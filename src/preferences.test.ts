import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { version } from "../package.json";
import tauri from "../src-tauri/tauri.conf.json";
import { parsePreferences } from "./preferences";

test("regional German defaults to German and unsupported languages fall back to English", () => {
  expect(parsePreferences(null, "de-AT")).toEqual({ language: "de", theme: "system" });
  expect(parsePreferences(null, "fr")).toEqual({ language: "en", theme: "system" });
});
test("stored settings take precedence and invalid values are ignored", () => {
  expect(parsePreferences('{"language":"en","theme":"dark"}', "de")).toEqual({
    language: "en",
    theme: "dark",
  });
  expect(parsePreferences('{"language":"constructor","theme":12}', "de")).toEqual({
    language: "de",
    theme: "system",
  });
});
test("native and frontend versions agree", () => {
  expect(tauri.version).toBe(version);
  expect(readFileSync("src-tauri/Cargo.toml", "utf8")).toContain(`\nversion = "${version}"\n`);
  const gradle = readFileSync("src-tauri/gen/android/app/build.gradle.kts", "utf8");
  expect(gradle).toContain(`"tauri.android.versionName", "${version}"`);
  expect(gradle).toContain(`"tauri.android.versionCode", "${tauri.bundle.android.versionCode}"`);
  expect(gradle).toContain(`minSdk = ${tauri.bundle.android.minSdkVersion}`);
});
