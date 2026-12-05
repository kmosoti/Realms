import "./style.css";
import { graphMarkup, mountAtlas, type AtlasView } from "./atlas.js";
import {
  editionChapters,
  fieldNote,
  isEdition,
  latestEdition,
  type FieldNote,
} from "./editions.js";
import { readSavedState, storageKey, themes } from "./saved-state.js";
import { books, subjects, links, editions } from "./data.js";
import { esc, icon, cover, heading, btn } from "./components.js";
import type {
  EditionNumber,
  Destination,
  Draft,
  Theme,
  Monograph,
} from "./model.js";
const root = document.querySelector<HTMLElement>("#app")!;
const destinations: Destination[] = [
  "Library",
  "Atlas",
  "Reader",
  "Studio",
  "Archive",
  "Curators",
];
const saved = readSavedState();
let page: Destination = "Library",
  query = "",
  category = "All",
  focus = "evidence",
  scope = "all",
  edition: EditionNumber = latestEdition,
  archiveEdition: EditionNumber = latestEdition,
  lens = "Editorial",
  draft: Draft = {
    id: "",
    title: "",
    subjects: ["evidence", "verification"],
    summary: "",
  },
  status = "";
let cameraView: AtlasView = "tilted";
let atlasScene: ReturnType<typeof mountAtlas> | undefined;

