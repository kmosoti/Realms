import type { Chapter, EditionNumber, Monograph } from "./model.js";

export const latestEdition = 3;

export function isEdition(value: unknown): value is EditionNumber {
  return value === 1 || value === 2 || value === 3;
}

const foundations: Record<
  string,
  { title: string; initial: string; revised: string }
> = {
  fabric: {
    title: "Foundations",
    initial:
      "Begin by cataloging the signals a service emits. Record the source of each observation so a reader can retrace it.",
    revised:
      "Group observations by the boundary where they were collected. Compare signals from different boundaries before interpreting the behavior of the whole system.",
  },
  latent: {
    title: "Introduction",
    initial:
      "Consider which regularities remain visible when two observations of the same event are encoded differently.",
    revised:
      "Compare predictive representations under a controlled change in the input. Record what the representation preserves before making claims about transfer.",
  },
  layer: {
    title: "The philosophy",
    initial:
      "A layer gives related decisions one place to live. Start by identifying which decisions can change independently.",
    revised:
      "Define each boundary through the assumptions its neighbors rely on. Evaluate the coupling introduced when a decision crosses that boundary.",
  },
  celestial: {
    title: "Orbital foundations",
    initial:
      "Use one orbit to compare motion in a fixed frame with its appearance to a moving observer.",
    revised:
      "Express the same initial state in two reference frames, then compare the resulting trajectories before choosing a numerical method.",
  },
};

export function editionChapters(
  book: Monograph,
  edition: EditionNumber,
): Chapter[] {
  if (edition === latestEdition) return book.chapters;
  const snapshot = foundations[book.id];
  return [
    {
      title: snapshot.title,
      body: [edition === 1 ? snapshot.initial : snapshot.revised],
    },
  ];
}

export interface FieldNote {
  revision: string;
  text: string;
  passages: { bookId: string; edition: EditionNumber; chapterIndex: number }[];
}

const fieldNotes: FieldNote[] = [
  {
    revision: "0.1",
    text: "Compare signal coverage across the two service paths.",
    passages: [
      { bookId: "fabric", edition: 1, chapterIndex: 0 },
      { bookId: "latent", edition: 1, chapterIndex: 0 },
    ],
  },
  {
    revision: "0.2",
    text: "Record which measurements came from the same service path before comparing their coverage.",
    passages: [
      { bookId: "fabric", edition: 2, chapterIndex: 0 },
      { bookId: "latent", edition: 2, chapterIndex: 0 },
    ],
  },
  {
    revision: "0.3",
    text: "Pair each observation with its service path and collection conditions so readers can check the comparison.",
    passages: [
      { bookId: "fabric", edition: 3, chapterIndex: 2 },
      { bookId: "latent", edition: 3, chapterIndex: 2 },
    ],
  },
];

export function fieldNote(bookId: string, edition: EditionNumber) {
  return fieldNotes.find((note) =>
    note.passages.some((passage) => passage.bookId === bookId && passage.edition === edition),
  );
}
