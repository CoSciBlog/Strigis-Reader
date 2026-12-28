import { expect, test } from "@playwright/test";
import type { Action } from "../src/catalog";

test("Android Back climbs visible folders before leaving the library", async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "userAgent", { value: "Android" });
    type Handler = { id: number; onmessage: (event: { canGoBack: boolean }) => void };
    const listeners = new Map<number, Handler>();
    let id = 0;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        transformCallback: () => ++id,
        async invoke(
          command: string,
          args: { request: Action; event: string; handler: Handler; channelId: number },
        ) {
          if (args?.event === "back-button") {
            if (command === "plugin:app|register_listener")
              listeners.set(args.handler.id, args.handler);
            if (command === "plugin:app|remove_listener") listeners.delete(args.channelId);
            return;
          }
          if (command !== "library") return null;
          const { request } = args;
          if (request.op === "list")
            return [
              { id: "a", name: "Novels", recursive: 1, copy: 0, folderView: 1 },
              { id: "b", name: "Mixed", recursive: 1, copy: 0 },
            ];
          if (request.op === "status") return { busy: false };
          if (request.op === "books") {
            const roots = [{ id: "cloud", name: "Cloud", network: 1, paths: ["Series/Volume/"] }];
            if (request.library === "b")
              roots.push({ id: "disk", name: "Disk", network: 0, paths: ["Local/"] });
            return { items: [], roots };
          }
          return null;
        },
      },
    });
    window.addEventListener("test-android-back", () => {
      if (!listeners.size) history.back();
      for (const listener of listeners.values()) listener.onmessage({ canGoBack: true });
    });
  });
  const back = () => page.evaluate(() => window.dispatchEvent(new Event("test-android-back")));
  await page.goto("/#libraries");
  await page.getByRole("link", { name: "Novels", exact: true }).click();
  await expect(page.locator(".folder-toggle")).toHaveAttribute("aria-pressed", "true");
  await page.locator('.folder-open[title="Series"]').click();
  await page.locator('.folder-open[title="Volume"]').click();
  const path = page.locator(".folder-path");
  await expect(path).toHaveText("SeriesVolume");
  await back();
  await expect(path).toHaveText("Series");
  await page.getByRole("button", { name: "Actions for Volume" }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  await back();
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(path).toHaveText("Series");
  await back();
  await expect(page.locator('.folder-open[title="Series"]')).toBeVisible();
  await expect(path).toHaveCount(0);
  await back();
  await expect(page).toHaveURL(/#libraries$/);
  await page.getByRole("link", { name: "Mixed", exact: true }).click();
  await page.locator(".folder-toggle").click();
  await page.locator('.folder-open[title="Disk"]').click();
  await page.locator('.folder-open[title="Local"]').click();
  await back();
  await expect(path.locator("[aria-current=page]")).toHaveText("Disk");
  await back();
  await expect(page.locator(".folder-open")).toHaveCount(2);
  await back();
  await expect(page).toHaveURL(/#libraries$/);
});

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
      progress: i === 0 ? 0.42 : null,
      status: i === 1 ? "finished" : null,
      series: i % 3 ? "" : "Field notes",
      number: i ? String(i) : "1",
      collections: [],
      added: 1700000000,
      language: "en",
      cover: i === 11 ? "autumn" : null,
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
        async invoke(
          command: string,
          {
            request: r,
          }: { request: Action | { op: "progress" } | { op: "metrics"; book: string } },
        ) {
          if (command === "activity" && r.op === "metrics" && r.book === "0") {
            const started = new Date(2023, 1, 3, 14).getTime();
            return {
              sessions: [
                {
                  id: "sample",
                  book: "0",
                  started,
                  ended: started + 60000,
                  active: 60000,
                  words: 201,
                  pages: 0,
                  revision: 1,
                },
              ],
            };
          }
          if (command === "activity" && r.op === "progress")
            return { status: "reading", latest: 0.42, furthest: 0.42, lastRead: null, revision: 1 };
          if (command !== "library") throw Error(command);
          switch (r.op) {
            case "list":
              return [
                {
                  id: "lib",
                  name: "Bookshelf",
                  bookCount: items.length,
                  recursive: 1,
                  copy: 0,
                  collections: [{ name: "Trips", id: "a", bookCount: 0 }],
                },
              ];
            case "status":
              return { busy: false };
            case "image":
              return r.id === "autumn" ? document.createElement("canvas").toDataURL() : null;
            case "networkCover":
              return null;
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
  const sort = page.getByRole("combobox", { name: "Sort by" });
  const records = page.locator("article .record");
  await expect(sort).toHaveValue("title");
  await expect(records.nth(1)).toHaveAccessibleName("A Night in June");
  await sort.selectOption("added");
  await expect(records.nth(1)).toHaveAccessibleName("Tide Tables");
  await sort.selectOption("title");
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
  await expect(
    page.getByRole("button", { name: "A Map of Winter", exact: true }),
  ).toHaveAccessibleDescription(/42%/);
  await expect(page.locator(".shelf-progress")).toHaveCount(2);
  const layout = await page.locator(".results.grid").evaluate((grid) => {
    const menu = grid.querySelector(".action-menu button")?.getBoundingClientRect();
    const select = grid.querySelector(".select-book")?.getBoundingClientRect();
    if (!menu || !select) throw Error("Missing cover actions");
    return {
      columns: getComputedStyle(grid).gridTemplateColumns.split(" ").length,
      height: menu.height,
      gap: menu.left - select.right,
    };
  });
  expect(layout.gap).toBeGreaterThanOrEqual(0);
  if (test.info().project.name === "phone") {
    expect(layout.columns).toBe(3);
    expect(layout.height).toBeGreaterThanOrEqual(44);
  } else {
    expect(layout.columns).toBeGreaterThanOrEqual(7);
    expect(layout.height).toBeLessThanOrEqual(40);
  }
  await capture("grid");
  const filters = page.getByRole("button", { name: "Filters", exact: true });
  await filters.click();
  await page.getByRole("combobox", { name: "All formats" }).selectOption("PDF");
  await filters.click();
  await expect(page.locator("article")).toHaveCount(1);
  await page.getByRole("button", { name: "Remove filter · PDF" }).click();
  await expect(page.locator("article")).toHaveCount(12);
  await search.fill("winter");
  await expect(page.locator("article")).toHaveCount(1);
  const actions = page.getByRole("button", { name: "Actions for A Map of Winter" });
  await actions.press("ArrowDown");
  await expect(page.getByRole("menuitem", { name: "Book information" })).toBeFocused();
  await expect(page.getByRole("menuitem")).toHaveCount(6);
  await expect(page.getByRole("menuitem", { name: "Download book" })).toBeVisible();
  await capture("book-actions");
  await page.keyboard.press("Escape");
  await expect(actions).toBeFocused();
  await actions.click();
  await page.getByRole("menuitem", { name: "Remove from favorites" }).click();
  await expect(page.locator("article .favorite-mark")).toHaveCount(0);
  await actions.click();
  await page.getByRole("menuitem", { name: "Add to favorites" }).click();
  await expect(page.locator("article .favorite-mark")).toHaveCount(1);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await actions.click();
  await page.getByRole("menuitem", { name: "Book information" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: "PDF" }).click();
  await expect(dialog.getByRole("button", { name: "PDF" })).toHaveAttribute("aria-pressed", "true");
  await expect(dialog.getByRole("progressbar")).toHaveJSProperty("value", 0.42);
  await expect(dialog.getByRole("alert")).toHaveCount(0);
  await expect(dialog.locator(".jacket small")).toHaveCSS("color", "rgb(255, 255, 255)");
  await capture("details");
  await dialog.getByText("Book statistics", { exact: true }).click();
  await expect(dialog.getByLabel("Select year")).toHaveValue("2023");
  await expect(dialog.locator(".book-stats .metrics").first()).toContainText("201");
  await dialog.getByLabel("Select year").selectOption({ index: 0 });
  await expect(dialog.locator(".review")).toContainText(
    "No reading time recorded for this period.",
  );
  await dialog.getByLabel("Select year").selectOption("2023");
  await expect(dialog.locator(".review .metrics")).toContainText("201");
  await expect(dialog.locator(".review li")).toHaveCount(0);
  await dialog.locator(".review").scrollIntoViewIfNeeded();
  await capture("book-statistics");
  await dialog.getByRole("button", { name: "Share statistics as an image" }).click();
  const preview = page.locator("dialog.statistics-card");
  await expect(preview.locator("img")).toHaveAttribute("alt", /Robin Hart.*42%.*201/);
  await expect(preview.getByText(/Cover unavailable/)).toBeVisible();
  await preview.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeVisible();
  expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  await dialog.getByText("Book statistics", { exact: true }).click();
  await dialog.getByRole("button", { name: "Edit metadata" }).click();
  await dialog.getByRole("textbox", { name: "Title", exact: true }).fill("Polar Light");
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(dialog.getByRole("heading", { name: "Polar Light" })).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
  await search.clear();
  const view = page.getByRole("group", { name: "View", exact: true });
  const cycle = view.locator(".cycle-view");
  await expect(view.getByRole("button")).toHaveCount(2);
  await expect(cycle).toHaveAccessibleName("Grid – switch to Cover gallery");
  await cycle.hover();
  await page.mouse.down();
  await expect(page.getByRole("tooltip")).toHaveText("Grid – switch to Cover gallery");
  await page.mouse.up();
  await expect(page.locator(".results.grid")).toBeVisible();
  await expect(page.getByRole("combobox", { name: "View", exact: true })).toHaveCount(0);
  for (const [option, layout, next] of [
    ["Cover gallery", "gallery", "Compact list"],
    ["Compact list", "compact", "Detailed list"],
    ["Detailed list", "detailed", "Grid"],
    ["Grid", "grid", "Cover gallery"],
  ] as const) {
    await cycle.click();
    await expect(cycle).toHaveAccessibleName(`${option} – switch to ${next}`);
    await expect(page.locator(`.results.${layout}`)).toBeVisible();
    await capture(option.replaceAll(" ", "-"));
    const trigger = page.getByRole("button", { name: "Actions for Polar Light" });
    await trigger.click();
    await expect(page.getByRole("menuitem", { name: "Mark as read" })).toBeInViewport();
    await page.keyboard.press("Escape");
  }
  const folders = view.getByRole("button", { name: "Folders" });
  await folders.click();
  await expect(folders).toHaveAttribute("aria-pressed", "true");
  await capture("Folders");
  const path = page.getByRole("navigation", { name: "Folder path" });
  const openFolder = (name: string) =>
    page
      .locator(".folder-list")
      .getByRole("button", { name: new RegExp(`^${name}`) })
      .click();
  await expect(page.locator("article")).toHaveCount(0);
  const localCover = page.locator('.folder-open[title="Poetry"] img');
  await expect(localCover).toHaveJSProperty("naturalWidth", 300);
  await sort.selectOption("added");
  await expect(localCover).toHaveCount(0);
  await sort.selectOption("title");
  await expect(localCover).toHaveJSProperty("naturalWidth", 300);
  await openFolder("Travel");
  await openFolder("Sea");
  await expect(page.locator("article")).toHaveCount(6);
  await expect(records.first()).toHaveAccessibleName("A Night in June");
  await expect(page.getByRole("button", { name: "Polar Light", exact: true })).toBeVisible();
  await cycle.press("Enter");
  await cycle.press("Space");
  await expect(cycle).toBeFocused();
  await expect(page.locator(".results.compact")).toBeVisible();
  await expect(folders).toHaveAttribute("aria-pressed", "true");
  await expect(path).toContainText("Sea");
  await path.getByRole("button", { name: "Bookshelf" }).click();
  await openFolder("Poetry");
  await expect(page.locator('.folder-open[title="Poems"] img')).toHaveJSProperty(
    "naturalWidth",
    300,
  );
  await openFolder("Empty");
  await expect(page.getByText(/This folder has no indexed/)).toBeVisible();
  await path.getByRole("button", { name: "Up one level" }).click();
  await search.fill("Garden");
  await expect(page.locator(".folder-list .folder-open")).toHaveCount(0);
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
  await expect(page.locator("article .favorite-mark")).toHaveCount(2);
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
      (_, i) => `Band ${26 - i}/${"Überlieferungen".repeat(6)}/`,
    );
    const branches = [
      "Abenteuer",
      "Geschichte",
      "Kurzgeschichten",
      "Romane",
      "Sachbücher",
      "Zeitschriften",
      "Abenteuer",
    ];
    const items = branches.map((name, i) => ({
      id: String(i),
      title: name === "Abenteuer" ? `Abenteuer Band ${i === 0 ? 1 : 2}` : name,
      author: "",
      series: "",
      number: "",
      tags: [],
      collections: [],
      added: 1700000000,
      favorite: 0,
      cover: i === 6 ? "band-2" : null,
      language: "de",
      preferred: `file-${i}`,
      files: [
        {
          id: `file-${i}`,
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
                bookCount: items.length,
                recursive: 1,
                copy: 0,
                network: [{ id: "cloud", name: "Nextcloud", provider: "nextcloud" }],
              },
              { id: "b", name: "Archiv", recursive: 1, copy: 0 },
              { id: "c", name: "Leer", recursive: 1, copy: 0 },
            ];
          if (request.op === "status") return { busy: false };
          if (request.op === "networkCover" || request.op === "image") {
            const cached = request.op === "image";
            if (cached && request.id !== "band-2") throw Error("Unknown cover");
            const n = request.op === "networkCover" ? Number(request.book) : 6;
            if (n === 1) return null;
            const cover = document.createElement("canvas");
            cover.width = cached ? 240 : 120;
            cover.height = 180;
            const ctx = cover.getContext("2d");
            if (!ctx) throw Error("Canvas unavailable");
            ctx.fillStyle =
              ["#29446a", "#634057", "#25595a", "#763c33", "#533372", "#435535", "#634057"][n] ??
              "#29446a";
            ctx.fillRect(0, 0, cover.width, cover.height);
            ctx.fillStyle = "#facb89";
            ctx.beginPath();
            ctx.arc(60, 106, 28, 0, 2 * Math.PI);
            ctx.fill();
            ctx.fillStyle = "#fff";
            ctx.textAlign = "center";
            ctx.font = "bold 15px Georgia";
            ctx.fillText(items[n]?.title ?? "", 60, 38, 104);
            return cover.toDataURL();
          }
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
  await expect(path).toHaveCount(0);
  await button("Aktionen für Lesestoff").click();
  await expect(page.getByRole("menuitem", { name: "Ordner herunterladen" })).toBeVisible();
  await expect(
    page.getByRole("menuitem", { name: "Ordner zur Sammlung hinzufügen" }),
  ).toBeEnabled();
  await page.keyboard.press("Escape");
  await expect(page.locator(".folder-list .folder-open")).toHaveCount(1);
  await expect(page.locator(".folder-open img")).toHaveJSProperty("naturalWidth", 120);
  await button("Aktionen für Bücher").click();
  await page.getByRole("menuitem", { name: "Ordner zur Sammlung hinzufügen" }).click();
  const chooser = page.getByRole("dialog", { name: "Ordner zur Sammlung hinzufügen" });
  await expect(chooser).toContainText("7 Bücher");
  await expect(chooser).toContainText("zuerst eine Sammlung");
  await expect(chooser.getByRole("link")).toHaveAttribute("href", "#collections");
  await page.keyboard.press("Escape");
  await button("Aktionen für Bücher").click();
  await page.getByRole("menuitem", { name: "Ordner öffnen" }).click();
  const folders = page.locator(".folder-list .folder-open");
  await expect(folders).toHaveCount(6);
  const [first, second] = [folders.first(), folders.nth(1)];
  const height = () => first.evaluate((el) => el.clientHeight);
  const sameRow = () =>
    folders.evaluateAll(
      ([a, b]) => a?.getBoundingClientRect().top === b?.getBoundingClientRect().top,
    );
  const cycle = page.locator(".cycle-view");
  const layout = async (label: string) => {
    await cycle.click();
    await expect(cycle).toHaveAccessibleName(new RegExp(`^${label} – zu`));
    await expect(path.locator("[aria-current=page]")).toHaveText("Bücher");
    await expect(first).toHaveAccessibleName("Abenteuer 2 Bücher");
    await expect(first.locator("img")).toHaveJSProperty("naturalWidth", 120);
    await expect(first.locator("img")).toBeVisible();
    await expect(second.locator(".folder-art > svg")).toBeVisible();
    await expect(second.locator("img")).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(
      true,
    );
    if (process.env.STRIGIS_SCREENSHOTS)
      await page.screenshot({
        path: `${process.env.STRIGIS_SCREENSHOTS}/folders-${info.project.name}-${label}.png`,
        fullPage: true,
      });
  };
  await layout("Covergalerie");
  expect(await sameRow()).toBe(true);
  const gallery = await height();
  const cover = await first.locator("img").boundingBox();
  const menu = await page.locator(".folder-list.gallery .action-menu button").first().boundingBox();
  if (!cover || !menu) throw Error("Missing folder cover or menu");
  expect(menu.y).toBeGreaterThanOrEqual(cover.y + cover.height);
  await layout("Kompakte Liste");
  expect(await sameRow()).toBe(false);
  const compact = await height();
  await layout("Detaillierte Liste");
  expect(await sameRow()).toBe(false);
  expect(await height()).toBeGreaterThan(compact);
  expect(await height()).toBeLessThan(gallery);
  await layout("Raster");
  if (info.project.name === "desktop") expect(await sameRow()).toBe(true);
  const search = page.getByRole("searchbox");
  await search.fill("Band 2");
  await expect(first.locator("img")).toHaveJSProperty("naturalWidth", 240);
  await search.clear();
  await expect(first.locator("img")).toHaveJSProperty("naturalWidth", 120);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/library-${info.project.name}-de.png`,
      fullPage: true,
    });
  await first.locator("img").click();
  await expect(path.locator("[aria-current=page]")).toHaveText("Abenteuer");
  await expect(page.locator("article .record").first()).toHaveAccessibleName("Abenteuer Band 1");
  await expect(path.locator(".crumb")).toHaveText(["Bücher", "Abenteuer"]);
  await path.getByRole("button", { name: "Bücher" }).click();
  await expect(path).toHaveText("Bücher");
  await path.getByRole("button", { name: "Eine Ebene höher" }).click();
  await expect(path).toHaveCount(0);
  await expect(first).toHaveAttribute("title", "Bücher");
  await go("Bücher");
  await go("Abenteuer");
  await path.getByRole("button", { name: "Lesestoff" }).click();
  await expect(path).toHaveCount(0);
  await expect(first).toHaveAttribute("title", "Bücher");
  await button("Ordner").click();
  await button("Ordner").click();
  await expect(path).toHaveCount(0);
  await expect(first).toHaveAttribute("title", "Bücher");
  const back = page.getByRole("link", { name: "Alle Bibliotheken", exact: true });
  expect(await back.evaluate((el) => el.clientWidth === el.clientHeight)).toBe(true);
  await expect(back.locator("svg")).toBeVisible();
  await expect(back).toHaveAttribute("title", "Alle Bibliotheken");
  await back.click();
  await page.getByRole("link", { name: "Archiv", exact: true }).click();
  await button("Ordner").click();
  await expect(path).toHaveCount(0);
  await expect(page.locator(".folder-list .folder-open")).toHaveCount(24);
  await expect(first).toHaveAccessibleName(/^Band 1\b/);
  await expect(second).toHaveAccessibleName(/^Band 2\b/);
  await button("Nächste Seite").click();
  await expect(page.locator(".folder-list .folder-open")).toHaveCount(2);
  await cycle.click();
  await expect(cycle).toHaveAttribute("title", "Covergalerie – zu „Kompakte Liste“ wechseln");
  await expect(folders).toHaveCount(2);
  await expect(first.locator(".folder-art > svg")).toBeVisible();
  await expect(first.locator(".jacket")).toHaveCount(0);
  await go("Band 26");
  for (const label of ["Covergalerie", "Kompakte Liste", "Detaillierte Liste"]) {
    await expect(cycle).toHaveAccessibleName(new RegExp(`^${label} – zu`));
    expect(await first.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
    await cycle.click();
  }
  await go("Überlieferungen".repeat(6));
  await expect(path).toContainText("Überlieferungen");
  await expect(path).not.toContainText("Lokal");
  await path.getByRole("button", { name: "Eine Ebene höher" }).click();
  await expect(path).toHaveText("Band 26");
  await path.getByRole("button", { name: "Eine Ebene höher" }).click();
  await expect(path).toHaveCount(0);
  await expect(first).toHaveAttribute("title", "Band 1");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await back.click();
  await page.getByRole("link", { name: "Leer", exact: true }).click();
  await button("Ordner").click();
  await expect(path).toHaveText("Leer");
  await expect(page.locator(".folder-list")).toHaveCount(0);
});

test("page controls navigate a mixed shelf, retain selection and resize around the first entry", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const paths = Array.from({ length: 30 }, (_, i) => `Shelf ${i + 1}/`);
    const items = Array.from({ length: 107 }, (_, i) => {
      const title = `Book ${String(i + 1).padStart(3, "0")}`;
      return {
        id: String(i),
        title,
        author: "",
        language: "en",
        tags: [],
        collections: [],
        series: "",
        number: "",
        favorite: 0,
        added: 0,
        cover: null,
        preferred: "text",
        files: [
          {
            id: "text",
            size: 12,
            format: "TXT",
            locations: [
              { source: "disk", relative: "", folder: "", name: title, managed: 0, missing: 0 },
            ],
          },
        ],
      };
    });
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(command: string, { request }: { request: Action }) {
          if (command !== "library") return null;
          if (request.op === "list")
            return [{ id: "lib", name: "Books", bookCount: items.length, recursive: 1, copy: 0 }];
          if (request.op === "status") return { busy: false };
          if (request.op === "books")
            return { items, roots: [{ id: "disk", name: "Local", network: 0, paths }] };
          throw Error(request.op);
        },
      },
    });
  });
  await page.goto("/#libraries/lib");
  const nav = page.getByRole("navigation", { name: "Page navigation" });
  const button = (name: string) => nav.getByRole("button", { name, exact: true });
  const input = page.getByRole("spinbutton", { name: /Page/ });
  const size = page.getByRole("combobox", { name: "Items per page" });
  const books = page.locator("article .record");
  await expect(books).toHaveCount(24);
  await page.locator(".folder-toggle").click();
  await expect(nav).toContainText("Page 1 of 6");
  await expect(button("First page")).toBeDisabled();
  await expect(button("Previous page")).toBeDisabled();
  await button("Page 2").click();
  await expect(page.locator(".folder-open")).toHaveCount(6);
  await expect(page.locator(".folder-open").first()).toBeInViewport();
  await expect(books).toHaveCount(18);
  const check = page.getByRole("checkbox", { name: "Select Book 001" });
  await check.check();
  await page.locator(".cycle-view").click();
  await expect(page.locator(".folder-list.gallery, .results.gallery")).toHaveCount(2);
  await expect(input).toHaveValue("2");
  await expect(check).toBeChecked();
  await button("Last page").click();
  await expect(button("Next page")).toBeDisabled();
  await expect(button("Last page")).toBeDisabled();
  await expect(books).toHaveCount(17);
  await expect(books.first()).toHaveAccessibleName("Book 091");
  await button("Previous page").click();
  await expect(input).toHaveValue("5");
  await input.fill("7");
  await input.press("Enter");
  await expect(nav.locator("[aria-current]")).toHaveText("5");
  await input.fill("2");
  await input.press("Enter");
  await expect(check).toBeChecked();
  await size.selectOption("12");
  await expect(nav).toContainText("Page 3 of 12");
  await expect(page.locator(".folder-open").first()).toHaveAttribute("title", "Shelf 25");
  await expect(books).toHaveCount(6);
  await input.fill("10");
  await page.getByRole("button", { name: "Go to page" }).click();
  await expect(books.first()).toHaveAccessibleName("Book 079");
  await size.selectOption("48");
  await expect(nav).toContainText("Page 3 of 3");
  await expect(books.first()).toHaveAccessibleName("Book 067");
  await button("First page").click();
  await expect(check).toBeChecked();
  await size.selectOption("96");
  await expect(books).toHaveCount(66);
  await button("Next page").click();
  await page.getByRole("searchbox").fill("Book 003");
  await expect(books).toHaveCount(1);
  await expect(nav).toHaveCount(0);
  await page.getByRole("searchbox").clear();
  await expect(input).toHaveValue("1");
  await size.selectOption("12");
  for (const width of [640, 360, 320]) {
    await page.setViewportSize({ width, height: 740 });
    await expect(button("Last page")).toBeVisible();
    // Sample one layout frame so a scroll after resizing cannot offset just one control.
    const [summary, selector, jump] = await page.evaluate(() =>
      [".shelf-summary", ".shelf-totals select", ".shelf-paging input"].map((query) => {
        const element = document.querySelector(query);
        if (!element?.getClientRects().length) throw Error(`Missing shelf control: ${query}`);
        const { x, y, width, height } = element.getBoundingClientRect();
        return { x, y, width, height };
      }),
    );
    if (!summary || !selector || !jump) throw Error("Missing shelf controls");
    expect(summary.x + summary.width).toBeLessThanOrEqual(selector.x);
    expect(
      Math.abs(summary.y + summary.height / 2 - selector.y - selector.height / 2),
    ).toBeLessThan(2);
    expect(jump.y).toBeGreaterThanOrEqual(selector.y + selector.height);
    expect(
      await nav.evaluate(
        (el) =>
          el.scrollWidth <= el.clientWidth && document.documentElement.scrollWidth <= innerWidth,
      ),
    ).toBe(true);
  }
});
