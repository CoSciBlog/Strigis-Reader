import { expect, test } from "@playwright/test";
import type { Action } from "../src/catalog";

test("use the catalog, switch files and edit metadata", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (["warning", "error"].includes(message.type())) errors.push(message.text());
  });
  await page.addInitScript(() => {
    const titles = [
      "A Map of Winter",
      "Tide Tables",
      "Garden Almanac",
      "The Way Home",
      "A Night in June",
      "Lanterns",
      "Beyond the Jetty",
      "Birds of the Coast",
      "The Last Station",
      "Quiet Hours",
      "Returning",
      "Autumn Light",
    ];
    const items = titles.map((title, i) => ({
      id: String(i),
      title,
      author: i % 2 ? "Lea Witt" : "Robin Hart",
      tags: ["Nature"],
      favorite: Number(!i),
      series: i % 3 ? "" : "Field notes",
      number: i ? String(i) : "1",
      collections: [],
      added: 1700000000,
      language: "en",
      cover: null,
      preferred: "EPUB",
      files: (i ? ["EPUB"] : ["EPUB", "PDF"]).map((format) => ({
        format,
        id: format,
        size: 2087,
        locations: [
          {
            name: title,
            folder: i % 2 ? "Poetry/Poems/Sea/" : "Travel/Sea/",
            managed: 0,
            missing: 0,
            source: i % 2 ? "local" : "cloud",
            relative: i % 2 ? "Poems/Sea/" : "Sea/",
            remote: i % 2 ? 0 : 1,
          },
        ],
      })),
    }));
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(command: string, { request: r }: { request: Action }) {
          if (command !== "library") throw Error(command);
          switch (r.op) {
            case "list":
              return [
                {
                  id: "lib",
                  name: "Bookshelf",
                  recursive: 1,
                  copy: 0,
                  collections: [{ name: "Trips", id: "a", bookCount: 0 }],
                },
              ];
            case "status":
              return { busy: false };
            case "books":
              return {
                items,
                roots: [
                  {
                    id: "local",
                    name: "Poetry",
                    network: 0,
                    paths: ["Poems/", "Poems/Sea/", "Empty/"],
                  },
                  { id: "cloud", name: "Travel", network: 1, paths: ["Sea/"] },
                ],
              };
            case "favorite":
              for (const item of items)
                if (r.books.includes(item.id)) item.favorite = Number(r.enabled);
              return;
            case "prefer":
              for (const item of items) if (item.id === r.book) item.preferred = r.file;
              return;
            case "details":
              return { ...items[Number(r.book)], tags: "Nature" };
            case "save":
              for (const item of items) if (item.id === r.book) item.title = r.data.title;
              return;
            default:
              throw Error(r.op);
          }
        },
      },
    });
  });
  await page.goto("/#libraries");
  await page.getByRole("link", { name: "Bookshelf", exact: true }).click();
  const search = page.getByRole("searchbox");
  await expect(page.locator("article")).toHaveCount(12);
  const selectPage = page.getByRole("button", { name: "Select page" });
  await expect(selectPage).toHaveCount(0);
  const capture = async (name: string) => {
    await expect
      .poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
      .toBe(true);
    if (process.env.STRIGIS_SCREENSHOTS)
      await page.screenshot({
        path: `${process.env.STRIGIS_SCREENSHOTS}/library-${test.info().project.name}-${name}.png`,
      });
  };
  await capture("grid");
  await search.fill("winter");
  await expect(page.locator("article")).toHaveCount(1);
  await page.getByRole("button", { name: "A Map of Winter" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: "PDF" }).click();
  await expect(dialog.getByRole("button", { name: "PDF" })).toHaveAttribute("aria-pressed", "true");
  await capture("details");
  await dialog.getByRole("button", { name: "Edit metadata" }).click();
  await dialog.getByRole("textbox", { name: "Title", exact: true }).fill("Polar Light");
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(dialog.getByRole("heading", { name: "Polar Light" })).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
  await search.clear();
  const view = page.getByRole("group", { name: "View", exact: true });
  const switchView = async (name: string) => {
    const button = view.getByRole("button", { name, exact: true });
    await button.click();
    await expect(button).toHaveAttribute("aria-pressed", "true");
  };
  await expect(page.getByRole("combobox", { name: "View", exact: true })).toHaveCount(0);
  for (const option of ["Compact list", "Cover gallery", "Detailed list", "Grid", "Folders"]) {
    await switchView(option);
    await capture(option.replaceAll(" ", "-"));
  }
  const path = page.getByRole("navigation", { name: "Folder path" });
  const openFolder = (name: string) =>
    page
      .locator(".folder-list")
      .getByRole("button", { name: new RegExp(`^${name}`) })
      .click();
  await expect(page.locator("article")).toHaveCount(0);
  await openFolder("Travel");
  await openFolder("Sea");
  await expect(page.locator("article")).toHaveCount(6);
  await expect(page.getByRole("button", { name: "Polar Light", exact: true })).toBeVisible();
  await switchView("Compact list");
  await expect(path).toContainText("Sea");
  await path.getByRole("button", { name: "Bookshelf" }).click();
  await openFolder("Poetry");
  await openFolder("Empty");
  await expect(page.getByText(/This folder has no indexed/)).toBeVisible();
  await path.getByRole("button", { name: "Up one level" }).click();
  await search.fill("Garden");
  await expect(page.locator(".folder-list button")).toHaveCount(0);
  await search.clear();
  await openFolder("Poems");
  await openFolder("Sea");
  await capture("nested");
  await expect(page.getByRole("button", { name: "Polar Light", exact: true })).toHaveCount(0);
  await expect(page.locator("article")).toHaveCount(6);
  await expect(selectPage).toHaveCount(0);
  const tide = page.getByRole("checkbox", { name: "Select Tide Tables" });
  await tide.check();
  await page.getByRole("button", { name: "Deselect all" }).click();
  await expect(tide).not.toBeChecked();
  await expect(selectPage).toHaveCount(0);
  await tide.check();
  await page.getByRole("checkbox", { name: "Select The Way Home" }).check();
  await page.getByRole("button", { name: "Add to favorites" }).first().click();
  await expect(page.locator("article [aria-pressed=true]")).toHaveCount(2);
  expect(errors).toEqual([]);
});

