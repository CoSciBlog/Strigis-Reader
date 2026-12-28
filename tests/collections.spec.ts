import { expect, test } from "@playwright/test";
import type { Action, Book, Library } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    const libraries: Library[] = [
      { id: "l1", name: "Sachbücher", bookCount: 0, recursive: 1, copy: 0, collections: [] },
      { id: "l2", name: "Romane", bookCount: 4, recursive: 1, copy: 0, collections: [] },
    ];
    const items: Book[] = ["Seewind", "Waldwege", "Sommernacht", "Eiszeit"].map((title, i) => ({
      id: String(i),
      title,
      author: i === 1 ? "Lea Witt" : "Robin Hart",
      added: 100,
      cover: null,
      language: "de",
      series: "",
      number: "",
      favorite: 0,
      tags: [],
      preferred: "txt",
      collections: [],
      files: [
        {
          id: "txt",
          format: "TXT",
          size: 9,
          locations: [
            {
              name: `${title}.txt`,
              folder: "Archiv/Bücher/",
              managed: 0,
              missing: 0,
              source: "archive",
              relative: ["Reihe/", "Reihe/Band 2/", "Reihe/Band 3/", "Reihe 2/"][i],
            },
          ],
        },
      ],
    }));
    const rows = libraries[1]?.collections ?? [];
    const members = (id: string) => items.filter((b) => b.collections.includes(id));
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud" && r.op === "list") return [];
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              if (location.search.includes("empty")) return [];
              if (location.search.includes("existing") && !rows.length)
                rows.push({ id: "old", name: "Leseliste", bookCount: 0 });
              if (location.search.includes("duplicates") && libraries[0])
                libraries[0].collections = [{ id: "other", name: "Leseliste", bookCount: 0 }];
              for (const row of rows) row.bookCount = members(row.id).length;
              return structuredClone(libraries);
            case "status":
              return { busy: false };
            case "books":
              document.body.dataset.shelf = r.library;
              return {
                items: r.library === "l2" ? structuredClone(items) : [],
                roots: [{ id: "archive", name: "Archiv", network: 0, paths: ["Leer/"] }],
              };
            case "details":
              return { ...items[Number(r.book)], tags: "" };
            case "collection":
              if (r.library !== "l2") throw "membership";
              if (rows.some((c) => c.name === r.name)) throw "name";
              rows.push({ id: "new", name: r.name, bookCount: 0 });
              return "new";
            case "renameCollection": {
              const row = rows.find((c) => c.id === r.id);
              if (row) row.name = r.name;
              return;
            }
            case "deleteCollection":
              rows.splice(
                rows.findIndex((c) => c.id === r.id),
                1,
              );
              return;
            case "collectionBooks":
              if (r.library !== "l2") throw "membership";
              return structuredClone(members(r.id));
            case "assign":
              document.body.dataset.assigned = r.books.join(",");
              for (const b of items.filter((b) => r.books.includes(b.id))) {
                b.collections = b.collections.filter((id) => id !== r.collection);
                if (r.enabled) b.collections.push(r.collection);
              }
              return;
            case "candidates":
              return items
                .filter((b) => !b.collections.includes(r.id))
                .map(({ id, title, author }) => ({ id, title, author }));
            default:
              return null;
          }
        },
      },
    });
  });
});

