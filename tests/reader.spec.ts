import { gunzipSync } from "node:zlib";
import { expect, type Page, test } from "@playwright/test";
import fixtures from "./reader-books.json" with { type: "json" };

async function launch(page: Page, format: string, legacy = false) {
  const sample = Object.fromEntries(
    Object.entries(fixtures).map(([k, v]) => [
      k,
      gunzipSync(Buffer.from(v, "base64")).toString("base64"),
    ]),
  );
  await page.addInitScript(
    ({ format, sample, legacy }) => {
      const bytes = (key: string) =>
        Uint8Array.from(atob(sample[key] ?? ""), (c) => c.charCodeAt(0));
      const content =
        format === "EPUB"
          ? [bytes("a"), bytes("b")]
          : format === "CBZ"
            ? [bytes("1"), bytes("10"), bytes("2")]
            : format === "PDF"
              ? [bytes("Stones.pdf")]
              : format === "MOBI"
                ? [bytes(legacy ? "North.mobi" : "Legacy.mobi")]
                : format === "AZW3"
                  ? [bytes("Voyage.azw3")]
                  : [
                      new TextEncoder().encode(
                        "Dunes\n\n" +
                          "The shining tide swept across the old sea wall.\n\n".repeat(110),
                      ),
                    ];
      const sections = content.map((_, i) => ({
        key: String(i),
        title: i ? "Landfall" : "Departure",
      }));
      const items = [
        {
          id: "id",
          title: "Islands",
          author: "Robin",
          favorite: 0,
          series: "",
          number: "",
          tags: [],
          collections: [],
          preferred: "file",
          files: [
            {
              id: "file",
              format,
              size: 100,
              locations: [{ name: "island", folder: "", managed: 0, missing: 0 }],
            },
          ],
        },
      ];
      let anchor: unknown;
      Object.assign(window, {
        isTauri: true,
        __TAURI_INTERNALS__: {
          async invoke(
            cmd: string,
            args: { request?: { op: string }; index: number; anchor: unknown; asset: boolean },
          ) {
            switch (cmd === "library" ? args.request?.op : cmd) {
              case "home":
                return { opened: [{ id: "id", library: "lib", title: "Islands", progress: 0.4 }] };
              case "list":
                return [{ id: "lib", name: "Shelf", recursive: 1, copy: 0 }];
              case "status":
                return { busy: false };
              case "books":
                return { items, collections: [] };
              case "details":
                return { title: "Islands" };
              case "open_reader":
                return {
                  token: "test",
                  format,
                  sections,
                  images: format === "CBZ" ? ["1.png", "10.png", "2.png"] : [],
                  size: content[0]?.length,
                  anchor,
                };
              case "reader_part":
                return content[args.index]?.slice().buffer;
              case "reader_save":
                anchor = args.anchor;
                return;
              case "close_reader":
                return;
              default:
                throw Error(cmd);
            }
          },
        },
      });
    },
    { format, sample, legacy },
  );
  await page.goto("/#libraries/lib/id");
  await page.getByRole("button", { name: `Read ${format}`, exact: true }).click();
  await expect(page.locator(".reader-stage .leaf").first()).toBeVisible({ timeout: 12000 });
}
function button(page: Page, name: string) {
  return page.getByRole("button", { name, exact: true });
}
async function capture(page: Page, name: string) {
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/read-${test.info().project.name}-${name}.png`,
    });
}
test("reflow, stable reopening, keyboard, search and rotation", async ({ page }) => {
  await launch(page, "EPUB");
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await capture(page, "epub");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator(".read-status small")).toContainText("Page 2 ");
  await button(page, "Search in book").click();
  await page.getByRole("searchbox").last().fill("Marker 140");
  await page.locator(".reader-panel form button").click();
  await page.locator(".reader-panel button").filter({ hasText: "Marker 140" }).click();
  await expect(page.locator(".leaf h2")).toHaveText("Landfall");
  await expect(page.locator(".leaf p").filter({ hasText: "Marker 140" })).toBeInViewport();
  await button(page, "Back to book details").click();
  await page.evaluate(() => {
    location.hash = "home";
  });
  await page.locator(".scenery a").filter({ hasText: "Islands" }).click();
  await expect(page.locator(".leaf p").filter({ hasText: "Marker 140" })).toBeInViewport();
  await button(page, "Reading settings").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("scroll");
  await page.getByRole("slider").press("ArrowRight");
  await page.setViewportSize({ width: 840, height: 410 });
  await button(page, "Close").click();
  await expect(page.locator(".reader-stage.scroll .leaf[data-current] h2")).toHaveText("Landfall");
  await capture(page, "scroll");
  await button(page, "Previous chapter").click();
  await expect(page.locator(".leaf[data-current] h2")).toHaveText("Departure");
});
test("PDF renders visible pixels, searches and can cancel obsolete renders", async ({ page }) => {
  await launch(page, "PDF");
  await expect(page.locator("canvas[data-page='1']")).toBeVisible();
  expect(
    await page.locator("canvas[data-page]").evaluate((c: HTMLCanvasElement) =>
      c
        .getContext("2d")
        ?.getImageData(0, 0, c.width, c.height)
        .data.some((n) => n < 80),
    ),
  ).toBe(true);
  await page.keyboard.press("End");
  await page.keyboard.press("Home");
  await expect(page.locator("canvas[data-page='1']")).toBeVisible();
  await button(page, "Search in book").click();
  await page.getByRole("searchbox").last().fill("Quartz");
  await page.locator(".reader-panel form button").click();
  await page.locator(".reader-panel button").filter({ hasText: "Quartz" }).click();
  await expect(page.locator("canvas[data-page='3']")).toBeVisible();
  await capture(page, "pdf");
});
test("CBZ uses natural order and right-to-left spreads", async ({ page }) => {
  await launch(page, "CBZ");
  await expect(button(page, "Search in book")).toHaveCount(0);
  await button(page, "Reading settings").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("spread");
  await page
    .getByRole("combobox", { name: "Reading direction" })
    .selectOption({ label: "Manga · right to left" });
  await button(page, "Close").click();
  const canvases = page.locator("canvas[data-page]");
  await expect(canvases).toHaveCount(2);
  await expect(page.locator(".reader-stage")).toHaveAttribute("dir", "rtl");
  expect(
    await canvases
      .nth(1)
      .evaluate((c: HTMLCanvasElement) => c.getContext("2d")?.getImageData(0, 0, 1, 1).data[1]),
  ).toBe(148);
  await capture(page, "cbz");
  await page.keyboard.press("ArrowLeft");
  await expect(page.locator("canvas[data-page='3']")).toBeVisible();
  await button(page, "Reading settings").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("single");
  await page.getByRole("slider").press("End");
  await button(page, "Close").click();
  const stage = page.locator(".reader-stage");
  await expect.poll(() => stage.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true);
  const point = await stage.boundingBox();
  if (!point) throw Error("Missing viewport");
  const x = point.x + point.width / 2,
    y = point.y + point.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x, y - 80, { steps: 4 });
  await page.mouse.up();
  await expect.poll(() => stage.evaluate((el) => el.scrollTop)).toBeGreaterThan(0);
});
for (const [format, expected, legacy] of [
  ["MOBI", "Marker 0.", false],
  ["MOBI", "Marker 7.", true],
  ["AZW3", "Marker 0.", false],
  ["TXT", "shining tide", false],
  ["FB2", "shining tide", false],
] as const) {
  test(`render ${format} ${legacy ? "legacy" : "text"}`, async ({ page }) => {
    await launch(page, format, legacy);
    await expect(page.locator(".reader-stage")).toContainText(expected);
    await button(page, "Reader diagnostics").click();
    await expect(page.locator(".reader-panel")).toContainText(format);
  });
}
