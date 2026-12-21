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
        locations: [{ name: title, folder: i % 2 ? "Poetry/" : "Travel/", managed: 0, missing: 0 }],
      })),
    }));
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(command: string, { request: r }: { request: Action }) {
          if (command !== "library") throw Error(command);
          switch (r.op) {
            case "list":
              return [{ id: "lib", name: "Bookshelf", recursive: 1, copy: 0 }];
            case "status":
              return { busy: false };
            case "books":
              return { items, collections: [{ name: "Trips", id: "a" }] };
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
  const search = page.getByRole("searchbox");
  await expect(page.locator("article")).toHaveCount(12);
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
  const view = page.getByRole("combobox", { name: "View", exact: true });
  for (const option of ["compact", "gallery", "detailed", "folder"]) {
    await view.selectOption(option);
    await capture(option);
  }
  await page.getByRole("combobox", { name: "All folders" }).selectOption("Poetry/");
  await expect(page.locator("article")).toHaveCount(6);
  await page.getByRole("button", { name: "Select page" }).click();
  await page.getByRole("button", { name: "Add to favorites" }).first().click();
  await expect(page.locator("article [aria-pressed=true]")).toHaveCount(6);
  expect(errors).toEqual([]);
});
