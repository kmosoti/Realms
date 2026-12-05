-- Add screen projections and owner-authored data without changing existing editions.
CREATE TABLE screen_curator (id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL) STRICT;
CREATE TABLE screen_monograph (
    monograph_id TEXT PRIMARY KEY REFERENCES monograph(id),
    subtitle TEXT NOT NULL, curator TEXT NOT NULL REFERENCES screen_curator(id), kind TEXT NOT NULL,
    color TEXT NOT NULL, ink TEXT NOT NULL, cover INTEGER NOT NULL
) STRICT;
CREATE TABLE screen_subject (
    id TEXT PRIMARY KEY, name TEXT NOT NULL, x REAL NOT NULL, y REAL NOT NULL,
    z REAL NOT NULL, color TEXT NOT NULL, description TEXT NOT NULL
) STRICT;
CREATE TABLE screen_subject_link (
    source_id TEXT NOT NULL REFERENCES screen_subject(id),
    target_id TEXT NOT NULL REFERENCES screen_subject(id),
    PRIMARY KEY(source_id,target_id), CHECK(source_id <> target_id)
) STRICT;
-- The global graph is a deduplicated projection of published edges and curated links.
CREATE TABLE global_atlas_pair (source_id TEXT NOT NULL, target_id TEXT NOT NULL, PRIMARY KEY(source_id,target_id)) STRICT;
CREATE INDEX global_atlas_pair_reverse ON global_atlas_pair(target_id,source_id);
INSERT OR IGNORE INTO global_atlas_pair SELECT subject,object FROM edge;
CREATE TRIGGER global_atlas_from_edge AFTER INSERT ON edge BEGIN
    INSERT OR IGNORE INTO global_atlas_pair VALUES(NEW.subject,NEW.object);
END;
CREATE TRIGGER global_atlas_from_editorial AFTER INSERT ON screen_subject_link BEGIN
    INSERT OR IGNORE INTO global_atlas_pair VALUES(NEW.source_id,NEW.target_id);
END;
CREATE TABLE screen_monograph_subject (
    monograph_id TEXT NOT NULL REFERENCES monograph(id),
    subject_id TEXT NOT NULL REFERENCES screen_subject(id), ordinal INTEGER NOT NULL CHECK(ordinal >= 0),
    PRIMARY KEY(monograph_id,ordinal), UNIQUE(monograph_id,subject_id)
) STRICT;
CREATE TABLE screen_edition (
    monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, date TEXT NOT NULL, title TEXT NOT NULL, description TEXT NOT NULL,
    PRIMARY KEY(monograph_id,edition_id), FOREIGN KEY(monograph_id,edition_id) REFERENCES edition(monograph_id,id)
) STRICT;
CREATE TABLE screen_chapter (
    monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, ordinal INTEGER NOT NULL CHECK(ordinal >= 0),
    title TEXT NOT NULL, body TEXT NOT NULL,
    PRIMARY KEY(monograph_id,edition_id,ordinal),
    FOREIGN KEY(monograph_id,edition_id) REFERENCES edition(monograph_id,id)
) STRICT;
CREATE TABLE screen_note (id TEXT PRIMARY KEY, revision TEXT NOT NULL, text TEXT NOT NULL) STRICT;
CREATE TABLE screen_note_passage (
    note_id TEXT NOT NULL REFERENCES screen_note(id), monograph_id TEXT NOT NULL,
    edition_id TEXT NOT NULL, chapter_ordinal INTEGER NOT NULL,
    PRIMARY KEY(note_id,monograph_id,edition_id,chapter_ordinal),
    FOREIGN KEY(monograph_id,edition_id,chapter_ordinal) REFERENCES screen_chapter(monograph_id,edition_id,ordinal)
) STRICT;
CREATE INDEX screen_note_passage_lookup ON screen_note_passage(monograph_id,edition_id,chapter_ordinal,note_id);
CREATE TABLE owner_draft (
    id TEXT PRIMARY KEY, title TEXT NOT NULL, summary TEXT NOT NULL
) STRICT;
CREATE TABLE owner_draft_subject (
    draft_id TEXT NOT NULL REFERENCES owner_draft(id) ON DELETE CASCADE,
    subject_id TEXT NOT NULL REFERENCES screen_subject(id), ordinal INTEGER NOT NULL CHECK(ordinal >= 0),
    PRIMARY KEY(draft_id,ordinal), UNIQUE(draft_id,subject_id)
) STRICT;
CREATE TABLE owner_annotation (
    id TEXT PRIMARY KEY, monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL,
    chapter_ordinal INTEGER NOT NULL, text TEXT NOT NULL,
    FOREIGN KEY(monograph_id,edition_id,chapter_ordinal) REFERENCES screen_chapter(monograph_id,edition_id,ordinal)
) STRICT;
CREATE INDEX owner_annotation_passage ON owner_annotation(monograph_id,edition_id,chapter_ordinal);
CREATE TABLE owner_bookmark (monograph_id TEXT PRIMARY KEY REFERENCES monograph(id)) STRICT;
CREATE TABLE owner_preferences (
    id INTEGER PRIMARY KEY CHECK(id=1), book_id TEXT, edition_id TEXT, chapter INTEGER, theme TEXT NOT NULL,
    FOREIGN KEY(book_id,edition_id,chapter) REFERENCES screen_chapter(monograph_id,edition_id,ordinal),
    CHECK((book_id IS NULL AND edition_id IS NULL AND chapter IS NULL) OR (book_id IS NOT NULL AND edition_id IS NOT NULL AND chapter IS NOT NULL))
) STRICT;
CREATE TABLE owner_import (id TEXT PRIMARY KEY, title TEXT NOT NULL, source_uri TEXT, content TEXT NOT NULL) STRICT;
CREATE TABLE draft_publication (
    monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, draft_id TEXT NOT NULL,
    snapshot TEXT NOT NULL, chapters TEXT NOT NULL,
    PRIMARY KEY(monograph_id,edition_id), FOREIGN KEY(monograph_id,edition_id) REFERENCES edition(monograph_id,id)
) STRICT;
CREATE TABLE screen_edition_subject (
    monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, ordinal INTEGER NOT NULL CHECK(ordinal>=0),
    subject_id TEXT NOT NULL REFERENCES screen_subject(id),
    PRIMARY KEY(monograph_id,edition_id,ordinal), UNIQUE(monograph_id,edition_id,subject_id),
    FOREIGN KEY(monograph_id,edition_id) REFERENCES edition(monograph_id,id)
) STRICT;
CREATE TABLE legacy_import_receipt (id TEXT PRIMARY KEY, source TEXT NOT NULL, report TEXT NOT NULL) STRICT;
PRAGMA user_version=2;
