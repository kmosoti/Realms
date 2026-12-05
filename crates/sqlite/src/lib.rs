use realms_core::*;
use rusqlite::{Connection, ErrorCode, OpenFlags, TransactionBehavior};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Semaphore;

#[derive(Debug)]
pub enum Error {
    Invalid(String),
    Conflict(String),
    Missing(String),
    Busy,
    Internal,
}
pub type Result<T> = std::result::Result<T, Error>;
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) | Self::Conflict(s) | Self::Missing(s) => f.write_str(s),
            Self::Busy => f.write_str("database busy"),
            Self::Internal => f.write_str("database operation failed"),
        }
    }
}
impl std::error::Error for Error {}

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
            0 => {
                tx.execute_batch(include_str!("../migrations/001.sql"))?;
                tx.execute_batch(include_str!("../migrations/002.sql"))?;
            }
            1 => tx.execute_batch(include_str!("../migrations/002.sql"))?,
            2 => (),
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
    /// Explicitly load the demonstration fixtures; ordinary database opening never seeds.
    pub async fn seed_demo(&self) -> Result<()> {
        self.run(seed::seed).await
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
    screen::register_functions(db)?;
    db.busy_timeout(Duration::from_secs(3))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
    Ok(())
}

pub mod legacy;
pub mod screen;
pub mod seed;

impl From<Error> for realms_app::Error {
    fn from(error: Error) -> Self {
        match error {
            Error::Invalid(s) => Self::Invalid(s),
            Error::Conflict(s) => Self::Conflict(s),
            Error::Missing(s) => Self::Missing(s),
            Error::Busy => Self::Busy,
            Error::Internal => Self::Internal,
        }
    }
}

macro_rules! service_method {
    ($name:ident ($($arg:ident : $ty:ty),*) -> $out:ty => $operation:expr) => {
        fn $name(&self, $($arg: $ty),*) -> realms_app::BoxFuture<'_, $out> {
            Box::pin(async move { self.run(move |db| ($operation)(db, $($arg),*)).await.map_err(Into::into) })
        }
    };
}
impl realms_app::Service for Database {
    fn health(&self) -> realms_app::BoxFuture<'_, ()> {
        Box::pin(async move {
            self.run(|db| {
                db.query_row("SELECT 1", [], |_| Ok(()))?;
                Ok(())
            })
            .await
            .map_err(Into::into)
        })
    }
    service_method!(create_entity(input: realms_core::Entity) -> realms_core::Entity => legacy::entity);
    service_method!(entity(id: String) -> realms_core::Entity => |db: &mut Connection, id: String| legacy::read_entity(db, &id));
    service_method!(create_evidence(input: realms_core::EvidenceInput) -> realms_core::Evidence => legacy::evidence);
    service_method!(evidence(id: String) -> realms_core::Evidence => |db: &mut Connection, id: String| legacy::read_evidence(db, &id));
    service_method!(create_assertion(input: realms_core::Assertion) -> realms_core::Assertion => legacy::assertion);
    service_method!(assertion(id: String) -> realms_core::Assertion => |db: &mut Connection, id: String| legacy::read_assertion(db, &id));
    service_method!(create_monograph(input: realms_core::MonographInput) -> realms_core::Monograph => legacy::monograph);
    service_method!(monograph(id: String) -> realms_core::Monograph => |db: &mut Connection, id: String| legacy::read_monograph(db, &id));
    service_method!(publish(book: String, input: realms_core::Publish) -> realms_app::Published => |db: &mut Connection, book: String, input| legacy::publish(db, &book, input).map(|(created, edition)| realms_app::Published { created, edition }));
    service_method!(edition(book: String, edition: String) -> realms_core::Edition => |db: &mut Connection, book: String, edition: String| legacy::edition(db, &book, &edition));
    service_method!(edition_evidence(book: String, edition: String, page: EvidenceRequest) -> EvidencePage => legacy::edition_evidence);
    service_method!(atlas_edges(book: String, edition: String, entity: String, page: realms_core::Page) -> realms_core::EdgePage => |db: &mut Connection, book: String, edition: String, entity: String, page| legacy::atlas(db, &book, &edition, &entity, page));
    service_method!(library(filter: LibraryFilter, page: ListRequest) -> List<LibraryItem> => screen::library);
    service_method!(editions(book: String, page: ListRequest) -> List<Edition> => screen::editions);
    service_method!(chapters(book: String, edition: String, page: ChapterRequest) -> ChapterPage => screen::chapters);
    service_method!(passage(reference: PassageRef) -> Passage => screen::passage);
    service_method!(comparison(id: String) -> Comparison => screen::comparison);
    service_method!(passage_comparisons(reference: PassageRef, page: ListRequest) -> List<Comparison> => screen::passage_comparisons);
    service_method!(related_works(reference: PassageRef, page: ListRequest) -> List<LibraryItem> => screen::related_works);
    service_method!(comparisons(page: ListRequest) -> List<Comparison> => screen::comparisons);
    service_method!(atlas_view(book: String, edition: String, page: Page) -> EditionAtlas => screen::atlas_view);
    service_method!(atlas_topic(id: String) -> AtlasNode => screen::atlas_topic);
    service_method!(atlas_topics(page: ListRequest) -> List<AtlasNode> => screen::atlas_topics);
    service_method!(atlas_links(page: AtlasLinkRequest) -> AtlasLinkPage => screen::atlas_links);
    service_method!(atlas_neighbors(id: String, page: ListRequest) -> List<AtlasNode> => screen::atlas_neighbors);
    service_method!(curators(page: ListRequest) -> List<Curator> => screen::curators);
    service_method!(draft(id: String) -> Draft => screen::read_draft);
    service_method!(drafts(page: ListRequest) -> List<Draft> => screen::drafts);
    service_method!(save_draft(draft: Draft) -> Draft => screen::save_draft);
    service_method!(publish_draft(input: DraftPublication) -> realms_app::Published => screen::publish_draft);
    service_method!(delete_draft(id: String) -> () => screen::delete_draft);
    service_method!(notes(reference: PassageRef, page: ListRequest) -> List<Note> => screen::notes);
    service_method!(save_note(note: Note) -> Note => screen::save_note);
    service_method!(delete_note(id: String) -> () => screen::delete_note);
    service_method!(preferences() -> Preferences => screen::preferences);
    service_method!(save_preferences(prefs: Preferences) -> Preferences => screen::save_preferences);
    service_method!(bookmarks(page: ListRequest) -> List<String> => screen::bookmarks);
    service_method!(set_bookmark(book: String, saved: bool) -> () => screen::set_bookmark);
    service_method!(imports(page: ListRequest) -> List<Import> => screen::imports);
    service_method!(import_legacy(input: LegacyImport) -> ImportReport => screen::import_legacy);
    service_method!(save_import(import: Import) -> Import => screen::save_import);
}
