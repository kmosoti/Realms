import "./style.css";

type Book = {
  id: string;
  title: string;
  category: string;
  description: string;
  theme: string;
  body?: string;
};
type View = "library" | "reading" | "archive" | "atlas" | "studio" | "curators";
const books: Book[] = [
  {
    id: "fabric",
    title: "FabricO11y",
    category: "Architecture & engineering",
    description: "A field guide to seeing the systems we build.",
    theme: "sage",
  },
  {
    id: "latent",
    title: "Latent Intelligence",
    category: "Research monograph",
    description: "On the patterns that wait beneath the surface.",
    theme: "lilac",
  },
  {
    id: "layer",
    title: "Layer Engineering",
    category: "Principles & practice",
    description: "A study of boundaries, materials, and change.",
    theme: "sand",
  },
  {
    id: "celestial",
    title: "Celestial Mechanics",
    category: "Mathematics & simulation",
    description: "Tracing the quiet order of moving bodies.",
    theme: "blue",
  },
];
let view: View = "library";
let selected = books[0];
let edition = "Current edition";
let search = "";
let studioText = "";
let studioTitle = "";
let notice = "";
const app = document.querySelector<HTMLDivElement>("#app")!;
const escape = (s: string) =>
  s.replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ]!,
  );
function art(id: string) {
  if (id === "fabric")
    return `<svg viewBox="0 0 400 240" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="1.25" opacity=".63"><path d="M68 54 200 120 332 54M68 186 200 120 332 186M200 54v132"/><circle cx="200" cy="120" r="68" stroke-dasharray="2 5"/></g><g fill="currentColor"><circle cx="68" cy="54" r="8"/><circle cx="200" cy="54" r="8"/><circle cx="332" cy="54" r="8"/><circle cx="200" cy="120" r="10"/><circle cx="68" cy="186" r="8"/><circle cx="200" cy="186" r="8"/><circle cx="332" cy="186" r="8"/></g></svg>`;
  if (id === "latent")
    return `<svg viewBox="0 0 400 240" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="1.7" opacity=".68">${[0, 1, 2, 3, 4, 5].map((i) => `<path d="M40 ${40 + i * 27} C110 ${18 + i * 27}, 177 ${4 + i * 27}, 214 ${50 + i * 27} S310 ${86 + i * 27}, 360 ${62 + i * 27}"/>`).join("")}</g></svg>`;
  if (id === "layer")
    return `<svg viewBox="0 0 400 240" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="1.5" opacity=".75">${[0, 1, 2, 3].map((i) => `<path d="M64 ${83 + i * 26} 200 ${28 + i * 26} 336 ${83 + i * 26} 200 ${138 + i * 26}Z"/>`).join("")}</g></svg>`;
  return `<svg viewBox="0 0 400 240" aria-hidden="true"><g fill="none" stroke="currentColor" stroke-width="1.5" opacity=".8" transform="rotate(-20 200 120)"><ellipse cx="200" cy="120" rx="140" ry="62"/><ellipse cx="200" cy="120" rx="94" ry="41"/><ellipse cx="200" cy="120" rx="47" ry="20"/></g><circle cx="200" cy="120" r="17" fill="currentColor"/><circle cx="313" cy="69" r="8" fill="currentColor"/></svg>`;
}
function cover(b: Book, large = false) {
  return `<span class="cover ${b.theme} ${large ? "cover-large" : ""}" aria-hidden="true">${art(b.id)}</span>`;
}
function header() {
  const navigation = [
    ["library", "Library"],
    ["atlas", "Atlas"],
    ["studio", "Studio"],
    ["curators", "Curators"],
  ]
    .map(
      ([id, label]) =>
        `<button data-view="${id}" ${(view === "reading" || view === "archive" ? "library" : view) === id ? 'aria-current="page"' : ""}>${label}</button>`,
    )
    .join("");
  return `<a class="skip-link" href="#main">Skip to content</a>
    <header class="site-header">
      <div class="header-inner">
        <button class="brand" data-view="library" aria-label="Realms home">
          <svg class="brand-mark" viewBox="0 0 32 32" fill="none" stroke="currentColor" aria-hidden="true">
            <ellipse cx="16" cy="16" rx="12" ry="12" />
            <ellipse cx="16" cy="16" rx="15" ry="6" transform="rotate(-35 16 16)" />
            <ellipse cx="16" cy="16" rx="5" ry="12" transform="rotate(-25 16 16)" />
            <circle cx="16" cy="4" r="1.6" fill="currentColor" />
            <circle cx="21" cy="16" r="1.6" fill="currentColor" />
          </svg>
          <span>Realms</span>
        </button>
        <nav aria-label="Main navigation">${navigation}</nav>
      </div>
    </header>`;
}
function footer() {
  return `<footer>Realms prototype · Sample content</footer>`;
}
function libraryResults() {
  const filtered = books.filter((b) =>
    (b.title + " " + b.category + " " + b.description)
      .toLowerCase()
      .includes(search.toLowerCase()),
  );
  if (filtered.length === 0) {
    return `<p class="empty" role="status">No titles match “${escape(search)}”.</p>`;
  }

  const cards = filtered.map(
    (book) => `
    <button class="book-card" data-book="${book.id}" aria-label="Read ${escape(book.title)}">
      ${cover(book)}
      <span class="book-meta">
        <strong>${escape(book.title)}</strong>
        <span class="book-category">${escape(book.category)}</span>
      </span>
    </button>`,
  );
  return `<div class="book-grid grid grid-cols-1 sm:grid-cols-2">${cards.join("")}</div>`;
}
function library() {
  return `<main id="main" tabindex="-1" class="library">
    <div class="library-heading">
      <div>
        <h1>The library</h1>
        <p>A universe of knowledge. Many perspectives.</p>
      </div>
      <button class="primary-button" data-view="studio">New Monograph</button>
    </div>
    <div class="search-wrap">
      <label for="search">Search the library</label>
      <input id="search" type="search" placeholder="Search titles or subjects" value="${escape(search)}">
    </div>
    <div id="library-results">${libraryResults()}</div>
  </main>`;
}
const narratives: Record<string, [string, string, string]> = {
  fabric: [
    "Seeing the whole",
    "A system is never only its parts. It is also the paths between them, the signals they exchange, and the questions we learn to ask of them.",
    "Observability begins with a change in attention. Instead of looking for a single perfect view, we gather partial perspectives and let their relationships tell a richer story.",
  ],
  latent: [
    "Patterns beneath the surface",
    "Some ideas are visible only through their effects. A pattern emerges across many small observations, long before it has a name.",
    "To study intelligence is to hold space for uncertainty. Each model is a lens, useful in some light and incomplete in another.",
  ],
  layer: [
    "Where things meet",
    "Layers let a complex system be understood one boundary at a time. Each boundary is both a separation and a place of exchange.",
    "Good layers make change possible without hiding its consequences. Their value lies in the relationships they clarify.",
  ],
  celestial: [
    "A moving order",
    "The night sky appears still only when we choose a short enough moment. Look longer and every point belongs to a motion.",
    "A model of the heavens is an invitation to trace those motions, to see how a small change can travel through an orbit.",
  ],
};
const earlierIntroductions: Record<string, string> = {
  fabric:
    "The first pass catalogs the independent signals available to a reviewer. A later edition follows the links between those signals.",
  latent:
    "This edition asks which regularities remain visible when we change how observations are represented.",
  layer:
    "The initial sketch treats a layer as a boundary around a particular kind of decision.",
  celestial:
    "This edition begins with a single orbit and examines how its apparent shape changes with the observer’s frame.",
};