test("collections start empty, manage names, navigate from the drawer and pick only nonmembers", async ({
  page,
}, info) => {
  const main = page.getByRole("main");
  const modal = page.getByRole("dialog");
  const button = (name: string) => main.getByRole("button", { name, exact: true });
  const capture = async (name: string) => {
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(
      true,
    );
    if (process.env.STRIGIS_SCREENSHOTS)
      await page.screenshot({
        path: `${process.env.STRIGIS_SCREENSHOTS}/collections-${info.project.name}-${name}.png`,
        animations: "disabled",
      });
  };
  await page.goto("/#collections");
  await expect(main.getByRole("heading", { name: "Noch keine Sammlungen" })).toBeVisible();
  await expect(page.locator("body")).not.toHaveAttribute("data-shelf", /.+/);
  await expect(main.locator("article")).toHaveCount(0);
  await button("Neue Sammlung").click();
  await expect(modal.getByRole("textbox")).toBeFocused();
  await expect(modal.getByRole("button", { name: "Sammlung erstellen" })).toBeDisabled();
  await modal.getByRole("combobox").selectOption("l2");
  await modal.getByRole("textbox").fill("Reise");
  await modal.getByRole("button", { name: "Sammlung erstellen" }).click();
  const trigger = button("Aktionen für Reise");
  await trigger.press("ArrowDown");
  const edit = page.getByRole("menuitem", { name: "Sammlung bearbeiten" });
  await expect(edit).toBeFocused();
  await page.keyboard.press("End");
  await expect(page.getByRole("menuitem", { name: "Sammlung löschen" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(trigger).toBeFocused();
  await trigger.click();
  await edit.click();
  await modal.getByRole("textbox").fill("Urlaubslektüre");
  await modal.getByRole("button", { name: "Änderungen speichern" }).click();
  await expect(main.getByRole("link", { name: /Urlaubslektüre/ })).toContainText("Romane");
  await capture("overview");
  if (info.project.name === "phone")
    await page.getByRole("button", { name: "Mehr", exact: true }).click();
  const toggle = page.getByRole("button", { name: /Sammlungen ein-/ });
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await toggle.click();
  const link = page.locator("#collection-links a").filter({ hasText: "Urlaubslektüre" });
  await expect(link).toBeHidden();
  await toggle.click();
  await link.click();
  await expect(main.getByText(/Diese Sammlung ist leer/)).toBeVisible();
  await button("Filter").click();
  await expect(main.getByRole("combobox", { name: "Alle Ordner" })).toHaveCount(0);
  await expect(main.locator(".folder-toggle, .folder-path, .folder-list")).toHaveCount(0);
  await expect(button("Neue Sammlung")).toHaveCount(0);
  await button("Filter").click();
  await button("Bücher hinzufügen").click();
  await expect(modal.getByRole("checkbox")).toHaveCount(4);
  await modal.getByRole("checkbox", { name: /Sommernacht/ }).check();
  await capture("picker");
  const count = modal.getByText("1 ausgewählt", { exact: true });
  expect(
    await count.evaluate(
      (el) => el.clientHeight <= parseFloat(getComputedStyle(el).lineHeight) + 1,
    ),
  ).toBe(true);
  await modal.getByRole("searchbox").fill("witt");
  await expect(modal.getByRole("checkbox")).toHaveCount(1);
  await modal.getByRole("checkbox").check();
  await modal.getByRole("button", { name: "Bücher hinzufügen" }).click();
  await expect(main.locator("article")).toHaveCount(2);
  await expect(button("Seite auswählen")).toHaveCount(0);
  await expect(button("Seewind")).toHaveCount(0);
  await capture("members");
  await button("Bücher hinzufügen").click();
  await expect(modal.getByRole("checkbox")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await main.getByRole("checkbox", { name: "Waldwege auswählen" }).check();
  await button("Aus Sammlung entfernen").click();
  await expect(main.locator("article")).toHaveCount(1);
  const back = main.getByRole("link", { name: "Alle Sammlungen", exact: true });
  expect(await back.evaluate((el) => el.clientWidth === el.clientHeight)).toBe(true);
  await expect(back.locator("svg")).toBeVisible();
  await expect(back).toHaveAttribute("title", "Alle Sammlungen");
  await back.click();
  await expect(main.locator(".library-overview")).toContainText("1 Buch");
  await button("Aktionen für Urlaubslektüre").click();
  await page.getByRole("menuitem", { name: "Sammlung löschen" }).click();
  await expect(modal).toContainText("Urlaubslektüre");
  await modal.getByRole("button", { name: "Sammlung löschen" }).click();
  await expect(main.locator(".library-overview")).toHaveCount(0);
  await page.evaluate(() => {
    location.hash = "collections/new";
  });
  await expect(main.getByText("Diese Sammlung ist nicht mehr verfügbar.")).toBeVisible();
  await expect(page.locator("body")).not.toHaveAttribute("data-shelf", /.+/);
});

test("direct navigation and overview actions address the right collection across libraries", async ({
  page,
}, info) => {
  await page.goto("/?existing&duplicates#libraries");
  const nav = page.locator(info.project.name === "phone" ? ".bottom" : "#sidebar-links");
  const main = page.getByRole("main");
  const link = nav.getByRole("link", { name: "Sammlungen", exact: true });
  await expect(main.locator(".library-overview .library-link")).toHaveCount(2);
  await link.click();
  await expect(link).toHaveAttribute("aria-current", "page");
  await expect(main.locator(".library-overview .library-link")).toHaveCount(2);
  await expect(main.getByRole("link", { name: "Leseliste · Sachbücher" })).toHaveAttribute(
    "href",
    "#collections/other",
  );
  await main.getByRole("button", { name: "Aktionen für Leseliste · Romane" }).click();
  const add = page.getByRole("menuitem", { name: "Bücher hinzufügen" });
  await expect(add).toBeInViewport({ ratio: 1 });
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/collection-menu-${info.project.name}.png`,
      animations: "disabled",
    });
  await add.click();
  const modal = page.getByRole("dialog");
  await modal.getByRole("checkbox", { name: /Seewind/ }).check();
  await modal.getByRole("button", { name: "Bücher hinzufügen" }).click();
  const shelf = main.getByRole("link", { name: "Leseliste · Romane" });
  await expect(shelf).toContainText("1 Buch");
  await expect(page.locator("body")).not.toHaveAttribute("data-shelf", /.+/);
  await shelf.click();
  await expect(main.locator(".shelf-heading")).toContainText("Leseliste · Romane");
  expect(
    await main.locator(".shelf-heading").evaluate((el) => {
      const [back, , add] = Array.from(el.children);
      return back?.getBoundingClientRect().top === add?.getBoundingClientRect().top;
    }),
  ).toBe(true);
  await expect(main.locator("article")).toHaveCount(1);
  await main.getByRole("button", { name: "Aktionen für Seewind" }).click();
  await page.getByRole("menuitem", { name: "Buchinformationen" }).click();
  await modal.getByRole("button", { name: "Zur Sammlung hinzufügen" }).click();
  await expect(
    page
      .getByRole("dialog", { name: "Zur Sammlung hinzufügen" })
      .getByRole("button", { name: /Leseliste/ }),
  ).toBeDisabled();
});

test("the empty collection overview leads to library creation when there is no library", async ({
  page,
}) => {
  await page.goto("/?empty#collections");
  const main = page.getByRole("main");
  await expect(main.getByRole("heading", { name: "Noch keine Sammlungen" })).toBeVisible();
  await expect(main.getByRole("button", { name: "Neue Sammlung" })).toHaveCount(0);
  await main.getByRole("link", { name: "Alle Bibliotheken" }).click();
  await expect(main.getByRole("button", { name: "Neue Bibliothek" })).toBeVisible();
  await expect(main.locator(".welcome")).toBeVisible();
});

test("selected collection members can be added to a second collection in the same library", async ({
  page,
}) => {
  await page.goto("/?existing#collections");
  const main = page.getByRole("main");
  const modal = page.getByRole("dialog");
  await main.getByRole("button", { name: "Neue Sammlung" }).click();
  await modal.getByRole("textbox").fill("Reise");
  await modal.getByRole("combobox").selectOption("l2");
  await modal.getByRole("button", { name: "Sammlung erstellen" }).click();
  await main.getByRole("link", { name: "Reise", exact: true }).click();
  await main.getByRole("button", { name: "Bücher hinzufügen" }).click();
  await modal.getByRole("checkbox", { name: /Seewind/ }).check();
  await modal.getByRole("button", { name: "Bücher hinzufügen" }).click();
  await main.getByRole("checkbox", { name: "Seewind auswählen" }).check();
  const other = main.getByRole("combobox", { name: "Zielsammlung" });
  await expect(other).toHaveValue("new");
  await other.selectOption("old");
  await main.getByRole("button", { name: "Zur Sammlung hinzufügen", exact: true }).click();
  await expect(await openInbox(page)).toContainText("Leseliste");
  await closeInbox(page);
  await main.getByRole("link", { name: "Alle Sammlungen" }).click();
  for (const name of ["Reise", "Leseliste"])
    await expect(main.getByRole("link", { name, exact: true })).toContainText("1 Buch");
});

test("right-click, keyboard and touch details add library books to an existing collection", async ({
  page,
}) => {
  await page.goto("/?existing#libraries/l2");
  const main = page.getByRole("main");
  const byTitle = (name: string) => main.getByRole("button", { name, exact: true });
  await byTitle("Filter").click();
  await expect(byTitle("Neue Sammlung")).toHaveCount(0);
  const target = page.getByRole("dialog", { name: "Zur Sammlung hinzufügen" });
  await byTitle("Aktionen für Waldwege").click();
  await page.getByRole("menuitem", { name: "Zur Sammlung hinzufügen" }).click();
  await expect(target).toContainText("Waldwege");
  await target.getByRole("button", { name: "Leseliste" }).click();
  await expect(target).toHaveCount(0);
  await byTitle("Seewind").click({ button: "right" });
  await expect(target).toContainText("Seewind");
  await target.getByRole("button", { name: "Leseliste" }).click();
  await expect(target).toHaveCount(0);
  await byTitle("Seewind").press("Shift+F10");
  await expect(target.getByRole("button", { name: /Leseliste/ })).toBeDisabled();
  await page.keyboard.press("Escape");
  await byTitle("Aktionen für Eiszeit").click();
  await page.getByRole("menuitem", { name: "Buchinformationen" }).click();
  const details = page.getByRole("dialog", { name: "Eiszeit" });
  await details.getByRole("button", { name: "Zur Sammlung hinzufügen" }).click();
  await target.getByRole("button", { name: "Leseliste" }).click();
  await expect(details.getByRole("status")).toContainText("hinzugefügt");
  await details.getByRole("button", { name: "Schließen", exact: true }).click();
  await (await openInbox(page)).getByRole("link", { name: "Sammlung öffnen" }).first().click();
  await expect(main.locator("article")).toHaveCount(3);
  await expect(byTitle("Waldwege")).toBeVisible();
  await expect(byTitle("Seewind")).toBeVisible();
  await expect(byTitle("Eiszeit")).toBeVisible();
  await expect(main.getByRole("searchbox")).toHaveValue("");
  await byTitle("Aktionen für Seewind").click();
  await page.getByRole("menuitem", { name: "Zur Sammlung hinzufügen" }).click();
  await expect(target.getByRole("button", { name: /Leseliste/ })).toBeDisabled();
});

test("library shortcuts work independently of collections and open the selected shelf", async ({
  page,
}, info) => {
  await page.goto("/?existing#collections");
  const nav = page.locator("#sidebar-links");
  const toggle = nav.getByRole("button", { name: /Bibliotheken ein-/ });
  const library = nav.getByRole("link", { name: "Romane 4 Bücher", exact: true });
  const drawer = page.getByRole("dialog", { name: "Navigation" });
  const showMenu = async () => {
    if (info.project.name === "phone")
      await page.getByRole("button", { name: "Mehr", exact: true }).click();
  };
  await showMenu();
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await toggle.press("Enter");
  await expect(library).toHaveAttribute("href", "#libraries/l2");
  await expect(nav.locator("#collection-links")).toBeVisible();
  await toggle.click();
  await expect(library).toBeHidden();
  await expect(nav.locator("#collection-links")).toBeVisible();
  await expect(page.locator("body")).not.toHaveAttribute("data-shelf", /.+/);
  await toggle.click();
  await library.click();
  await expect(drawer).toBeHidden();
  await expect(page.locator("body")).toHaveAttribute("data-shelf", "l2");
  await showMenu();
  await expect(library).toHaveAttribute("aria-current", "page");
  await expect(nav.locator('[aria-current="page"]')).toHaveCount(1);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/library-links-${info.project.name}.png`,
      animations: "disabled",
    });
  await nav.getByRole("link", { name: "Bibliotheken", exact: true }).click();
  await expect(page.getByRole("button", { name: "Neue Bibliothek" })).toBeVisible();
});

test("collection shortcuts survive tablet rotation, a collapsed rail and a narrow drawer", async ({
  page,
}, info) => {
  await page.setViewportSize({ width: 768, height: 1024 });
  await page.goto("/?existing#libraries/l2");
  await expect(page.locator(".sidebar.rail")).toBeVisible();
  await page.getByRole("button", { name: "Seitenleiste ausklappen" }).click();
  await expect(page.locator("#library-links [aria-current]")).toContainText("Romane");
  const toggle = page.getByRole("button", { name: /Sammlungen ein-/ });
  await toggle.click();
  const row = page.locator("#collection-links a").filter({ hasText: "Leseliste" });
  await expect(row).toContainText("Romane");
  await row.click();
  await expect(page.getByRole("main").getByRole("heading", { name: "Leseliste" })).toBeVisible();
  await expect(row).toHaveAttribute("aria-current", "page");
  await page.setViewportSize({ width: 1180, height: 820 });
  await expect(row).toBeVisible();
  await page.setViewportSize({ width: 320, height: 680 });
  await page.getByRole("button", { name: "Mehr", exact: true }).click();
  await expect(row).toBeVisible();
  await expect(row).toHaveAttribute("aria-current", "page");
  await page
    .locator("#sidebar-links")
    .getByRole("link", { name: "Sammlungen", exact: true })
    .click();
  await expect(page.getByRole("main").getByRole("button", { name: "Neue Sammlung" })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/collections-${info.project.name}-narrow.png`,
      animations: "disabled",
    });
});

test("folder menu adds a complete subtree once to a flat collection in all layouts", async ({
  page,
}, info) => {
  await page.goto("/?existing#libraries/l2");
  const main = page.getByRole("main");
  const button = (name: string) => main.getByRole("button", { name, exact: true });
  const action = page.getByRole("menuitem", { name: "Ordner zur Sammlung hinzufügen" });
  await button("Seewind").click({ button: "right" });
  await page.getByRole("dialog").getByRole("button", { name: "Leseliste" }).click();
  await button("Ordner").click();
  await button("Aktionen für Leer").click();
  await expect(action).toBeDisabled();
  await page.keyboard.press("Escape");
  const trigger = button("Aktionen für Reihe");
  for (const view of ["gallery", "compact", "detailed", "grid"]) {
    await main.locator(".cycle-view").click();
    await expect(main.locator(`.folder-list.${view}`)).toBeVisible();
    await trigger.click();
    await expect(page.getByRole("menuitem", { name: "Ordner öffnen" })).toBeFocused();
    await expect(action).toBeInViewport({ ratio: 1 });
    await page.keyboard.press("Escape");
    await expect(trigger).toBeFocused();
    await expect(page.locator(".folder-path")).toHaveCount(0);
  }
  await main.getByRole("searchbox").fill("Waldwege");
  await trigger.press("ArrowUp");
  await expect(action).toBeFocused();
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/folder-menu-${info.project.name}.png`,
    });
  await action.click();
  const dialog = page.getByRole("dialog", { name: "Ordner zur Sammlung hinzufügen" });
  await expect(dialog).toContainText("3 Bücher");
  const add = dialog.getByRole("button", { name: /Leseliste/ });
  await expect(add).toContainText("2 Bücher hinzufügen");
  await add.click();
  await expect(dialog).toHaveCount(0);
  await expect(page.locator("body")).toHaveAttribute("data-assigned", "1,2");
  await trigger.click();
  await action.click();
  await expect(add).toBeDisabled();
  await page.keyboard.press("Escape");
  await page.goto("/?existing#collections/old");
  await expect(main.locator("article")).toHaveCount(3);
  const views = main.getByRole("group", { name: "Ansicht", exact: true });
  await expect(views.getByRole("button")).toHaveCount(1);
  await views.getByRole("button").click();
  await expect(main.locator(".results.gallery")).toBeVisible();
  await expect(main.locator(".folder-list")).toHaveCount(0);
  await expect(button("Eiszeit")).toHaveCount(0);
});
