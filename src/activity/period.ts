import type { Sample, Work } from "./data";
import { type Summary, summarize, uniqueSessions } from "./statistics";

export function monthlyTotals(days: Summary["days"], year: number) {
  const values = Array<number>(12).fill(0);
  for (const [day, duration] of Object.entries(days)) {
    if (Number(day.slice(0, 4)) !== year) continue;
    const index = Number(day.slice(5, 7)) - 1;
    values[index] = (values[index] ?? 0) + duration;
  }
  return values;
}

// Clip after resolving revisions. Each title has its own union of intervals,
// while the cross-title total counts simultaneous reading only once.
export function periodReport(
  records: Sample[],
  books: Work[],
  now: Date,
  year: number,
  month?: number,
) {
  const start = new Date(year, month ?? 0, 1).getTime();
  const end = new Date(
    Math.min(now.getTime(), new Date(year, month == null ? 12 : month + 1, 1).getTime()),
  );
  const samples = uniqueSessions(records).filter(
    (s) => s.started < end.getTime() && s.ended > start,
  );
  const summary = summarize(samples, [], end, start);
  const byBook = new Map<string, Sample[]>();
  for (const s of samples) {
    const group = byBook.get(s.book) ?? [];
    group.push(s);
    byBook.set(s.book, group);
  }
  const ranked = books
    .flatMap((book) => {
      const group = byBook.get(book.id);
      if (!group) return [];
      const { total, wpm, pagesPerHour } = summarize(group, [], end, start);
      return total ? [{ book, total, wpm, pagesPerHour }] : [];
    })
    .sort((a, b) => b.total - a.total || a.book.title.localeCompare(b.book.title));
  const completed = books.filter(
    (b) => b.completed != null && b.completed >= start && b.completed < end.getTime(),
  ).length;
  return { summary, ranked, completed };
}
