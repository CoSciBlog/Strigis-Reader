import { expect, test } from "@playwright/test";
import type { Action, Library } from "../src/catalog";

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
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return libraries;
            case "status":
              return { busy: false };
            case "books":
              document.body.dataset.books = r.library;
              return { items: [], collections: [] };
            case "scan":
              document.body.dataset.scan = `${r.library}/${r.mode}`;
              return { busy: false, visited: 1, added: 1 };
            case "create":
              libraries.push({ id: "three", name: r.name, bookCount: 0, copy: 0, recursive: 1 });
              return "three";
            case "configure": {
              const row = libraries.find((l) => l.id === r.library);
              if (row) row.recursive = Number(r.recursive);
              return;
            }
            case "rename": {
              if (libraries.some((l) => l.name === r.name)) throw "name";
              const row = libraries.find((l) => l.id === r.library);
              if (row) row.name = r.name;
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
  const row = rows.filter({ hasText: "Sachbücher" });
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText("83 Bücher");
  await expect(page.locator("body")).not.toHaveAttribute("data-books", /.+/);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/overview-${info.project.name}.png`,
    });
  await row.getByRole("button", { name: "Dateien hinzufügen" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/files");
  await row.getByRole("button", { name: "Ordner hinzufügen" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-scan", "two/folder");
  await row.getByText("Bibliothekseinstellungen").click();
  const recursive = row.getByRole("checkbox", { name: "Unterordner einbeziehen" });
  await recursive.uncheck();
  await expect(recursive).toBeEnabled();
  await expect(recursive).not.toBeChecked();
  await row.getByRole("button", { name: "Bibliothek umbenennen" }).click();
  const input = dialog.getByRole("textbox");
  await expect(input).toHaveValue("Sachbücher");
  await input.fill("Romane");
  await dialog.getByRole("button", { name: "Bibliothek umbenennen" }).click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await input.fill("Fachbücher");
  await dialog.getByRole("button", { name: "Bibliothek umbenennen" }).click();
  await expect(link("Fachbücher")).toHaveAttribute("href", "#libraries/two");
  await link("Fachbücher").click();
  await expect(page.getByRole("searchbox")).toBeVisible();
  await expect(page.locator("body")).toHaveAttribute("data-books", "two");
  await expect(
    page.getByRole("button", { name: /Dateien hinzufügen|Ordner hinzufügen|Netzwerkordner/ }),
  ).toHaveCount(0);
  await link("Bibliotheken").click();
  await button("Neue Bibliothek").click();
  await input.fill("Test");
  await dialog.getByRole("button", { name: "Neue Bibliothek" }).click();
  await expect(rows).toHaveCount(3);
  const remove = rows.last().getByRole("button", { name: "Bibliothek entfernen" });
  await remove.click();
  await expect(dialog).toContainText("Test");
  await dialog.getByRole("button", { name: "Abbrechen" }).click();
  await expect(rows).toHaveCount(3);
  await remove.click();
  await dialog.getByRole("button", { name: "Bibliothek entfernen" }).click();
  await expect(rows).toHaveCount(2);
  await expect(link("Fachbücher")).toBeVisible();
  await page.evaluate(() => {
    location.hash = "libraries/three";
  });
  await expect(page.getByText("Diese Bibliothek ist nicht mehr verfügbar.")).toBeVisible();
});
