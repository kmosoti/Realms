//! Reproducible, local SQLite microbenchmark for the Atlas cursor query.
use rusqlite::{Connection, params};
use std::{error::Error, time::Instant};

const ROWS: i64 = 100_000;
const RUNS: usize = 100;
const QUERY_PREFIX: &str =
    "SELECT e.ordinal,s.assertion_id,e.subject,a.predicate,e.object FROM edge e
    JOIN selection s USING (monograph_id,edition_id,ordinal) JOIN assertion a ON a.id=s.assertion_id
    WHERE e.monograph_id=?1 AND e.edition_id=?2 AND e.";

pub fn run() -> Result<(), Box<dyn Error>> {
    let temp = tempfile::tempdir()?;
    let mut db = Connection::open(temp.path().join("benchmark.sqlite3"))?;
    db.execute_batch(include_str!("../../crates/sqlite/migrations/001.sql"))?;
    {
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO entity VALUES ('hub','Hub'),('target','Target'),('source','Source'),('other','Other')",
            [],
        )?;
        tx.execute(
            "INSERT INTO monograph(id,title) VALUES ('book','Benchmark')",
            [],
        )?;
        tx.execute(
            "INSERT INTO edition(monograph_id,id,narrative) VALUES ('book','one','Benchmark')",
            [],
        )?;
        {
            let mut assertion = tx.prepare("INSERT INTO assertion(id,subject,predicate,object,author) VALUES (?1,?2,'relates',?3,'benchmark')")?;
            let mut selection = tx.prepare("INSERT INTO selection VALUES ('book','one',?1,?2)")?;
            for ordinal in 0..ROWS {
                let id = format!("claim-{ordinal:08}");
                let (subject, object) = match ordinal % 4 {
                    0 => ("hub", "target"),
                    1 => ("source", "hub"),
                    2 => ("other", "target"),
                    _ => ("source", "other"),
                };
                assertion.execute(params![id, subject, object])?;
                selection.execute(params![ordinal, id])?;
            }
        }
        tx.commit()?;
    }
    db.execute_batch("ANALYZE")?;
    let version: String = db.query_row("SELECT sqlite_version()", [], |r| r.get(0))?;
    let bytes = std::fs::metadata(temp.path().join("benchmark.sqlite3"))?.len();
    println!(
        "Atlas SQLite benchmark: SQLite {version}; {ROWS} assertions and edges; 1 edition; 4 entities; 25,000 matches per direction and 75,000 distractors; {bytes} database bytes"
    );
    println!(
        "On-disk temporary database, warm cache; {RUNS} measured queries per cursor; page size 25 (+1 lookahead); excludes fixture creation and HTTP/serialization."
    );
    for (direction, column, index, remainder) in [
        ("outgoing", "subject", "outgoing", 0_i64),
        ("incoming", "object", "incoming", 1_i64),
    ] {
        let sql = format!("{QUERY_PREFIX}{column}=?3 AND e.ordinal>?4 ORDER BY e.ordinal LIMIT ?5");
        println!("{direction} query plan:");
        let mut plan = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
        let lines = plan
            .query_map(params!["book", "one", "hub", -1_i64, 26], |row| {
                row.get::<_, String>(3)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for line in &lines {
            println!("  {line}");
        }
        if !lines.iter().any(|s| s.contains(index)) {
            return Err(
                format!("Atlas {direction} query plan does not use the {index} index").into(),
            );
        }
        let mut query = db.prepare(&sql)?;
        for (label, after) in [
            ("first", -1_i64),
            ("middle", ROWS / 2),
            ("near end", ROWS - 108),
        ] {
            let execute = |stmt: &mut rusqlite::Statement<'_>| -> rusqlite::Result<usize> {
                let mut rows = stmt.query(params!["book", "one", "hub", after, 26])?;
                let mut count = 0;
                while let Some(row) = rows.next()? {
                    let ordinal: i64 = row.get(0)?;
                    let _: (String, String, String, String) =
                        (row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
                    if ordinal <= after || ordinal % 4 != remainder {
                        return Err(rusqlite::Error::InvalidQuery);
                    }
                    count += 1;
                }
                Ok(count)
            };
            for _ in 0..5 {
                if execute(&mut query)? != 26 {
                    return Err(format!("unexpected {direction} {label} warmup page size").into());
                }
            }
            let mut samples = Vec::with_capacity(RUNS);
            for _ in 0..RUNS {
                let start = Instant::now();
                let count = execute(&mut query)?;
                let elapsed = start.elapsed();
                if count != 26 {
                    return Err(format!("unexpected {direction} {label} page size: {count}").into());
                }
                samples.push(elapsed.as_secs_f64() * 1_000.0);
            }
            samples.sort_by(f64::total_cmp);
            println!(
                "{direction} {label}: p50 {:.3} ms, p95 {:.3} ms",
                samples[RUNS / 2],
                samples[(RUNS * 95 / 100) - 1]
            );
        }
    }
    Ok(())
}
