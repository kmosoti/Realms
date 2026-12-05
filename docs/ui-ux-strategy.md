# Realms UI and UX Strategy

December 2026

Two curators read the same benchmark and recommend opposite architectures. Excellent. Put the benchmark between them and show their work.

Realms gives every Monograph its own argument, every edition a stable address, and every citation a way back. A reader can enter through a work, a question, or a source. They should be able to find the other two without touring six screens.

In the running library, search for `evidence` to find works that share that subject. Open FabricO11y, follow its edition into the Atlas, and switch from **Flat** to **Tilted**. The camera moves while the selected concept and its neighbors stay the same. [Library snapshot](images/ui-ux/rust-library.png) · [Atlas snapshot](images/ui-ux/rust-atlas.png)

The remaining screenshots are from the earlier prototype. Run 43 is fictional. [Run Realms](../README.md)

## Discovery and wayfinding

1. **Give newcomers something to read.** Show a title, scope, and curator together. Offer **Continue reading** after someone reads a work.
2. **Start with a question.** Keep “What would we lose without replay?” open while the reader gathers passages. Keep title search for known works.
3. **Open where the link points.** A citation lands on its passage and edition. Offer the latest edition separately. Browser Back restores the search and filters.
4. **Show why a result matched.** Display the matching words, curator, or relationship. Let the reader remove one filter without retyping the query.
5. **Make one good detour.** Offer a dismissible **Also cites run 43** link. Label a topic match as a topic match.

> **Search “incident replay.”** The result shows an excerpt from *FabricO11y Architecture*, edition 3. **Also cites run 43** opens the independent review.

![Two Engineering results in the Library: FabricO11y and Layer Engineering, with distinct covers and curator bylines.](images/ui-ux/library.png)

*Prototype · The Engineering filter returns two works.*

## Reading and judgment

