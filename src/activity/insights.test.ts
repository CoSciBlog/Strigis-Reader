import { expect, test } from "vitest";
import type { Work } from "./data";
import {
  achieved,
  breakdown,
  finishDate,
  habits,
  longestRun,
  typicalTime,
  yearGrid,
} from "./insights";
import { periodReport } from "./period";
import { localDay, summarize } from "./statistics";

const started = new Date(2023, 11, 31, 23, 30).getTime();
const now = new Date(2024, 0, 2, 12);
const work: Work = {
  id: "a",
  title: "Book",
  name: "Shelf",
  library: "l",
  status: "reading",
  started,
  completed: null,
  author: "Lee, A; Poe",
  genres: "Fantasy, Crime; Fantasy",
  publisher: "Pub",
  language: "de",
  fraction: 0.5,
};
const sample = {
  started,
  ended: started + 3600000,
  active: 3600000,
  id: "1",
  revision: 1,
  device: "one",
  book: "a",
  pages: 60,
  words: 6000,
};
const next = {
  ...sample,
  id: "2",
  device: "two",
  started: sample.ended,
  ended: sample.ended + 1800000,
  active: 1800000,
};
test("local reading calendar includes leap days and streaks across New Year", () => {
  const days = summarize([sample], [work], now).days;
  expect(longestRun({ ...days, "2024-01-03": 100 })).toBe(2);
  expect(longestRun({})).toBe(0);
  const cells = yearGrid(days, 2024);
  expect(cells).toHaveLength(366);
  expect(cells[0]).toMatchObject({ column: 1, row: 1, level: 3 });
  expect(cells[59]?.key).toBe("2024-02-29");
  expect(yearGrid(days, 2023)[0]?.row).toBe(7);
});
test("hourly time clips at the year boundary and merges overlapping devices", () => {
  const rows = [sample, { ...sample, id: "copy", device: "two" }, next];
  const { hours, weekdays } = habits(rows, now);
  expect(hours[0]).toBe(3600000);
  expect(hours[23]).toBe(1800000);
  expect(weekdays[6]).toBe(1800000);
  expect(weekdays[0]).toBe(3600000);
  const period = periodReport(rows, [work], now, 2024, 0);
  expect(period.summary.total).toBe(3600000);
  expect(periodReport(rows, [work], now, 2023, 11).summary.total).toBe(1800000);
});
test("dimension groups respect multiple subjects, identities, unknowns and weighted speed", () => {
  const rows = [sample, next, { ...next, revision: 0, words: 200 }];
  const groups = breakdown(rows, [work], "genres", now);
  expect(groups.map((g) => g.label)).toEqual(["Fantasy", "Crime"]);
  expect(groups[0]).toMatchObject({ total: 5400000, wpm: 133, pagesPerHour: 80, activeBooks: 1 });
  expect(breakdown(rows, [work], "author", now).map((g) => g.label)).toEqual(["Lee, A", "Poe"]);
  expect(breakdown(rows, [work], "publisher", now)[0]?.label).toBe("Pub");
  expect(breakdown(rows, [work], "title", now)[0]?.wpm).toBe(133);
  expect(breakdown(rows, [work], "device", now)).toHaveLength(2);
  expect(breakdown(rows, [{ ...work, language: null }], "language", now)[0]?.label).toBe("");
});
test("forecasts depend on valid progress and exclude reading after completion", () => {
  expect(localDay(finishDate(work, now) ?? now)).toBe("2024-01-05");
  expect(finishDate({ ...work, fraction: 0 }, now)).toBeNull();
  expect(finishDate({ ...work, status: "finished" }, now)).toBeNull();
  expect(typicalTime([work], [sample], now)).toBe(0);
  expect(typicalTime([{ ...work, completed: started + 2700000 }], [sample, next], now)).toBe(
    2700000,
  );
});
test("challenge includes the entire last day, prorates split sessions and counts completions", () => {
  const c = { name: "read", target: 10, from: "2024-01-01", to: "2024-01-01" };
  const books = [{ ...work, completed: sample.ended }];
  const records = [sample, next];
  const days = summarize(records, books, now).days;
  const run = (unit: "days" | "minutes" | "pages" | "books") =>
    achieved({ ...c, unit }, days, books, records, now);
  expect(run("days")).toBe(1);
  expect(run("minutes")).toBe(60);
  expect(run("books")).toBe(1);
  expect(run("pages")).toBe(90);
});
