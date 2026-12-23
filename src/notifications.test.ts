import { createPinia, setActivePinia } from "pinia";
import { beforeEach, expect, it } from "vitest";
import type { Progress } from "./catalog";
import { useNotifications } from "./notifications";

const report: Progress = {
  busy: false,
  cancelled: false,
  visited: 1,
  added: 1,
  duplicates: 0,
  unchanged: 0,
  missing: 0,
  denied: 0,
  failed: 0,
  invalid: 0,
  unsupported: 0,
  artwork: 0,
  reloaded: 0,
};

beforeEach(() => {
  setActivePinia(createPinia());
});

it("limits session history and counts only unread entries still present", () => {
  const center = useNotifications();
  for (let n = 0; n < 55; n++) center.result(report, String(n));
  expect(center.unread).toBe(50);
  expect(center.entries.at(-1)?.name).toBe("5");
  expect(center.entries[0]?.name).toBe("54");
  center.dismiss(55);
  expect(center.unread).toBe(49);
  center.show(true);
  center.result(report);
  center.show(false);
  expect(center.unread).toBe(0);
  center.result(report);
  expect(center.unread).toBe(1);
  center.dismiss();
  expect(center.entries).toEqual([]);
  expect(center.unread).toBe(0);
});

it("preserves scan and transfer outcomes, including partial results", () => {
  const center = useNotifications();
  center.result({ ...report, denied: 1 }, "Local");
  center.result({ ...report, downloadTotal: 2, networkError: "network" });
  center.result({ ...report, cancelled: true });
  center.result({ ...report, downloadTotal: 1 });
  expect(center.entries).toMatchObject([
    { key: "shelf.downloadDone", error: false },
    { key: "shelf.stopped", error: false },
    { key: "shelf.downloadPartial", error: true, report: { networkError: "network" } },
    { key: "shelf.partial", name: "Local", error: true, report: { denied: 1 } },
  ]);
});
