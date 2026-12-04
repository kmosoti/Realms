use crate::domain::*;
use crate::error::{Error, Result};
use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Semaphore;

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        if matches!(
            err.sqlite_error_code(),
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
        ) {
            return Self::Busy;
        }
        eprintln!("Realms database error: {err}");
        Self::Internal
    }
}
#[derive(Clone)]
pub struct Database {
    path: Arc<PathBuf>,
    slots: Arc<Semaphore>,
    idle: Arc<Mutex<Vec<Connection>>>,
}
impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if path.as_os_str().is_empty() || path == Path::new(":memory:") {
            return Err(Error::Invalid(
                "a persistent database path is required".into(),
            ));
        }
        let mut db = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )?;
        configure(&db)?;
        let mode: String = db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
        if mode != "wal" {
            return Err(Error::Internal);
        }
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        match version {
            0 => tx.execute_batch(include_str!("../migrations/001.sql"))?,
            1 => (),
            _ => {
                return Err(Error::Invalid(format!(
                    "unsupported database version {version}"
                )));
            }
        }
        tx.commit()?;
        Ok(Self {
            path: Arc::new(path.into()),
            slots: Arc::new(Semaphore::new(8)),
            idle: Arc::new(Mutex::new(vec![db])),
        })
    }
    pub(crate) async fn run<T: Send + 'static>(
        &self,
        op: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let permit = self
            .slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| Error::Busy)?;
        let pool = self.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let idle = pool.idle.lock().map_err(|_| Error::Internal)?.pop();
            let mut db = match idle {
                Some(db) => db,
                None => {
                    let db = Connection::open_with_flags(
                        pool.path.as_path(),
                        OpenFlags::SQLITE_OPEN_READ_WRITE,
                    )?;
                    configure(&db)?;
                    db
                }
            };
            let result = op(&mut db);
            if db.is_autocommit() {
                pool.idle.lock().map_err(|_| Error::Internal)?.push(db);
            }
            result
        })
        .await
        .map_err(|_| Error::Internal)?
    }
}
fn configure(db: &Connection) -> Result<()> {
    db.busy_timeout(Duration::from_secs(3))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
    Ok(())
}

pub enum Resource {
    Entity,
    Evidence,
    Assertion,
    Monograph,
}
impl Resource {
    fn lookup(&self) -> &'static str {
        match self {
            Self::Entity => "SELECT 1 FROM entity WHERE id=?1",
            Self::Evidence => "SELECT 1 FROM evidence WHERE id=?1",
            Self::Assertion => "SELECT 1 FROM assertion WHERE id=?1",
            Self::Monograph => "SELECT 1 FROM monograph WHERE id=?1",
        }
    }
    fn exists(&self, db: &Connection, key: &str) -> Result<bool> {
        Ok(db
            .query_row(self.lookup(), [key], |_| Ok(()))
            .optional()?
            .is_some())
    }
    fn fresh(&self, db: &Connection, key: &str) -> Result<()> {
        id(key)?;
        if self.exists(db, key)? {
            return Err(Error::Conflict(format!("ID already exists: {key}")));
        }
        Ok(())
    }
    fn required(&self, db: &Connection, key: &str) -> Result<()> {
        if !self.exists(db, key)? {
            return Err(Error::Invalid(format!("missing required reference {key}")));
        }
        Ok(())
    }
}