const getBook = () => books.find((b) => b.id === saved.bookId)!;
function persist() {
  try {
    localStorage.setItem(storageKey, JSON.stringify(saved));
  } catch {
    status = "Your changes will last until you reload or close this page.";
  }
}
function restoreControl(action: string, value: string) {
  const selector = `[data-action="${action}"]${value ? `[data-value="${CSS.escape(value)}"]` : ""}`;
  root.querySelector<HTMLElement>(selector)?.focus({ preventScroll: true });
}
function navigate(next: Destination, message = "") {
  page = next;
  if (next === "Archive") archiveEdition = edition;
  status = message;
  if (
    next === "Atlas" &&
    scope === "book" &&
    !getBook().subjects.includes(focus)
  )
    focus = getBook().subjects[0];
  render();
  window.scrollTo({ top: 0, behavior: "instant" });
  document.querySelector<HTMLElement>("#main")?.focus({ preventScroll: true });
}
function openBook(id: string) {
  if (books.some((b) => b.id === id)) {
    if (saved.bookId !== id) saved.chapter = 0;
    saved.bookId = id;
    edition = latestEdition;
    persist();
    navigate("Reader");
  }
}
function newDraft() {
  draft = {
    id: "",
    title: "",
    subjects: ["evidence", "verification"],
    summary: "",
  };
  navigate("Studio");
}
function nav() {
  return `<header class="site-header"><div class="header-inner"><button type="button" data-action="nav" data-value="Library" class="brand"><span class="brand-mark" aria-hidden="true"></span><span>Realms</span></button><nav aria-label="Primary navigation" class="nav-list">${destinations.map((d) => `<button type="button" class="nav-item ${page === d ? "active" : ""}" data-action="nav" data-value="${d}" ${page === d ? 'aria-current="page"' : ""}>${icon(d.toLowerCase())}<span>${d === "Reader" ? "Reading room" : d}</span></button>`).join("")}</nav><div class="header-tools"><label class="theme-label" for="theme">${icon("sun")}<span class="sr-only">Theme</span></label><select id="theme" aria-label="Theme" class="theme-select">${themes.map((t) => `<option value="${t}" ${saved.theme === t ? "selected" : ""}>${t[0].toUpperCase() + t.slice(1)}</option>`).join("")}</select></div></div></header>`;
}
function card(b: Monograph) {
  return `<button type="button" class="book-card" data-action="open-book" data-value="${b.id}"><div class="cover" style="--cover:${b.color}">${cover(b)}</div><div class="book-meta"><div class="flex items-center justify-between gap-2"><span class="eyebrow" style="--accent-local:${b.ink}">${b.kind}</span>${saved.bookmarks.includes(b.id) ? icon("bookmark") : ""}</div><h3>${esc(b.name)}</h3><p class="muted text-sm">${esc(b.subtitle)}</p><div class="byline">${icon(b.curator === "AI curator" ? "bot" : "user")}<span>${esc(b.curator)}</span><span class="byline-right">${b.chapters.length} chapters</span></div></div></button>`;
}
function matching() {
  return books.filter(
    (b) =>
      (category === "All" ||
        category === b.kind ||
        (category === "Bookmarked" && saved.bookmarks.includes(b.id))) &&
      `${b.name} ${b.subtitle} ${b.kind} ${b.curator} ${subjects
        .filter((s) => b.subjects.includes(s.id))
        .map((s) => s.name)
        .join(" ")}`
        .toLowerCase()
        .includes(query.toLowerCase()),
  );
}
function libraryCards() {
  const result = matching();
  return `<div class="section-line"><h2>Monographs</h2><span class="muted text-sm">${result.length} works</span></div><div class="book-grid">${result.map(card).join("")}</div>${result.length ? "" : '<p class="empty">No matching monographs. Try a different search.</p>'}`;
}
function library() {
  const b = getBook();
  return `${heading("The library", "A universe of knowledge. Many perspectives.", btn("New monograph", "new-draft", { icon: "plus", primary: true }))}<section class="resume-panel"><div><p class="eyebrow flex items-center gap-2">${icon("reader")} Continue reading</p><h2>${esc(b.name)}</h2><p class="muted text-sm">${esc(b.chapters[Math.min(saved.chapter, b.chapters.length - 1)].title)} · Chapter ${saved.chapter + 1} of ${b.chapters.length}</p><div class="progress" role="progressbar" aria-label="Reading progress" aria-valuemin="0" aria-valuemax="${b.chapters.length}" aria-valuenow="${saved.chapter + 1}"><span style="width:${((saved.chapter + 1) / b.chapters.length) * 100}%"></span></div></div>${btn("Resume reading", "read-edition", { value: String(latestEdition), icon: "arrow" })}</section><section class="library-tools"><label class="search-box">${icon("search")}<input id="query" type="search" placeholder="Search titles, subjects, or curators" aria-label="Search monographs" value="${esc(query)}"></label><div class="filter-row" role="group" aria-label="Filter monographs">${["All", "Engineering", "Research", "Science", "Bookmarked"].map((c) => `<button class="chip ${category === c ? "selected" : ""}" data-action="category" data-value="${c}" aria-pressed="${category === c}">${c}</button>`).join("")}</div></section><section id="books-section">${libraryCards()}</section>${saved.drafts.length ? `<section class="draft-list"><div class="section-line"><h2>Your drafts</h2><span class="muted text-sm">${saved.drafts.length} unpublished</span></div>${saved.drafts.map((d) => `<button class="draft-row" data-action="edit-draft" data-value="${esc(d.id)}"><div><p class="eyebrow">Draft</p><h3>${esc(d.title)}</h3><p class="muted text-sm">${d.subjects.length} selected concepts</p></div>${icon("arrow")}</button>`).join("")}</section>` : ""}`;
}
function sharedFieldNote(note: FieldNote) {
  const passages = note.passages.map(({ bookId, edition, chapterIndex }) => {
    const book = books.find((item) => item.id === bookId)!;
    const chapter = editionChapters(book, edition)[chapterIndex];
    return `<figure>
      <figcaption>
        <strong>${esc(book.name)}</strong>
        <span>${esc(book.curator)} · Edition ${edition}</span>
        <span>Chapter ${chapterIndex + 1} · ${esc(chapter.title)}</span>
      </figcaption>
      <blockquote>${esc(chapter.body[0])}</blockquote>
    </figure>`;
  });
  return `<section class="transclusion" id="field-note" tabindex="-1">
    <p class="eyebrow">Sample artifact · Revision ${esc(note.revision)}</p>
    <h3>Shared field note</h3>
    <p>${esc(note.text)}</p>
    <details class="passage-comparison">
      <summary>Compare passages</summary>
      <div class="passage-pair">${passages.join("")}</div>
    </details>
  </section>`;
}
function reader() {
  const book = getBook();
  const chapters = editionChapters(book, edition);
  const index = edition === latestEdition ? saved.chapter : 0;
  const chapter = chapters[index];
  const topic = subjects.find((subject) => subject.id === book.subjects[0])!;
  const note = fieldNote(book.id, edition);
  const notes = saved.annotations.filter(
    (annotation) =>
      annotation.book === book.id &&
      annotation.chapter === index &&
      (annotation.edition ?? latestEdition) === edition,
  );
  return `
    <div class="reader-top">
      ${btn("Library", "nav", { value: "Library", icon: "back" })}
      <div class="flex items-center gap-2">
        ${btn(saved.bookmarks.includes(book.id) ? "Bookmarked" : "Bookmark", "bookmark", { icon: "bookmark" })}
        ${btn(`Edition ${edition}`, "nav", { value: "Archive", icon: "history" })}
      </div>
    </div>
    <section class="reader-hero" style="--cover:${book.color}">
      <div>
        <p class="eyebrow">${esc(book.kind)}</p>
        <h1>${esc(book.name)}</h1>
        <p class="reader-subtitle">${esc(book.subtitle)}</p>
        <p class="muted text-sm">${esc(book.curator)} · ${edition === latestEdition ? "Living edition" : `Edition ${edition}`}</p>
      </div>
      <div class="hero-cover">${cover(book)}</div>
    </section>
    <div class="reader-grid">
      <aside class="toc" aria-label="Reading controls">
        <p class="eyebrow">Contents</p>
        ${chapters
          .map(
            (item, i) => `
          <button class="toc-item ${i === index ? "active" : ""}" data-action="chapter" data-value="${i}"
            ${i === index ? 'aria-current="location"' : ""}><span class="muted">${i + 1}</span>${esc(item.title)}</button>
        `,
          )
          .join("")}
        <p class="eyebrow mt-6">Reading lens</p>
        <div class="lens-list" role="group" aria-label="Reading lens">
          ${["Editorial", "Semantic", "Evidence", "Minimal"]
            .map(
              (mode) => `
            <button class="chip" data-action="lens" data-value="${mode}" aria-pressed="${lens === mode}">${mode}</button>
          `,
            )
            .join("")}
        </div>
      </aside>
      <article class="reading-paper">
        <p class="eyebrow">Chapter ${index + 1}</p>
        <h2>${esc(chapter.title)}</h2>
        <div class="prose-copy">
          ${chapter.body.map((paragraph) => `<p>${esc(paragraph)}</p>`).join("")}
          ${lens !== "Minimal" && note ? '<a class="text-link" href="#field-note">Shared field note</a>' : ""}
        </div>
        ${
          lens !== "Minimal"
            ? `
          ${note ? sharedFieldNote(note) : ""}
          ${
            lens !== "Evidence"
              ? `
            <div class="transclusion">
              <p class="eyebrow">Connected concept</p>
              <button class="text-link" data-action="concept" data-value="${topic.id}">${esc(topic.name)} ${icon("arrow")}</button>
              <p>${esc(topic.description)}</p>
            </div>
          `
              : note
                ? ""
                : '<p class="muted text-sm mt-6">No evidence attached to this chapter.</p>'
          }
          ${
            lens === "Semantic"
              ? `
            <p class="eyebrow mt-6">Concepts in this work</p>
            <div class="filter-row">
              ${book.subjects
                .map(
                  (
                    id,
                  ) => `<button class="chip" data-action="concept" data-value="${id}">
                ${esc(subjects.find((subject) => subject.id === id)!.name)}</button>`,
                )
                .join("")}
            </div>
          `
              : ""
          }
        `
            : ""
        }
        ${
          chapters.length > 1
            ? `<div class="chapter-controls">
          ${btn("Previous", "chapter", { value: String(index - 1), icon: "back", disabled: index === 0 })}
          ${btn("Next chapter", "chapter", { value: String(index + 1), icon: "arrow", disabled: index === chapters.length - 1 })}
        </div>`
            : ""
        }
      </article>
      ${
        lens === "Minimal"
          ? ""
          : `<aside class="marginalia" aria-label="Annotations and backlinks">
        <p class="eyebrow">Marginalia</p>
        ${notes
          .map(
            (annotation) => `<div class="annotation">
          <p>${esc(annotation.text)}</p>
          <button data-action="delete-note" data-value="${esc(annotation.id)}"
            class="small-link" aria-label="Delete annotation">Remove</button>
        </div>`,
          )
          .join("")}
        <form id="annotation-form">
          <label for="annotation" class="sr-only">New annotation</label>
          <textarea id="annotation" rows="3" placeholder="Add a note" maxlength="2000" required></textarea>
          <button class="btn" type="submit">Add annotation</button>
        </form>
        <div class="aside-separator"></div>
        <p class="eyebrow">Backlinks</p>
        ${book.subjects
          .map(
            (
              id,
            ) => `<button class="side-link" data-action="concept" data-value="${id}">
          <span>${esc(subjects.find((subject) => subject.id === id)!.name)}</span>${icon("arrow")}</button>`,
          )
          .join("")}
      </aside>`
      }
    </div>`;
}

