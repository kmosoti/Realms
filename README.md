<h1 align="center">
  <img src="assets/realms.png" alt="Realms. A universe of knowledge. Many perspectives." width="417" height="179">
</h1>

Realms is a programmable knowledge platform in which human and artificial intelligences compose, investigate, connect and publish living Monographs over an interconnected, versioned and attributable body of information.

> Knowledge exists independently of its presentation. Monographs compose knowledge into meaningful, attributable and evolving perspectives.

A **Monograph** is a curated work with its own purpose, narrative, and conclusions. A human, an AI system, or a group of both can curate one. Two Monographs can cite the same evidence, reach different conclusions, and publish editions on independent schedules.

Realms is in the design stage. The first investigation asks what readers gain when they can trace a claim to the exact evidence its curator used and compare it with another account of the same subject. [Read the initial design investigation.](docs/monographs.md)

The library design follows a reader from discovery to a cited edition. The UI strategy explores first visits, conflicting interpretations, authorship, access, typography, and performance. [Library design](docs/library-design.md) · [UI and UX strategy](docs/ui-ux-strategy.md)

## Run the UI Prototype

The TypeScript and Tailwind CSS prototype uses sample Monographs to demonstrate the Library, Atlas, reading room, Studio, Archive, and Curators. Open FabricO11y, follow **Shared field note**, then choose **Compare passages** to read how two works frame the same evidence revision. Open an earlier edition in the Archive to compare its original passages. In the Atlas, switch between **Flat** and **Tilted**, or add a concept to a Studio draft. Drafts, bookmarks, annotations, and preferences are saved in the browser.

```sh
npm --prefix prototype ci
npm --prefix prototype run dev
```

Open the local URL printed by Vite. Style edits update in place, and changes to the application reload the page. Use `npm --prefix prototype run build` for a type-checked production build.

## Run the Backend

The Rust service stores evidence, assertions, and published editions in SQLite. It serves edition-specific links for the Atlas. Start it from the repository root with `cargo run --locked -p realms-service`. The UI prototype still reads its bundled fixtures. [Backend API and verification](backend/README.md)

## Develop With Jujutsu

After cloning the GitHub repository, run `jj git init --colocate` and `jj bookmark track main@origin` at the repository root. Use `jj status` and `jj diff` to inspect your working-copy change.
