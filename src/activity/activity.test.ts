import { expect, test } from "vitest";
import { type Checkpoint, type Point, ReadingClock } from "./clock";
import type { Mark, Session, Work } from "./data";
import { serialize } from "./export";
import { monthlyTotals, periodReport } from "./period";
import { localDay, summarize } from "./statistics";

import { weekdays } from "./statisticsCard";

test("the image groups local calendar days Monday through Sunday across DST", () => {
  expect(weekdays({ "2024-03-10": 5, "2024-03-11": 8, "2024-03-17": 11 })).toEqual([
    8, 0, 0, 0, 0, 0, 16,
  ]);
});

const anchor = { key: "one", offset: 0, ratio: 0 };
const point: Point = { anchor, fraction: 0, section: 0, word: 0, fixed: false, mode: "paged" };
const book: Work = {
  id: "book",
  name: "Shelf",
  library: "library",
  title: "=SUM(1,2)",
  status: "rereading",
  started: 1,
  completed: 2,
};
function session(started: number, active: number, id = "one", revision = 1): Session {
  return {
    id,
    started,
    active,
    ended: started + active,
    state: "closed",
    mode: "paged",
    device: "local",
    book: "book",
    file: "file",
    revision,
    words: 0,
    pages: 0,
    initial: anchor,
    final: anchor,
    updated: started + active,
  };
}
function setup() {
  const events: Checkpoint[] = [];
  let id = 0;
  const clock = new ReadingClock(
    (_, s) => events.push(s),
    () => String(++id),
  );
  clock.move(point, 0, 0);
  return { clock, events };
}
test("a stationary reader checkpoints then stops at two minutes until real input", () => {
  const { clock, events } = setup();
  for (let t = 1000; t <= 360000; t += 1000) clock.sample(t, t);
  expect(events).toHaveLength(9);
  expect(events.at(-1)).toMatchObject({ active: 120000, state: "idle", id: "1" });
  clock.move(point, 361000, 361000);
  clock.interact(362000, 362000);
  clock.flush("closed", 363000, 363000);
  expect(events.at(-1)).toMatchObject({ active: 1000, state: "closed", id: "2" });
});
test("background events and sleep gaps do not add hours or duplicate sessions", () => {
  const { clock, events } = setup();
  clock.sample(5000, 5000);
  clock.sample(3600000, 5001);
  expect(events.at(-1)).toMatchObject({ active: 5000, state: "sleep" });
  clock.interact(3600000, 5001);
  clock.flush("background", 3602000, 7001);
  clock.flush("background", 3602001, 7002);
  clock.resume(7200000, 8001);
  clock.resume(7200000, 8001);
  clock.flush("closed", 7201000, 9001);
  expect(events.filter((s) => s.state !== "active").map((s) => s.active)).toEqual([
    5000, 2000, 1000,
  ]);
});
test("mode changes split sessions and estimates exclude jumps", () => {
  const { clock, events } = setup();
  clock.move({ ...point, word: 60 }, 15000, 15000);
  clock.move({ ...point, word: 2000 }, 16000, 16000);
  clock.move({ ...point, mode: "rapid" }, 17000, 17000);
  expect(events.at(-2)).toMatchObject({ words: 60, state: "switch", active: 17000 });
  expect(events.at(-1)).toMatchObject({ words: 0, mode: "rapid", id: "2" });
});
test("new year, local midnight and overlapping devices use distinct active intervals", () => {
  const start = new Date(2025, 11, 31, 23, 50).getTime();
  const data = summarize(
    [
      session(start, 1200000, "a", 2),
      session(start, 100000, "a"),
      session(start + 600000, 1200000, "b"),
    ],
    [book],
    new Date(2026, 0, 1, 1),
  );
  expect(data).toMatchObject({
    total: 1800000,
    today: 1200000,
    week: 1800000,
    month: 1200000,
    year: 1200000,
    streak: 2,
    sessions: 2,
    average: 900000,
    started: 1,
    current: 1,
    completed: 1,
  });
  expect(data.days["2025-12-31"]).toBe(600000);
});
test("local calendar uses Monday, leap days and yesterday for an unbroken streak", () => {
  const start = new Date(2024, 1, 29, 23, 45);
  const records = [session(start.getTime(), 1800000)];
  expect(localDay(start)).toBe("2024-02-29");
  expect(summarize(records, [], new Date(2024, 2, 2))).toMatchObject({
    streak: 2,
    month: 900000,
    today: 0,
  });
  expect(summarize(records, [], new Date(2024, 2, 4))).toMatchObject({ streak: 0, week: 0 });
});
test("private exports quote spreadsheet formulas and leave Markdown text inert", () => {
  const m: Mark = {
    id: "a",
    book: "book",
    file: "file",
    anchor,
    kind: "note",
    title: "a, b",
    body: '  +1"\n![image](https://example.invalid)',
    quote: "",
    color: "mint",
    revision: 1,
  };
  const exportAs = (extension: "json" | "csv" | "md") =>
    serialize("marks", extension, [book], [], [m], summarize([], []), 0);
  expect(exportAs("csv")).toContain(`"'${book.title}"`);
  expect(exportAs("csv")).toContain(`"'  +1""`);
  expect(exportAs("md")).toContain("\n    ![image]");
  expect(JSON.parse(exportAs("json")).rows[0]).toMatchObject(m);
});

test("pace uses only the corresponding measured time and averages across active days", () => {
  const start = new Date(2024, 0, 1, 12).getTime();
  const data = summarize(
    [
      { ...session(start, 60000, "text"), words: 230 },
      { ...session(start + 60000, 120000, "pages"), pages: 3 },
      session(start + 86400000, 60000, "stationary"),
    ],
    [book],
    new Date(2024, 0, 5),
  );
  expect(data).toMatchObject({
    secondsPerPage: 40,
    pagesPerHour: 90,
    wpm: 230,
    activeDays: 2,
    dailyAverage: 120000,
    activeBooks: 1,
  });
  expect(summarize([{ ...session(start, 9000), words: 20, pages: 1 }], [])).toMatchObject({
    secondsPerPage: null,
    pagesPerHour: null,
    wpm: null,
  });
});

test("year and month reports prorate boundary sessions and rank titles independently", () => {
  const start = new Date(2024, 11, 31, 23, 59).getTime();
  const now = new Date(2025, 2, 1);
  const records = [
    { ...session(start, 120000, "first", 2), words: 240 },
    session(start, 150000, "first", 1),
    { ...session(start + 90000, 120000, "second"), book: "other", pages: 4 },
  ];
  const books = [book, { ...book, id: "other", completed: start + 60000 }];
  const totals = summarize(records, books, now);
  expect(monthlyTotals(totals.days, 2024)[11]).toBe(60000);
  expect(monthlyTotals(totals.days, 2025)[0]).toBe(150000);
  const january = periodReport(records, books, now, 2025, 0);
  expect(january.completed).toBe(1);
  expect(periodReport(records, books, now, 2024).completed).toBe(0);
  expect(january.summary).toMatchObject({
    total: 150000,
    activeBooks: 2,
    words: 120,
    wpm: 120,
    pages: 3,
    pagesPerHour: 120,
  });
  expect(january.ranked.map((r) => [r.book.id, r.total])).toEqual([
    ["other", 120000],
    ["book", 60000],
  ]);
  expect(periodReport(records, books, now, 2024).summary.total).toBe(60000);
  expect(periodReport(records, books, now, 2025, 1).ranked).toEqual([]);
});