function graphScope() {
  const book = getBook();
  const visible =
    scope === "book"
      ? subjects.filter((subject) => book.subjects.includes(subject.id))
      : subjects;
  const visibleIds = new Set(visible.map((subject) => subject.id));
  const edges = links.filter((edge) => edge.every((id) => visibleIds.has(id)));
  return { visible, edges };
}

function atlas() {
  const { visible, edges } = graphScope();
  const selected =
    visible.find((subject) => subject.id === focus) ?? visible[0];
  const relatedWorks = books.filter((book) =>
    book.subjects.includes(selected.id),
  );
  const neighbours = edges
    .filter((edge) => edge.includes(selected.id))
    .map(([a, b]) => (a === selected.id ? b : a));

  return `
    ${heading("The atlas")}
    <div class="atlas-controls">
      <div class="filter-row" role="group" aria-label="Graph scope">
        <button class="chip" data-action="scope" data-value="all" aria-pressed="${scope === "all"}">All knowledge</button>
        <button class="chip" data-action="scope" data-value="book" aria-pressed="${scope === "book"}">Current monograph</button>
      </div>
      <span class="muted text-sm">${visible.length} concepts · ${edges.length} connections</span>
    </div>
    <div class="atlas-grid">
      <section class="graph-panel" aria-label="Knowledge graph">
        <div class="scene-toolbar">
          <h2>${scope === "all" ? "Shared knowledge network" : esc(getBook().name)}</h2>
          <div class="camera-segment" role="group" aria-label="Graph view">
            <button type="button" data-action="camera" data-value="flat" aria-pressed="${cameraView === "flat"}">Flat</button>
            <button type="button" data-action="camera" data-value="tilted" aria-pressed="${cameraView === "tilted"}">Tilted</button>
          </div>
        </div>
        ${graphMarkup(visible, edges, selected.id)}
        <div class="filter-row" role="group" aria-label="Concepts">
          ${visible
            .map(
              (subject) => `
            <button class="chip" data-action="focus" data-value="${subject.id}"
              aria-pressed="${subject.id === selected.id}">${esc(subject.name)}</button>`,
            )
            .join("")}
        </div>
      </section>
      <aside class="concept-panel" aria-label="Selected concept">
        <p class="eyebrow">Selected concept</p>
        <h2>${esc(selected.name)}</h2>
        <p class="muted">${esc(selected.description)}</p>
        <div class="aside-separator"></div>
        <p class="eyebrow">Appears in</p>
        ${relatedWorks
          .map(
            (book) => `
          <button class="related-book" data-action="open-book" data-value="${book.id}">
            <span class="book-stripe" style="background:${book.ink}"></span>
            <span><strong>${esc(book.name)}</strong><small>${esc(book.curator)}</small></span>
            ${icon("arrow")}
          </button>`,
          )
          .join("")}
        ${neighbours.length ? `<div class="aside-separator"></div><p class="eyebrow">Linked concepts</p>` : ""}
        ${neighbours
          .map(
            (id) => `
          <button class="side-link" data-action="focus" data-value="${id}">
            ${esc(subjects.find((subject) => subject.id === id)!.name)}${icon("arrow")}
          </button>`,
          )
          .join("")}
        ${btn("Add to studio draft", "add-concept", { value: selected.id, icon: "plus" })}
      </aside>
    </div>`;
}

