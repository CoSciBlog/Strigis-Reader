import { expect, test } from "@playwright/test";
import type { Action, Library } from "../src/catalog";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    const libraries: Library[] = [
      { id: "original", name: "10ToDo", bookCount: 2, copy: 0, recursive: 1 },
    ];
    const folders = ["00WIP", "10ToDo", "20MaF", "100Fachbücher"];
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return structuredClone(libraries);
            case "status":
              return { busy: false };
            case "pickFolder":
              return { ticket: "picked", label: "100eBooks" };
            case "connections":
              return [{ id: "cloud", name: "Archiv", provider: "nextcloud" }];
            case "browseNetwork":
              return { folders: r.config.path ? folders : ["100eBooks"], books: 1 };
            case "previewLibraries":
              if (
                r.source.kind === "folder"
                  ? r.source.ticket !== "picked"
                  : !("connection" in r.source.config) ||
                    r.source.config.connection !== "cloud" ||
                    r.source.config.path !== "100eBooks"
              )
                throw "cancelled";
              return {
                ticket: r.source.kind,
                parent: "100eBooks",
                folders: location.search.includes("empty") ? [] : folders.slice(),
              };
            case "discardPreview":
              document.body.dataset.discarded = r.ticket;
              return;
            case "createLibraries":
              document.body.dataset.submitted = [r.ticket, r.prefix, ...r.folders].join("/");
              return r.folders.map((folder) => {
                const id = `book-${libraries.length}`;
                libraries.push({
                  id,
                  name: r.prefix ? `100eBooks - ${folder}` : folder,
                  bookCount: 0,
                  copy: 0,
                  recursive: 1,
                });
                return id;
              });
            case "refreshLibraries":
              document.body.dataset.refreshed = r.libraries.join("/");
              return { busy: false, visited: 0, added: 0 };
            default:
              return null;
          }
        },
      },
    });
  });
});

test("preview local children, resolve name conflicts with a prefix and index only selected folders", async ({
  page,
}, info) => {
  await page.goto("/#libraries");
  await page.getByRole("button", { name: "Neue Bibliothek" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: "Ordner auswählen" }).click();
  await dialog.getByLabel("Je Unterordner").check();
  await expect(dialog.getByRole("textbox")).toHaveCount(0);
  await expect(dialog.getByLabel(/10ToDo/)).toBeDisabled();
  await expect(dialog.getByRole("button", { name: "3 Bibliotheken erstellen" })).toBeEnabled();
  await dialog.getByLabel(/voranstellen/).check();
  await expect(dialog.getByLabel("100eBooks - 10ToDo")).toBeChecked();
  const all = dialog.getByLabel(/Alle auswählen/);
  await all.uncheck();
  await expect(dialog.locator('button[type="submit"]')).toBeDisabled();
  await all.check();
  await dialog.getByLabel("100eBooks - 20MaF").uncheck();
  expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/subfolders-${info.project.name}.png`,
    });
  await dialog.getByRole("button", { name: "3 Bibliotheken erstellen" }).click();
  await expect(page.locator("body")).toHaveAttribute(
    "data-submitted",
    "folder/true/00WIP/10ToDo/100Fachbücher",
  );
  await expect(page.locator("body")).toHaveAttribute("data-refreshed", "book-1/book-2/book-3");
  await expect(page.locator(".library-overview > li")).toHaveCount(4);
});

test("split a saved network folder without a prefix", async ({ page }) => {
  await page.goto("/#libraries");
  await page.getByRole("button", { name: "Neue Bibliothek" }).click();
  await page.getByRole("button", { name: "Netzwerkordner hinzufügen" }).click();
  const network = page.getByRole("dialog", { name: "Netzwerkordner" });
  await network.getByRole("combobox").first().selectOption("cloud");
  await network.getByRole("button", { name: "Ordner durchsuchen" }).click();
  await network.getByRole("button", { name: "100eBooks" }).click();
  await network.getByLabel("Je Unterordner").check();
  await network.getByRole("button", { name: "Auswahl übernehmen" }).click();
  const preview = page.getByRole("dialog", { name: "Bibliotheken aus Unterordnern" });
  await expect(preview.getByLabel("00WIP")).toBeChecked();
  await expect(preview.getByLabel(/voranstellen/)).not.toBeChecked();
  await preview.getByRole("button", { name: "3 Bibliotheken erstellen" }).click();
  await expect(page.locator("body")).toHaveAttribute(
    "data-submitted",
    "network/false/00WIP/20MaF/100Fachbücher",
  );
  await expect(page.locator("body")).toHaveAttribute("data-refreshed", "book-1/book-2/book-3");
});

test("an empty parent can return to single-library mode", async ({ page }) => {
  await page.goto("/?empty#libraries");
  await page.getByRole("button", { name: "Neue Bibliothek" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox").fill("Archiv");
  await dialog.getByRole("button", { name: "Ordner auswählen" }).click();
  await dialog.getByLabel("Je Unterordner").check();
  await expect(dialog.getByText("Keine direkten Unterordner gefunden.")).toBeVisible();
  await expect(dialog.locator('button[type="submit"]')).toBeDisabled();
  await dialog.getByLabel("Je Unterordner").uncheck();
  await expect(dialog.getByRole("textbox")).toHaveValue("Archiv");
  await expect(page.locator("body")).toHaveAttribute("data-discarded", "folder");
});
