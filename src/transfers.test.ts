import { expect, test, vi } from "vitest";
import { createTransfers } from "./transfers";

test("Wi-Fi gating, deduplication and pause keep independent queued files intact", async () => {
  vi.stubGlobal("window", globalThis);
  try {
    const run = vi.fn(async (_job: unknown, begin: () => void) => {
      begin();
      return undefined;
    });
    const manager = createTransfers({
      run,
      active: () => false,
      idle: () => true,
      refreshAll: async () => {},
    });
    manager.offline.value = {
      network: "mobile",
      pins: [],
      used: {},
      policy: {
        parallel: 2,
        retries: 1,
        wifi: true,
        reserve: 0,
        days: 0,
        interval: 0,
        ahead: 0,
        limits: {},
      },
    };
    manager.network.value = "mobile";
    const file = { book: "b", file: "a", size: 5 };
    manager.enqueue("lib", "first", [file, file]);
    manager.enqueue("lib", "second", [file, { ...file, file: "other" }]);
    expect(manager.jobs.value.map((j) => [j.state, j.bytes])).toEqual([
      ["wifi", 5],
      ["queued", 5],
    ]);
    await manager.control(1, "pause");
    expect(run).not.toHaveBeenCalled();
    manager.network.value = "wifi";
    await manager.control(2, "resume");
    expect(manager.pending("other")).toBe(false);
    expect(manager.pending("a")).toBe(true);
    await manager.control(1, "cancel");
    expect(run).toHaveBeenCalledOnce();
    expect(manager.jobs.value).toHaveLength(0);
  } finally {
    vi.unstubAllGlobals();
  }
});
