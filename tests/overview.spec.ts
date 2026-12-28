import { expect, test } from "@playwright/test";
import type { Action, Library } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

test("rescan all libraries together and cancel from the overview", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    let finish: (() => void) | undefined;
    const remote = {
      id: "remote",
      name: "Reisen",
      network: [{ id: "n", name: "Urlaub" }],
      bookCount: 0,
    };
    const libraries = [
      { id: "local", name: "Romane", refreshOnStart: 0, hasSources: 1, bookCount: 1 },
      remote,
    ];
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud" && r.op === "list") return [];
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return structuredClone(libraries);
            case "status":
              return { busy: !!finish, visited: 2 };
            case "refreshLibraries":
              if (!r.rescan || r.libraries.join() !== "local,remote") throw Error("wrong batch");
              if (!document.body.dataset.batch) {
                document.body.dataset.batch = "started";
                await new Promise<void>((resolve) => {
                  finish = resolve;
                });
                return { busy: false, cancelled: true, visited: 2 };
              }
              remote.bookCount = 3;
              return { busy: false, visited: 4, added: 3, reloaded: 1 };
            case "cancel":
              finish?.();
              finish = undefined;
              return;
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/#libraries");
  const menu = page.getByRole("button", { name: "Aktionen für Alle Bibliotheken" });
  const rescan = page.getByRole("menuitem", { name: "Alle Bibliotheken erneut scannen" });
  await menu.press("ArrowDown");
  await expect(rescan).toBeFocused();
  await expect(rescan).toBeInViewport({ ratio: 1 });
  await rescan.click();
  await expect(page.locator("body")).toHaveAttribute("data-batch", "started");
  await menu.click();
  await expect(rescan).toBeVisible();
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Aktionen für Reisen" }).click();
  await expect(page.getByRole("menuitem", { name: "Bibliothek bearbeiten" })).toBeEnabled();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("button", { name: "Neue Bibliothek" })).toBeEnabled();
  const panel = await openInbox(page);
  await panel.getByRole("button", { name: "Abbrechen" }).click();
  await expect(page.getByText("Suche abgebrochen")).toBeVisible();
  await closeInbox(page);
  await menu.click();
  await rescan.click();
  await openInbox(page);
  await expect(page.getByText("1 Cover neu geladen")).toBeVisible();
  await closeInbox(page);
  await expect(page.locator(".library-overview li").last()).toContainText("3 Bücher");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("a scan recovered after reload keeps menus available and owns the scanner until done", async ({
  page,
}) => {
  await page.addInitScript(() => {
    let active = true;
    window.addEventListener("finish-native", () => {
      active = false;
    });
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud" && r.op === "list") return [];
          if (cmd !== "library") return null;
          if (r.op === "list") return [{ id: "local", name: "Books", bookCount: 0 }];
          if (r.op === "status") return { busy: active, visited: 34 };
          if (r.op === "scan") {
            document.body.dataset.rescan = active ? "overlap" : r.mode;
            return { busy: false, visited: 1 };
          }
          return null;
        },
      },
    });
  });
  await page.goto("/#libraries");
  await expect(await openInbox(page)).toContainText("Checked 34");
  await closeInbox(page);
  const menu = page.getByRole("button", { name: "Actions for Books", exact: true });
  await menu.click();
  await page.getByRole("menuitem", { name: "Rescan", exact: true }).click();
  await expect(await openInbox(page)).toContainText("1 library waiting to scan");
  await closeInbox(page);
  await menu.click();
  await page.evaluate(() => window.dispatchEvent(new Event("finish-native")));
  await expect(page.locator("body")).toHaveAttribute("data-rescan", "rescan");
  await expect(page.getByRole("menuitem", { name: "Edit library" })).toBeVisible();
});

