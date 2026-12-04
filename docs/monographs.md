# Investigating Living Monographs

An architecture Monograph and an independent review can examine the same system. Their curators may agree on the measurements and disagree about which risks matter. Realms should let a reader follow either argument to its evidence, see where the arguments diverge, and recover the evidence available when an edition was published.

## What a Monograph Owns

The Monograph owns its purpose, scope, selection, narrative, and original contributions. It can draw from across the knowledge network. A subject such as FabricO11y can appear in an architecture guide, a literature review, and an operating history, each with its own curators and editions.

| Proposed Term | Responsibility |
| --- | --- |
| Entity | Give a subject a stable identity that multiple works can cite. |
| Artifact and source | Preserve the resource used as evidence and record where it came from. |
| Assertion and relation | State an attributable claim about an entity or a connection between entities. |
| Principal and curator | Identify who acted and record who has curatorial responsibility for the work. |
| Collection and lens | Reuse a selection of material or give readers a way to explore it. |
| Edition | Publish a revision with the content and evidence it resolved at publication time. |

A contribution should identify who made it and which source revisions they used. A contribution from an AI system can also identify its run, model version, and delegation where known. Review is a separate record of who assessed the claim and on what basis. A reader can then distinguish conflicting claims by evidence and scope, even when both contributors were authorized to write.

## What an Edition Captures

A draft can follow the current revision of a source. The first prototype should test a publication model that records the narrative revision, the ordered selection, and the exact revisions of transcluded material from a single consistent read. Include any underlying evidence that the edition promises to reproduce. A mutable external link can serve as a citation. Reproducing its contents requires a retained copy or an immutable, retrievable reference.

If a required revision cannot be resolved or published to the intended audience, publication should fail with the affected reference identified. Start with local fixtures and define reproduction as recovering the same content, citations, and order. Renderer preservation and the treatment of evidence whose access changes after publication are open design questions.

A resolved selection makes membership comparisons deterministic. Curators can find shared sources or identify which evidence appears in just one edition. A synthesis can add new claims and cite both editions as inputs, preserving where the new interpretation came from.

## The First Experiment

A local baseline trial used two Markdown files that linked to one artifact. Updating the artifact changed one file, and the original commit recovered both narratives and the earlier evidence. This establishes that a shared file and recoverable history work in a plain Git repository. [Git Objects](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects)

Use a fictional FabricO11y benchmark to compare that baseline with a small Rust prototype. Give a human curator and an AI curator the same initial dataset and constraints. Have them make attributable claims about event sourcing and transactional state, then publish an edition from each. Revise the benchmark and add a source that matches a draft’s selection rules. Publish a new edition of one Monograph while the other continues to cite the original evidence. The prototype should support three checks.

1. From either edition, follow a claim to its author, the exact evidence revision, and any recorded review.
2. Compare the two editions and identify which sources they share, where their source revisions differ, and which claims depend on the revised evidence.
3. Rebuild both older editions from their recorded references after the change. Verify content, citations, and order against the original publications. A missing required dependency must produce an explicit failure.

Run the same tasks with Markdown and Git using pinned links, stable claim anchors, and a small metadata index. Record which questions need manual reconciliation and what each approach costs to maintain. If file-based composition answers them with little extra work, it may be enough for early Realms editions. If cross-edition dependency tracing is the missing operation, build an index around it before committing to a graph store.

## Prior Work

- Wikidata’s qualifiers, references, and ranks give a concrete example of attaching context and evidence to multiple statements about one subject. [Wikidata Statements](https://www.wikidata.org/wiki/Help:Statements)
- W3C PROV distinguishes entities, activities, and agents, including people and software. Its attribution and delegation relations are candidates for exchanging contribution history. [PROV Data Model](https://www.w3.org/TR/prov-dm/)
- RO-Crate packages research resources with machine-readable metadata. It offers a model for exporting a Monograph edition together with the evidence it can carry. [RO-Crate](https://www.researchobject.org/ro-crate/)
- Resource Description Framework (RDF) datasets can hold multiple named graphs. Test whether importing and exporting those graphs preserves the claim and revision identities Realms needs for comparison. [RDF 1.1 Concepts](https://www.w3.org/TR/rdf11-concepts/#section-dataset)

## Implementation Direction

The local backend stores immutable evidence and assertion revisions in SQLite. Publication records the selected revisions in order and advances the Monograph head within the same transaction. The Atlas reads links indexed by edition and endpoint. [Backend API and verification](../backend/README.md)
