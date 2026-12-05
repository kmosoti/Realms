CREATE TABLE entity(id TEXT PRIMARY KEY, label TEXT NOT NULL) STRICT;
CREATE TABLE evidence(id TEXT PRIMARY KEY, source_id TEXT NOT NULL, source_uri TEXT, content TEXT NOT NULL, sha256 TEXT NOT NULL) STRICT;
CREATE TABLE assertion(id TEXT PRIMARY KEY, subject TEXT NOT NULL REFERENCES entity, predicate TEXT NOT NULL,
    object TEXT REFERENCES entity, literal TEXT, author TEXT NOT NULL, CHECK ((object IS NULL) <> (literal IS NULL))) STRICT;
CREATE TABLE citation(assertion_id TEXT NOT NULL REFERENCES assertion, ordinal INTEGER NOT NULL, evidence_id TEXT NOT NULL REFERENCES evidence,
    PRIMARY KEY(assertion_id, ordinal), UNIQUE(assertion_id, evidence_id)) STRICT;
CREATE TABLE monograph(id TEXT PRIMARY KEY, title TEXT NOT NULL, head TEXT,
    FOREIGN KEY(id,head) REFERENCES edition(monograph_id,id)) STRICT;
CREATE TABLE edition(monograph_id TEXT NOT NULL REFERENCES monograph, id TEXT NOT NULL, parent TEXT, narrative TEXT NOT NULL,
    PRIMARY KEY(monograph_id,id), FOREIGN KEY(monograph_id,parent) REFERENCES edition(monograph_id,id)) STRICT;
CREATE TABLE selection(monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, ordinal INTEGER NOT NULL, assertion_id TEXT NOT NULL REFERENCES assertion,
    PRIMARY KEY(monograph_id,edition_id,ordinal), UNIQUE(monograph_id,edition_id,assertion_id),
    FOREIGN KEY(monograph_id,edition_id) REFERENCES edition(monograph_id,id)) STRICT;
CREATE TABLE edge(monograph_id TEXT NOT NULL, edition_id TEXT NOT NULL, ordinal INTEGER NOT NULL, subject TEXT NOT NULL, object TEXT NOT NULL,
    PRIMARY KEY(monograph_id,edition_id,ordinal), FOREIGN KEY(monograph_id,edition_id,ordinal) REFERENCES selection(monograph_id,edition_id,ordinal)) STRICT;
CREATE INDEX outgoing ON edge(monograph_id,edition_id,subject,ordinal);
CREATE INDEX incoming ON edge(monograph_id,edition_id,object,ordinal);
CREATE TRIGGER project_edge AFTER INSERT ON selection BEGIN
    INSERT INTO edge SELECT NEW.monograph_id,NEW.edition_id,NEW.ordinal,subject,object FROM assertion
        WHERE id=NEW.assertion_id AND object IS NOT NULL;
END;
PRAGMA user_version=1;
