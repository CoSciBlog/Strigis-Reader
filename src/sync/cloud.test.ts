import { describe, expect, it } from "vitest";
import { defaults } from "../preferences";
import { documentV1 } from "../reader/profiles";
import { type Account, categories, due, newProfile, preferences } from "./cloud";

describe("sync policy", () => {
  it("requires opt-in, runs on app and reader events and retries on reconnect", () => {
    const config = newProfile();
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
    expect(config.categories).toEqual(["progress", "bookmarks", "highlights"]);
    expect(due(a, "online")).toBe(false);
    config.enabled = true;
    expect(due(a, "online")).toBe(true);
    a.requested = 0;
    expect(due(a, "online")).toBe(false);
    for (const trigger of [
      "startup",
      "resume",
      "exit",
      "open",
      "onClose",
      "reading",
      "mark",
      "background",
    ] as const) {
      expect(due(a, trigger)).toBe(true);
    }
    config.library = "old";
    expect(due(a, "startup")).toBe(false);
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