function reading() {
  const work = selected;
  const draft = work.body !== undefined;
  const previous = edition === "Previous edition";
  const hasSharedNote = work.id === "fabric" || work.id === "latent";
  const [section, lead, claim] = narratives[work.id] ?? [
    "Opening",
    work.body ?? "",
    "",
  ];
  const related = books
    .filter((book) => book.id !== work.id && book.body === undefined)
    .slice(0, 2)
    .map((book) => {
      const sharesNote =
        hasSharedNote && (book.id === "fabric" || book.id === "latent");
      return `<button class="related" data-book="${book.id}">
        <span>
          <strong>${escape(book.title)}</strong>
          <small>${sharesNote ? "Shares the field note" : "Related by theme"}</small>
        </span>
      </button>`;
    })
    .join("");

  return `<main id="main" tabindex="-1" class="inner-page">
    <div class="breadcrumbs">
      <button data-view="library">Library</button>
      <span aria-hidden="true">/</span>
      <span>Reading room</span>
    </div>
    <div class="reading-layout">
      <article>
        <div class="eyebrow">${escape(work.category)}</div>
        <h1>${escape(work.title)}</h1>
        <p class="reading-deck">${escape(draft ? "Draft in this session" : work.description)}</p>
        <div class="reading-byline">
          ${
            draft
              ? "<span>Curator <strong>You</strong></span>"
              : `<span>Curator <button data-view="curators">Realms editorial</button></span>
               <span><strong>${escape(edition)}</strong></span>
               <button data-view="archive">View archive</button>`
          }
        </div>
        <div class="reading-art">${cover(work, true)}</div>
        <div class="article-body">
          <h2>${previous ? "Earlier introduction" : escape(section)}</h2>
          <p class="lead">${escape(previous ? earlierIntroductions[work.id] : lead)}</p>
          ${
            !previous && claim
              ? `<p>${escape(claim)}
            ${hasSharedNote ? '<button id="claim" class="citation" data-action="source" aria-label="Go to source note 1">[1]</button>' : ""}
          </p>`
              : ""
          }
        </div>
      </article>
      ${
        draft
          ? ""
          : `<aside class="reading-aside" aria-label="Reading context">
        ${
          hasSharedNote
            ? `<div class="aside-block" id="source-note" tabindex="-1">
          <div class="eyebrow">Sources</div>
          <h3>Shared field note</h3>
          <p>Sample artifact · Revision ${previous ? "0.1" : "0.2"}</p>
          <p>${
            previous
              ? "Compare signal coverage across the two service paths."
              : "The second pass records which observations come from the same service path."
          }</p>
          <p>Shared by FabricO11y and Latent Intelligence.</p>
          ${previous ? "" : '<a href="#claim" class="source-return">Return to claim</a>'}
        </div>`
            : ""
        }
        <div class="aside-block" id="related">
          <h3>Related works</h3>
          ${related}
        </div>
      </aside>`
      }
    </div>
  </main>`;
}