6. **Let readers set the type.** Size, spacing, and line length can change without losing the passage. Scale footnotes with the prose. Let wide tables scroll in place.
7. **Open the evidence in place.** Put the excerpt, locator, and revision beside the citation on desktop and below it on mobile. Closing it returns focus to the citation.
8. **Pin exact words.** Store the edition, quote, and surrounding text. If a new edition has two matches, keep the old anchor and let the reader pick. [W3C Web Annotation](https://www.w3.org/TR/annotation-model/#text-quote-selector)
9. **Name the limit.** Say what was measured, under which conditions, and by whom. Say when a source is unavailable or a claim awaits review.
10. **Give the margin two doors.** Save a private note or propose a public correction. Put the choice where the reader writes.

> **“Recovery took 18 seconds [1].”** Open [1] to see *Run 43 · revision 1 · row 6 · warm start*. Leave a private note asking for the cold-start run.

## Comparison and exploration

11. **Show the source once.** Put each work’s excerpt, curator, and edition beneath it. Align two passages where space allows. Stack them in the same order on a phone. [Baldonado, Woodruff and Kuchinsky on multiple views](https://courses.ischool.berkeley.edu/i247/f05/readings/Baldonado_MultipleViews_AVI00.pdf)
12. **Find the premise.** Select a criterion and highlight claims whose authors recorded a dependency on it. Mark the rest unknown.
13. **Put the objection next to the claim.** Show who challenged it, what they cite, and any reply or correction.
14. **Read an edge.** Show who connects to whom, how, and in which edition. Expand one neighborhood at a time. Keep selection in sync across Flat, Tilted, and the list.
15. **Save the useful trail.** Pin the passages that answered a question. Let the reader edit or export that trail. Sharing takes an explicit action.

> **Two curators, one run.** One wants replay for incident reconstruction. The other needs to stay under a storage cap. Select **Storage limit** to see which recommendation depends on it.

![The shared field note at revision 0.3 above side-by-side excerpts from FabricO11y and Latent Intelligence. Each excerpt shows its curator, edition and chapter.](images/ui-ux/compare-passages.png)

*Prototype · One field note, two excerpts.*

## Writing, collaboration and AI

16. **Start with prose or sources.** Cite a paragraph in place or collect sources into an outline. Test where a form interrupts the writing.
17. **Quote, reuse, or follow.** A quote pins words. A reused assertion carries its author and identity. Following a source flags changes for review. Editions pin their dependencies.
18. **Review the actual change.** Show the edit, author, reason, and base revision. Accept wording and assess evidence independently. Keep objections and allow undo in drafts.
19. **Give AI a bounded job.** Name the sources, allowed actions, and who may publish. Return one proposal per finding with its source and run identity. Record who accepts it. [Microsoft Research on human–AI interaction](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/), [W3C provenance model](https://www.w3.org/TR/prov-dm/)
20. **Let a group read independently.** Each reader can mark what changed their mind before anyone shares. Publish a mark only with its author’s consent.

> **Ask AI to check three runs for cold starts.** It finds none and proposes adding “warm starts only,” with citations. The curator can accept the wording and review the evidence separately.

![A Studio draft titled Cold-start replay with intent, selected concepts and a preview.](images/ui-ux/studio.png)

*Prototype · Local draft and preview.*

## Publication, change and return

21. **Proof the edition.** Show the narrative, claim order, sources, and intended audience. Point to any missing or inaccessible source. Keep the draft after a failed publish.
22. **Handle two curators publishing.** If the head moves, show what changed and keep the draft. Reconcile, then publish from the new head. An identical retry returns the existing edition. [Service publication contract](../backend/README.md)
23. **Trace the correction.** Show the accessible claims and editions that cited an old revision. Curators decide whether the correction changes their argument.
24. **Resume at the question.** Restore the edition, passage, and optional note. Offer the new edition alongside it. Test whether the question helps a reader recover their place. [Altmann and Trafton on resuming interrupted tasks](https://escholarship.org/uc/item/18b4r661)
25. **Print an edition you can cite.** Include release date, numbered citations, and a list of included sources. Respect access when reporting omissions.

> **18 seconds becomes 21.** Edition 2 still cites the original measurement. **View correction** shows the new revision and the later editions that cite it.

![The Archive lists editions 3, 2 and 1. Edition 2 is expanded with a Read edition 2 button.](images/ui-ux/archive.png)

*Prototype · Edition 2 opens from the Archive.*

## Visual identity and movement

26. **Make works recognizable.** Give each cover a distinct motif. Repeat title, edition, and byline in the reader and Archive. The orbital mark can stay small.
27. **Give type a job.** Serif for prose, sans for controls, tabular numerals for dates you need to compare.
28. **Choose the layout by the task.** Grid to browse. Column to read. Aligned rows to compare. Group related things inside one boundary. [Palmer’s common-region experiments](https://pubmed.ncbi.nlm.nih.gov/1516361/)
29. **Use color to guide the eye.** Pair color with text or shape. Give opposing claims the same typographic weight. Let the evidence do the arguing. [WCAG on use of color](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html)
30. **Keep your place when the graph tilts.** Hold selection and neighbors through the move. Stop on arrival. Under reduced motion, go straight to the final view. Test whether the tilt helps people follow a link. [Heer and Robertson on animated chart transitions](https://idl.cs.washington.edu/files/2007-AnimatedTransitions-InfoVis.pdf)

> **Select Evidence in Flat, then switch to Tilted.** Evidence stays selected. The camera can have drama. The data stays put.

![The Atlas in Tilted view with Evidence selected, related works and linked concepts in the adjacent panel.](images/ui-ux/atlas.png)

*Prototype · Tilted Atlas with the same neighbors listed beside it.*

## Access, language and control

31. **Give every action a keyboard route.** Test keyboard, touch, pointer, and screen reader on the same tasks. Where people can drag, give them move buttons. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
32. **Test actual reading conditions.** Try zoom, text spacing, forced colors, and reduced motion on a real passage and an error. Keep controls in reach above the mobile keyboard.
33. **Keep the original with the translation.** Mark language and direction. Keep citation anchors stable. Define *Monograph* on first use. [W3C on language of parts](https://www.w3.org/WAI/WCAG22/Understanding/language-of-parts.html)
34. **Put permissions at the decision.** Show who can read, edit, review, or publish. Attach review status to the revision the reviewer saw.
35. **Let readers choose their interruptions.** Follow a claim or work. Choose which changes merit an alert. Offer mute or unsubscribe on the alert itself.

> **Keyboard path.** Open **Shared field note** → Tab to **Compare passages** → Enter to open → Space to close. Focus stays on the control.

![At a phone width, the focused Compare passages control is followed by the two excerpts stacked vertically.](images/ui-ux/compare-passages-mobile.png)

*Prototype · Comparison at 360 CSS pixels.*

## Feedback, resilience and cost

36. **Say where the save landed.** In memory, on this device, or confirmed by the service. Keep the text after failure. Offer retry, copy, and undo where applicable.
37. **Explain the empty space.** Say whether a result is loading, missing, offline, or restricted, within the reader’s access. Announce status changes without stealing focus. [W3C on status messages](https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html)
38. **Make the control answer first.** Search, bookmarks, and graph selection should respond where the reader acts. Profile input before adding an index or thread.
39. **Name what works offline.** Show the cached edition and available sources. On reconnect, let readers review pending changes and see which ones synced.
40. **Test on a phone with work in it.** Load a long catalog, a busy Atlas, and a large notebook. Measure time to readable text and response after input. Check the evidence revision the reader reached.

> **“Edition 2 is on this device. The benchmark needs a connection.”** Quoting the cached passage still works. If a note fails to save, keep it in the editor with **Retry** and **Copy note**.

## Prototype priorities

| Try | Measure |
| --- | --- |
| **1. Compare at the citation.** Inline excerpts vs. two separate works. Include a pair with different revisions of the same source. | Exact revision, right curator, reasoning, and false impressions of agreement. |
| **2. Start from a question or a work.** Same question, same two editions. | Time to a defensible answer and whether readers can still explain each curator’s position. |
| **3. Resume after a correction.** Title alone vs. title, edition, and last question. | Can readers recover the old passage and locate the correction? |
| **4. Trace a link in Flat or Tilted.** Same nodes, labels, and selection. Test the list by keyboard. | Correct edge, time, and wrong selections. Use the simpler view when tilt adds errors. |
| **5. Add evidence while writing or start with a claim form.** Change a source mid-draft and simulate a publish conflict. | Correctly pinned sources, unsupported claims, lost text, and interruptions. |

Counterbalance tasks with matched material. Include readers and curators using assistive technology and small screens. A browser trace tells you where time went. Ask the reader what the two curators meant.

## CSS and visual design

Keep the shared CSS tokens for paper, ink, borders, and accents. Use Grid for the page and container queries for panels that need to adapt to their own width. Clip cover art at the card edge and keep the focus ring visible outside it. Share type and spacing across themes. [MDN on container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries)

Familiar layouts and visual complexity affect first impressions. Surface polish can raise perceived credibility even when the content stays the same. Give claims consistent treatment and show what backs them. [Reber et al. on processing fluency](https://psy2.ucsd.edu/~pwinkiel/reber-schwarz-winkielman-beauty-PSPR-2004.pdf), [Tuch et al. on first impressions](https://edoc.unibas.ch/entities/publication/5752512e-9b52-4af9-9140-d07fed6b562e), [Robins and Holmes on perceived credibility](https://doi.org/10.1016/j.ipm.2007.02.003)

A straight edge can meet a circular corner with a matching tangent (G1). A G2 join matches curvature as well, which changes the highlight on a polished object. Average contour preferences vary with the task and stimulus. Try `corner-shape: squircle` on Library cards and hold the art, text, and radius fixed. Rate ease of scanning and perceived care separately. Keep the ordinary radius as the fallback. Chrome 157 and Firefox 157 showed the two shapes at the same card width with visible focus. [Tartarotti’s short](https://www.youtube.com/shorts/Pj1LMypsinI), [Autodesk on continuity](https://help.autodesk.com/cloudhelp/2027/ENU/Alias-Video-Tutorials/files/essential-concepts/continuity-g0-g1-g2-g3.html), [Contour meta-analysis](https://pmc.ncbi.nlm.nih.gov/articles/PMC10091794/), [MDN on corner-shape](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/corner-shape)

## Performance priorities

At `b16f2dd`, the former Vite prototype reported `6.05 kB` of CSS and `12.68 kB` of JavaScript with gzip for an Atlas of eight concepts and twelve links. These figures do not measure the current Rust interface. Use a larger graph to evaluate renderer changes.

- **Update the part that changed.** Keep selection updates local to the selection and detail panel, then measure input latency and focus. [web.dev on INP](https://web.dev/articles/optimize-inp)
- **Draw one neighborhood.** Page by edition and keep the list in sync. Compare SVG, Canvas, or WebGL if traces show rendering is the bottleneck. Match labels, data, and input behavior across candidates. [web.dev on animation performance](https://web.dev/articles/animations-guide)
- **Keep the first read cheap.** Give covers dimensions. Use system fonts or measure a subsetted WOFF2 with a metric-matched fallback. When traces show offscreen layout cost, test `content-visibility: auto` with intrinsic sizing. Check focus, anchors, and Find in Page. [web.dev on fonts](https://web.dev/learn/performance/optimize-web-fonts), [MDN on CSS performance](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Performance/CSS)
- **Save a big notebook.** Trace a save with a populated notebook. If it blocks input, identify the work on the critical path. Verify reload and failed-write recovery. [MDN on Web Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API)

Repeat cold and warm runs on the same build, browser, device, and fixtures. Track mobile and desktop p75 in the field against LCP ≤ 2.5 s, INP ≤ 200 ms, and CLS ≤ 0.1. [Core Web Vitals](https://web.dev/articles/vitals)