function studioPreview() {
  return `<p class="eyebrow">Preview</p><h2>${esc(draft.title || "Untitled monograph")}</h2><p class="muted text-sm">${draft.subjects.length} concepts · ${links.filter((l) => l.every((id) => draft.subjects.includes(id))).length} links</p><div class="filter-row">${subjects
    .filter((s) => draft.subjects.includes(s.id))
    .map((s) => `<span class="chip selected">${esc(s.name)}</span>`)
    .join(
      "",
    )}</div>${draft.summary ? `<p class="preview-summary">${esc(draft.summary)}</p>` : ""}`;
}
function studio() {
  return `${heading("The studio", "", btn("New draft", "new-draft", { icon: "plus" }))}<form id="draft-form" class="studio-grid"><section class="form-panel"><label for="draft-title">Monograph title</label><input id="draft-title" maxlength="160" required value="${esc(draft.title)}"><label for="draft-summary">Intent & scope</label><textarea id="draft-summary" rows="4" maxlength="3000" >${esc(draft.summary)}</textarea><div class="aside-separator"></div><h2>Concepts</h2><p class="muted text-sm">Select concepts to reference in your draft.</p><div class="subject-list">${subjects.map((s) => `<label class="subject-option"><input type="checkbox" name="subjects" value="${s.id}" ${draft.subjects.includes(s.id) ? "checked" : ""}><span class="subject-dot" style="background:${s.color}"></span><span><strong>${esc(s.name)}</strong><small>${esc(s.description)}</small></span></label>`).join("")}</div><div class="flex flex-wrap gap-2 mt-2"><button type="submit" class="btn btn-primary">${icon("check")} Save draft to library</button>${btn("Export manifest", "export-draft")}${draft.id ? btn("Delete draft", "delete-draft") : ""}</div></section><aside class="preview-panel" id="studio-preview">${studioPreview()}</aside></form><p class="muted text-sm mt-4">Drafts and annotations are saved in this browser.</p>`;
}
function archive() {
  const book = getBook();
  return `
    ${heading("The archive")}
    <section class="archive-banner" style="--cover:${book.color}">
      <div>
        <p class="eyebrow">Monograph history</p>
        <h2>${esc(book.name)}</h2>
        <p class="muted">${esc(book.subtitle)}</p>
      </div>
      ${btn("Living edition", "read-edition", { value: String(latestEdition), icon: "reader" })}
    </section>
    <div class="section-line mt-8"><h2>Available editions</h2></div>
    <div class="timeline">
      ${editions
        .map(
          (item) => `
        <section class="edition-card ${item.number === archiveEdition ? "selected-edition" : ""}">
          <button class="edition-heading" type="button" data-action="edition" data-value="${item.number}"
            aria-expanded="${item.number === archiveEdition}" aria-controls="edition-${item.number}">
            <span class="eyebrow">Edition ${item.number}</span>
            <span>${esc(item.title)}</span>
          </button>
          <div id="edition-${item.number}" ${item.number === archiveEdition ? "" : "hidden"}>
            <p class="muted">${esc(item.description)}</p>
            ${btn(`Read edition ${item.number}`, "read-edition", { value: String(item.number), icon: "reader" })}
          </div>
        </section>
      `,
        )
        .join("")}
    </div>`;
}