function archive() {
  const editions = [
    ["Current edition", "Latest sample revision"],
    ["Previous edition", "Earlier sample revision"],
  ];
  const rows = editions.map(
    ([name, description]) => `
    <button class="edition-row" data-edition="${name}">
      <span>
        <strong>${name}</strong>
        <small>${description}</small>
      </span>
      <span class="edition-status">${edition === name ? "Selected" : "Read edition"}</span>
    </button>`,
  );
  return `<main id="main" tabindex="-1" class="inner-page narrow">
    <div class="breadcrumbs">
      <button data-view="library">Library</button>
      <span aria-hidden="true">/</span>
      <button data-view="reading">${escape(selected.title)}</button>
    </div>
    <h1>Edition archive</h1>
    <p class="page-intro">Browse the published sample revisions of ${escape(selected.title)}.</p>
    ${rows.join("")}
  </main>`;
}

function atlas() {
  const nodes = books.slice(0, 4).map(
    (book, index) => `
    <button class="atlas-node node-${index}" data-book="${book.id}">${escape(book.title)}</button>`,
  );
  return `<main id="main" tabindex="-1" class="inner-page">
    <h1>The atlas</h1>
    <p class="page-intro">Follow a shared subject to a Monograph.</p>
    <div class="atlas-grid">
      <div class="atlas-visual" aria-label="Monographs connected by shared themes">
        <div class="atlas-lines" aria-hidden="true">
          <svg viewBox="0 0 600 400" preserveAspectRatio="none">
            <path d="M300 200 120 90M300 200 480 85M300 200 130 315M300 200 480 310M120 90 480 85" />
          </svg>
        </div>
        <div class="atlas-center">Shared themes</div>
        ${nodes.join("")}
      </div>
      <aside class="atlas-note">
        <h2>Shared evidence</h2>
        <p>FabricO11y and Latent Intelligence cite the same field note.</p>
        <button class="related" data-book="fabric">Read FabricO11y</button>
      </aside>
    </div>
  </main>`;
}

