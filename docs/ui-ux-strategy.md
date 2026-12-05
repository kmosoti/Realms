# Realms UI and UX Strategy

December 2026

Realms should feel like a carefully edited library. Give each Monograph a recognizable cover and byline, keep the reading room quiet, and let readers follow a claim to the exact evidence its curator used. The most consequential details are the ones readers encounter on every visit, including where they resume, how they recognize an edition, and how they return from a source.

## What the Corner Example Shows

Enrico Tartarotti compares a rounded corner made from a circular arc with a corner whose curvature changes gradually into and out of the turn. Both can meet the straight edge with the same tangent direction (G1). At a G2 join, the curvature also matches. A circular arc meets a straight edge with a jump from zero to constant curvature, even though the outline has no kink. On a reflective surface, changing that transition changes the highlight. The short attributes the premium impression to this detail and to its repetition across hardware and software. Manufacturing cost and what viewers infer from a rendered Realms card are separate questions. [Tartarotti’s short](https://www.youtube.com/shorts/Pj1LMypsinI), [Autodesk on geometric continuity](https://help.autodesk.com/cloudhelp/2027/ENU/Alias-Video-Tutorials/files/essential-concepts/continuity-g0-g1-g2-g3.html)

| Research | Application to Realms |
| --- | --- |
| A 61-study meta-analysis found an average preference for curved over angular contours, with effects varying by stimulus, task, viewing time, and expertise. In a separate mock hotel site experiment, rounded corners increased enjoyment while sharp corners had a direct positive effect on perceived luxury. These studies compared contour categories. The effect of smoothing an already rounded Realms card remains a design hypothesis. [Curvature meta-analysis](https://pmc.ncbi.nlm.nih.gov/articles/PMC10091794/), [Chen and Lehto’s hotel website experiment](https://doi.org/10.1016/j.tourman.2024.105059) | Test a subtle corner treatment on Library cards. Keep the paper and fine rules of the reading room. A preference for an outline and an impression of care are distinct ratings. |
| **Processing fluency** is the ease of taking in a stimulus. Contrast and recognizable form can affect aesthetic judgments. Website screenshot experiments also found that visual complexity and familiarity with a layout affected first impressions. [Reber, Schwarz, and Winkielman](https://psy2.ucsd.edu/~pwinkiel/reber-schwarz-winkielman-beauty-PSPR-2004.pdf), [Tuch et al.](https://edoc.unibas.ch/entities/publication/5752512e-9b52-4af9-9140-d07fed6b562e) | Keep the catalog, navigation, and reader controls recognizable. Carry the same Monograph title, cover, edition label, and curator treatment across views. Concentrate the distinctive style in the Realms mark, artwork, and Atlas. |
| **Perceptual grouping** experiments show that a shared boundary makes people see enclosed items as related. [Palmer’s common-region experiments](https://pubmed.ncbi.nlm.nih.gov/1516361/) | Enclose a claim’s source excerpt, locator, and evidence revision together. Use spacing and a rule for ordinary chapter sections, so a bordered region consistently signals an actual group. |
| People sometimes infer quality from apparent effort, though replications of the effort heuristic produced mixed results. A website experiment also found that aesthetic treatment can raise perceived credibility for the same content. [Effort heuristic study](https://doi.org/10.1016/S0022-1031%2803%2900065-9), [Replication](https://online.ucpress.edu/collabra/article/9/1/87489/197632/The-Effort-Heuristic-Revisited-Mixed-Results-for), [Robins and Holmes on perceived credibility](https://doi.org/10.1016/j.ipm.2007.02.003) | Make craftsmanship visible in stable links and accurate attribution. Give opposing claims the same typographic hierarchy, with differences in support expressed through source details and explicit evidence labels. Apply the same provenance treatment to human and AI curators. |

## Apply It to the Library

- **Library.** Keep the existing two-column editorial grid where space allows. Treat cover, title, scope, curator, and edition as one object. Show Continue reading only after a reader opens a work. Resume the recorded edition and place, with a separate link to its latest edition when relevant.
- **Reading room and Archive.** Give an inline citation a consistent route to the attributed assertion, source locator, and evidence revision. Close the evidence panel back to the same reading position and restore focus to the citation. Keep past editions visibly identified in the reader and give them stable URLs. Comparing two Monographs should make shared sources and distinct interpretations easy to identify.
- **Atlas.** Start from the concept a reader followed and show a bounded neighborhood. Keep the selected concept, scope, and visible links consistent between Flat and Tilted. Label what each relationship means and expose the same links as a keyboard-operable list. Use motion when the reader changes the camera and apply the target view directly under reduced motion. Chart experiments motivate preserving the identity of moving objects, while the value of tilt for a Realms task remains open. [Heer and Robertson on animated chart transitions](https://jheer.org/publications/2007-AnimatedTrans-InfoVis.pdf), [WCAG on interaction animation](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)
- **Studio and Curators.** Give draft save and publication separate controls and show each result next to the action. A confirmed publication exposes the edition link. Curator names and roles sit next to the work they contributed to, with evidence and conflicts visible at the claim level.

## CSS and Visual Design

Use the theme variables already exposed through Tailwind CSS for paper, ink, muted text, borders, and accents. Add radius tokens for controls and surfaces as components are touched. Keep pill shapes for compact chips. Use each Library card’s outer silhouette to clip its cover. Keep the focus outline on the outer interactive element. Use the same spacing and type hierarchy across themes. Keep system sans for controls and the existing serif for reading and editorial headings. Let Grid handle the shell and use container size queries where a card or evidence panel needs to adapt to the space it occupies. [MDN on container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries)

The first corner experiment can compare the current rounded card with `corner-shape: squircle`, holding dimensions, radius, artwork, and text fixed. Chrome shipped corner shaping in version 139. MDN still lists limited availability as of December 2026, so the base radius supplies the shape on browsers without support. CSS specifies its own superellipse geometry for box corners. [Chrome 139 release notes](https://developer.chrome.com/blog/new-in-chrome-139#css_corner_shaping), [MDN on corner-shape](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/corner-shape)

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

For field measurement, use the mobile and desktop 75th percentile targets of LCP within 2.5 seconds, INP within 200 milliseconds, and CLS at or below 0.1. Until field data exists, record lab timings by build revision, fixture size, device, browser, and cache state. Use repeatable cold and warm runs for the Library load and the same scripted search, evidence, and Atlas interactions for each candidate. [Core Web Vitals](https://web.dev/articles/vitals)

## Test the First Slice

Start with Library → FabricO11y → one claim → its evidence → the original passage. Compare the current path with a contextual evidence panel. Record whether a reader can name the evidence revision and return to the passage without help, alongside task time, wrong turns, and focus behavior. Repeat for an older edition and with keyboard navigation. Use a separate screenshot comparison in randomized order to test the rounded and smoothed card treatments. Ask about perceived care and how easy each card is to scan before revealing the change. Check the fallback on mobile Safari and Firefox. Check text contrast and visible focus in each theme. Give task accuracy and accessibility priority if preference and performance disagree. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
