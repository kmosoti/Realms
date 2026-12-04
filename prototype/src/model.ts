export type EditionNumber = 1 | 2 | 3;

export type Subject = {
  id: string;
  name: string;
  x: number;
  y: number;
  z: number;
  color: string;
  description: string;
};
export type Chapter = { title: string; body: string[] };
export type Monograph = {
  id: string;
  name: string;
  subtitle: string;
  curator: string;
  kind: string;
  color: string;
  ink: string;
  cover: number;
  chapters: Chapter[];
  subjects: string[];
};
export type Draft = {
  id: string;
  title: string;
  subjects: string[];
  summary: string;
};
export type Annotation = {
  id: string;
  book: string;
  chapter: number;
  edition?: EditionNumber;
  text: string;
};
export type Theme = "editorial" | "nocturne" | "academia" | "precision";
export type Destination =
  | "Library"
  | "Atlas"
  | "Reader"
  | "Studio"
  | "Archive"
  | "Curators";
export type SavedState = {
  bookId: string;
  chapter: number;
  drafts: Draft[];
  annotations: Annotation[];
  theme: Theme;
  bookmarks: string[];
};
