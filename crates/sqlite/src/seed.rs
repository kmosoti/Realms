//! Explicit, transactional installation of the prototype's demonstration data.
//!
//! This is never run implicitly during migration. A completed seed is marked in
//! the same transaction; subsequent calls leave all data untouched. A collision
//! with existing identifiers aborts the transaction instead of replacing data.

use std::collections::HashMap;

use rusqlite::{Connection, Error as SqlError, ErrorCode, params};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{Error, Result};

#[derive(Deserialize)]
struct Fixtures {
    subjects: Vec<Subject>,
    links: Vec<[String; 2]>,
    books: Vec<Book>,
    editions: Vec<Edition>,
    foundations: HashMap<String, Foundation>,
    #[serde(rename = "fieldNotes")]
    field_notes: Vec<Note>,
}
#[derive(Deserialize)]
struct Subject {
    id: String,
    name: String,
    x: f64,
    y: f64,
    z: f64,
    color: String,
    description: String,
}
#[derive(Deserialize)]
struct Book {
    id: String,
    name: String,
    subtitle: String,
    curator: String,
    kind: String,
    color: String,
    ink: String,
    cover: i64,
    subjects: Vec<String>,
    chapters: Vec<Chapter>,
}
#[derive(Deserialize)]
struct Chapter {
    title: String,
    body: Vec<String>,
}
#[derive(Deserialize)]
struct Edition {
    number: u8,
    date: String,
    title: String,
    description: String,
}
#[derive(Deserialize)]
struct Foundation {
    title: String,
    initial: String,
    revised: String,
}
#[derive(Deserialize)]
struct Note {
    revision: String,
    text: String,
    passages: Vec<Passage>,
}
#[derive(Deserialize)]
struct Passage {
    #[serde(rename = "bookId")]
    book_id: String,
    edition: u8,
    #[serde(rename = "chapterIndex")]
    chapter_index: i64,
}