test("German folder navigation wraps long labels, paginates and resets on library change", async ({
  page,
}, info) => {
  if (info.project.name === "desktop") await page.setViewportSize({ width: 1024, height: 768 });
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "language", { value: "de-DE" });
    const paths = Array.from(
      { length: 26 },
      (_, i) => `Band ${i + 1}/${"Überlieferungen".repeat(6)}/`,
    );
    const branches = [
      "Abenteuer",
      "Geschichte",
      "Kurzgeschichten",
      "Romane",
      "Sachbücher",
      "Zeitschriften",
    ];
    const items = branches.map((name, i) => ({
      id: String(i),
      title: name,
      author: "",
      series: "",
      number: "",
      tags: [],
      collections: [],
      added: 1700000000,
      favorite: 0,
      cover: null,
      language: "de",
      preferred: "TXT",
      files: [
        {
          id: "TXT",
          format: "TXT",
          size: 500,
          locations: [
            {
              name: `${name}.txt`,
              folder: `Nextcloud/Bücher/${name}/`,
              relative: `Bücher/${name}/`,
              source: "cloud",
              missing: 0,
              managed: 0,
              remote: 1,
            },
          ],
        },
      ],
    }));
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(command: string, { request }: { request: Action }) {
          if (command !== "library") return null;
          if (request.op === "list")
            return [
              {
                id: "a",
                name: "Lesestoff",
                recursive: 1,
                copy: 0,
                network: [{ id: "cloud", name: "Nextcloud", provider: "nextcloud" }],
              },
              { id: "b", name: "Archiv", recursive: 1, copy: 0 },
              { id: "c", name: "Leer", recursive: 1, copy: 0 },
            ];
          if (request.op === "status") return { busy: false };
          if (request.op === "books") {
            if (request.library === "a")
              return {
                items,
                roots: [{ id: "cloud", name: "Nextcloud", network: 1, paths: ["Bücher/"] }],
              };
            if (request.library === "b")
              return { items: [], roots: [{ id: "disk", name: "Lokal", network: 0, paths }] };
            return { items: [], roots: [] };
          }
          throw Error(request.op);
        },
      },
    });
  });
  await page.goto("/#libraries");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  await page.getByRole("link", { name: "Lesestoff", exact: true }).click();
  await button("Ordner").click();
  const go = (name: string) =>
    page.locator(".folder-list").getByText(name, { exact: true }).click();
  const path = page.getByRole("navigation", { name: "Ordnerpfad" });
  await expect(path.locator("[aria-current=page]")).toHaveText("Nextcloud");
  await expect(page.locator(".folder-list button")).toHaveCount(1);
  await go("Bücher");
  await expect(page.locator(".folder-list button")).toHaveCount(6);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/library-${info.project.name}-de.png`,
      fullPage: true,
    });
  await path.getByRole("button", { name: "Lesestoff" }).click();
  await go("Nextcloud");
  await button("Ordner").click();
  await button("Ordner").click();
  await expect(path.locator("[aria-current=page]")).toHaveText("Nextcloud");
  await page.getByRole("link", { name: "Alle Bibliotheken" }).click();
  await page.getByRole("link", { name: "Archiv", exact: true }).click();
  await button("Ordner").click();
  await expect(path.locator("[aria-current=page]")).toHaveText("Lokal");
  await expect(page.locator(".folder-list button")).toHaveCount(24);
  await button("Nächste Seite").click();
  await expect(page.locator(".folder-list button")).toHaveCount(2);
  await go("Band 26");
  await go("Überlieferungen".repeat(6));
  await expect(path).toContainText("Überlieferungen");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.getByRole("link", { name: "Alle Bibliotheken" }).click();
  await page.getByRole("link", { name: "Leer", exact: true }).click();
  await button("Ordner").click();
  await expect(path).toHaveText("Leer");
  await expect(page.locator(".folder-list")).toHaveCount(0);
});
