# Realms UI and UX Strategy

December 5, 2026

Two readers open the same benchmark. One wants to know whether FabricO11y can reconstruct an incident. The other wants to know how much storage the design will consume. The most valuable moment in Realms is when they can point to the same measurement and say where their judgments part company.

Give each published work a front door and each cited passage an address. A reader who arrives through either should be able to find the other, follow a different interpretation, and return to the exact place they left. The Library, Atlas, reading room, Studio, Archive, and Curators serve different parts of that journey. A reader should be able to finish it without learning the names of all six.

The browser prototype uses sample works and local drafts. In FabricO11y or Latent Intelligence, open **Shared field note → Compare passages** to read two attributed excerpts beside one evidence revision. Try it in an older edition to see the earlier text. The Rust service separately supports immutable evidence and edition publication. Live cross-work queries, shared editing, access control, and delegated AI review are proposed capabilities. [Prototype and service](../README.md)

The examples using run 43 illustrate proposed workflows with fictional measurements. The snapshots show the browser prototype with sample data.

## Discovery and wayfinding

1. **First visit.** Put a readable work on the first screen. Its cover, title, scope and curator should tell a newcomer enough to choose it. Show *Continue reading* after an actual visit. The prototype currently offers it on a fresh visit.
2. **A question as an entry point.** Let someone start with “What would we lose by giving up replay?” They can keep the question open and gather passages beneath it. A title search still serves someone who already knows which work they want.
3. **A citation as an entry point.** A shared URL should open the cited edition at its passage, with the enclosing argument one action away. Label a separate link to the latest edition. Browser Back should return to the prior result, including its filters.
4. **Search results with reasons.** Show the matching passage for a text hit, the byline for a curator match, and the relationship for a shared-source match. Keep the query editable after an empty result and let the reader remove one filter.
5. **Unexpected connections.** Offer a single detour that names the link, such as *Also cites run 43*. Give people a way to dismiss the suggestion. A topic match and a citation deserve different labels.

> **Example search result** · A search for “incident replay” finds *FabricO11y Architecture*, edition 3, chapter 2. Below the matching excerpt, a link reads **Also cites run 43** and leads to the independent review.

![Two Engineering results in the Library: FabricO11y and Layer Engineering, with distinct covers and curator bylines.](images/ui-ux/library.png)

*Prototype snapshot. The Library uses a consistent card layout to make the works easy to scan.*

## Reading and judgment