test("manage libraries in the German overview and browse a shelf without import controls", async ({
  page,
}, info) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    const libraries: Library[] = [
      {
        id: "one",
        name: "Romane",
        bookCount: 83,
        copy: 0,
        recursive: 1,
        network: [{ id: "n", name: "Bücher", provider: "nextcloud" }],
      },
      { id: "two", name: "Sachbücher", bookCount: 21, copy: 0, recursive: 1 },
    ];
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud" && r.op === "list") return [];
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return structuredClone(libraries);
            case "status":
              return { busy: false };
            case "books":
              document.body.dataset.books = r.library;
              return {
                items: [],
                roots: [{ id: "local", name: "Archiv", network: 0, paths: ["Geschichte/"] }],
              };
            case "scan":
              document.body.dataset.scan = `${r.library}/${r.mode}`;
              return { busy: false, visited: 1, added: 1, reloaded: r.mode === "rescan" ? 7 : 0 };
            case "pickFolder":
              return { ticket: "local", label: "Bücher" };
            case "discardFolder":
              document.body.dataset.discard = r.ticket;
              return;
            case "createWithSource":
              if (r.source.kind !== "folder" || r.source.ticket !== "local") throw Error("folder");
              document.body.dataset.source = r.source.ticket;
              libraries.push({ id: "three", name: r.name, bookCount: 0, copy: 0, recursive: 1 });
              return "three";
            case "create":
              libraries.push({ id: "three", name: r.name, bookCount: 0, copy: 0, recursive: 1 });
              return "three";
            case "configure": {
              if (libraries.some((l) => l.name === r.name && l.id !== r.library)) throw "name";
              const row = libraries.find((l) => l.id === r.library);
              if (row)
                Object.assign(row, {
                  name: r.name,
                  refreshOnStart: Number(r.refreshOnStart),
                  folderView: Number(r.folderView),
                  recursive: Number(r.recursive),
                  copy: Number(r.copy),
                  evictFinished: Number(r.evictFinished),
                });
              return;
            }
            case "remove":
              libraries.splice(
                libraries.findIndex((l) => l.id === r.library),
                1,
              );
              return;
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/#libraries");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  const link = (name: string) => page.getByRole("link", { name, exact: true });
  const dialog = page.getByRole("dialog");
  const rows = page.locator(".library-overview > li");
  const shortcuts = page.locator("#library-links");
  const row = rows.filter({ hasText: "Sachbücher" });
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText("83 Bücher");
  if (info.project.name === "phone") await button("Mehr").click();
  await expect(shortcuts.locator("a")).toHaveCount(2);
  await expect(shortcuts.locator("a").first()).toHaveAccessibleName("Romane 83 Bücher");
  if (info.project.name === "phone") await page.keyboard.press("Escape");
  await expect(page.locator("body")).not.toHaveAttribute("data-books", /.+/);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/overview-${info.project.name}.png`,
    });
  const kebab = row.getByRole("button", { name: "Aktionen für Sachbücher" });
  const action = (name: string) => page.getByRole("menuitem", { name });
  await expect(row.getByRole("button")).toHaveCount(1);
  await expect(page.getByText("Bibliothekseinstellungen")).toHaveCount(0);
  await kebab.click();
  await expect(action("Bibliothek bearbeiten")).toBeFocused();
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/menu-${info.project.name}.png`,
    });
  await page.keyboard.press("End");
  await expect(action("Bibliothek löschen")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(kebab).toBeFocused();
  await kebab.click();
  await page.getByRole("heading", { name: "Bibliotheken" }).click();
  await expect(page.getByRole("menu")).toHaveCount(0);
  await kebab.click();
  await action("Dateien hinzufügen").click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/files");
  await kebab.click();
  await action("Ordner hinzufügen").click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/folder");
  await kebab.click();
  await action("Bibliothek bearbeiten").click();
  await expect(dialog.getByText("Bibliothekseinstellungen")).toBeVisible();
  const recursive = dialog.getByRole("checkbox", { name: "Unterordner einbeziehen" });
  const hierarchy = dialog.getByRole("checkbox", {
    name: "Standardmäßig in der Ordneransicht öffnen",
  });
  await expect(hierarchy).not.toBeChecked();
  await hierarchy.check();
  const input = dialog.getByRole("textbox");
  await expect(input).toHaveValue("Sachbücher");
  await recursive.uncheck();
  await input.fill("Nicht speichern");
  await dialog.getByRole("button", { name: "Abbrechen" }).click();
  await kebab.click();
  await action("Bibliothek bearbeiten").click();
  await expect(recursive).toBeChecked();
  await expect(hierarchy).not.toBeChecked();
  await hierarchy.check();
  await expect(input).toHaveValue("Sachbücher");
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/edit-${info.project.name}.png`,
    });
  await recursive.uncheck();
  const automatic = dialog.getByRole("checkbox", { name: "Beim Start automatisch aktualisieren" });
  await expect(automatic).toBeChecked();
  await automatic.uncheck();
  await input.fill("Romane");
  await button("Änderungen speichern").click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await input.fill("Fachbücher");
  await button("Änderungen speichern").click();
  await expect(shortcuts.locator('[href="#libraries/two"]')).toContainText("Fachbücher");
  await button("Aktionen für Fachbücher").click();
  await action("Bibliothek bearbeiten").click();
  await expect(recursive).not.toBeChecked();
  await expect(automatic).not.toBeChecked();
  await expect(hierarchy).toBeChecked();
  await dialog.getByRole("button", { name: "Abbrechen" }).click();
  await button("Aktionen für Fachbücher").click();
  const rescan = action("Neu scannen");
  await expect(rescan).toHaveAccessibleDescription("Neue Dateien suchen und Cover neu laden");
  await rescan.click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/rescan");
  await expect(await openInbox(page)).toContainText("7 Cover neu geladen");
  await closeInbox(page);
  await expect(link("Fachbücher")).toHaveAttribute("href", "#libraries/two");
  await link("Fachbücher").click();
  await expect(page.getByRole("searchbox")).toBeVisible();
  await expect(page.locator("body")).toHaveAttribute("data-books", "two");
  const toggle = page.locator(".folder-toggle");
  const folder = page.locator('.folder-open[title="Geschichte"]');
  await expect(toggle).toHaveAttribute("aria-pressed", "true");
  await expect(folder).toBeVisible();
  await toggle.click();
  await expect(folder).toHaveCount(0);
  await link("Bibliotheken").click();
  await link("Romane").click();
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await link("Bibliotheken").click();
  await link("Fachbücher").click();
  await expect(folder).toBeVisible();
  await link("Bibliotheken").click();
  await button("Aktionen für Fachbücher").click();
  await action("Bibliothek bearbeiten").click();
  await hierarchy.uncheck();
  await button("Änderungen speichern").click();
  await link("Fachbücher").click();
  await expect(toggle).toHaveAttribute("aria-pressed", "false");
  await expect(button("Neu scannen")).toHaveCount(0);
  await expect(
    page.getByRole("button", { name: /Dateien hinzufügen|Ordner hinzufügen|Netzwerkordner/ }),
  ).toHaveCount(0);
  await link("Bibliotheken").click();
  await button("Neue Bibliothek").click();
  await expect(button("Netzwerkordner hinzufügen")).toBeVisible();
  await expect(dialog.getByRole("checkbox")).toHaveCount(0);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/create-${info.project.name}.png`,
    });
  await button("Ordner auswählen").click();
  await expect(dialog).toContainText("Bücher");
  await page.keyboard.press("Escape");
  await expect(page.locator("body")).toHaveAttribute("data-discard", "local");
  await expect(rows).toHaveCount(2);
  await button("Neue Bibliothek").click();
  await input.fill("Test");
  await button("Ordner auswählen").click();
  await button("Bibliothek erstellen").click();
  await expect(page.locator("body")).toHaveAttribute("data-source", "local");
  await expect(page.locator("body")).toHaveAttribute("data-scan", "three/refresh");
  await expect(rows).toHaveCount(3);
  await expect(shortcuts.locator('[href="#libraries/three"]')).toContainText("Test");
  const remove = action("Bibliothek löschen");
  await button("Aktionen für Test").click();
  await remove.click();
  await expect(dialog).toContainText("Test");
  await dialog.getByRole("button", { name: "Abbrechen" }).click();
  await expect(rows).toHaveCount(3);
  await button("Aktionen für Test").click();
  await remove.click();
  await dialog.getByRole("button", { name: "Bibliothek löschen" }).click();
  await expect(rows).toHaveCount(2);
  await expect(shortcuts.locator('[href="#libraries/three"]')).toHaveCount(0);
  await button("Aktionen für Fachbücher").click();
  await rescan.click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/rescan");
  await expect(link("Fachbücher")).toBeVisible();
  await page.evaluate(() => {
    location.hash = "libraries/three";
  });
  await expect(page.getByText("Diese Bibliothek ist nicht mehr verfügbar.")).toBeVisible();
});