/// Install the pinned demo once, or report a collision without overwriting data.
pub fn seed(conn: &mut Connection) -> Result<()> {
    let fixtures: Fixtures =
        serde_json::from_str(include_str!("seed/fixtures.json")).map_err(|_| Error::Internal)?;
    let tx = conn.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS realms_demo_seed (id INTEGER PRIMARY KEY CHECK(id = 1)) STRICT;")?;
    let installed: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM realms_demo_seed WHERE id = 1)",
        [],
        |r| r.get(0),
    )?;
    if installed {
        return Ok(());
    }
    let result = (|| -> rusqlite::Result<()> {
        for (id, name, description) in [
            ("human", "Human curator", "Architecture and engineering."),
            ("ai", "AI curator", "Mathematics and simulation."),
            (
                "joint",
                "Joint curatorship",
                "Research on learning and reasoning.",
            ),
        ] {
            tx.execute(
                "INSERT INTO screen_curator (id,name,description) VALUES (?1,?2,?3)",
                params![id, name, description],
            )?;
        }
        for s in &fixtures.subjects {
            tx.execute(
                "INSERT INTO entity (id,label) VALUES (?1,?2)",
                params![s.id, s.name],
            )?;
            tx.execute("INSERT INTO screen_subject (id,name,x,y,z,color,description) VALUES (?1,?2,?3,?4,?5,?6,?7)", params![s.id,s.name,s.x,s.y,s.z,s.color,s.description])?;
        }
        for [a, b] in &fixtures.links {
            tx.execute(
                "INSERT INTO screen_subject_link (source_id,target_id) VALUES (?1,?2)",
                params![a, b],
            )?;
        }
        for b in &fixtures.books {
            let curator = match b.curator.as_str() {
                "Human curator" => "human",
                "AI curator" => "ai",
                "Joint curatorship" => "joint",
                _ => unreachable!("pinned fixture curator"),
            };
            tx.execute(
                "INSERT INTO monograph (id,title) VALUES (?1,?2)",
                params![b.id, b.name],
            )?;
            tx.execute("INSERT INTO screen_monograph (monograph_id,subtitle,curator,kind,color,ink,cover) VALUES (?1,?2,?3,?4,?5,?6,?7)", params![b.id,b.subtitle,curator,b.kind,b.color,b.ink,b.cover])?;
            for (ordinal, subject) in b.subjects.iter().enumerate() {
                tx.execute("INSERT INTO screen_monograph_subject (monograph_id,subject_id,ordinal) VALUES (?1,?2,?3)", params![b.id,subject,ordinal as i64])?;
            }
            let foundation = &fixtures.foundations[&b.id];
            // Insert parent-first so the existing edition ancestry FK remains valid.
            for number in 1..=3 {
                let id = number.to_string();
                let parent = if number == 1 {
                    None
                } else {
                    Some((number - 1).to_string())
                };
                let chapters = if number == 3 {
                    b.chapters
                        .iter()
                        .map(|c| (&c.title, c.body.clone()))
                        .collect::<Vec<_>>()
                } else {
                    vec![(
                        &foundation.title,
                        vec![if number == 1 {
                            foundation.initial.clone()
                        } else {
                            foundation.revised.clone()
                        }],
                    )]
                };
                let narrative = chapters
                    .iter()
                    .flat_map(|(_, body)| body.iter())
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n\n");
                tx.execute(
                    "INSERT INTO edition (monograph_id,id,parent,narrative) VALUES (?1,?2,?3,?4)",
                    params![b.id, id, parent, narrative],
                )?;
                // The prototype graph is an editorial association, not a claim
                // that the text explicitly cites or proves the association.
                let links = fixtures
                    .links
                    .iter()
                    .filter(|[a, target]| b.subjects.contains(a) && b.subjects.contains(target))
                    .collect::<Vec<_>>();
                let link_list = links
                    .iter()
                    .map(|[a, b]| format!("{a} -- {b}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let evidence_id = format!("demo-{}-{}-graph", b.id, id);
                let content = format!(
                    "Prototype curated topic associations selected for {} edition {}: {}. These associations are editorial, not citations asserted by the edition text.\n\nEdition text:\n{}",
                    b.name, id, link_list, narrative
                );
                let digest: String = Sha256::digest(content.as_bytes())
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                tx.execute("INSERT INTO evidence (id,source_id,source_uri,content,sha256) VALUES (?1,?2,NULL,?3,?4)", params![evidence_id,format!("demo-{}-{}",b.id,id),content,digest])?;
                for (ordinal, [source, target]) in links.iter().enumerate() {
                    let assertion_id = format!("demo-{}-{}-edge-{}", b.id, id, ordinal);
                    tx.execute("INSERT INTO assertion (id,subject,predicate,object,literal,author) VALUES (?1,?2,'demo-topic-association',?3,NULL,'prototype')", params![assertion_id,source,target])?;
                    tx.execute(
                        "INSERT INTO citation (assertion_id,ordinal,evidence_id) VALUES (?1,0,?2)",
                        params![assertion_id, evidence_id],
                    )?;
                    tx.execute("INSERT INTO selection (monograph_id,edition_id,ordinal,assertion_id) VALUES (?1,?2,?3,?4)", params![b.id,id,ordinal as i64,assertion_id])?;
                }
                let metadata = fixtures
                    .editions
                    .iter()
                    .find(|e| e.number == number)
                    .expect("pinned edition metadata");
                tx.execute("INSERT INTO screen_edition (monograph_id,edition_id,date,title,description) VALUES (?1,?2,?3,?4,?5)", params![b.id,id,metadata.date,metadata.title,metadata.description])?;
                for (ordinal, (title, body)) in chapters.iter().enumerate() {
                    let json = serde_json::to_string(body).expect("string array serializes");
                    tx.execute("INSERT INTO screen_chapter (monograph_id,edition_id,ordinal,title,body) VALUES (?1,?2,?3,?4,?5)", params![b.id,id,ordinal as i64,title,json])?;
                }
            }
            tx.execute("UPDATE monograph SET head='3' WHERE id=?1", params![b.id])?;
        }
        for (index, note) in fixtures.field_notes.iter().enumerate() {
            let id = format!("field-note-{}", index + 1);
            tx.execute(
                "INSERT INTO screen_note (id,revision,text) VALUES (?1,?2,?3)",
                params![id, note.revision, note.text],
            )?;
            for p in &note.passages {
                tx.execute("INSERT INTO screen_note_passage (note_id,monograph_id,edition_id,chapter_ordinal) VALUES (?1,?2,?3,?4)", params![id,p.book_id,p.edition.to_string(),p.chapter_index])?;
            }
        }
        tx.execute("INSERT INTO realms_demo_seed (id) VALUES (1)", [])?;
        Ok(())
    })();
    match result {
        Ok(()) => {
            tx.commit()?;
            Ok(())
        }
        Err(SqlError::SqliteFailure(ref e, _)) if e.code == ErrorCode::ConstraintViolation => Err(
            Error::Conflict("demo seed conflicts with existing data; no changes were made".into()),
        ),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        db.execute_batch(include_str!("../migrations/001.sql"))
            .unwrap();
        db.execute_batch(include_str!("../migrations/002.sql"))
            .unwrap();
        db
    }

    #[test]
    fn seed_preserves_user_changes_on_repeat_and_pins_graph_evidence() {
        let mut db = database();
        seed(&mut db).unwrap();
        let count = |table: &str| -> i64 {
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
        };
        assert_eq!(
            (
                count("monograph"),
                count("edition"),
                count("screen_subject")
            ),
            (4, 12, 8)
        );
        assert_eq!(count("screen_subject_link"), 12);
        assert_eq!(
            db.query_row(
                "SELECT text FROM screen_note WHERE revision='0.3'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "Pair each observation with its service path and collection conditions so readers can check the comparison."
        );
        assert!(db.query_row("SELECT EXISTS(SELECT 1 FROM edge e JOIN selection s ON e.monograph_id=s.monograph_id AND e.edition_id=s.edition_id AND e.ordinal=s.ordinal JOIN citation c ON c.assertion_id=s.assertion_id JOIN evidence v ON v.id=c.evidence_id WHERE e.monograph_id='fabric' AND e.edition_id='1' AND e.subject='rust' AND e.object='sansio' AND v.content LIKE '%editorial%')", [], |r| r.get::<_, bool>(0)).unwrap());
        db.execute("UPDATE monograph SET title='custom' WHERE id='fabric'", [])
            .unwrap();
        seed(&mut db).unwrap();
        assert_eq!(
            db.query_row("SELECT title FROM monograph WHERE id='fabric'", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            "custom"
        );
    }

    #[test]
    fn collision_rolls_back_every_insert() {
        let mut db = database();
        db.execute(
            "INSERT INTO monograph(id,title) VALUES ('latent','existing')",
            [],
        )
        .unwrap();
        assert!(matches!(seed(&mut db), Err(Error::Conflict(_))));
        assert_eq!(
            db.query_row("SELECT count(*) FROM monograph", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM screen_curator", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            db.query_row("SELECT title FROM monograph WHERE id='latent'", [], |r| {
                r.get::<_, String>(0)
            })
            .unwrap(),
            "existing"
        );
    }
}