pub fn entity(db: &mut Connection, input: Entity) -> Result<Json> {
    label(&input.label, "label", 512)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    Resource::Entity.fresh(&tx, &input.id)?;
    tx.execute(
        "INSERT INTO entity VALUES (?,?)",
        params![input.id, input.label],
    )?;
    tx.commit()?;
    Ok(json!(input))
}
pub fn evidence(db: &mut Connection, input: Evidence) -> Result<Json> {
    id(&input.source_id)?;
    if let Some(uri) = &input.source_uri {
        label(uri, "source_uri", 4096)?;
    }
    if input.content.len() > 1_048_576 {
        return Err(Error::Invalid("content exceeds 1 MiB".into()));
    }
    use std::fmt::Write;
    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(input.content.as_bytes()) {
        write!(digest, "{byte:02x}").expect("formatting into a String is infallible");
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    Resource::Evidence.fresh(&tx, &input.id)?;
    tx.execute(
        "INSERT INTO evidence VALUES (?,?,?,?,?)",
        params![
            input.id,
            input.source_id,
            input.source_uri,
            input.content,
            digest
        ],
    )?;
    let result = read(&tx, Resource::Evidence, &input.id)?;
    tx.commit()?;
    Ok(result)
}
pub fn assertion(db: &mut Connection, input: Assertion) -> Result<Json> {
    id(&input.subject)?;
    label(&input.predicate, "predicate", 256)?;
    label(&input.author, "author", 512)?;
    refs(&input.evidence, 256)?;
    let (object, literal) = match &input.value {
        Value::Entity(s) => {
            id(s)?;
            (Some(s), None)
        }
        Value::Text(s) => {
            label(s, "text", 65536)?;
            (None, Some(s))
        }
    };
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    Resource::Assertion.fresh(&tx, &input.id)?;
    Resource::Entity.required(&tx, &input.subject)?;
    if let Some(obj) = object {
        Resource::Entity.required(&tx, obj)?;
    }
    for reference in &input.evidence {
        Resource::Evidence.required(&tx, reference)?;
    }
    tx.execute(
        "INSERT INTO assertion VALUES (?,?,?,?,?,?)",
        params![
            input.id,
            input.subject,
            input.predicate,
            object,
            literal,
            input.author
        ],
    )?;
    let mut insert = tx.prepare("INSERT INTO citation VALUES (?,?,?)")?;
    for (i, e) in input.evidence.iter().enumerate() {
        insert.execute(params![input.id, i as i64, e])?;
    }
    drop(insert);
    tx.commit()?;
    Ok(json!(input))
}
pub fn monograph(db: &mut Connection, input: Monograph) -> Result<Json> {
    label(&input.title, "title", 512)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    Resource::Monograph.fresh(&tx, &input.id)?;
    tx.execute(
        "INSERT INTO monograph VALUES (?,?,NULL)",
        params![input.id, input.title],
    )?;
    tx.commit()?;
    Ok(json!({"id":input.id,"title":input.title,"head":null}))
}
pub fn read(db: &Connection, kind: Resource, key: &str) -> Result<Json> {
    id(key)?;
    let row = match kind {
        Resource::Entity => db.query_row("SELECT label FROM entity WHERE id=?", [key], |row| {
            Ok(json!(Entity {
                id: key.into(),
                label: row.get(0)?
            }))
        }),
        Resource::Evidence => db.query_row(
            "SELECT source_id, source_uri, content, sha256 FROM evidence WHERE id=?",
            [key],
            |row| {
                Ok(json!({
                    "id": key,
                    "source_id": row.get::<_, String>(0)?,
                    "source_uri": row.get::<_, Option<String>>(1)?,
                    "content": row.get::<_, String>(2)?,
                    "sha256": row.get::<_, String>(3)?,
                }))
            },
        ),
        Resource::Monograph => db.query_row(
            "SELECT title, head FROM monograph WHERE id=?",
            [key],
            |row| {
                Ok(json!({
                    "id": key,
                    "title": row.get::<_, String>(0)?,
                    "head": row.get::<_, Option<String>>(1)?,
                }))
            },
        ),
        Resource::Assertion => {
            let mut claim = db
                .query_row(
                    "SELECT subject, predicate, object, literal, author FROM assertion WHERE id=?",
                    [key],
                    |row| {
                        let value = match row.get::<_, Option<String>>(2)? {
                            Some(entity) => Value::Entity(entity),
                            None => Value::Text(row.get(3)?),
                        };
                        Ok(Assertion {
                            id: key.into(),
                            subject: row.get(0)?,
                            predicate: row.get(1)?,
                            value,
                            author: row.get(4)?,
                            evidence: Vec::new(),
                        })
                    },
                )
                .optional()?
                .ok_or_else(|| Error::Missing(key.into()))?;
            let mut stmt = db.prepare(
                "SELECT evidence_id FROM citation WHERE assertion_id=? ORDER BY ordinal",
            )?;
            claim.evidence = stmt
                .query_map([key], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            Ok(json!(claim))
        }
    };
    row.optional()?.ok_or_else(|| Error::Missing(key.into()))
}

fn edition_row(db: &Connection, book: &str, key: &str) -> Result<Option<(Option<String>, String)>> {
    Ok(db
        .query_row(
            "SELECT parent,narrative FROM edition WHERE monograph_id=? AND id=?",
            [book, key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}
fn selection(db: &Connection, book: &str, key: &str) -> Result<Vec<String>> {
    let mut stmt = db.prepare(
        "SELECT assertion_id FROM selection WHERE monograph_id=? AND edition_id=? ORDER BY ordinal",
    )?;
    Ok(stmt
        .query_map([book, key], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
pub fn edition(db: &Connection, book: &str, key: &str) -> Result<Json> {
    id(book)?;
    id(key)?;
    let (parent, narrative) =
        edition_row(db, book, key)?.ok_or_else(|| Error::Missing(key.into()))?;
    Ok(
        json!({"id":key,"monograph_id":book,"parent":parent,"narrative":narrative,"assertions":selection(db,book,key)?}),
    )
}
pub fn publish(db: &mut Connection, book: &str, input: Publish) -> Result<(bool, Json)> {
    id(book)?;
    id(&input.id)?;
    if let Some(parent) = &input.expected_head {
        id(parent)?;
    }
    if input.narrative.len() > 262144 {
        return Err(Error::Invalid("narrative exceeds 256 KiB".into()));
    }
    refs(&input.assertions, 4096)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some((parent, narrative)) = edition_row(&tx, book, &input.id)? {
        if parent != input.expected_head
            || narrative != input.narrative
            || selection(&tx, book, &input.id)? != input.assertions
        {
            return Err(Error::Conflict(format!(
                "edition ID already used: {}",
                input.id
            )));
        }
        let result = edition(&tx, book, &input.id)?;
        tx.commit()?;
        return Ok((false, result));
    }
    let head: Option<String> = tx
        .query_row("SELECT head FROM monograph WHERE id=?", [book], |r| {
            r.get(0)
        })
        .optional()?
        .ok_or_else(|| Error::Missing(book.into()))?;
    if head != input.expected_head {
        return Err(Error::Conflict(
            "expected_head differs from current head".into(),
        ));
    }
    tx.execute(
        "INSERT INTO edition VALUES (?,?,?,?)",
        params![book, input.id, head, input.narrative],
    )?;
    let mut insert = tx.prepare("INSERT INTO selection VALUES (?,?,?,?)")?;
    for (i, a) in input.assertions.iter().enumerate() {
        Resource::Assertion.required(&tx, a)?;
        insert.execute(params![book, input.id, i as i64, a])?;
    }
    drop(insert);
    tx.execute(
        "UPDATE monograph SET head=? WHERE id=?",
        params![input.id, book],
    )?;
    let result = edition(&tx, book, &input.id)?;
    tx.commit()?;
    Ok((true, result))
}
pub fn atlas(db: &Connection, book: &str, key: &str, entity: &str, page: Page) -> Result<Json> {
    id(book)?;
    id(key)?;
    id(entity)?;
    let limit = page.limit.unwrap_or(25);
    if !(1..=100).contains(&limit) || page.after.is_some_and(|cursor| cursor < 0) {
        return Err(Error::Invalid(
            "limit must be 1–100 and after must be nonnegative".into(),
        ));
    }
    if db
        .query_row(
            "SELECT 1 FROM edition WHERE monograph_id=? AND id=?",
            [book, key],
            |_| Ok(()),
        )
        .optional()?
        .is_none()
    {
        return Err(Error::Missing(key.into()));
    }
    if !Resource::Entity.exists(db, entity)? {
        return Err(Error::Missing(entity.into()));
    }
    let column = match page.direction {
        Direction::Out => "subject",
        Direction::In => "object",
    };
    let sql=format!("SELECT e.ordinal,s.assertion_id,e.subject,a.predicate,e.object FROM edge e
        JOIN selection s USING (monograph_id,edition_id,ordinal) JOIN assertion a ON a.id=s.assertion_id
        WHERE e.monograph_id=? AND e.edition_id=? AND e.{column}=? AND e.ordinal>? ORDER BY e.ordinal LIMIT ?");
    let mut stmt = db.prepare(&sql)?;
    #[derive(serde::Serialize)]
    struct Edge {
        ordinal: i64,
        assertion_id: String,
        subject: String,
        predicate: String,
        object: String,
    }
    let mut edges = stmt
        .query_map(
            params![book, key, entity, page.after.unwrap_or(-1), limit + 1],
            |row| {
                Ok(Edge {
                    ordinal: row.get(0)?,
                    assertion_id: row.get(1)?,
                    subject: row.get(2)?,
                    predicate: row.get(3)?,
                    object: row.get(4)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let next = if edges.len() > usize::from(limit) {
        edges.pop();
        edges.last().map(|edge| edge.ordinal)
    } else {
        None
    };
    Ok(json!({"edges":edges,"next_after":next}))
}
