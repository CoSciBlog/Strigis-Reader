import { invoke } from "@tauri-apps/api/core";
import type { Anchor, Layout } from "../reader/types";

export const statuses = ["unread", "reading", "finished", "abandoned", "rereading"] as const;
export type Status = (typeof statuses)[number];
export const kinds = ["bookmark", "highlight", "annotation", "note"] as const;
export type Kind = (typeof kinds)[number];
export const colors = ["gold", "mint", "sky", "rose"] as const;
export interface Mark {
  id: string;
  book: string;
  file: string;
  kind: Kind;
  anchor: Anchor;
  title: string;
  body: string;
  quote: string;
  color: (typeof colors)[number];
  revision: number;
  updated?: number;
  device?: string;
}
export function newMark(book: string, file: string, kind: Kind, anchor: Anchor, quote = ""): Mark {
  return {
    book,
    file,
    kind,
    anchor: { ...anchor },
    quote,
    title: "",
    body: "",
    color: "gold",
    id: "",
    revision: 0,
  };
}
export type MarkPreview = Pick<Mark, "id" | "kind" | "title" | "body" | "quote">;
export interface Progress {
  status: Status;
  latest: number;
  furthest: number;
  lastRead: number | null;
  revision: number;
}
export interface Work {
  author?: string | null;
  genres?: string | null;
  publisher?: string | null;
  language?: string | null;
  fraction?: number | null;
  cover?: string | null;
  id: string;
  title: string;
  library: string;
  name: string;
  status: Status;
  started: number | null;
  completed: number | null;
}
export type Mode = Layout | "listen" | "rapid";
export type State =
  "active" | "background" | "sleep" | "idle" | "closed" | "switch" | "interrupted";
export interface Measurement {
  id: string;
  started: number;
  active: number;
  revision: number;
  mode: Mode;
  state: State;
  words: number;
  pages: number;
  initial: Anchor;
}
export interface Session extends Measurement {
  book: string;
  file: string;
  final: Anchor;
  ended: number;
  device: string;
  updated: number;
}
export type Sample = Pick<
  Session,
  "id" | "book" | "started" | "ended" | "active" | "revision" | "words" | "pages"
>;
export interface Metrics {
  sessions: Sample[];
  inventory: number;
  completed: number;
}
export interface Snapshot {
  device?: string;
  inventory: { library: string; name?: string; count: number; unread: number }[];
  books: Work[];
  sessions: Session[];
  projections?: (Session & { projection: "history" | "statistics" })[];
  goal: number;
}
export interface Check {
  ok: boolean;
  counts: Record<string, number>;
}
interface Operations {
  snapshot: [object, Snapshot];
  metrics: [{ book?: string }, Metrics];
  progress: [{ book: string }, Progress | null];
  marks: [{ book?: string }, Mark[]];
  put: [{ mark: Mark }, null];
  remove: [{ id: string; revision: number }, null];
  reset: [{ book: string }, null];
  status: [{ book: string; status: Status }, null];
  goal: [{ minutes: number }, null];
  clear: [object, null];
  check: [object, Check];
  event: [{ event: "anchor" | "restored" | "summary" }, null];
}
export function activity<K extends keyof Operations>(op: K, args: Operations[K][0]) {
  return invoke<Operations[K][1]>("activity", { request: { op, ...args } });
}
export function diagnostic(event: Operations["event"][0]["event"]) {
  void activity("event", { event }).catch(() => {});
}
