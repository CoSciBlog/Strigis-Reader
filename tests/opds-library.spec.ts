import { expect, test } from "@playwright/test";
import type { Action, Library } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

test("link OPDS sources, browse on demand, download into the correct library and unlink", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const feeds = [{ id: "saved", name: "Shore", server: "https://shore.invalid" }];
    const libraries: Library[] = [
      { id: "base", name: "Other", bookCount: 0, recursive: 1, copy: 0 },
    ];
    function library(r: Action) {
      switch (r.op) {
        case "list":
          return structuredClone(libraries);
        case "status":
          return { busy: false };
        case "books":
          return { items: [], collections: [] };
        case "scan":
          document.body.dataset.scan = r.library;
          return { busy: false };
        case "createWithSource": {
          const source = r.source;
          if (source.kind !== "opds") throw Error("unexpected import");
          libraries.push({
            id: "lib",
            name: r.name,
            bookCount: 0,
            recursive: 1,
            copy: 0,
            catalogs: feeds.filter((f) => source.catalogs.includes(f.id)),
          });
          return "lib";
        }
        case "setCatalogs": {
          const row = libraries.find((l) => l.id === r.library);
          if (row) row.catalogs = feeds.filter((f) => r.catalogs.includes(f.id));
          return;
        }
        default:
          return null;
      }
    }
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          {
            request: r,
          }: {
            request:
              | Action
              | { op: string; catalog: string; library: string; name: string; server: string };
          },
        ) {
          if (cmd === "library") return library(r as Action);
          if (cmd !== "opds") return null;
          if (r.op === "list") return structuredClone(feeds);
          if (r.op === "save" && "server" in r) {
            feeds.push({ id: "new", name: r.name, server: r.server });
            return "new";
          }
          if (r.op === "browse") {
            document.body.dataset.browse = r.catalog;
            return {
              title: "Discover",
              items: [{ title: "Island", formats: [{ token: "pdf", format: "PDF" }] }],
            };
          }
          if (r.op === "download") {
            document.body.dataset.destination = r.library;
            return "book";
          }
          return null;
        },
      },
    });
  });
  await page.goto("/#libraries");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  const rows = page.locator(".library-overview > li");
  const body = page.locator("body");
  await button("New library").click();
  await button("Choose OPDS catalog").click();
  await button("Add catalog").click();
  await page.getByLabel("Catalog name").fill("Harbor");
  await page.getByLabel("Server URL").fill("https://harbor.invalid");
  await button("Save catalog").click();
  const harbor = page.getByRole("checkbox", { name: /Harbor/ });
  const shore = page.getByRole("checkbox", { name: /Shore/ });
  await expect(harbor).toBeChecked();
  await button("Use selection").click();
  await button("Create library").click();
  const row = rows.filter({ hasText: "Harbor" });
  await expect(row).toContainText("1 OPDS catalog");
  const manage = async () => {
    await row.getByRole("button").click();
    await page.getByRole("menuitem", { name: /OPDS catalogs/ }).click();
  };
  await manage();
  await shore.check();
  await button("Use selection").click();
  await expect(row).toContainText("2 OPDS catalogs");
  await row.getByRole("link").click();
  const link = page.getByRole("link", { name: "Shore", exact: true });
  await expect(link).toBeVisible();
  await expect(body).not.toHaveAttribute("data-scan", /.+/);
  await expect(body).not.toHaveAttribute("data-browse", /.+/);
  await link.click();
  await page.getByRole("button", { name: /Island/ }).click();
  await expect(body).toHaveAttribute("data-browse", "saved");
  await expect(page.getByRole("combobox")).toHaveCount(1);
  await button("Download book").click();
  await expect(body).toHaveAttribute("data-destination", "lib");
  await expect(page.getByRole("link", { name: "View in library" })).toHaveAttribute(
    "href",
    "#libraries/lib/book",
  );
  await page
    .getByRole("link", { name: "Harbor", exact: true })
    .filter({ has: page.locator("svg") })
    .first()
    .click();
  await expect(link).toBeVisible();
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  await manage();
  await shore.uncheck();
  await harbor.uncheck();
  await button("Use selection").click();
  await expect(row).not.toContainText("OPDS");
  await page.evaluate(() => {
    delete document.body.dataset.browse;
    location.hash = "#libraries/lib/opds/saved";
  });
  await expect(await openInbox(page)).toContainText("no longer available");
  await closeInbox(page);
  await expect(body).not.toHaveAttribute("data-browse", /.+/);
});

test("cancel OPDS selection without losing a German library draft", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request }: { request?: { op: string } }) {
          if (cmd === "library" && request?.op === "list") return [];
          if (cmd === "opds" && request?.op === "list")
            return [
              {
                id: "books",
                name: "Bücher".repeat(16),
                server: `https://example.invalid/${"k".repeat(180)}`,
              },
            ];
          return null;
        },
      },
    });
  });
  await page.goto("/#libraries");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  await button("Neue Bibliothek").click();
  const name = page.getByRole("textbox", { name: "Name", exact: true });
  await name.fill("Lesestoff");
  await button("OPDS-Katalog auswählen").click();
  const dialog = page.getByRole("dialog", { name: "OPDS-Kataloge" });
  await dialog.getByRole("checkbox").check();
  expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  await dialog.getByRole("button", { name: "Abbrechen" }).click();
  await expect(name).toHaveValue("Lesestoff");
  await button("OPDS-Katalog auswählen").click();
  await expect(dialog.getByRole("checkbox")).not.toBeChecked();
  await expect(button("Auswahl übernehmen")).toBeDisabled();
  await dialog.getByRole("checkbox").check();
  await button("Auswahl übernehmen").click();
  await expect(name).toHaveValue("Lesestoff");
});
