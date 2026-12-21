import { describe, expect, it } from "vitest";
import { defaults } from "../preferences";
import { documentV1 } from "../reader/profiles";
import { type Account, categories, due, newProfile, preferences } from "./cloud";

describe("sync policy", () => {
  it("requires opt-in and respects interval, retry and trigger choices", () => {
    const config = newProfile("shelf");
    const a: Account = {
      config,
      report: { at: 50 },
      pending: 1,
      success: null,
      requested: 1,
      missing: [],
      conflicts: [],
      events: [],
    };
    expect(categories).toHaveLength(14);
    expect(config.categories).toEqual(["progress", "bookmarks"]);
    expect(due(a, "online", 100)).toBe(false);
    config.enabled = true;
    expect(due(a, "online", 100)).toBe(true);
    expect(due(a, "startup", 100)).toBe(true);
    a.requested = 0;
    for (const t of ["startup", "resume", "onClose", "online", "interval"] as const)
      expect(due(a, t, 100)).toBe(false);
    config.onClose = true;
    expect(due(a, "onClose", 100)).toBe(true);
    config.interval = 15;
    expect(due(a, "interval", 900049)).toBe(false);
    expect(due(a, "interval", 900050)).toBe(true);
  });
  it("separates book layers, strips local voices and splits appearance", () => {
    const doc = documentV1({
      layers: { "book-a": { voice: "device-only" }, global: { voice: "device-only" } },
    });
    const out = preferences(defaults, doc);
    expect(out.settings).toEqual({ start: "home", language: "auto" });
    expect(out.appearance).toHaveProperty("theme");
    expect(out.books).toHaveProperty("a");
    expect(JSON.stringify(out.profiles)).not.toContain("book-a");
    expect(JSON.stringify(out)).not.toContain("device-only");
    expect(doc.layers.global?.voice).toBe("device-only");
  });
});
