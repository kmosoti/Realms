<h1 align="center">
  <img src="assets/realms.png" alt="Realms. A universe of knowledge. Many perspectives." width="417" height="179">
</h1>

Realms is a programmable knowledge platform in which human and artificial intelligences compose, investigate, connect, and publish living Monographs over an interconnected, versioned, and attributable body of information.

> Knowledge exists independently of its presentation. Monographs compose knowledge into meaningful, attributable and evolving perspectives.

A **Monograph** is a curated work with its own purpose, narrative, and conclusions. A human, an AI system, or a group of both can curate one. Two Monographs can cite the same evidence, reach different conclusions, and publish editions on independent schedules.

Realms explores how a reader can trace a claim to the evidence its curator used and compare it with another account of the same subject. [Design investigation](docs/monographs.md) · [Library design](docs/library-design.md) · [UI and UX strategy](docs/ui-ux-strategy.md)

## Run Realms

The workspace pins Rust 1.100.1. Install the `wasm32-unknown-unknown` Rust target and `cargo-leptos` to build the server-rendered interface and its interactive islands. From the repository root, create a demonstration library and start the development server:

```sh
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.11 --locked
REALMS_DB=realms.sqlite3 cargo run --locked -p realms-service -- seed
cargo xtask dev
```

Open `http://127.0.0.1:3000`. Use `REALMS_DB` to select a database and `REALMS_BIND` to select a loopback address. Opening a database does not seed it. The explicit seed is repeatable after it completes and rejects conflicts with existing data. To use another database with both commands, set `REALMS_DB` in the environment for each command.

`cargo xtask build` builds the optimized server and site. `cargo xtask test`, `cargo xtask prove`, and `cargo xtask arch` run workspace tests, the Lean and Z3 model checks, and architecture and target checks respectively. The proof command needs Lean 4.24.0 through `elan` and Z3. `cargo xtask e2e` uses Chromium and ChromeDriver; `cargo xtask bench` measures the SQLite Atlas query. See [the architecture](docs/architecture.md) and [service API](backend/README.md) for the boundaries and limits of these checks.

## Transfer Prototype State

Browser storage belongs to the old prototype's exact origin and browser profile. To export it, stop the old server and start Realms on the same port. For example, if the prototype ran at `http://localhost:5173`, run `REALMS_BIND=127.0.0.1:5173 cargo run --locked -p realms-service` and open `http://localhost:5173/legacy-export` in the original browser profile. Download the JSON file. Use the original host, port, and protocol exactly; `127.0.0.1` and `localhost` are different origins. For other setups, see the [legacy export instructions](migration/legacy/README.md).

Start Realms, open `http://127.0.0.1:3000/transfer`, and choose the downloaded file or paste its contents. The report lists imported records, collisions, and unresolved references. Keep the original browser data and export until the transferred data has been verified. The source is limited to 1 MiB.

## Develop With Jujutsu

After cloning the GitHub repository, run `jj git init --colocate` and `jj bookmark track main@origin` at the repository root. Use `jj status` and `jj diff` to inspect your working-copy change.
