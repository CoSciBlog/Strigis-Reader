import { expect, type Page, test } from "@playwright/test";
import pkg from "../package.json" with { type: "json" };
import type { Action } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

async function capture(page: Page, name: string) {
  await page.evaluate(() => document.fonts.ready);
  await expect
    .poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    .toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS) {
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/stage2-${test.info().project.name}-${name}.png`,
      animations: "disabled",
    });
  }
}
async function category(page: Page, name: string) {
  const back = page.getByRole("link", { name: /^(All settings|Alle Einstellungen)$/ });
  if (await back.isVisible()) await back.click();
  await page.getByRole("link", { name, exact: true }).click();
}
test("home, appearance settings, switch languages and restore preferences offline", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (err) => errors.push(err.message));
  page.on("console", (message) => {
    if (["warning", "error"].includes(message.type())) errors.push(message.text());
  });
  await page.route("**/*", (route) =>
    route.request().url().startsWith("http://127.0.0.1:4173/") ? route.continue() : route.abort(),
  );
  await page.goto("/");
  await expect(page).toHaveTitle("Strigis Reader");
  await expect(page.getByRole("heading", { name: "Home" })).toBeVisible();
  await expect(page.getByText("No books opened yet")).toBeVisible();
  await expect(page.locator(".resume-fab")).toHaveCount(0);
  await expect(page.locator(".scenery")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Quick jump" })).toHaveCount(0);
  await page.keyboard.press("Control+k");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await capture(page, "home");
  await page.getByRole("link", { name: "Settings", exact: true }).click();
  await category(page, "Appearance and accessibility");
  await expect(page.getByRole("radio", { name: "System" })).toBeChecked();
  await capture(page, "appearance");
  await page.emulateMedia({ colorScheme: "dark" });
  const root = page.locator("html");
  await expect(root).toHaveCSS("color-scheme", "dark");
  await page.getByRole("radio", { name: "Light" }).check();
  await expect(root).toHaveCSS("color-scheme", "light");
  await page.getByRole("radio", { name: "Light" }).press("ArrowRight");
  await expect(page.getByRole("radio", { name: "Dark" })).toBeChecked();
  await page.emulateMedia({ colorScheme: "light" });
  await page.getByRole("radio", { name: "Compact" }).check();
  await page.getByRole("textbox", { name: "Hex color" }).fill("#00AB55");
  await category(page, "General");
  await page.getByRole("combobox", { name: "Language" }).selectOption("de");
  await page.reload();
  await expect(root).toHaveAttribute("lang", "de");
  await expect(root).toHaveAttribute("data-density", "compact");
  await expect(root).toHaveCSS("color-scheme", "dark");
  await category(page, "Darstellung und Barrierefreiheit");
  await expect(page.getByRole("textbox", { name: "Hex-Farbcode" })).toHaveValue("#00AB55");
  await capture(page, "de-dark");
  await expect(page.getByRole("heading", { name: "Barrierefreiheit", exact: true })).toBeVisible();
  await page.getByRole("checkbox", { name: "Hoher Kontrast" }).check();
  await page.getByRole("checkbox", { name: "Bewegungen reduzieren" }).check();
  await page.getByRole("slider").press("End");
  await page.reload();
  await expect(root).toHaveCSS("font-size", "24px");
  await expect(root).toHaveClass(/contrast/);
  await expect(page.locator("body")).toHaveCSS("transition-duration", "0s");
  await capture(page, "large");
  await category(page, "Erweitert und Entwickleroptionen");
  await page.getByRole("button", { name: "Einstellungen zurücksetzen" }).click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Einstellungen zurücksetzen" })
    .click();
  await expect(root).toHaveAttribute("lang", "en");
  await expect(root).toHaveCSS("font-size", "16px");
  expect(errors).toEqual([]);
});

test("home links show local and network covers, keep progress and tolerate unavailable artwork", async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    const cover = (label: string, color: string, width: number) => {
      const canvas = document.createElement("canvas");
      canvas.width = width;
      canvas.height = width * 1.5;
      const ctx = canvas.getContext("2d");
      if (!ctx) throw Error("Canvas unavailable");
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, width, canvas.height);
      ctx.fillStyle = "#ffdda5";
      ctx.beginPath();
      ctx.arc(width / 2, width * 0.71, width * 0.25, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#182640";
      for (let i = 0; i < 5; i++) ctx.fillRect(0, width * (0.78 + i * 0.065), width, width * 0.04);
      ctx.fillStyle = "white";
      ctx.textAlign = "center";
      ctx.font = `bold ${width * 0.16}px Georgia`;
      ctx.fillText(label, width / 2, width * 0.29);
      return canvas.toDataURL();
    };
    const local = { id: "a", library: "l1", title: "Nordlicht", cover: "custom", remoteFile: null };
    const online = {
      id: "b",
      library: "l2",
      title: "Die Insel am Ende des Sommers",
      cover: null,
      remoteFile: "file-b",
    };
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action | { op: "metrics" } }) {
          if (cmd === "activity" && r.op === "metrics")
            return {
              inventory: 34,
              completed: 8,
              sessions: [
                {
                  id: "one",
                  book: "a",
                  started: 10000,
                  ended: 70000,
                  active: 60000,
                  words: 191,
                  pages: 0,
                  revision: 1,
                },
              ],
            };
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return [];
            case "home":
              return {
                sessions: 8,
                favorites: [local],
                opened: [
                  { ...local, progress: 0.28 },
                  { ...online, progress: 0.64 },
                ],
                added: [online, local, { ...local, id: "c", title: "Waldwege", cover: "missing" }],
              };
            case "readTarget": {
              const item = r.book === local.id ? local : online;
              if (item.library !== r.library || item.id !== r.book) return null;
              const preferred = item.remoteFile ?? "file-a";
              return {
                ...item,
                favorite: Number(item === local),
                preferred,
                files: [
                  { id: preferred, locations: [{ remote: Number(!!item.remoteFile), missing: 0 }] },
                ],
              };
            }
            case "image":
              return r.id === "custom" ? cover("Nordlicht", "#356368", 160) : null;
            case "networkCover":
              if (r.book !== "b" || r.file !== "file-b") throw Error("wrong preview");
              return cover("Die Insel", "#824661", 200);
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/");
  for (const name of ["Zuletzt geöffnet", "Zuletzt hinzugefügt"]) {
    const shelf = page.locator(".shelves section").filter({ hasText: name });
    const local = shelf.getByRole("link", { name: /Nordlicht/ });
    const online = shelf.getByRole("link", { name: /Die Insel/ });
    await expect(local.locator("img")).toHaveJSProperty("naturalWidth", 160);
    await expect(online.locator("img")).toHaveJSProperty("naturalWidth", 200);
    const positions = await shelf
      .locator(".home-cover")
      .evaluateAll((covers) => covers.slice(0, 2).map((cover) => cover.getBoundingClientRect()));
    if (!positions[0] || !positions[1]) throw Error("Missing shelf covers");
    expect(positions[0].top).toBe(positions[1].top);
    expect(positions[0].right).toBeLessThan(positions[1].left);
    await expect(online).toHaveAttribute("href", "#libraries/l2/b/read");
  }
  await expect(page.locator(".shelves progress").first()).toHaveJSProperty("value", 0.28);
  await expect(page.getByRole("link", { name: "Waldwege" }).locator("svg")).toBeVisible();
  await expect(page.locator(".shelves .favorites img")).toHaveJSProperty("naturalWidth", 160);
  for (const meter of await page.locator(".opened .book-text small").all()) {
    expect(await meter.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  }
  await expect(page.locator(".stats .metrics")).toContainText("Wörter pro Minute");
  await expect(page.locator(".stats .metrics")).toContainText("191");
  await capture(page, "covers");
  const opened = page.locator(".shelves .opened");
  await opened.getByRole("button", { name: /Aktionen für Nordlicht/ }).click();
  await expect(page.getByRole("menuitem", { name: "Aus Favoriten entfernen" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Buch herunterladen" })).toHaveCount(0);
  await page.keyboard.press("Escape");
  const added = page.locator(".shelves .added");
  await added.getByRole("button", { name: /Aktionen für Die Insel/ }).click();
  await expect(page.getByRole("menuitem", { name: "Buch herunterladen" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Zu Favoriten hinzufügen" })).toBeInViewport({
    ratio: 1,
  });
  await capture(page, "cover-menu");
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: /Zuletzt hinzugefügt/ }).click();
  await expect(page).toHaveURL(/#libraries$/);
  await expect(page.getByRole("button", { name: "Schnellzugriff" })).toHaveCount(0);
});

test("navigation, preview boundaries, diagnostics and back", async ({ page }) => {
  await page.goto("/");
  const more = page.getByRole("button", { name: "More" });
  for (const name of [
    "Libraries",
    "Collections",
    "Favorites",
    "Reading history",
    "Statistics",
    "OPDS catalogs",
  ]) {
    if (await more.isVisible()) {
      await more.click();
      await page.getByRole("dialog").getByRole("link", { name, exact: true }).click();
    } else await page.getByRole("link", { name, exact: true }).click();
    await expect(page.getByRole("heading", { name, exact: true })).toBeVisible();
    if (["Libraries", "Collections", "Favorites"].includes(name))
      await expect(
        page.getByText("Local libraries are available in the installed app."),
      ).toBeVisible();
    else if (["Reading history", "Statistics"].includes(name))
      await expect(page.getByText("Reading data is available in the installed app.")).toBeVisible();
    else await expect(page.getByText("Available in the installed app.")).toBeVisible();
  }
  await page.getByRole("link", { name: "Settings", exact: true }).click();
  await page.getByRole("link", { name: "About and licenses" }).click();
  await expect(page.getByText(pkg.version, { exact: false }).first()).toBeVisible();
  await page.getByRole("link", { name: "Diagnostics" }).click();
  await expect(page.getByText("Browser preview.", { exact: false })).toBeVisible();
  await expect(page.locator("dd").first()).toHaveText(pkg.version);
  await page.goBack();
  await expect(page.getByRole("heading", { name: "About and licenses" })).toBeVisible();
});

test("migration and responsive navigation across folded and landscape widths", async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem("strigis.preferences.v1", '{"language":"de","theme":"dark"}'),
  );
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  await expect(page.locator("html")).toHaveCSS("color-scheme", "dark");
  expect(
    await page.evaluate(
      () => JSON.parse(localStorage.getItem("strigis.preferences") ?? "null").version,
    ),
  ).toBe(2);
  for (const [width, height] of [
    [320, 680],
    [820, 390],
    [768, 1024],
    [1180, 800],
  ] as const) {
    await page.setViewportSize({ width, height });
    await expect(page.getByRole("button", { name: "Mehr" })).toHaveCount(width < 672 ? 1 : 0);
    await capture(page, `width-${width}`);
  }
});

test("recovers from corrupt local preferences", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("strigis.preferences", "{"));
  await page.goto("/#settings/appearance");
  const panel = await openInbox(page);
  await expect(panel).toContainText("Settings could not be loaded or saved");
  await panel.getByRole("button", { name: "Dismiss notification" }).click();
  await expect(panel).toContainText("No notifications yet");
  await closeInbox(page);
  await page.getByRole("radio", { name: "Dark" }).check();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("future documents are preserved", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("strigis.preferences", '{"version":99}'));
  await page.goto("/#settings/appearance");
  await page.getByRole("radio", { name: "Dark" }).check();
  await expect(await openInbox(page)).toContainText("These settings come from a newer version");
  expect(await page.evaluate(() => localStorage.getItem("strigis.preferences"))).toBe(
    '{"version":99}',
  );
});
test.describe("German device language", () => {
  test.use({ locale: "de-DE" });
  test("automatic language, startup selection and system reduced motion", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/#settings/general");
    await expect(page.getByRole("combobox", { name: "Sprache" })).toHaveValue("auto");
    await expect(page.locator("body")).toHaveCSS("transition-duration", "0s");
    await page.getByRole("combobox", { name: "Startansicht" }).selectOption("about");
    await page.goto("/");
    await page.reload();
    await expect(page.getByRole("heading", { name: "Über die App" })).toBeVisible();
    await page.getByText("Projektlizenz", { exact: false }).click();
    await expect(
      page.getByText("Permission is hereby granted", { exact: false }).first(),
    ).toBeVisible();
  });
});
test("all settings sections can be reached and deferred controls are labeled", async ({ page }) => {
  await page.goto("/#settings");
  const sections = page.getByRole("navigation", { name: "Settings" });
  await expect(sections.getByRole("link")).toHaveCount(12);
  for (const title of [
    "Library",
    "Reader",
    "Controls and gestures",
    "Text-to-speech",
    "Synchronization",
    "Backup and restore",
    "Cloud",
    "Storage and cache",
    "About and licenses",
  ]) {
    const back = page.getByRole("link", { name: "All settings" });
    if (await back.isVisible()) await back.click();
    await sections.getByRole("link", { name: title, exact: true }).click();
    await expect(page.getByRole("heading", { name: title, exact: true })).toBeVisible();
    if (title === "About and licenses") {
      await page.getByText("CREDITS.md", { exact: true }).click();
      await expect(
        page.locator("pre").filter({ hasText: "CoSciBlog and the Strigis Reader contributors" }),
      ).toBeVisible();
      await page.getByText("Project license · MIT", { exact: true }).click();
      await expect(
        page.locator("pre").filter({ hasText: "SPDX-License-Identifier: MIT" }).first(),
      ).toBeVisible();
    }
    if (title === "Synchronization")
      await expect(page.getByText("Cloud accounts require the installed app.")).toBeVisible();
    if (title === "Backup and restore") {
      await expect(page.getByText("Available in the installed app.")).toBeVisible();
    }
  }
});
