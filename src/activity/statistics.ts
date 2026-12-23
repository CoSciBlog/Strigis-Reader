import type { Sample, Work } from "./data";
export function midnight(date: Date, offset = 0) {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + offset);
}
export function localDay(date: Date) {
  return [date.getFullYear(), date.getMonth() + 1, date.getDate()]
    .map((n) => String(n).padStart(2, "0"))
    .join("-");
}
export function uniqueSessions<T extends Sample>(records: T[]) {
  const versions = new Map<string, T>();
  for (const session of records) {
    const old = versions.get(session.id);
    if (!old || old.revision < session.revision) versions.set(session.id, session);
  }
  return [...versions.values()].sort((a, b) => a.started - b.started || a.id.localeCompare(b.id));
}
function activeSessions(records: Sample[], now: Date, since: number) {
  return uniqueSessions(records).filter(
    (s) =>
      s.started < now.getTime() &&
      Math.min(s.ended, s.started + s.active) > since &&
      s.active > 0 &&
      s.ended > s.started,
  );
}

// Intervals are ordered by start time. Count concurrent reading only once.
export function* intervals(sessions: Sample[], now: Date, since = 0) {
  let until = since;
  for (const s of sessions) {
    const end = Math.min(s.ended, s.started + s.active, now.getTime());
    const start = Math.max(s.started, until);
    if (start >= end) continue;
    until = end;
    yield { session: s, start, end };
  }
}
export function summarize(records: Sample[], books: Work[], now = new Date(), since = 0) {
  const days: Record<string, number> = {};
  const sessions = activeSessions(records, now, since);
  const activeBooks = new Set<string>();
  const started = new Set(books.filter((b) => b.started != null).map((b) => b.id));
  const today = midnight(now);
  const week = midnight(now, -((now.getDay() + 6) % 7));
  const month = new Date(now.getFullYear(), now.getMonth(), 1);
  const year = new Date(now.getFullYear(), 0, 1);
  const totals = { total: 0, today: 0, week: 0, month: 0, year: 0 };
  let timedPages = 0,
    words = 0,
    pages = 0,
    timedText = 0;
  for (const s of sessions) {
    started.add(s.book);
    activeBooks.add(s.book);
  }
  for (const span of intervals(sessions, now, since)) {
    const { session: s, end } = span;
    let start = span.start;
    const duration = end - start;
    const share = duration / s.active;
    if (s.words > 0) {
      words += s.words * share;
      timedText += duration;
    }
    if (s.pages > 0) {
      pages += s.pages * share;
      timedPages += duration;
    }
    while (start < end) {
      const date = new Date(start);
      const next = Math.min(end, midnight(date, 1).getTime());
      const elapsed = next - start;
      const key = localDay(date);
      days[key] = (days[key] ?? 0) + elapsed;
      totals.total += elapsed;
      if (start >= today.getTime()) totals.today += elapsed;
      if (start >= week.getTime()) totals.week += elapsed;
      if (start >= month.getTime()) totals.month += elapsed;
      if (start >= year.getTime()) totals.year += elapsed;
      start = next;
    }
  }
  let streak = 0;
  let day = days[localDay(today)] ? today : midnight(today, -1);
  while (days[localDay(day)]) {
    streak++;
    day = midnight(day, -1);
  }
  const activeDays = Object.keys(days).length;
  return {
    ...totals,
    activeDays,
    activeBooks: activeBooks.size,
    dailyAverage: activeDays ? Math.round(totals.total / activeDays) : 0,
    secondsPerPage: timedPages >= 10_000 ? timedPages / (pages * 1000) : null,
    pagesPerHour: timedPages >= 10_000 ? (pages * 3600000) / timedPages : null,
    days,
    streak,
    started: started.size,
    completed: books.filter((b) => b.completed != null).length,
    current: books.filter(
      (b) => b.started != null && (b.status === "reading" || b.status === "rereading"),
    ).length,
    sessions: sessions.length,
    average: sessions.length ? Math.round(totals.total / sessions.length) : 0,
    words: Math.round(words),
    pages: Math.round(pages),
    wpm: timedText >= 10_000 ? Math.round((words * 60000) / timedText) : null,
  };
}
export type Summary = ReturnType<typeof summarize>;