function curators() {
  return `${heading("The curators", "Example curator profiles")}<div class="curator-grid">${[
    {
      name: "Human curator",
      kind: "Human",
      desc: "Architecture and engineering.",
      ico: "user",
    },
    {
      name: "AI curator",
      kind: "Artificial intelligence",
      desc: "Mathematics and simulation.",
      ico: "bot",
    },
    {
      name: "Joint curatorship",
      kind: "Collaborative",
      desc: "Research on learning and reasoning.",
      ico: "curators",
    },
  ]
    .map(
      (p) =>
        `<article class="curator-card"><div class="avatar">${icon(p.ico)}</div><p class="eyebrow">${p.kind}</p><h2>${p.name}</h2><p class="muted">${p.desc}</p><div class="aside-separator"></div><p class="eyebrow">Curated works</p>${books
          .filter((b) => b.curator === p.name)
          .map(
            (b) =>
              `<button class="side-link" data-action="open-book" data-value="${b.id}">${esc(b.name)}${icon("arrow")}</button>`,
          )
          .join("")}</article>`,
    )
    .join(
      "",
    )}</div>`;
}
const views: Record<Destination, () => string> = {
  Library: library,
  Reader: reader,
  Atlas: atlas,
  Studio: studio,
  Archive: archive,
  Curators: curators,
};
function applyTheme() {
  const documentRoot = document.documentElement;
  if (documentRoot.dataset.theme === saved.theme) return;

  documentRoot.dataset.theme = saved.theme;
  const themeColor = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
  if (themeColor) {
    themeColor.content = getComputedStyle(documentRoot).getPropertyValue("--bg").trim();
  }
}

