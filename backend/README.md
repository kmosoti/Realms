# Realms Service

The service stores independent entities, evidence revisions, and assertions. Publish an ordered selection of assertions as an edition, then retrieve its narrative and citations after newer editions are published. An assertion whose value is an entity becomes an Atlas link in the editions that include it.

## Start the Service

Rust 1.100.1 is pinned in the workspace. Build the browser assets with `cargo xtask build`, then start the server from the repository root. The server also serves the browser interface.

```sh
cargo run --locked -p realms-service
curl --fail-with-body http://127.0.0.1:3000/healthz
```

Set `REALMS_DB` to choose the database file. It defaults to `realms.sqlite3`. Set `REALMS_BIND` to choose a loopback address and port. This service is for local use. An assertion's `author` is attribution supplied by the caller.

## Publish an Edition

Run the following against an empty database. The evidence is a fixture for a FabricO11y query result. The `content` field holds the exact UTF-8 bytes Realms retains and hashes.

```sh
base=http://127.0.0.1:3000/v1
post() { curl --fail-with-body -sS "$base/$1" -H 'Content-Type: application/json' -d "$2" && printf '\n'; }

post entities '{"id":"fabric","label":"FabricO11y"}'
post entities '{"id":"replay","label":"Replay"}'
post evidence '{"id":"run-43-v1","source_id":"fabric-fixture","content":"{\"run\":43,\"observed_replays\":2}"}'
post assertions '{"id":"claim-1","subject":"fabric","predicate":"examines","value":{"kind":"entity","value":"replay"},"author":"curator-one","evidence":["run-43-v1"]}'
post monographs '{"id":"fabric-review","title":"FabricO11y replay review"}'
post monographs/fabric-review/editions '{"id":"first","expected_head":null,"narrative":"Two replays were observed in this run.","assertions":["claim-1"]}'

curl --fail-with-body "$base/monographs/fabric-review/editions/first"
curl --fail-with-body "$base/assertions/claim-1"
curl --fail-with-body "$base/evidence/run-43-v1"
curl --fail-with-body "$base/monographs/fabric-review/editions/first/atlas/fabric?direction=out&limit=25"
```

To publish a subsequent edition, supply a new edition ID and the current head as `expected_head`. A new edition returns `201`. Retrying an identical request returns the existing edition with `200`, even after the head advances. A stale head or a reused ID with different content returns `409`. Unknown dependencies return `422` and leave the head at its previous edition. Entity, evidence, assertion, and Monograph creation return `409` when their IDs are reused.

The API accepts request bodies up to 2 MiB. Decoded evidence content can occupy up to 1 MiB, and a narrative can occupy up to 262,144 bytes. JSON escaping counts toward the request limit. The service reuses up to eight SQLite connections and returns `503` when all database slots are occupied.

Atlas accepts `direction=in` or `direction=out`. For another page, send the returned `next_after` as `after` with the same edition, entity, and direction. Results are ordered by their zero-based positions in the edition. A page contains at most 100 links. SQLite indexes each direction by Monograph, edition, entity, and position, so a page can seek to its cursor and read forward through matching links.

## Check the Model and Implementation

```sh
cargo xtask prove
cargo xtask test
cargo xtask arch
```

The Lean model describes publication as an append to a ledger. Its cursor theorem identifies the exact remaining suffix of a strictly ordered list after its last returned ordinal. Z3 checks the publication conditions and produces a counterexample for an inclusive cursor. The model assumes serialized publication, immutable dependencies, and ordered unique ordinals. The model does not cover the browser, the full database implementation, or concurrent execution. Integration tests exercise publication and cursor behavior through SQLite and HTTP.
