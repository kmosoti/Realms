import type { Monograph } from "./model.js";
export function esc(value: unknown): string {
  return String(value).replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ] || c,
  );
}
const icons: Record<string, string> = {
  library: '<path d="M4 4h4v16H4zM10 4h4v16h-4zM16 5l4-1 4 15-4 1z"/>',
  atlas:
    '<circle cx="5" cy="5" r="2.5"/><circle cx="19" cy="5" r="2.5"/><circle cx="12" cy="19" r="2.5"/><path d="M7 7l4 10M17 7l-4 10M8 5h8"/>',
  reader:
    '<path d="M12 6c-3-3-7-3-10-2v15c4-1 7-1 10 2 3-3 6-3 10-2V4c-3-1-7-1-10 2zM12 6v15"/>',
  studio: '<path d="M13 5l6 6M4 20l5-1L21 7l-5-5L4 14z"/>',
  archive:
    '<rect x="3" y="3" width="18" height="5" rx="1"/><path d="M5 8v13h14V8M9 12h6"/>',
  curators:
    '<circle cx="9" cy="7" r="3"/><path d="M2 21v-3a7 7 0 0114 0v3M16 4a3 3 0 010 6M18 13a5 5 0 014 5v3"/>',
  search: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="M16 16l5 5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  arrow: '<path d="M4 12h15m-6-6 6 6-6 6"/>',
  back: '<path d="M20 12H5m6-6-6 6 6 6"/>',
  bookmark: '<path d="M6 3h12v18l-6-4-6 4z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2M5 19l2-2M17 7l2-2"/>',
  user: '<circle cx="12" cy="8" r="3"/><path d="M5 21v-3a7 7 0 0114 0v3"/>',
  bot: '<rect x="4" y="6" width="16" height="14" rx="3"/><path d="M12 2v4M8 12h.01M16 12h.01M9 16h6"/>',
  check: '<path d="M5 12l4 4L19 6"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  history: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l4 2"/>',
  globe:
    '<circle cx="12" cy="12" r="10"/><ellipse cx="12" cy="12" rx="4.5" ry="10"/><ellipse cx="12" cy="12" rx="10" ry="4.5"/><path d="M2 12h20M12 2v20"/>',
};
export function icon(name: string): string {
  return `<svg class="icon" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name] || icons.reader}</svg>`;
}
export function cover(b: Monograph): string {
  const ink = b.ink;
  let shape = "";
  if (b.cover === 0) {
    const points = [
      [45, 40],
      [150, 40],
      [255, 40],
      [45, 140],
      [150, 140],
      [255, 140],
      [150, 90],
    ];
    shape =
      points
        .slice(0, -1)
        .map(
          ([x, y]) =>
            `<path d="M${x} ${y} L150 90" stroke="${ink}" stroke-opacity=".55" stroke-width="1.6"/>`,
        )
        .join("") +
      points
        .map(([x, y]) => `<circle cx="${x}" cy="${y}" r="6.5" fill="${ink}"/>`)
        .join("");
  } else if (b.cover === 1) {
    shape = Array.from(
      { length: 7 },
      (_, i) =>
        `<path d="M24 ${32 + i * 19} C115 ${-5 + i * 19} 150 ${5 + i * 19} 167 ${35 + i * 19} S225 ${65 + i * 19} 276 ${35 + i * 19}" fill="none" stroke="${ink}" stroke-opacity=".65" stroke-width="1.5"/>`,
    ).join("");
  } else if (b.cover === 2) {
    shape = Array.from(
      { length: 5 },
      (_, i) =>
        `<path d="M150 ${15 + i * 21} L256 ${52 + i * 21} L150 ${89 + i * 21} L44 ${52 + i * 21} Z" fill="none" stroke="${ink}" stroke-opacity=".7" stroke-width="1.6"/>`,
    ).join("");
  } else {
    shape =
      [25, 50, 78, 106]
        .map(
          (r) =>
            `<ellipse cx="150" cy="90" rx="${r}" ry="${r * 0.46}" transform="rotate(-28 150 90)" stroke="${ink}" fill="none" stroke-width="1.6"/>`,
        )
        .join("") +
      `<circle cx="150" cy="90" r="12" fill="${ink}"/><circle cx="231" cy="39" r="7" fill="${ink}"/>`;
  }
  return `<svg viewBox="0 0 300 180" class="cover-art" aria-hidden="true">${shape}</svg>`;
}
export function heading(
  kicker: string,
  title: string,
  description: string,
  action = "",
): string {
  return `<header class="page-heading"><div><p class="eyebrow">${esc(kicker)}</p><h1>${esc(title)}</h1><p class="muted mt-2">${esc(description)}</p></div>${action}</header>`;
}
export function btn(
  label: string,
  action: string,
  opts: {
    value?: string;
    icon?: string;
    primary?: boolean;
    disabled?: boolean;
  } = {},
): string {
  return `<button type="button" class="btn ${opts.primary ? "btn-primary" : ""}" data-action="${esc(action)}" ${opts.value !== undefined ? `data-value="${esc(opts.value)}"` : ""} ${opts.disabled ? "disabled" : ""}>${opts.icon ? icon(opts.icon) : ""}${esc(label)}</button>`;
}
