import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { version } from "../package.json";
import tauri from "../src-tauri/tauri.conf.json";
import { dateLabel, durationParts, megabyteLabel } from "./format";
import { messages } from "./messages";
import { parseRoute } from "./navigation";
import { defaults, loadSettings, resolveLanguage, settingsDocument } from "./preferences";
import { contrastRatio, palette } from "./theme";

test("regional and unsupported locales, manual choice and equal translation keys", () => {
  expect(resolveLanguage("auto", "de-AT")).toBe("de");
  expect(resolveLanguage("auto", "fr-FR")).toBe("en");
  expect(resolveLanguage("de", "en-US")).toBe("de");
  expect(Object.keys(messages.de).sort()).toEqual(Object.keys(messages.en).sort());
});
test("formats dates, durations and large numbers", () => {
  const date = new Date(2026, 0, 15);
  expect(dateLabel(date, "de-DE")).not.toBe(dateLabel(date, "en-US"));
  expect(durationParts(60001, "de-DE").map((p) => p.count)).toEqual(["1.000", "1"]);
  expect(durationParts(60, "en-US")).toEqual([{ key: "minute", value: 1, count: "1" }]);
  expect(durationParts(0, "en-US")[0]?.count).toBe("0");
});
test("book file sizes use localized decimal megabytes without rounding tiny files to zero", () => {
  expect(megabyteLabel(7_649_850, "de-DE")).toMatch(/^7,65\sMB$/);
  expect(megabyteLabel(7_649_850, "en-US")).toMatch(/^7\.65\sMB$/);
  expect(megabyteLabel(9_999, "de-DE")).toMatch(/^< 0,01\sMB$/);
  expect(megabyteLabel(10_000, "de-DE")).toMatch(/^0,01\sMB$/);
  expect(megabyteLabel(0, "en-US")).toMatch(/^0\sMB$/);
});
function load(current: string | null, legacy: string | null = null) {
  return loadSettings({
    getItem: (key) => (key.endsWith(".v1") ? legacy : current),
  });
}
test("legacy settings are migrated without changing explicit choices", () => {
  expect(load(null, '{"language":"de","theme":"dark"}')).toEqual({
    settings: { ...defaults, language: "de", theme: "dark" },
    future: false,
    migrated: true,
  });
  expect(load(null).settings).toEqual(defaults);
});
test("rejects invalid values and never imports unknown fields", () => {
  expect(
    load(
      '{"version":2,"settings":{"language":"constructor","accent":"red","theme":12,"fontSize":151,"highContrast":"true","secret":42}}',
    ).settings,
  ).toEqual(defaults);
  expect(() => load("{")).toThrow();
  expect(load('{"version":3}').future).toBe(true);
});
test("portable settings round trip and override legacy values", () => {
  const custom = { ...defaults, fontSize: 130, accent: "#449955", reducedMotion: true };
  expect(load(JSON.stringify(settingsDocument(custom)), '{"theme":"dark"}').settings).toEqual(
    custom,
  );
});
test("derived foreground retains contrast with extreme user accents", () => {
  for (const accent of ["#FFFFFF", "#000000", "#FF0066", "#FFD000", "#505050"]) {
    for (const dark of [true, false]) {
      for (const high of [true, false]) {
        const colors = palette(accent, dark, high);
        for (const base of [
          colors.surface,
          colors.background,
          colors.panel,
          colors.selected,
          colors.nav,
        ]) {
          expect(contrastRatio(colors.primary, base)).toBeGreaterThanOrEqual(high ? 7 : 4.5);
        }
      }
    }
  }
});
test("handles links, start pages and invalid routes", () => {
  expect(parseRoute("", "settings").page).toBe("settings");
  expect(parseRoute("#settings/appearance", "home").category).toBe("appearance");
  expect(parseRoute("#constructor", "home").page).toBe("home");
  expect(parseRoute("#home/advanced", "home").category).toBeNull();
});
test("native and frontend versions agree", () => {
  expect(tauri.version).toBe(version);
  expect(JSON.parse(readFileSync("release.json", "utf8"))).toEqual({
    version,
    androidCode: tauri.bundle.android.versionCode,
  });
  expect(readFileSync("src-tauri/Cargo.toml", "utf8")).toContain(`\nversion = "${version}"\n`);
  const gradle = readFileSync("src-tauri/gen/android/app/build.gradle.kts", "utf8");
  expect(gradle).toContain(`"tauri.android.versionName", "${version}"`);
  expect(gradle).toContain(`"tauri.android.versionCode", "${tauri.bundle.android.versionCode}"`);
  expect(gradle).toContain(`minSdk = ${tauri.bundle.android.minSdkVersion}`);
});