function studio() {
  return `<main id="main" tabindex="-1" class="inner-page narrow">
    <h1>Studio</h1>
    <p class="page-intro">Create a Monograph draft to read in this session.</p>
    <form id="studio-form">
      <label for="studio-title">Monograph title</label>
      <input id="studio-title" name="title" required maxlength="70" value="${escape(studioTitle)}">
      <label for="studio-copy">Opening text</label>
      <textarea id="studio-copy" name="copy" required rows="7">${escape(studioText)}</textarea>
      <div class="form-bottom">
        <p>Drafts reset when you reload the page.</p>
        <button class="primary-button" type="submit">Add to library</button>
      </div>
    </form>
    <p class="notice" role="status" ${notice ? "" : "hidden"}>${escape(notice)}</p>
  </main>`;
}

function curators() {
  return `<main id="main" tabindex="-1" class="inner-page narrow">
    <h1>Curators</h1>
    <p class="page-intro">Sample contributor roles in the Realms library.</p>
    <div class="curator-list">
      <div>
        <p class="eyebrow">Human</p>
        <h2>Realms editorial</h2>
        <p>Chooses the scope of each work and organizes the collection.</p>
        <button class="related" data-book="fabric">Read FabricO11y</button>
      </div>
      <div>
        <p class="eyebrow">AI</p>
        <h2>Research assistant</h2>
        <p>Contributes draft text and helps identify related material.</p>
        <button class="related" data-book="latent">Read Latent Intelligence</button>
      </div>
    </div>
  </main>`;
}
function render(focus = false) {
  app.innerHTML =
    header() +
    (view === "library"
      ? library()
      : view === "reading"
        ? reading()
        : view === "archive"
          ? archive()
          : view === "atlas"
            ? atlas()
            : view === "studio"
              ? studio()
              : curators()) +
    footer();
  if (focus) {
    window.scrollTo(0, 0);
    document
      .querySelector<HTMLElement>("#main")
      ?.focus({ preventScroll: true });
  }
}
app.addEventListener("click", (e) => {
  const el = (e.target as HTMLElement).closest<HTMLElement>(
    "[data-view],[data-book],[data-edition],[data-action]",
  );
  if (!el) return;
  if (el.dataset.view) {
    view = el.dataset.view as View;
    notice = "";
    render(true);
  } else if (el.dataset.book) {
    selected = books.find((b) => b.id === el.dataset.book)!;
    edition = "Current edition";
    view = "reading";
    render(true);
  } else if (el.dataset.edition) {
    edition = el.dataset.edition;
    view = "reading";
    render(true);
  } else if (el.dataset.action === "source") {
    document.querySelector("#source-note")?.scrollIntoView({
      behavior: matchMedia("(prefers-reduced-motion: reduce)").matches
        ? "instant"
        : "smooth",
      block: "center",
    });
    (document.querySelector("#source-note") as HTMLElement)?.focus?.();
  }
});
app.addEventListener("input", (e) => {
  const t = e.target as HTMLInputElement | HTMLTextAreaElement;
  if (t.id === "search") {
    search = t.value;
    const results = document.querySelector("#library-results");
    if (results) results.innerHTML = libraryResults();
  } else if (t.id === "studio-title") studioTitle = t.value;
  else if (t.id === "studio-copy") studioText = t.value;
});
app.addEventListener("submit", (e) => {
  if ((e.target as HTMLElement).id !== "studio-form") return;
  e.preventDefault();
  const title = studioTitle.trim(),
    copy = studioText.trim();
  if (!title || !copy) {
    const status = document.querySelector<HTMLParagraphElement>(".notice");
    if (status) {
      status.hidden = false;
      status.textContent = "Enter a title and opening text.";
    }
    document.getElementById(title ? "studio-copy" : "studio-title")?.focus();
    return;
  }
  const b: Book = {
    id: `draft-${books.length}`,
    title,
    category: "Session monograph",
    description: copy.slice(0, 92),
    body: copy,
    theme: "sage",
  };
  books.push(b);
  selected = b;
  studioTitle = "";
  studioText = "";
  notice = `“${title}” was added to the library for this session.`;
  render();
  document.getElementById("studio-title")?.focus();
});
render();
