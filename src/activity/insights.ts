import type { Sample, Work } from "./data";
import {
  intervals,
  localDay,
  midnight,
  type Summary,
  summarize,
  uniqueSessions,
} from "./statistics";

export function longestRun(days: Summary["days"]) {
  let best = 0,
    run = 0,
    next = "";
  for (const key of Object.keys(days).sort()) {
    if (!days[key]) continue;
    run = key === next ? run + 1 : 1;
    best = Math.max(best, run);
    next = localDay(midnight(new Date(`${key}T12:00:00`), 1));
  }
  return best;
}

export function yearGrid(days: Summary["days"], year: number) {
  const first = new Date(year, 0, 1);
  const offset = (first.getDay() + 6) % 7;
  const cells = [];
  for (let i = 0; ; i++) {
    const date = midnight(first, i);
    if (date.getFullYear() !== year) break;
    const key = localDay(date);
    const time = days[key] ?? 0;
    cells.push({
      date,
      key,
      time,
      column: 1 + Math.floor((i + offset) / 7),
      row: 1 + ((i + offset) % 7),
      level: !time ? 0 : time < 900000 ? 1 : time < 1800000 ? 2 : time < 3600000 ? 3 : 4,
    });
  }
  return cells;
}

export function habits(records: Sample[], now: Date, since = 0) {
  const hours = Array<number>(24).fill(0);
  const weekdays = Array<number>(7).fill(0);
  for (const { start, end } of intervals(uniqueSessions(records), now, since)) {
    let cursor = start;
    while (cursor < end) {
      const d = new Date(cursor);
      const next = Math.min(
        end,
        cursor + 3600000 - (d.getMinutes() * 60000 + d.getSeconds() * 1000 + d.getMilliseconds()),
      );
      const day = (d.getDay() + 6) % 7;
      hours[d.getHours()] = (hours[d.getHours()] ?? 0) + next - cursor;
      weekdays[day] = (weekdays[day] ?? 0) + next - cursor;
      cursor = next;
    }
  }
  return { hours, weekdays };
}

export const dimensions = ["title", "genres", "author", "publisher", "language", "device"] as const;
export type Dimension = (typeof dimensions)[number];
type WithDevice = Sample & { device?: string };
export function breakdown(records: WithDevice[], books: Work[], dimension: Dimension, now: Date) {
  const titles = new Map(books.map((b) => [b.id, b]));
  const groups = new Map<string, Sample[]>();
  for (const s of uniqueSessions(records)) {
    const book = titles.get(s.book);
    if (!book) continue;
    const field =
      dimension === "device" ? s.device : dimension === "title" ? book.id : book[dimension];
    const parts =
      dimension === "genres"
        ? field?.split(/[,;]/u)
        : dimension === "author"
          ? field?.split(";")
          : [field];
    const names = new Set(parts?.map((v) => v?.trim()).filter((v): v is string => !!v));
    if (!names.size) names.add("");
    for (const key of names) {
      const samples = groups.get(key) ?? [];
      samples.push(s);
      groups.set(key, samples);
    }
  }
  return [...groups]
    .map(([key, samples]) => {
      const { total, wpm, pagesPerHour, activeBooks } = summarize(samples, [], now);
      return {
        key,
        label: dimension === "title" ? titles.get(key)?.title : key,
        total,
        wpm,
        pagesPerHour,
        activeBooks,
      };
    })
    .filter((r) => r.total > 0)
    .sort((a, b) => b.total - a.total);
}

// Extrapolate the observed fraction per calendar day, including gaps between sessions.
export function finishDate(book: Work, now: Date) {
  const progress = book.fraction;
  if (
    book.status !== "reading" ||
    !progress ||
    progress <= 0 ||
    progress >= 1 ||
    book.started == null ||
    book.started > now.getTime()
  )
    return null;
  const day = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86400000;
  const elapsed = day(now) - day(new Date(book.started)) + 1;
  const result = midnight(now, Math.ceil((elapsed * (1 - progress)) / progress));
  return Number.isFinite(result.getTime()) ? result : null;
}

export function typicalTime(books: Work[], records: Sample[], now: Date) {
  const finished = new Map(
    books.flatMap((b) =>
      b.completed != null && b.completed <= now.getTime() ? [[b.id, b.completed] as const] : [],
    ),
  );
  const groups = new Map<string, Sample[]>();
  for (const sample of uniqueSessions(records)) {
    const end = finished.get(sample.book);
    if (end == null || sample.started >= end) continue;
    const list = groups.get(sample.book) ?? [];
    list.push(sample);
    groups.set(sample.book, list);
  }
  let sum = 0,
    count = 0;
  for (const [id, samples] of groups) {
    const time = summarize(samples, [], new Date(finished.get(id) ?? 0)).total;
    if (time) {
      sum += time;
      count++;
    }
  }
  return count ? sum / count : 0;
}

export const units = ["minutes", "days", "books", "pages"] as const;
export interface Challenge {
  name: string;
  unit: (typeof units)[number];
  target: number;
  from: string;
  to: string;
}
export function achieved(
  c: Challenge,
  days: Summary["days"],
  books: Work[],
  records: Sample[],
  now: Date,
) {
  const start = new Date(`${c.from}T00:00:00`).getTime();
  const end = Math.min(now.getTime(), midnight(new Date(`${c.to}T00:00:00`), 1).getTime());
  if (end <= start) return 0;
  if (c.unit === "books")
    return books.filter((b) => b.completed != null && b.completed >= start && b.completed < end)
      .length;
  if (c.unit === "pages") return summarize(records, [], new Date(end), start).pages;
  const selected = Object.entries(days).filter(([key]) => key >= c.from && key <= c.to);
  return c.unit === "days"
    ? selected.length
    : Math.floor(selected.reduce((n, [, ms]) => n + ms, 0) / 60000);
}