6. **A comfortable line of text.** Let readers adjust type size, line spacing and measure while retaining the passage in view. Footnote markers should enlarge with the text. Let long equations or tables scroll within their own region.
7. **Evidence in the margin.** Open a citation adjacent to its sentence on a wide screen and immediately after the sentence on a narrow one. Group the excerpt, source, locator and revision. Closing it should restore both focus and place.
8. **A traceable quotation.** Store the edition, exact words and enough surrounding text to disambiguate repeated phrases. If an edited passage has two plausible matches, keep the original edition available and ask the annotator to choose. The Web Annotation model specifies quote, prefix and suffix selectors. [W3C Web Annotation](https://www.w3.org/TR/annotation-model/#text-quote-selector)
9. **Evidence quality in ordinary language.** Show what was measured, under which conditions, who supplied it and which question it leaves open. A missing locator, inaccessible source and unreviewed interpretation each call for different wording.
10. **A place to leave a question.** Pin an excerpt and a private question in the margin. Distinguish a private note from a proposed public correction at the point of writing. Let the reader quote either into a later draft by choice.

> **Example citation** · “Recovery completed in 18 seconds [1].” Opening [1] shows *Run 43 · revision 1 · recovery table, row 6* and the test condition *warm start*. The reader pins a private note to the sentence: “Do we have a cold-start run?”

## Comparison and exploration

11. **One source, several readings.** Display the exact revision once, followed by each work’s attributed passage and edition. Start with two excerpts. On a small screen keep the same reading order under the source. Multiple-view design research identifies both the memory benefits of comparison and the overhead of switching views. [Baldonado, Woodruff and Kuchinsky](https://courses.ischool.berkeley.edu/i247/f05/readings/Baldonado_MultipleViews_AVI00.pdf)
12. **Find the premise that changes the decision.** Put the curators’ stated criteria beside their conclusions. Let readers isolate a criterion such as replay completeness. Highlight only the claims whose author or reviewer recorded a dependency on it. Leave unrecorded dependencies unknown.
13. **Find a challenge.** Attach a sourced objection to the particular assertion it contests. Show a reply or a later correction beside it. Two works citing the same source establishes shared evidence. Only an explicit argument establishes disagreement.
14. **Read a relationship in the Atlas.** Select an edge to read a sentence giving its endpoints, direction, predicate and edition. Expand one neighborhood at a time. Keep Flat, tilted orthographic 2.5D, and a text list on the same selection. The camera’s height carries no evidentiary rank.
15. **Leave a trail across works.** Keep a short, editable sequence of the passages a reader pinned and the question each helped answer. Let them reopen the route in either direction or export it. Treat private navigation history and a deliberately shared trail as separate records.

> **Example comparison** · Two curators cite run 43. One recommends retaining events for replay. The other recommends transactional state to stay within the storage limit. Selecting **Storage limit** highlights the second curator’s stated reason and leaves the benchmark itself in view.

![The shared field note at revision 0.3 above side-by-side excerpts from FabricO11y and Latent Intelligence. Each excerpt shows its curator, edition and chapter.](images/ui-ux/compare-passages.png)

*Prototype snapshot. Both excerpts use the same sample field note. Each keeps its own byline and edition.*

## Writing, collaboration and AI

16. **Write first or assemble first.** A curator can begin with a paragraph and cite a selection, or collect sources and arrange them into an outline. Keep ordinary prose editable in either order. Test where asking for structured evidence interrupts a train of thought.
17. **Quote, reuse or follow.** When inserting material, show the consequence of each choice. A quotation pins the chosen wording. Reusing an assertion carries its identity and attribution. Following a source invites review when it changes. A published edition pins its dependencies.
18. **Review in place.** Show a proposed edit, its author, reason and base passage. Accepting a wording change and endorsing its evidence are separate actions. Preserve dissent and let the curator undo a draft decision.
19. **A bounded assignment for an AI.** A curator might ask “Find counterexamples in these three sources.” Show the allowed evidence, actions and publication authority before the run. Return individual proposals with passages, execution identity and an option to edit or dismiss each. Record who accepted a proposal. [Microsoft Research on human–AI interaction](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/), [W3C provenance model](https://www.w3.org/TR/prov-dm/)
20. **Independent reading before discussion.** In a reading group, invite each person to mark the passage that changed their mind before revealing others’ marks. Members choose what to publish. A private or unanswered response contributes no vote to an apparent consensus.

> **Example review** · A curator asks an AI to check three runs for cold starts. It proposes adding “warm starts only” to a paragraph and cites the run conditions. The curator accepts the wording. The proposal keeps its attribution and the evidence remains separately reviewable.

![A Studio draft titled Cold-start replay with intent, selected concepts and a preview.](images/ui-ux/studio.png)

*Prototype snapshot. Studio previews the title and selected concepts for a local draft.*

## Publication, change and return

21. **An edition proof.** Before publication, preview the narrative, ordered assertions, exact evidence and intended audience. Identify a missing or inaccessible dependency at its citation. Keep the draft intact if publication fails.
22. **Publishing after a concurrent edit.** If another curator advanced the edition, show their changes beside the draft and retain the author’s work. After reconciliation, publish from the new base. The service already reports a stale head and recognizes an identical publication retry. [Service publication contract](../backend/README.md)
23. **Show the reach of a correction.** Starting at a revised source, list the assertions and editions that used the old revision, within the reader’s access. Curators can retain the original, adopt the correction in a new edition or explain why it leaves the conclusion intact.
24. **Resume a thought.** Restore the edition, passage and unresolved question. If a newer edition exists, offer to compare changes at that place. Interruption experiments give a reason to test context cues on return. Test whether the personal question helps readers recover the original evidence more often than a chapter title alone. [Altmann and Trafton on resuming interrupted tasks](https://escholarship.org/uc/item/18b4r661)
25. **A portable edition.** Let a reader print or download a packet with the work, release date, numbered citations and a manifest of included sources. List unavailable or restricted material only to the extent the reader may see it. A citation must remain intelligible on a sheet of paper.

> **Example correction** · Run 43 was corrected from 18 to 21 seconds. A link to edition 2 still opens the 18-second citation. **View correction** opens the revised source and identifies any later editions that cite it.

![The Archive lists editions 3, 2 and 1. Edition 2 is expanded with a Read edition 2 button.](images/ui-ux/archive.png)

*Prototype snapshot. A reader can open edition 2 directly from the Archive.*

## Visual identity and movement

26. **Recognize the work across contexts.** Give each Monograph one distinctive cover motif. Repeat its title, edition and byline in the reader and Archive. A shared line weight and a small orbital mark give Realms a family resemblance without placing the logo on every control.
27. **Give type a job.** Set prose and quotations in a reading face, controls in a compact sans, and comparable edition numbers and dates with tabular numerals. Use a common baseline for metadata so a reader can scan down one column.
28. **Compose for the task.** Use the Library grid for recognizing works, a single column for sustained reading and aligned rows for matching evidence. On a phone, stack the two interpretations beneath their common source. Reserve enclosures for information that belongs together.
29. **Color and symbols.** Use accent color to locate the active item. Pair a labeled arrow with a directional citation, and use a text label for a shared source. Check diagrams in monochrome and in each theme. Typography, sample size and uncertainty should remain legible for opposing accounts. [WCAG on use of color](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html)
30. **Motion with an identifiable destination.** In the Atlas, keep the selected node and its neighbors identifiable while the camera tilts. Stop on arrival. Give reduced-motion users the same final positions immediately. Animated-chart studies motivate testing object tracking. They establish no benefit for tilt in this particular graph. [Heer and Robertson](https://idl.cs.washington.edu/files/2007-AnimatedTransitions-InfoVis.pdf)

> **Example view change** · Select **Evidence** in Flat view and switch to Tilted. Evidence stays selected, with its neighbors and related works still in view. With reduced motion, the camera snaps to the final position.

![The Atlas in Tilted view with Evidence selected, related works and linked concepts in the adjacent panel.](images/ui-ux/atlas.png)

*Prototype snapshot. The Atlas shows the selected concept on the graph and repeats its neighbors in the adjacent panel.*

## Access, language and control

31. **Equal routes through an interaction.** A reader should be able to trace the same link by keyboard, touch, pointer or screen reader. Give each connection a named action and a visible focus target. Any drag-to-arrange feature needs move-up and move-down controls. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
32. **Personal reading conditions.** Check enlargement, text-spacing overrides, forced colors and reduced motion against real paragraphs, citations and error states. Keep primary controls usable with a thumb and focused elements visible above a mobile keyboard.
33. **Language and direction.** Preserve the original passage alongside a labeled translation. Mark the text language, allow bidirectional quotations, and keep citation locators stable when font, language or writing direction changes. Explain *Monograph* once where a newcomer encounters it. [W3C on language of parts](https://www.w3.org/WAI/WCAG22/Understanding/language-of-parts.html)
34. **Who can see and change a work.** Put audience and allowed actions beside sharing and publishing. A curator’s profile should identify contributions and relevant reviews. Review status belongs to the assessed revision. Identity and role alone establish neither accuracy nor access to a source.
35. **Attention by invitation.** Follow a claim, question or work and choose which changes merit a notification. A correction to a cited measurement and a cover change have different consequences. Let a reader batch updates or stop following from the update itself.

> **Example keyboard path** · Activate **Shared field note**, tab to **Compare passages**, then press Enter. Both excerpts follow the source in reading order. Press Space to close the comparison with focus still on the same control.

![At a phone width, the focused Compare passages control is followed by the two excerpts stacked vertically.](images/ui-ux/compare-passages-mobile.png)

*Prototype snapshot at a 360 CSS-pixel viewport. The excerpts stack in the same order as the desktop comparison.*

## Feedback, resilience and cost

36. **Visible save boundaries.** Distinguish an in-memory change, a browser save and a server-confirmed edition. Preserve the text after a failure and offer retry or export. For a deleted private annotation, keep an undo action within reach.
37. **Useful partial results.** Distinguish no matches, access limits, offline content, missing evidence and a request still in progress, according to what the user may know. Keep available text readable. Status changes should reach assistive technology without moving focus. [W3C on status messages](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html)
38. **Immediate local feedback.** Search typing, bookmarks and Atlas selections should respond at the control being used. The current search rebuilds cards on input and the Atlas remounts on selection. Measure those paths before choosing an index, a new renderer or a background thread.
39. **Offline reading with a named boundary.** Let someone keep an allowed edition on their device and inspect what it contains. A saved citation can survive when its external source is unreachable. Reconnection should offer pending work for review and show when the service acknowledges it.
40. **Respect the cost of participation.** Benchmark on a modest phone, with a long catalog, a dense neighborhood and a large personal notebook. Measure time to usable text and to the next paint after input. Record whether the reader still reached the right evidence. A fast route to the wrong revision fails the task.

> **Example offline status** · “Edition 2 is available on this device. The linked benchmark needs a connection.” The reader can still quote the cached passage with its edition number. If saving a note fails, the text stays in the editor with **Retry** and **Copy note**.

## An investigation in FabricO11y

Suppose a benchmark records recovery time and storage growth for one workload. In an architecture Monograph, a curator recommends retaining events for incident reconstruction. In an independent review, another recommends transactional state given the storage limit. Both cite the same run. These are illustrative claims.

A reader enters from the run’s citation. They open the two pinned passages and find each curator’s stated criterion. The workload excluded cold starts, so the reader attaches “Does this hold after a cold start?” to the comparison. A third curator publishes a short synthesis that cites both editions and proposes a separate test. All three positions remain attributable.

Later, a corrected run revises the storage measurement. A returning reader can recover the number available to the original reviewers. They can then inspect which drafts adopted the correction. Whether the recommendation changed requires a new curatorial judgment.

## Prototype priorities

| Order | Decision | Task and evidence |
| --- | --- | --- |
| 1 | Put two passages in reach of one citation. | Compare inline excerpts with opening the two works separately. Use fresh, matched source pairs in counterbalanced order. Include a pair citing different revisions of the same source. Record correct attribution, revision, each curator’s reasoning, time and navigation errors. Simplify or remove the comparison if readers infer agreement or merge revisions more often. |
| 2 | Choose the entry point for investigation. | Give readers a real question and the same two works. Compare starting from a question with starting inside an authored edition. Ask for each author’s position and supporting passage. A quicker answer that loses attribution favors keeping the work as the default. |
| 3 | Preserve context through interruption and change. | Interrupt a reader partway through a citation trail. Return them to an older edition after a source update. Compare a title-only resume control with edition, passage and optional question. Check whether they recover the original evidence and distinguish the correction. |
| 4 | Decide when Atlas depth helps. | Trace the same labeled relationship in Flat and Tilted using matched visible nodes, labels, controls and starting selection. Counterbalance tasks, check accuracy and wrong selections, and test the equivalent list with keyboard users. Prefer the simpler view for the task if depth adds errors. |
| 5 | Find the right point to ask for evidence. | Compare composing freely and attaching evidence in context with starting from a structured assertion form. Ask authors to revise a source and recover from a stale publication. Count pinned revisions, lost text and unsupported assertions alongside time and reported interruptions. |

Recruit readers, curators and people who use assistive technology. Include narrow-screen and keyboard sessions. A browser trace can establish rendering cost and a fixture can establish which text appeared. Only observed reader and curator tasks can establish whether these designs help people reason.

## CSS and Visual Design

Use the theme variables already exposed through Tailwind CSS for paper, ink, muted text, borders, and accents. Add radius tokens for controls and surfaces as components are touched. Keep pill shapes for compact chips. Use each Library card’s outer silhouette to clip its cover. Keep the focus outline on the outer interactive element. Use the same spacing and type hierarchy across themes. Keep system sans for controls and the existing serif for reading and editorial headings. Let Grid handle the shell and use container size queries where a card or evidence panel needs to adapt to the space it occupies. [MDN on container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries)

### Perception and credibility

| Research | Application to Realms |
| --- | --- |
| **Processing fluency** is the ease of taking in a stimulus. Contrast and recognizable form can affect aesthetic judgments. Website screenshot experiments also found that visual complexity and familiarity with a layout affected first impressions. [Reber, Schwarz, and Winkielman](https://psy2.ucsd.edu/~pwinkiel/reber-schwarz-winkielman-beauty-PSPR-2004.pdf), [Tuch et al.](https://edoc.unibas.ch/entities/publication/5752512e-9b52-4af9-9140-d07fed6b562e) | Keep the catalog, navigation, and reader controls recognizable. Carry the same Monograph title, cover, edition label, and curator treatment across views. Concentrate the distinctive style in the Realms mark, artwork, and Atlas. |
| **Perceptual grouping** experiments show that a shared boundary makes people see enclosed items as related. [Palmer’s common-region experiments](https://pubmed.ncbi.nlm.nih.gov/1516361/) | Enclose a claim’s source excerpt, locator, and evidence revision together. Use spacing and a rule for ordinary chapter sections, so a bordered region consistently signals an actual group. |
| People sometimes infer quality from apparent effort, though replications of the effort heuristic produced mixed results. A website experiment also found that aesthetic treatment can raise perceived credibility for the same content. [Effort heuristic study](https://doi.org/10.1016/S0022-1031%2803%2900065-9), [Replication](https://online.ucpress.edu/collabra/article/9/1/87489/197632/The-Effort-Heuristic-Revisited-Mixed-Results-for), [Robins and Holmes on perceived credibility](https://doi.org/10.1016/j.ipm.2007.02.003) | Make craftsmanship visible in stable links and accurate attribution. Give opposing claims the same typographic hierarchy, with differences in support expressed through source details and explicit evidence labels. Apply the same provenance treatment to human and AI curators. |

### Corner geometry

A circular arc can meet a straight edge with the same tangent direction (G1), even as its curvature jumps from zero to a constant value. At a G2 join, curvature also matches, so it can increase gradually into the bend. This changes how light reflects across a polished corner. Enrico Tartarotti suggests that this detail, and the repetition of similar shapes across Apple’s hardware and software, contribute to the impression of quality. [Tartarotti’s short](https://www.youtube.com/shorts/Pj1LMypsinI), [Autodesk on geometric continuity](https://help.autodesk.com/cloudhelp/2027/ENU/Alias-Video-Tutorials/files/essential-concepts/continuity-g0-g1-g2-g3.html)

A 61-study meta-analysis found an average preference for curved over angular contours, with effects varying by stimulus, task, viewing time, and expertise. In a separate mock hotel site experiment, rounded corners increased enjoyment while sharp corners had a direct positive effect on perceived luxury. These studies compared contour categories. The effect of smoothing an already rounded Realms card remains a design hypothesis. [Curvature meta-analysis](https://pmc.ncbi.nlm.nih.gov/articles/PMC10091794/), [Chen and Lehto’s hotel website experiment](https://doi.org/10.1016/j.tourman.2024.105059)

Test a subtle corner treatment on Library cards. Keep the paper and fine rules of the reading room. A preference for an outline and an impression of care are distinct ratings.

A shape experiment can compare the current rounded card with `corner-shape: squircle`, holding dimensions, radius, artwork, and text fixed. Chrome shipped corner shaping in version 139. MDN still lists limited availability as of December 2026, so the base radius supplies the shape on browsers without support. CSS specifies its own superellipse geometry for box corners. [Chrome 139 release notes](https://developer.chrome.com/blog/new-in-chrome-139#css_corner_shaping), [MDN on corner-shape](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/corner-shape)

```css
.book-card {
  border-radius: var(--radius-surface, 7px);
}

@supports (corner-shape: squircle) {
  .book-card {
    corner-shape: squircle;
  }
}
```

Applying this snippet to the production prototype at a 390 CSS-pixel viewport gave Chrome 157 the superellipse and Firefox 157 the rounded fallback. The card width stayed the same and the focus outline remained visible in both browsers.

## Performance Priorities

The production prototype build at `b16f2dd` emitted a stylesheet and script estimated by Vite at `6.05 kB` and `12.68 kB` with gzip. It uses system fonts and an Atlas fixture of eight concepts and twelve links. Page responsiveness needs browser measurements with representative catalogs and graphs.

1. **Keep common interactions local.** The prototype currently replaces the root markup and remounts the Atlas on node selection. Update the selected node, adjacent links, and detail panel in place. Preserve focus and use one stable status region. Profile layout and scripting on evidence opening, search, and Atlas selection with the production build. [web.dev on improving interaction latency](https://web.dev/articles/optimize-inp)
2. **Bound what Atlas draws.** The SVG camera projects visible nodes and edges every frame. Connect it to paged, edition-scoped reads from the service when the UI starts using live data. Keep SVG for bounded, keyboard-operable neighborhoods. Compare Canvas or WebGL only if representative traces show per-frame rendering is the bottleneck, and carry over the same selection, labels, and list behavior in the comparison. Use `transform` and `opacity` where they express a simple transition and measure the SVG camera separately. [web.dev on animation performance](https://web.dev/articles/animations-guide)
3. **Render what readers can see.** For long catalogs or archives, page the data first. If browser traces still show costly offscreen work, try `content-visibility: auto` on independent batches paired with `contain-intrinsic-size`. Recheck keyboard focus, Find in Page for rendered entries, direct anchors, and scroll stability. Keep the opening content and active evidence panel immediately rendered. [MDN on CSS rendering performance](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Performance/CSS)
4. **Keep initial reading cheap.** Retain system fonts unless a chosen face adds recognizable character. For a custom font, compare a subsetted WOFF2 and a metric-matched fallback with `font-display: swap` or `optional`. Give covers known dimensions, lazy-load offscreen raster art, and prioritize an above-the-fold cover only if a trace shows it is the LCP element. Split Atlas-specific code from the initial reader if its growth measurably delays the reader. [web.dev on web fonts](https://web.dev/learn/performance/optimize-web-fonts), [web.dev on improving main-content load](https://web.dev/articles/optimize-lcp)

The prototype synchronously serializes drafts, notes, bookmarks and preferences in one browser storage write. Compare saving a note in a fresh browser profile with saving it in a populated notebook. If that work blocks input, test smaller writes or asynchronous storage and verify that the same edits survive a reload or a failed write. [MDN on Web Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API)

For field measurement, use the mobile and desktop 75th percentile targets of LCP within 2.5 seconds, INP within 200 milliseconds, and CLS at or below 0.1. Until field data exists, record lab timings by build revision, fixture size, device, browser, and cache state. Use repeatable cold and warm runs for the Library load and the same scripted search, evidence, and Atlas interactions for each candidate. [Core Web Vitals](https://web.dev/articles/vitals)
