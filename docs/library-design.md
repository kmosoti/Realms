# Designing a Living Library

Realms can treat each Monograph as a curated work with its own contributors, sources, and published editions. The proposed journey begins in the Library, follows a claim from the reading room to its evidence and related work, and returns to a specific edition through the Archive.

## Precedents

JSTOR Workspace lets readers save material from search results or item pages, organize it in folders, add notes, and export citations. Its reading interface can connect selected passages to related scholarship, and citations in its research tool open the original passages. These mechanisms keep a reader's inquiry attached to a place in a text. [JSTOR Workspace](https://about.jstor.org/products/jstor-platform/features-and-tools/workspace/), [JSTOR research workflow](https://about.jstor.org/blog/how-jstor-supports-smarter-research-workflows/)

OpenAlex separates a work's outgoing references, incoming citations, and semantically related works. Its reference lists retain the printed reference text even when a reference cannot be matched to a cataloged work. The distinction makes both the direction and the limits of a connection visible. [OpenAlex citations](https://help.openalex.org/data/works/citations/), [OpenAlex reference lists](https://help.openalex.org/data/works/references/), [OpenAlex work attributes](https://help.openalex.org/data/works/attributes/)

Zenodo creates a separate record with its own metadata, files, and persistent identifier for each new version, while linking it to the other versions. Readers can browse earlier versions, and a citation to a specific version identifies files that do not change. [Zenodo version management](https://help.zenodo.org/docs/deposit/manage-versions/)

## Proposed Reader Journey

In the Library, show each Monograph's title, short scope, curator names, and current edition. Search and topic filters help readers find a work, while a clear read action opens it in the reading room. A separate create action leads to Studio, and a personal collection gives readers a way back to work they have saved.

In the reading room, keep the text central and the table of contents within reach. A claim marker can open an adjacent panel with the claim, its attributed source, a passage or locator when available, and a link to the source. Preserve the reader's place when the panel closes. If a source or passage is unavailable, say so and retain the citation text.

From that panel, offer related Monographs with a named reason for each connection, such as a shared source, an explicit citation, or a topical match. A citation and a topical match carry different meanings, so label them separately. Opening a related Monograph should preserve a route back to the originating claim. The Atlas can show the same labeled relationships in a wider graph, with a list view for readers who prefer direct navigation.

Show the edition and its curators beside the work's title. An Archive link can open a list of published editions with dates, contributors, and stable links. Selecting an edition should open that edition in the reader and make its identity visible throughout the journey. An edition-specific citation should return readers to the same edition, while a separate link can lead to the current edition.

## Interface Direction

Use the catalog for browsing and give the reading room a narrow text column. Warm paper, fine rules, and muted covers distinguish the works while the titles remain easy to scan. Use shared color and type tokens across views, keep keyboard focus visible, and honor reduced-motion preferences. Check the rendered layout at narrow and wide widths, including the path from a claim to its source and back. [Hallmark](https://github.com/Nutlope/hallmark/blob/04977e15f3dfd6ee4b74c887dac3eb52665d6c92/skills/hallmark/SKILL.md), [Impeccable](https://github.com/pbakaus/impeccable/blob/7d273a03d10623200a970bd782fdf0b9b7607469/skill/SKILL.src.md)

The [UI and UX strategy](ui-ux-strategy.md) documents the perception research, CSS decisions, and performance priorities for this design.

## Atlas Projection

The Atlas projects fixed concept coordinates into flat and tilted views. Orthographic projection keeps the scale independent of depth, while upright labels and keyboard controls let readers follow the same links in either view. Height gives the diagram depth. The selected concept and its edges carry the relationship cues. The camera moves when a reader switches views and snaps directly to the new view when reduced motion is enabled. [Three.js orthographic camera](https://threejs.org/docs/pages/OrthographicCamera.html)