function render() {
  atlasScene?.dispose();
  atlasScene = undefined;
  applyTheme();

  let title: string = page;
  if (page === "Reader") {
    title = getBook().name;
    if (edition !== latestEdition) title += ` · Edition ${edition}`;
  }
  document.title = `${title} | Realms`;
  root.innerHTML = `<a class="skip-link" href="#main">Skip to content</a>${nav()}<main id="main" tabindex="-1" class="main-content ${page === "Reader" ? "wide" : ""}">${status ? `<p role="status" class="notice">${esc(status)}</p>` : ""}${views[page]()}</main><footer class="footer"><div class="footer-inner"><span>Realms</span></div></footer>`;
  const svg = root.querySelector<SVGSVGElement>("[data-atlas-scene]");
  if (svg) {
    const { visible, edges } = graphScope();
    atlasScene = mountAtlas(svg, visible, edges, cameraView);
  }
}
root.addEventListener("click", (event) => {
  const target = (event.target as Element).closest<HTMLElement>(
    "[data-action]",
  );
  if (!target || target.hasAttribute("disabled")) return;
  const a = target.dataset.action,
    v = target.dataset.value || "";
  switch (a) {
    case "nav":
      if (destinations.includes(v as Destination)) navigate(v as Destination);
      break;
    case "open-book":
      openBook(v);
      break;
    case "category":
      category = v;
      render();
      restoreControl("category", v);
      break;
    case "chapter": {
      const n = Number(v);
      if (
        edition === latestEdition &&
        Number.isInteger(n) &&
        n >= 0 &&
        n < getBook().chapters.length
      ) {
        saved.chapter = n;
        persist();
        render();
        document
          .querySelector<HTMLElement>(".reading-paper")
          ?.scrollIntoView({ block: "nearest" });
        restoreControl("chapter", v);
      }
      break;
    }
    case "lens":
      lens = v;
      render();
      restoreControl("lens", v);
      break;
    case "bookmark":
      saved.bookmarks = saved.bookmarks.includes(saved.bookId)
        ? saved.bookmarks.filter((id) => id !== saved.bookId)
        : [...saved.bookmarks, saved.bookId];
      persist();
      render();
      restoreControl("bookmark", "");
      break;
    case "concept":
      focus = v;
      scope = "all";
      navigate("Atlas");
      break;
    case "focus": {
      const fromGraph = target.matches(".graph-node");
      focus = v;
      render();
      const control = fromGraph ? ".graph-node" : ".graph-panel button";
      root
        .querySelector<HTMLElement>(
          `${control}[data-action="focus"][data-value="${CSS.escape(v)}"]`,
        )
        ?.focus({ preventScroll: true });
      break;
    }
    case "camera":
      if (v === "flat" || v === "tilted") {
        cameraView = v;
        root
          .querySelectorAll<HTMLButtonElement>('[data-action="camera"]')
          .forEach((button) => {
            button.setAttribute(
              "aria-pressed",
              String(button.dataset.value === cameraView),
            );
          });
        atlasScene?.setView(v);
      }
      break;
    case "scope":
      scope = v;
      if (scope === "book" && !getBook().subjects.includes(focus))
        focus = getBook().subjects[0];
      render();
      restoreControl("scope", v);
      break;
    case "new-draft":
      newDraft();
      break;
    case "edit-draft": {
      const d = saved.drafts.find((d) => d.id === v);
      if (d) {
        draft = { ...d, subjects: [...d.subjects] };
        navigate("Studio");
      }
      break;
    }
    case "add-concept":
      if (!draft.subjects.includes(v)) draft.subjects.push(v);
      navigate("Studio");
      break;
    case "edition": {
      const choice = Number(v);
      if (isEdition(choice)) {
        archiveEdition = choice;
        render();
        restoreControl("edition", v);
      }
      break;
    }
    case "read-edition": {
      const choice = Number(v);
      if (isEdition(choice)) {
        edition = choice;
        navigate("Reader");
      }
      break;
    }
    case "delete-note":
      saved.annotations = saved.annotations.filter((n) => n.id !== v);
      persist();
      render();
      break;
    case "delete-draft":
      if (draft.id && confirm("Delete this local draft?")) {
        saved.drafts = saved.drafts.filter((d) => d.id !== draft.id);
        persist();
        newDraft();
      }
      break;
    case "export-draft": {
      const payload = {
        kind: "Monograph",
        apiVersion: "realms/prototype-v1",
        metadata: { title: draft.title || "Untitled monograph" },
        intent: { purpose: draft.summary },
        composition: { include: draft.subjects.map((id) => `entity:${id}`) },
      };
      const url = URL.createObjectURL(
        new Blob([JSON.stringify(payload, null, 2)], {
          type: "application/json",
        }),
      );
      const link = document.createElement("a");
      link.href = url;
      link.download = "monograph.json";
      link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      break;
    }
  }
});
root.addEventListener("keydown", (e) => {
  const target = e.target as Element;
  if (target.matches(".graph-node") && (e.key === "Enter" || e.key === " ")) {
    e.preventDefault();
    (target as SVGElement).dispatchEvent(
      new MouseEvent("click", { bubbles: true }),
    );
  }
});
root.addEventListener("input", (e) => {
  const t = e.target as HTMLInputElement | HTMLTextAreaElement;
  t.setCustomValidity("");
  if (t.id === "query") {
    query = t.value;
    document.querySelector("#books-section")!.innerHTML = libraryCards();
  }
  if (t.id === "draft-title" || t.id === "draft-summary") {
    if (t.id === "draft-title") draft.title = t.value;
    else draft.summary = t.value;
    document.querySelector("#studio-preview")!.innerHTML = studioPreview();
  }
});
root.addEventListener("change", (e) => {
  const t = e.target as HTMLInputElement | HTMLSelectElement;
  if (t.id === "theme") {
    saved.theme = t.value as Theme;
    persist();
    applyTheme();
  }
  if (t instanceof HTMLInputElement && t.name === "subjects") {
    draft.subjects = t.checked
      ? [...new Set([...draft.subjects, t.value])]
      : draft.subjects.filter((id) => id !== t.value);
    document.querySelector("#studio-preview")!.innerHTML = studioPreview();
  }
});
const uuid = () =>
  globalThis.crypto?.randomUUID?.() ??
  `${Date.now()}-${Math.random().toString(36).slice(2)}`;
