import { books, subjects } from "./data.js";
import { isEdition, latestEdition } from "./editions.js";
import type { Annotation, Draft, SavedState, Theme } from "./model.js";

export const themes: Theme[] = [
  "editorial",
  "nocturne",
  "academia",
  "precision",
];
export const storageKey = "realms-design-study-v1";

const bookIndex = new Map(books.map((book) => [book.id, book]));
const subjectIds = new Set(subjects.map((subject) => subject.id));

function record(value: unknown): Record<string, unknown> {
  return value && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

function array(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

function readDrafts(value: unknown): Draft[] {
  return array(value).flatMap((item) => {
    const { id, title, summary, subjects } = record(item);
    if (
      typeof id !== "string" ||
      typeof title !== "string" ||
      typeof summary !== "string"
    )
      return [];
    return [
      {
        id,
        title: title.slice(0, 160),
        summary: summary.slice(0, 3000),
        subjects: [
          ...new Set(
            array(subjects).filter(
              (id): id is string =>
                typeof id === "string" && subjectIds.has(id),
            ),
          ),
        ],
      },
    ];
  });
}

function readAnnotations(value: unknown): Annotation[] {
  return array(value).flatMap((item): Annotation[] => {
    const { id, book, chapter, edition, text } = record(item);
    if (
      typeof id !== "string" ||
      typeof book !== "string" ||
      typeof text !== "string"
    )
      return [];
    const work = bookIndex.get(book);
    if (
      !work ||
      typeof chapter !== "number" ||
      !Number.isInteger(chapter) ||
      chapter < 0
    )
      return [];
    const number = isEdition(edition) ? edition : latestEdition;
    const chapterCount = number === latestEdition ? work.chapters.length : 1;
    if (chapter >= chapterCount) return [];
    return [{ id, book, chapter, edition: number, text: text.slice(0, 2000) }];
  });
}

export function readSavedState(): SavedState {
  let stored: Record<string, unknown> = {};
  try {
    stored = record(JSON.parse(localStorage.getItem(storageKey) ?? "null"));
  } catch {
    // The prototype also works when browser storage is unavailable.
  }

  const book =
    bookIndex.get(typeof stored.bookId === "string" ? stored.bookId : "") ??
    books[1];
  const chapter =
    typeof stored.chapter === "number" && Number.isInteger(stored.chapter)
      ? Math.max(0, Math.min(stored.chapter, book.chapters.length - 1))
      : 0;
  return {
    bookId: book.id,
    chapter,
    theme: themes.find((theme) => theme === stored.theme) ?? "editorial",
    drafts: readDrafts(stored.drafts),
    annotations: readAnnotations(stored.annotations),
    bookmarks: [
      ...new Set(
        array(stored.bookmarks).filter(
          (id): id is string => typeof id === "string" && bookIndex.has(id),
        ),
      ),
    ],
  };
}
