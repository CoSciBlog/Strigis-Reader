import { expect, test } from "vitest";
import { ReadingClock } from "../activity/clock";
import { type Entry, filterEntries, mergeEntries, policy, recentFailure } from "./monitor";

const row = (id: number): Entry => ({
  id,
  at: 1_700_000_000_000 + id,
  level: id === 1 ? "warn" : "info",
  event: id === 1 ? "sync.failed" : "ui.mounted",
  subsystem: id === 1 ? "synchronization" : "ui",
});
test("developer collection defaults off and incremental polls do not duplicate IDs", () => {
  expect(policy.value.enabled).toBe(false);
  const entries = mergeEntries([row(2), row(1)], [row(4), row(3), row(2)], 3);
  expect(entries.map((e) => e.id)).toEqual([4, 3, 2]);
  expect(filterEntries(entries, "info", "ui", "MOUNTED")).toHaveLength(3);
  expect(filterEntries([row(1)], "warn", "synchronization", "2023-11")).toHaveLength(1);
  expect(filterEntries([row(1)], "info", "", "")).toEqual([]);
});
test("distinguish failed transfers from reviews and cancellations", () => {
  for (const code of [undefined, "tested", "ok", "review", "cancelled"])
    expect(recentFailure(code)).toBe(false);
  expect(recentFailure("timeout")).toBe(true);
});
test("eight hours of synthetic foreground use stay bounded and checkpointed", () => {
  let count = 0,
    last = 0;
  const clock = new ReadingClock(
    (_, checkpoint) => {
      count++;
      last = checkpoint.active;
    },
    () => "fixture",
  );
  for (let i = 0; i <= 28800; i++) {
    const n = 1_700_000_000_000 + i * 1000;
    if (i % 20 === 0) {
      clock.interact(n, i * 1000);
      clock.move(
        {
          anchor: { key: "1", ratio: 0, offset: i },
          section: 0,
          fixed: false,
          word: i,
          fraction: i / 28800,
          mode: "paged",
        },
        n,
        i * 1000,
      );
    } else clock.sample(n, i * 1000);
  }
  clock.flush("closed", 1_700_028_800_000, 28_800_000);
  expect(last).toBe(28_800_000);
  expect(count).toBeLessThan(2000);
});