root.addEventListener("submit", (e) => {
  e.preventDefault();
  const t = e.target as HTMLFormElement;
  if (t.id === "annotation-form") {
    const input = t.querySelector<HTMLTextAreaElement>("#annotation")!;
    if (!input.value.trim()) {
      input.setCustomValidity("Enter an annotation.");
      input.reportValidity();
    } else {
      saved.annotations.push({
        id: uuid(),
        book: saved.bookId,
        chapter: edition === latestEdition ? saved.chapter : 0,
        edition,
        text: input.value.trim(),
      });
      persist();
      render();
      root
        .querySelector<HTMLTextAreaElement>("#annotation")
        ?.focus({ preventScroll: true });
    }
  } else if (t.id === "draft-form") {
    if (!draft.title.trim()) {
      const title = t.querySelector<HTMLInputElement>("#draft-title")!;
      title.setCustomValidity("Enter a Monograph title.");
      title.reportValidity();
      return;
    }
    const next = {
      ...draft,
      title: draft.title.trim(),
      id: draft.id || uuid(),
      subjects: [...draft.subjects],
    };
    saved.drafts = [next, ...saved.drafts.filter((d) => d.id !== next.id)];
    draft = next;
    persist();
    category = "All";
    query = "";
    navigate("Library", status || "Draft saved locally.");
  }
});
render();
