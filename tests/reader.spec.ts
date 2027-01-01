import { gunzipSync } from "node:zlib";
import { expect, type Page, test } from "@playwright/test";
import fixtures from "./reader-books.json" with { type: "json" };

async function prepareReader(
  page: Page,
  format: string,
  legacy = false,
  developer = false,
  large = false,
) {
  const sample = Object.fromEntries(
    Object.entries(fixtures).map(([k, v]) => [
      k,
      gunzipSync(Buffer.from(v, "base64")).toString("base64"),
    ]),
  );
  await page.addInitScript(
    ({ format, sample, legacy, developer, large }) => {
      const bytes = (key: string) =>
        Uint8Array.from(atob(sample[key] ?? ""), (c) => c.charCodeAt(0));
      // ASCII only so string offsets are byte offsets in the cross-reference table.
      function largePdf() {
        const count = 1000;
        let pdf = "%PDF-1.4\n";
        const offsets = [0];
        function obj(body: string) {
          offsets.push(pdf.length);
          pdf += `${offsets.length - 1} 0 obj\n${body}\nendobj\n`;
        }
        obj("<< /Type /Catalog /Pages 2 0 R >>");
        obj(
          `<< /Type /Pages /Kids [${Array.from({ length: count }, (_, i) => `${3 + i * 2} 0 R`).join(" ")}] /Count ${count} >>`,
        );
        for (let n = 0; n < count; n++) {
          obj(
            `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Resources << >> /Contents ${4 + n * 2} 0 R >>`,
          );
          const stream = "0.1 0.3 0.7 rg 24 30 180 140 re f\n".repeat(480);
          obj(`<< /Length ${stream.length} >>\nstream\n${stream}endstream`);
        }
        const start = pdf.length;
        pdf +=
          `xref\n0 ${offsets.length}\n0000000000 65535 f \n` +
          offsets
            .slice(1)
            .map((offset) => `${String(offset).padStart(10, "0")} 00000 n \n`)
            .join("") +
          `trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF`;
        const bytes = new TextEncoder().encode(pdf);
        return Array.from({ length: Math.ceil(bytes.length / 1048576) }, (_, i) =>
          bytes.slice(i * 1048576, (i + 1) * 1048576),
        );
      }
      const illustrated = location.search.includes("illustrated");
      const content = illustrated
        ? [
            new TextEncoder().encode(
              location.search.includes("coverOnly")
                ? '<img src="coast.png" alt="The coast">'
                : '<p>Start</p><img src="coast.png" alt="The coast"><table><caption>Ferry schedule</caption>' +
                    "<tr><th>Harbour</th><th>Departure</th></tr><tr><td>Port North</td><td>09:15</td></tr>" +
                    "<tr><td>White Bay</td><td>12:30</td></tr></table><pre>A   B</pre><p>Finish</p>",
            ),
          ]
        : format === "EPUB"
          ? [bytes("a"), bytes("b")]
          : format === "CBZ"
            ? [bytes("1"), bytes("10"), bytes("2")]
            : format === "PDF"
              ? large
                ? largePdf()
                : [bytes("Stones.pdf")]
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
      if (location.search.includes("glyphs"))
        content[0] = new TextEncoder().encode(
          '<h1><span><img src="chapter.jpg" alt="2"></span>A new chapter</h1>' +
            '<p>Start <img src="dot.jpg"> middle <img src="dot.jpg"> end</p>' +
            '<div><img src="logo.jpg" alt="Publisher"></div><p>Following text</p>',
        );
      if (location.search.includes("ornaments"))
        content[0] = new TextEncoder().encode(
          "<style>h1 {font-size:1.75em} .square {width:15%} .wide {width:24%}</style>" +
            '<h1><img class="square" alt="1" src="chapter.jpg">New day</h1>' +
            '<h1><img class="wide" alt="2" src="wide.jpg">Low tide</h1>' +
            '<p>Text <img class="square" src="dot.jpg"> continues</p>',
        );
      if (location.search.includes("bookCss"))
        content[0] = new TextEncoder().encode(
          '<head><link rel="stylesheet" href="book.css"><style>p .run {font-style:italic}</style></head>' +
            '<body><p class="lead">Sea <span class="run">wind</span> today.</p><p style="text-align:right"><strong>End</strong></p></body>',
        );
      const sections = content.map((_, i) => ({
        key: String(i),
        title: i ? "Landfall" : "Departure",
      }));
      const title = location.search.includes("widgetSample")
        ? "Islands and the Rivers of the Western Coast: An Illustrated Field Guide to the Northern Archipelago".repeat(
            3,
          )
        : "Islands";
      const items = [
        {
          id: "id",
          title,
          author: "Robin",
          favorite: 0,
          series: "",
          number: "",
          tags: [],
          collections: [],
          preferred: "file",
          files: [
            ...(location.search.includes("editions")
              ? [
                  {
                    id: "alternate",
                    format: "PDF",
                    size: 10,
                    locations: [{ name: "alternate", folder: "", managed: 0, missing: 0 }],
                  },
                ]
              : []),
            {
              id: "file",
              format,
              size: 100,
              locations: [
                {
                  name: "island",
                  folder: "",
                  managed: 0,
                  missing: Number(location.search.includes("missing")),
                },
              ],
            },
          ],
        },
      ];
      let anchor: unknown;
      let marks: Record<string, unknown>[] = [];
      let status = "reading";
      let latest = 0.4;
      Object.assign(window, {
        isTauri: true,
        __TAURI_INTERNALS__: {
          async invoke(
            cmd: string,
            args: {
              request?: {
                op: string;
                mark?: Record<string, unknown>;
                status?: string;
                id?: string;
              };
              file?: string;
              index: number;
              indices: number[];
              anchor: unknown;
              asset: boolean;
            },
          ) {
            switch (cmd === "library" ? args.request?.op : cmd) {
              case "backup":
                return null;
              case "shutdown_complete":
                document.body.dataset.exited = "yes";
                return;
              case "cloud":
                if (args.request?.op === "list")
                  return location.search.includes("autosync")
                    ? [
                        {
                          config: { id: "sync", enabled: true, library: "*" },
                          pending: 0,
                          requested: 0,
                          conflicts: [],
                          missing: [],
                          report: {},
                          events: [],
                        },
                      ]
                    : [];
                if (args.request?.op === "run") {
                  const data = document.body.dataset;
                  data.syncs = String(Number(data.syncs ?? 0) + 1);
                  data.syncedMarks = String(marks.length);
                  data.syncedState = JSON.parse(data.checkpoint ?? "{}").checkpoint?.state;
                }
                return null;
              case "developer":
                if (args.request?.op === "policy")
                  return { enabled: developer, level: "info", keep: 500 };
                if (args.request?.op === "signal")
                  document.body.dataset.lastSignal = JSON.stringify(args.request);
                return;
              case "activity": {
                const r = args.request;
                if (r?.op === "marks") {
                  if (document.body.dataset.changed)
                    return [
                      {
                        title: "Changed passage",
                        id: "a",
                        book: "id",
                        file: "file",
                        kind: "annotation",
                        revision: 1,
                        body: "Preserved",
                        quote: "Different text",
                        anchor: { key: "0", offset: 0, ratio: 0 },
                        color: "mint",
                      },
                    ];
                  return structuredClone(marks);
                }
                if (r?.op === "put" && r.mark) {
                  if (document.body.dataset.failMark) throw Error("Write failed");
                  const id = r.mark.id || crypto.randomUUID();
                  marks = [
                    { ...JSON.parse(JSON.stringify(r.mark)), id, revision: 1 },
                    ...marks.filter((m) => m.id !== id),
                  ];
                }
                if (r?.op === "remove") marks = marks.filter((m) => m.id !== r.id);
                if (r?.op === "progress") return { status, latest, furthest: latest ? 0.7 : 0 };
                if (r?.op === "status" && r.status) status = r.status;
                if (r?.op === "reset") {
                  latest = 0;
                  status = "unread";
                  anchor = null;
                }
                return;
              }
              case "reader_device":
                document.body.dataset.screen = JSON.stringify(args);
                return location.search.includes("widgetSample") ? { battery: 99 } : {};
              case "reader_voices":
                return [{ id: "local", language: "en-GB", name: "Test system voice" }];
              case "reader_speak":
                document.body.dataset.spoken = String(
                  Number(document.body.dataset.spoken ?? 0) + 1,
                );
                await new Promise((resolve) => setTimeout(resolve, 200));
                return new ArrayBuffer(16);
              case "reader_silence":
              case "reader_event":
                return;
              case "home":
                return { opened: [{ id: "id", library: "lib", title: "Islands", progress: 0.4 }] };
              case "resume":
                return status === "reading" || status === "rereading"
                  ? { id: "id", library: "lib", file: "file", title: "Islands", progress: latest }
                  : null;
              case "list":
                return [{ id: "lib", name: "Shelf", recursive: 1, copy: 0 }];
              case "status":
                return { busy: false };
              case "readTarget":
                document.body.dataset.target = "requested";
                return items[0];
              case "books":
                document.body.dataset.shelf = "requested";
                return { items, collections: [] };
              case "details":
                document.body.dataset.details = "requested";
                return { title };
              case "open_reader":
                document.body.dataset.file = args.file;
                document.body.dataset.opens = String(Number(document.body.dataset.opens ?? 0) + 1);
                return {
                  token: "test",
                  format,
                  sections,
                  styles: location.search.includes("bookCss")
                    ? [
                        ["book.css", "@import 'format.css';"],
                        ["format.css", ".lead {text-align:center; text-indent:1.5em;}"],
                      ]
                    : [],
                  images: illustrated
                    ? ["coast.png", "chapter.jpg", "dot.jpg", "logo.jpg", "wide.jpg"]
                    : format === "CBZ"
                      ? ["1.png", "10.png", "2.png"]
                      : [],
                  size: content.reduce((n, x) => n + x.length, 0),
                  anchor,
                };
              case "reader_image_sizes":
                return args.indices.map(
                  (i) =>
                    [
                      [300, 440],
                      [191, 191],
                      [8, 19],
                      [150, 150],
                      [314, 191],
                    ][i],
                );
              case "reader_part":
                if (location.search.includes("holdPage") && args.index === 2) {
                  document.body.dataset.requested = "2";
                  await new Promise<void>((resolve) =>
                    window.addEventListener("release-page", () => resolve(), { once: true }),
                  );
                }
                if (illustrated && args.asset)
                  return location.search.includes("broken")
                    ? new ArrayBuffer(4)
                    : bytes("1").buffer;
                return content[args.index]?.slice().buffer;
              case "reader_save":
                anchor = args.anchor;
                document.body.dataset.checkpoint = JSON.stringify(args);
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
    { format, sample, legacy, developer, large },
  );
}
async function launch(...args: Parameters<typeof prepareReader>) {
  await prepareReader(...args);
  const [page, format] = args;
  await page.goto("/#libraries/lib/id");
  await page.getByRole("button", { name: `Read ${format}`, exact: true }).click();
  await expect(page.locator(".reader-stage .leaf").first()).toBeVisible({ timeout: 12000 });
}
function button(page: Page, name: string) {
  return page.getByRole("button", { name, exact: true });
}
test("pressing a reader tool for help keeps the page in place", async ({ page }) => {
  await launch(page, "EPUB");
  const settings = button(page, "Reading settings");
  const stage = page.locator(".reader-stage");
  const before = await stage.boundingBox();
  await settings.hover();
  await page.mouse.down();
  const tip = page.getByRole("tooltip");
  await expect(tip).toContainText("layout and appearance");
  await expect(tip).toBeInViewport({ ratio: 1 });
  await page.mouse.up();
  await expect(page.locator(".reader-panel")).toHaveCount(0);
  expect(await stage.boundingBox()).toEqual(before);
  await page.keyboard.press("Escape");
  await expect(tip).toHaveCount(0);
  await settings.click();
  await expect(page.locator(".reader-panel")).toBeVisible();
});
function readingTab(page: Page, name: string) {
  return page.getByRole("tab", { name, exact: true });
}
async function capture(page: Page, name: string) {
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/read-${test.info().project.name}-${name}.png`,
    });
}
test("book click opens the preferred file and returns to the filtered list", async ({ page }) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?editions#libraries/lib");
  await page.getByRole("searchbox").fill("Isla");
  await button(page, "Islands").click();
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await expect(page.locator("body")).toHaveAttribute("data-file", "file");
  await expect(page.locator("body")).not.toHaveAttribute("data-details", "requested");
  await button(page, "Back to books").click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.getByRole("searchbox")).toHaveValue("Isla");
  await expect(button(page, "Islands")).toBeFocused();
  await page.getByRole("link", { name: "Home", exact: true }).click();
  await page
    .locator(".shelves")
    .getByRole("link", { name: /Islands/ })
    .click();
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await expect(page.locator("body")).toHaveAttribute("data-opens", "2");
});

test("a missing preferred file offers the book information and alternative formats", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?editions&missing#libraries/lib");
  await button(page, "Islands").click();
  await expect(button(page, "Read EPUB")).toBeDisabled();
  await expect(button(page, "PDF")).toBeEnabled();
  await expect(page.locator("body")).not.toHaveAttribute("data-opens", /.+/);
});

test("a direct reading link requests only its book until exit", async ({ page }) => {
  await prepareReader(page, "TXT");
  await page.goto("/#libraries/lib/id/read");
  await expect(page.locator("body")).toHaveAttribute("data-opens", "1");
  await expect(page.locator("body")).toHaveAttribute("data-target", "requested");
  await expect(page.locator("body")).not.toHaveAttribute("data-shelf", "requested");
  await button(page, "Back to books").click();
  await expect(page.locator("body")).toHaveAttribute("data-shelf", "requested");
  await expect(page.getByRole("button", { name: "Actions for Islands" })).toBeVisible();
});
test("floating resume restores the latest anchor and works again on the same link", async ({
  page,
}) => {
  await launch(page, "EPUB");
  const fab = page.locator(".resume-fab");
  await expect(fab).toBeHidden();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await button(page, "Back to book details").click();
  await expect(fab).toBeHidden();
  await button(page, "Close").click();
  await page.getByRole("link", { name: "Home", exact: true }).click();
  await expect(fab).toHaveAccessibleName("Continue reading “Islands” · 40%");
  await capture(page, "resume");
  const previous = page.url();
  await page.goto("/#settings/general");
  await expect(fab).toBeHidden();
  await page.goto(previous);
  await expect(fab).toBeVisible();
  const bounds = await fab.boundingBox();
  const viewport = page.viewportSize();
  if (!bounds || !viewport) throw Error("Missing resume button or viewport");
  const tabs = page.locator(".bottom");
  const bar = (await tabs.isVisible()) ? await tabs.boundingBox() : null;
  expect(bounds.x + bounds.width).toBeGreaterThan(viewport.width - 48);
  expect(bounds.y + bounds.height).toBeLessThan(bar?.y ?? viewport.height);
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  await expect(fab).toBeInViewport();
  for (const count of ["2", "3"]) {
    await fab.click();
    await expect(page.locator("body")).toHaveAttribute("data-opens", count);
    await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
    await button(page, "Back to book details").click();
    if (count === "3")
      await page.getByRole("combobox", { name: "Reading status" }).selectOption("finished");
    await button(page, "Close").click();
  }
  await expect(fab).toHaveCount(0);
});
test("developer cache rebuild and serialized reload retain the reading anchor", async ({
  page,
}) => {
  await launch(page, "EPUB", false, true);
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await button(page, "Reader diagnostics").click();
  await button(page, "Rebuild current page cache").click();
  await expect(page.locator("body")).toHaveAttribute("data-last-signal", /rebuilt/);
  await button(page, "Save position and reload").click();
  await expect(page.locator("body")).toHaveAttribute("data-opens", "2");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await expect(page.locator(".reader[open]")).toHaveCount(1);
});
test("reflow, stable reopening, keyboard, search and rotation", async ({ page }) => {
  await launch(page, "EPUB");
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await capture(page, "epub");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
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
  await page.locator(".shelves a").filter({ hasText: "Islands" }).click();
  await expect(page.locator(".leaf p").filter({ hasText: "Marker 140" })).toBeInViewport();
  await button(page, "Reading settings").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("scroll");
  await page.getByRole("slider", { name: "Text size", exact: true }).press("ArrowRight");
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

test("settings only change from the checkbox or slider thumb", async ({ page }, info) => {
  const phone = info.project.name === "phone";
  if (phone) await page.setViewportSize({ width: 360, height: 580 });
  await launch(page, "EPUB");
  await button(page, "Reading settings").click();
  const css = page.getByRole("checkbox", { name: "Ignore book CSS" });
  const label = page.getByText("Ignore book CSS", { exact: true });
  if (phone) await label.tap();
  else await label.click();
  await expect(css).not.toBeChecked();
  if (phone) await css.tap();
  else await css.click();
  await expect(css).toBeChecked();
  await css.press("Space");
  await expect(css).not.toBeChecked();
  await readingTab(page, "Screen").click();
  const slider = page.getByRole("slider", { name: "Page brightness" });
  await expect(slider).toHaveValue("100");
  await slider.evaluate((el) => el.scrollIntoView({ block: "center" }));
  const box = await slider.boundingBox();
  if (!box) throw Error("Missing brightness control");
  const y = box.y + box.height / 2;
  const track = box.x + box.width / 4;
  const thumb = box.x + 8 + (box.width - 16) * 0.75;
  if (phone) await page.touchscreen.tap(track, y);
  else await page.mouse.click(track, y);
  await expect(slider).toHaveValue("100");
  if (phone) {
    const client = await page.context().newCDPSession(page);
    async function swipe(dx: number, dy: number) {
      await client.send("Input.dispatchTouchEvent", {
        type: "touchStart",
        touchPoints: [{ x: thumb, y }],
      });
      for (let i = 1; i <= 8; i++) {
        await client.send("Input.dispatchTouchEvent", {
          type: "touchMove",
          touchPoints: [{ x: thumb + (dx * i) / 8, y: y + (dy * i) / 8 }],
        });
      }
      await client.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    }
    await swipe(track - thumb, 0);
    await expect(slider).toHaveValue("60");
    await slider.press("End");
    for (let i = 0; i < 4; i++) await slider.press("ArrowLeft");
    const panel = page.getByRole("tabpanel", { name: "Screen" });
    const scroll = () => panel.evaluate((el) => el.scrollTop);
    const before = await scroll();
    await swipe(3, -75);
    await expect.poll(scroll).toBeGreaterThan(before);
    await expect(slider).toHaveValue("100");
  } else {
    await page.mouse.move(thumb, y);
    await page.mouse.down();
    await page.mouse.move(track, y, { steps: 8 });
    await page.mouse.up();
    await expect(slider).toHaveValue("60");
  }
});

test("reading tabs follow focus, keep the current scope and stay above long settings", async ({
  page,
}) => {
  await launch(page, "EPUB");
  await button(page, "Reading settings").click();
  const tabs = page.getByRole("tablist", { name: "Reading settings" });
  const panel = page.getByRole("tabpanel");
  const area = await page.locator(".reading-area").boundingBox();
  const settings = await page.locator(".reader-panel").boundingBox();
  if (!area || !settings) throw Error("Missing reading area or settings panel");
  if (test.info().project.name === "phone") {
    expect(settings.y - area.y).toBeGreaterThan(80);
    expect(settings.width).toBe(area.width);
    expect(settings.y + settings.height).toBeCloseTo(area.y + area.height, 0);
  } else {
    expect(settings.width).toBeGreaterThanOrEqual(512);
    expect(settings.width).toBeLessThanOrEqual(area.width / 2);
    expect(settings.x + settings.width).toBeCloseTo(area.x + area.width, 0);
    await expect(button(page, "Show more tabs")).toBeHidden();
    for (const tab of await tabs.getByRole("tab").all()) {
      await expect(tab).toBeInViewport({ ratio: 0.99 });
    }
    expect(settings.height).toBe(area.height);
  }
  await expect(tabs.getByRole("tab")).toHaveCount(9);
  await expect(panel).toHaveAccessibleName("Layout");
  await readingTab(page, "Layout").press("ArrowRight");
  const typography = readingTab(page, "Typography");
  await expect(typography).toBeFocused();
  await expect(typography).toHaveAttribute("aria-selected", "true");
  await expect(panel).toHaveAccessibleName("Typography");
  const scope = page.getByRole("combobox", { name: "Apply changes to" });
  await page.keyboard.press("Tab");
  await expect(scope).toBeFocused();
  await page.getByRole("slider", { name: "Text size" }).press("End");
  const preview = page.getByRole("region", { name: "Text preview" });
  await expect(preview).toHaveAttribute("tabindex", "0");
  await scope.focus();
  await page.keyboard.press("Tab");
  await expect(preview).toBeFocused();
  await scope.selectOption("EPUB");
  await expect(panel).toHaveAccessibleName("Typography");
  await panel.evaluate((el) => {
    el.scrollTop = el.scrollHeight;
  });
  await expect(tabs).toBeInViewport({ ratio: 0.99 });
  await typography.press("End");
  await expect(readingTab(page, "My profiles")).toBeFocused();
  await expect(readingTab(page, "My profiles")).toBeInViewport({ ratio: 0.98 });
  await expect(scope).toHaveValue("EPUB");
  await readingTab(page, "My profiles").press("ArrowLeft");
  await expect(panel).toHaveAccessibleName("Speed reading");
  await expect(panel.getByRole("combobox", { name: "Speed reading mode" })).toBeVisible();
  await capture(page, "speed-tabs");
  await readingTab(page, "Speed reading").press("Home");
  await expect(readingTab(page, "Layout")).toBeFocused();
  await expect(panel).toHaveAccessibleName("Layout");
  await expect(preview).toBeInViewport();
  expect(await preview.evaluate((el) => el.clientHeight)).toBeGreaterThan(50);
  await capture(page, "layout-tabs");
  if (test.info().project.name === "phone") await button(page, "Show more tabs").click();
  await expect(readingTab(page, "Widgets")).toBeInViewport({ ratio: 0.98 });
  await readingTab(page, "Widgets").click();
  await expect(panel).toHaveAccessibleName("Widgets");
  await expect(scope).toHaveCount(0);
  if (test.info().project.name === "phone") await button(page, "Show previous tabs").click();
  await expect(readingTab(page, "Layout")).toBeInViewport({ ratio: 0.98 });
});
test("desktop reading settings scale with the window without repaginating the book", async ({
  page,
}) => {
  test.skip(test.info().project.name !== "desktop");
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await prepareReader(page, "EPUB");
  await page.goto("/#libraries/lib/id");
  await button(page, "EPUB lesen").click();
  await expect(page.locator(".reader-stage .leaf").first()).toBeVisible();
  const stage = page.locator(".reader-stage");
  const panel = page.locator(".reader-panel");
  const settings = button(page, "Leseeinstellungen");
  const before = await stage.boundingBox();
  await settings.click();
  await expect(panel).toBeVisible();
  if (!before) throw Error("Missing book");
  expect(await stage.boundingBox()).toEqual(before);
  await readingTab(page, "Widgets").click();
  for (const width of [1024, 1366, 1920]) {
    await page.setViewportSize({ width, height: 768 });
    const bounds = await panel.boundingBox();
    if (!bounds) throw Error("Missing reader settings");
    expect(bounds.width).toBeGreaterThanOrEqual(512);
    expect(bounds.width).toBeLessThanOrEqual(736);
    expect(bounds.x + bounds.width).toBeCloseTo(width, 0);
    const book = await stage.boundingBox();
    if (!book) throw Error("Missing book");
    expect(book.width).toBe(before.width);
    expect(book.x).toBeCloseTo((width - book.width) / 2, 0);
    await expect(page.getByRole("tabpanel")).toHaveAccessibleName("Widgets");
    expect(
      await panel.getByRole("tablist").evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
    ).toBe(true);
    await expect(panel.locator(".reader-bar button")).toBeInViewport();
    if (width === 1366) await capture(page, "settings-de");
  }
  await page.setViewportSize({ width: 1280, height: 540 });
  await expect(panel.locator(".browse-tabs").last()).toBeVisible();
  await expect(readingTab(page, "Widgets")).toBeInViewport({ ratio: 0.99 });
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await button(page, "Im Buch suchen").click();
  await expect(panel).toHaveCSS("width", "384px");
});
test("global reader tabs fall back to layout when switching to fixed pages", async ({ page }) => {
  await page.goto("/#settings/reader");
  await readingTab(page, "Typography").click();
  await page.getByRole("combobox", { name: "Apply changes to" }).selectOption("PDF");
  await expect(readingTab(page, "Typography")).toHaveCount(0);
  await expect(page.getByRole("tabpanel")).toHaveAccessibleName("Layout");
  await expect(readingTab(page, "Speed reading")).toHaveCount(0);
  await expect(page.getByRole("slider", { name: "Zoom" })).toBeVisible();
  await page.goto("/#settings/controls");
  await expect(page.getByRole("combobox", { name: "Input device" })).toBeVisible();
  await expect(page.getByRole("tablist")).toHaveCount(0);
});
async function tapReadingArea(page: Page, fraction = 0.5) {
  const box = await page.locator(".reader-stage").boundingBox();
  if (!box) throw Error("Missing reading area");
  const x = box.x + box.width * fraction;
  const y = box.y + box.height / 2;
  if (test.info().project.use.hasTouch) await page.touchscreen.tap(x, y);
  else await page.mouse.click(x, y);
}

test("page turns work across the full reading area and after closing settings", async ({
  page,
}) => {
  await launch(page, "EPUB");
  const area = page.locator(".reading-area");
  const indicator = page.locator("[data-widget=page]");
  const edge = async (right: boolean) => {
    const box = await area.boundingBox();
    if (!box) throw Error("Missing reading area");
    const x = box.x + (right ? box.width - 14 : 14);
    const y = box.y + box.height / 2;
    if (test.info().project.use.hasTouch) await page.touchscreen.tap(x, y);
    else await page.mouse.click(x, y);
  };
  await edge(true);
  await expect(indicator).toHaveText("Page 2");
  await button(page, "Reading settings").click();
  if (test.info().project.name === "desktop") {
    await edge(false);
    await expect(page.locator(".reader-panel")).toBeHidden();
  } else await button(page, "Close").click();
  await edge(false);
  await expect(indicator).toHaveText("Page 1");
  await page.keyboard.press("ArrowRight");
  await expect(indicator).toHaveText("Page 2");
});

test("separate taps survive the double-tap delay and small wheel deltas add up", async ({
  page,
}) => {
  await launch(page, "EPUB");
  const indicator = page.locator("[data-widget=page]");
  const stage = page.locator(".reader-stage");
  const box = await stage.boundingBox();
  if (!box) throw Error("Missing reading area");
  for (const fraction of [0.35, 0.65]) {
    const x = box.x + box.width - 10;
    const y = box.y + box.height * fraction;
    if (test.info().project.use.hasTouch) await page.touchscreen.tap(x, y);
    else await page.mouse.click(x, y);
  }
  await expect(indicator).toHaveText("Page 3");
  await stage.evaluate((el) => {
    for (let i = 0; i < 5; i++)
      el.dispatchEvent(new WheelEvent("wheel", { bubbles: true, deltaY: -2 }));
  });
  await expect(indicator).toHaveText("Page 2");
  await page.mouse.dblclick(box.x + box.width - 10, box.y + box.height * 0.4);
  await expect(button(page, "Show controls")).toBeVisible();
  await button(page, "Show controls").click();
  await expect(indicator).toHaveText("Page 2");
});

test("page turns during a slow comic render keep the requested direction", async ({ page }) => {
  await prepareReader(page, "CBZ");
  await page.goto("/?holdPage#libraries/lib/id");
  await button(page, "Read CBZ").click();
  const canvas = page.locator("canvas[data-page]");
  await expect(canvas).toHaveAttribute("data-page", "1");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("body")).toHaveAttribute("data-requested", "2");
  await page.keyboard.press("ArrowRight");
  await page.evaluate(() => window.dispatchEvent(new Event("release-page")));
  await expect(canvas).toHaveAttribute("data-page", "3");
  await page.keyboard.press("ArrowLeft");
  await expect(page.locator(".reader-message[role=status]")).toBeVisible();
  await page.keyboard.press("ArrowRight");
  await page.evaluate(() => window.dispatchEvent(new Event("release-page")));
  await expect(page.locator(".reader-message[role=status]")).toHaveCount(0);
  await expect(canvas).toHaveAttribute("data-page", "3");
});

for (const format of ["EPUB", "PDF", "CBZ"]) {
  test(`horizontal touch swipes turn ${format} pages`, async ({ page }) => {
    await launch(page, format);
    const client = await page.context().newCDPSession(page);
    const box = await page.locator(".reader-stage").boundingBox();
    if (!box) throw Error("Missing reading area");
    const y = box.y + box.height / 2;
    for (let i = 0; i < 6; i++) {
      await client.send("Input.dispatchTouchEvent", {
        type: i === 0 ? "touchStart" : "touchMove",
        touchPoints: [{ x: box.x + box.width * (0.8 - 0.1 * i), y }],
      });
    }
    await client.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await client.detach();
    if (format === "EPUB") await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
    else await expect(page.locator("canvas[data-page]")).toHaveAttribute("data-page", "2");
  });
}

test("hide both reader bars on open and toggle them from the center zone", async ({ page }) => {
  await launch(page, "EPUB");
  const header = page.locator(".reader-shell > .reader-bar");
  const footer = page.locator(".reader-footer");
  const bar = page.getByRole("progressbar", { name: "Book progress" });
  const stage = page.locator(".reader-stage");
  const setting = page.getByLabel("Hide header and footer when reading");
  const center = page.getByRole("combobox", { name: "Tap center" });
  await expect(header).toBeVisible();
  await expect(footer).toBeVisible();
  await button(page, "Reading settings").click();
  await readingTab(page, "Controls").click();
  await center.selectOption("contents");
  await setting.check();
  await expect(center).toBeDisabled();
  await button(page, "Close").click();
  await expect(header).toBeHidden();
  await expect(footer).toBeHidden();
  await expect(button(page, "Show controls")).toBeHidden();
  await expect(bar).toHaveAttribute("data-position", "footer");
  await expect(bar.locator(".chapter-markers")).toBeVisible();
  const hiddenBounds = await stage.boundingBox();
  const bottom = await bar.evaluate((el) => el.getBoundingClientRect().bottom);
  expect(bottom).toBeCloseTo(page.viewportSize()?.height ?? 0, 0);
  const initial = Number(await bar.getAttribute("aria-valuenow"));
  await tapReadingArea(page, 0.95);
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await expect
    .poll(async () => Number(await bar.getAttribute("aria-valuenow")))
    .toBeGreaterThan(initial);
  const progress = await bar.getAttribute("aria-valuenow");
  await expect(header).toBeHidden();
  await capture(page, "progress-hidden-menus");
  const leaf = page.locator(".reader-stage .leaf").first();
  const bounds = await leaf.boundingBox();
  await tapReadingArea(page);
  await expect(header).toBeVisible();
  expect(await leaf.boundingBox()).toEqual(bounds);
  await expect(footer).toBeVisible();
  expect(await stage.boundingBox()).toEqual(hiddenBounds);
  expect(await bar.evaluate((el) => el.getBoundingClientRect().top)).toBeCloseTo(
    await footer.evaluate((el) => el.getBoundingClientRect().top),
    0,
  );
  await tapReadingArea(page);
  await expect(footer).toBeHidden();
  await expect(bar).toHaveAttribute("aria-valuenow", progress ?? "");
  expect(await stage.boundingBox()).toEqual(hiddenBounds);
  expect(await leaf.boundingBox()).toEqual(bounds);
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await page.keyboard.press("Escape");
  await button(page, "Back to book details").click();
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(page.locator(".reader-stage .leaf").first()).toBeVisible();
  await expect(header).toBeHidden();
  await expect(footer).toBeHidden();
  await expect(bar).toBeVisible();
  await tapReadingArea(page);
  await button(page, "Reading settings").click();
  await readingTab(page, "Controls").click();
  await setting.uncheck();
  await expect(center).toHaveValue("contents");
  await expect(center).toBeEnabled();
  await button(page, "Close").click();
  await expect(header).toBeVisible();
  await expect(footer).toBeVisible();
});

test("German global widget settings allow independent choices in each zone", async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await page.goto("/#settings/reader");
  await readingTab(page, "Widgets").click();
  await button(page, "Unten rechts").click();
  const battery = page.getByRole("checkbox", { name: "Akku", exact: true });
  await battery.check();
  await page.getByLabel("Restzeit im Buch", { exact: true }).check();
  await capture(page, "widgets-de");
  await button(page, "Oben links").click();
  await expect(battery).not.toBeChecked();
  await button(page, "Unten rechts").click();
  await expect(battery).toBeChecked();
  await button(page, "Overlay").click();
  await expect(page.getByLabel("Overlay bei ausgeblendeten Menüs anzeigen")).not.toBeChecked();
  await expect(button(page, "Oben rechts")).toHaveAttribute("aria-pressed", "true");
  await expect(battery).toBeChecked();
  await button(page, "Menüleisten").click();
  await expect(button(page, "Unten rechts")).toHaveAttribute("aria-pressed", "true");
  const panel = page.getByRole("tabpanel");
  expect(await panel.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
});

test("reading settings hide footer progress without moving the page", async ({ page }) => {
  await launch(page, "EPUB");
  await button(page, "Next page").click();
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  const bar = page.locator(".reading-progress");
  const stage = page.locator(".reader-stage");
  await expect(bar).toHaveAttribute("data-position", "footer");
  await expect(bar.locator(".chapter-markers")).toBeVisible();
  const before = await stage.boundingBox();
  const progress = await bar.getAttribute("aria-valuenow");
  await button(page, "Reading settings").click();
  await expect(page.getByRole("tabpanel", { name: "Layout" })).toBeVisible();
  await capture(page, "settings-no-progress");
  await expect(bar).toBeHidden();
  expect(await stage.boundingBox()).toEqual(before);
  await readingTab(page, "Typography").click();
  await expect(bar).toBeHidden();
  await button(page, "Close").click();
  await expect(bar.locator(".chapter-markers")).toBeVisible();
  await expect(bar).toHaveAttribute("aria-valuenow", progress ?? "");
  expect(await stage.boundingBox()).toEqual(before);
  await button(page, "Reading tools").click();
  await button(page, "Customize menu").click();
  await expect(bar).toBeHidden();
  await button(page, "Close").click();
  await expect(bar).toBeVisible();
});

test("the progress bar follows each screen edge and survives hidden menus", async ({ page }) => {
  await launch(page, "EPUB");
  const openSettings = async () => {
    await button(page, "Reading settings").click();
    await readingTab(page, "Widgets").click();
    await button(page, "Progress bar").click();
  };
  await openSettings();
  const position = page.getByLabel("Bar position");
  const bar = page.locator(".reading-progress");
  const markers = bar.locator(".chapter-markers");
  await expect(position).toHaveValue("footer");
  const viewport = page.viewportSize();
  if (!viewport) throw Error("Missing viewport");
  const { width, height } = viewport;
  for (const edge of ["top", "bottom", "left", "right"]) {
    await position.selectOption(edge);
    await expect(bar).toBeHidden();
    await button(page, "Close").click();
    await expect(bar).toBeVisible();
    await expect(bar).toHaveAttribute("data-position", edge);
    const vertical = edge === "left" || edge === "right";
    expect(await bar.boundingBox()).toEqual({
      x: edge === "right" ? width - 4 : 0,
      y: edge === "bottom" ? height - 4 : 0,
      width: vertical ? 4 : width,
      height: vertical ? height : 4,
    });
    await expect(markers).toHaveCSS("background-image", /repeating-linear-gradient.*50%/);
    await openSettings();
    await expect(bar).toBeHidden();
  }
  await expect(bar).toHaveCSS("pointer-events", "none");
  await page.getByLabel("Mark chapter starts").uncheck();
  await expect(markers).toHaveCount(0);
  await page.getByLabel("Mark chapter starts").check();
  await capture(page, "progress-settings");
  await readingTab(page, "Controls").click();
  await page.getByLabel("Hide header and footer when reading").check();
  await button(page, "Close").click();
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(bar).toHaveAttribute("data-position", "right");
  await expect(markers).toBeVisible();
  await expect(page.locator(".reader-footer")).toBeHidden();
  await tapReadingArea(page);
  await button(page, "Next chapter").click();
  await expect
    .poll(async () => Number(await bar.getAttribute("aria-valuenow")))
    .toBeGreaterThanOrEqual(50);
  await openSettings();
  await page.getByLabel("Show progress for").selectOption("chapter");
  await expect(bar).toBeHidden();
  await button(page, "Close").click();
  await expect(bar).toHaveAccessibleName("Chapter progress");
  await expect(markers).toHaveCount(0);
  await expect(bar).toHaveAttribute("aria-valuenow", "0");
  await openSettings();
  await position.selectOption("off");
  await button(page, "Close").click();
  await expect(bar).toHaveCount(0);
});

test("fixed pages use book progress without chapter markers", async ({ page }) => {
  await launch(page, "CBZ");
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  await button(page, "Progress bar").click();
  await page.getByLabel("Bar position").selectOption("bottom");
  const bar = page.locator(".reading-progress");
  await expect(bar).toBeHidden();
  await expect(bar.locator(".chapter-markers")).toHaveCount(0);
  await page.getByLabel("Show progress for").selectOption("chapter");
  await button(page, "Close").click();
  await expect(bar).toHaveAccessibleName("Book progress");
  await expect(bar).toHaveAttribute("aria-valuenow", "33.3");
});

test("the title uses free space and the optional overlay stays compact without moving the page", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?widgetSample#libraries/lib/id");
  await button(page, "Read EPUB").click();
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  await button(page, "Top right").click();
  await page.getByLabel("Current time", { exact: true }).check();
  await page.getByLabel("Battery", { exact: true }).check();
  await button(page, "Close").click();
  const title = page.locator("[data-widget=title]");
  const clock = page.locator("[data-widget=clock]");
  const battery = page.locator("[data-widget=battery]");
  await expect(battery).toHaveText("99%");
  const textBox = await title.boundingBox();
  const timeBox = await clock.boundingBox();
  if (!textBox || !timeBox) throw Error("Missing reader widgets");
  expect(textBox.width).toBeGreaterThan((page.viewportSize()?.width ?? 0) * 0.6);
  expect(timeBox.x - textBox.x - textBox.width).toBeGreaterThanOrEqual(6);
  expect(timeBox.x - textBox.x - textBox.width).toBeLessThan(12);
  await capture(page, "title-width");
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  await button(page, "Overlay").click();
  const enabled = page.getByLabel("Show overlay when menus are hidden");
  await expect(enabled).not.toBeChecked();
  await enabled.check();
  await expect(page.getByText(/Tap the center of the page to switch/)).toBeVisible();
  await capture(page, "overlay-settings");
  await readingTab(page, "Controls").click();
  await page.getByLabel("Hide header and footer when reading").check();
  await button(page, "Close").click();
  await page.reload();
  await button(page, "Read EPUB").click();
  const overlay = page.locator(".widget-row.overlay [data-zone=topRight]");
  await expect(overlay.locator("span")).toHaveText(["99%", /\d+:\d+/, "1 / 2"]);
  await expect(overlay).toHaveCSS("pointer-events", "none");
  await expect(page.locator('.reading-progress[data-position="footer"]')).toBeVisible();
  const box = await overlay.boundingBox();
  if (!box) throw Error("Missing overlay");
  expect(box.width).toBeLessThan(220);
  const corner = button(page, "Add bookmark");
  await expect(corner).toBeInViewport({ ratio: 1 });
  const cornerBox = await corner.boundingBox();
  if (!cornerBox) throw Error("Missing bookmark corner");
  expect(cornerBox.y).toBe(0);
  expect(box.x + box.width).toBeLessThanOrEqual(cornerBox.x);
  await corner.click();
  await expect(button(page, "Show saved bookmark")).toBeVisible();
  await capture(page, "overlay");
  const stage = page.locator(".reader-stage");
  // Widgets can appear before the EPUB renderer applies the text column width.
  await expect(stage.locator(".leaf").first()).toBeVisible();
  const before = await stage.boundingBox();
  await tapReadingArea(page);
  await expect(title).toBeVisible();
  await expect(overlay).toHaveCount(0);
  expect(await stage.boundingBox()).toEqual(before);
  await capture(page, "overlay-bars");
  await tapReadingArea(page);
  await expect(overlay).toBeVisible();
  expect(await stage.boundingBox()).toEqual(before);
  await page.keyboard.press("Escape");
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  await button(page, "Overlay").click();
  await enabled.uncheck();
  await button(page, "Close").click();
  await tapReadingArea(page);
  await expect(page.locator(".reader-footer")).toBeHidden();
  await expect(page.locator(".widget-row.overlay")).toHaveCount(0);
});

test("six widget zones have independent checklists and keep their positions across reload", async ({
  page,
}) => {
  await launch(page, "EPUB");
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  const zones = page.getByRole("group", { name: "Widget zone" });
  await expect(zones.getByRole("button")).toHaveCount(6);
  const check = (name: string) => page.getByRole("checkbox", { name, exact: true });
  await expect(check("Book title")).toBeChecked();
  await expect(page.locator("[data-widget=page]")).toBeVisible();
  await capture(page, "widget-settings");
  await button(page, "Top center").click();
  await check("Current time").check();
  await button(page, "Top right").click();
  await check("Total pages").check();
  await button(page, "Bottom left").click();
  await check("Chapter time left").check();
  await button(page, "Bottom right").click();
  await check("Book time left").check();
  await check("Current time").check();
  await button(page, "Bottom center").click();
  await expect(check("Current time")).not.toBeChecked();
  await expect(check("Book progress")).toBeChecked();
  await expect(check("Current page")).toBeChecked();
  await button(page, "Close").click();
  const widget = (zone: string, value: string) =>
    page.locator(`[data-zone="${zone}"] [data-widget="${value}"]`);
  await expect(widget("topLeft", "title")).toBeVisible();
  await expect(widget("topCenter", "clock")).toBeVisible();
  await expect(widget("topRight", "pages")).toHaveText(/^\d+$/);
  await expect(widget("bottomLeft", "chapterTime")).toContainText("≈");
  await expect(widget("bottomCenter", "pages")).toHaveText(/^\/ \d+$/);
  await expect(widget("bottomRight", "bookTime")).toContainText("≈");
  await expect(widget("bottomRight", "clock")).toBeVisible();
  await capture(page, "widget-zones");
  for (const row of ["top", "bottom"]) {
    const boxes = await page
      .locator(`[data-widget-row="${row}"] > div`)
      .evaluateAll((els) => els.map((el) => el.getBoundingClientRect().x + el.clientWidth / 2));
    if (boxes[1] === undefined) throw Error("Missing center zone");
    expect(boxes[0]).toBeLessThan(boxes[1]);
    expect(boxes[1]).toBeCloseTo((page.viewportSize()?.width ?? 0) / 2, -1);
    expect(boxes[2]).toBeGreaterThan(boxes[1]);
  }
  await button(page, "Back to book details").click();
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(widget("bottomRight", "clock")).toBeVisible();
  await button(page, "Reading settings").click();
  await readingTab(page, "Widgets").click();
  await button(page, "Top center").click();
  await check("Current time").uncheck();
  await button(page, "Overlay").click();
  await check("Show overlay when menus are hidden").check();
  await check("Current time").uncheck();
  await button(page, "Bottom right").click();
  await check("Current time").check();
  await page.getByText("Widget appearance", { exact: true }).click();
  await page.getByRole("combobox", { name: "Widget", exact: true }).selectOption("clock");
  await button(page, "Reset appearance").click();
  await expect(check("Current time")).toBeChecked();
  await button(page, "Close").click();
  await expect(widget("topCenter", "clock")).toHaveCount(0);
  await expect(widget("bottomRight", "clock")).toBeVisible();
  await button(page, "Reading settings").click();
  await readingTab(page, "Controls").click();
  await page.getByLabel("Hide header and footer when reading").check();
  await button(page, "Close").click();
  await expect(page.locator(".widget-row.overlay [data-widget=clock]")).toBeVisible();
  await expect(page.locator(".widget-row.overlay [data-widget=bookTime]")).toHaveCount(0);
  await tapReadingArea(page);
  await expect(page.locator(".reader-footer")).toBeVisible();
  await expect(widget("bottomRight", "clock")).toHaveCount(1);
});
test("app fullscreen persists and reader overrides restore the shell on exit", async ({ page }) => {
  await prepareReader(page, "EPUB");
  await page.goto("/#settings/appearance");
  const shell = page.getByRole("checkbox", { name: "Fullscreen app" });
  const screen = page.locator("body");
  await expect(shell).not.toBeChecked();
  await shell.check();
  await expect(screen).toHaveAttribute("data-screen", /"token":null.*"full":true/);
  await page.reload();
  await expect(shell).toBeChecked();
  await expect(screen).toHaveAttribute("data-screen", /"full":true/);
  await page.goto("/#libraries/lib/id");
  const read = button(page, "Read EPUB");
  await read.click();
  await expect(screen).toHaveAttribute("data-screen", /"token":".*".*"full":true/);
  await button(page, "Reading settings").click();
  await readingTab(page, "Screen").click();
  const setting = page.getByLabel("Fullscreen while reading");
  await expect(
    page.getByLabel("Show status and navigation bars with menus in fullscreen"),
  ).toHaveCount(0);
  await expect(setting).toHaveValue("appScreen");
  await setting.selectOption("windowed");
  await expect(screen).toHaveAttribute("data-screen", /"full":false/);
  await button(page, "Close").click();
  await button(page, "Back to book details").click();
  await expect(screen).toHaveAttribute("data-screen", /"token":null.*"full":true/);
  await page.reload();
  await read.click();
  await expect(screen).toHaveAttribute("data-screen", /"full":false/);
  await button(page, "Reading tools").click();
  await button(page, "Fullscreen").click();
  await expect(screen).toHaveAttribute("data-screen", /"full":true/);
  await button(page, "Close").click();
  await page.keyboard.press("Escape");
  await expect(screen).toHaveAttribute("data-screen", /"full":false/);
  await button(page, "Back to book details").click();
  await page.goto("/#settings/appearance");
  await expect(shell).toBeChecked();
  await page.keyboard.press("Escape");
  await expect(shell).not.toBeChecked();
  await expect(screen).toHaveAttribute("data-screen", /"full":false/);
});

test("Android fullscreen can show system bars with menus without repaginating", async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "userAgent", { value: "Android" });
    if (!localStorage.getItem("strigis.reading.v1"))
      localStorage.setItem("strigis.reading.v1", JSON.stringify({ controls: { hideBars: true } }));
  });
  await launch(page, "EPUB");
  const screen = page.locator("body");
  const stage = page.locator(".reader-stage");
  const option = page.getByLabel("Show status and navigation bars with menus in fullscreen");
  const settings = async () => {
    await button(page, "Reading settings").click();
    await readingTab(page, "Screen").click();
  };
  await tapReadingArea(page);
  await settings();
  await expect(option).not.toBeChecked();
  await page.getByLabel("Fullscreen while reading").selectOption("fullscreen");
  await expect(screen).toHaveAttribute("data-screen", /"full":true.*"menuInsets":false/);
  await page.evaluate(() => {
    const style = document.documentElement.style;
    style.setProperty("--android-top", "28px");
    style.setProperty("--android-bottom", "48px");
    style.setProperty("--android-right", "16px");
  });
  await option.check();
  await expect(screen).toHaveAttribute("data-screen", /"full":false.*"menuInsets":true/);
  await capture(page, "system-bars-settings");
  await button(page, "Close").click();
  const header = page.locator(".reader-shell > .reader-bar");
  const footer = page.locator(".reader-footer .reader-bar");
  const viewport = page.viewportSize();
  if (!viewport) throw Error("Missing viewport");
  const back = await button(page, "Back to book details").boundingBox();
  const navigation = await footer.boundingBox();
  if (!back || !navigation) throw Error("Missing controls");
  expect(back.y).toBeGreaterThanOrEqual(28);
  expect(navigation.y + navigation.height).toBeLessThanOrEqual(viewport.height - 48);
  expect(navigation.x + navigation.width).toBeLessThanOrEqual(viewport.width - 16);
  await button(page, "Next page").click();
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  const before = await stage.boundingBox();
  const sheet = await stage.locator(".leaf").first().elementHandle();
  await tapReadingArea(page);
  await expect(header).toBeHidden();
  await expect(screen).toHaveAttribute("data-screen", /"full":true.*"menuInsets":true/);
  expect(await stage.boundingBox()).toEqual(before);
  await tapReadingArea(page);
  await expect(screen).toHaveAttribute("data-screen", /"full":false.*"menuInsets":true/);
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  expect(await stage.boundingBox()).toEqual(before);
  expect(await sheet?.evaluate((el) => el.isConnected)).toBe(true);
  await page.evaluate(() => {
    delete document.body.dataset.screen;
    window.dispatchEvent(new Event("readerResume"));
  });
  await expect(screen).toHaveAttribute("data-screen", /"full":false.*"menuInsets":true/);
  await button(page, "Back to book details").click();
  await expect(screen).toHaveAttribute("data-screen", /"token":null.*"full":false/);
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(screen).toHaveAttribute("data-screen", /"full":true.*"menuInsets":true/);
  await tapReadingArea(page);
  await settings();
  await expect(option).toBeChecked();
  await page.getByLabel("Fullscreen while reading").selectOption("windowed");
  await expect(screen).toHaveAttribute("data-screen", /"full":false.*"menuInsets":false/);
  await button(page, "Close").click();
  await tapReadingArea(page);
  await expect(header).toBeHidden();
  await expect(screen).toHaveAttribute("data-screen", /"full":false.*"menuInsets":false/);
});

test("reader-only fullscreen survives reopening without hiding the app bars", async ({ page }) => {
  await prepareReader(page, "EPUB");
  await page.goto("/#settings/reader");
  await readingTab(page, "Screen").click();
  await page.getByLabel("Fullscreen while reading").selectOption("fullscreen");
  await page.goto("/#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const screen = page.locator("body");
  await expect(screen).toHaveAttribute("data-screen", /"full":true/);
  await page.keyboard.press("Escape");
  await expect(screen).toHaveAttribute("data-screen", /"full":false/);
  await button(page, "Back to book details").click();
  await button(page, "Read EPUB").click();
  await expect(screen).toHaveAttribute("data-screen", /"full":true/);
  await button(page, "Back to book details").click();
  await expect(screen).toHaveAttribute("data-screen", /"token":null.*"full":false/);
});

test("custom profile, widget placement, focus mode and native fullscreen lifecycle", async ({
  page,
}) => {
  await launch(page, "EPUB");
  await button(page, "Reading settings").click();
  await readingTab(page, "Colors").click();
  await button(page, "Sepia").click();
  await expect(page.locator(".reader-stage")).toHaveCSS("background-color", "rgb(245, 229, 196)");
  await readingTab(page, "My profiles").click();
  await page.getByRole("textbox", { name: "Profile name" }).fill("After dinner");
  await button(page, "Save profile").click();
  await readingTab(page, "Colors").click();
  await button(page, "Dark").click();
  await readingTab(page, "My profiles").click();
  await button(page, "After dinner").click();
  await readingTab(page, "Colors").click();
  await capture(page, "colors");
  await readingTab(page, "Widgets").click();
  await button(page, "Top center").click();
  await page.getByLabel("Current time", { exact: true }).check();
  await page.getByLabel("Battery", { exact: true }).check();
  await button(page, "Close").click();
  await expect(page.locator("[data-zone=topCenter] [data-widget=clock]")).toBeVisible();
  await expect(page.locator("[data-widget=battery]")).toHaveCount(0);
  await page.keyboard.press("f");
  await expect(button(page, "Reading settings")).toBeHidden();
  await expect(page.locator('.reading-progress[data-position="footer"]')).toBeVisible();
  await button(page, "Show controls").click();
  await button(page, "Reading tools").click();
  await button(page, "Fullscreen").click();
  await expect(page.locator("body")).toHaveAttribute("data-screen", /"full":true/);
  await button(page, "Close").click();
  await button(page, "Back to book details").click();
  await expect(page.locator("body")).toHaveAttribute("data-screen", /"full":false/);
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(page.locator(".reader-stage")).toHaveCSS("background-color", "rgb(245, 229, 196)");
  await expect(page.locator("[data-zone=topCenter] [data-widget=clock]")).toBeVisible();
});
test("RSVP retains the exact word across close and reopen", async ({ page }) => {
  await launch(page, "EPUB");
  await page.keyboard.press("r");
  await expect(page.locator(".flash")).toHaveText("Departure");
  await expect(page.locator('.reading-progress[data-position="footer"]')).toBeHidden();
  await button(page, "Next passage").click();
  await button(page, "Next passage").click();
  await expect(page.locator(".flash")).toHaveText("0.");
  await capture(page, "rapid");
  await button(page, "Stop").click();
  await button(page, "Back to book details").click();
  await button(page, "Read EPUB").click();
  await expect(page.locator(".reader-stage .leaf")).toBeVisible();
  await page.keyboard.press("r");
  await expect(page.locator(".flash")).toHaveText("0.");
  await button(page, "Play").click();
  await expect(page.locator(".flash")).not.toHaveText("0.");
  await button(page, "Pause").click();
  await button(page, "Stop").click();
  await expect(page.locator(".player")).toHaveCount(0);
});
test("EPUB book CSS can be ignored and restored without changing text anchors", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?bookCss#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const leaf = page.locator(".reader-stage .leaf").first();
  const paragraph = leaf.locator("p").first();
  const end = leaf.getByText("End", { exact: true });
  const toggle = page.getByLabel("Ignore book CSS");
  const verify = async () => {
    await expect(paragraph).toHaveCSS("text-align", "center");
    await expect(paragraph.getByText("wind", { exact: true })).toHaveCSS("font-style", "italic");
    await expect(end).toHaveAttribute("data-start", "16");
    await expect(leaf.locator("p").last()).toHaveCSS("text-align", "right");
  };
  await verify();
  await paragraph.evaluate((el) => {
    const range = document.createRange();
    range.selectNodeContents(el);
    window.getSelection()?.removeAllRanges();
    window.getSelection()?.addRange(range);
  });
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await button(page, "Annotation").click();
  await page.getByLabel("Note text").fill("Across styles");
  await page.getByLabel("Highlight color").selectOption("mint");
  await button(page, "Save").click();
  await expect(page.locator(".notebook article blockquote")).toHaveText("Sea wind today.");
  await button(page, "Close").click();
  const highlighted = () =>
    page.evaluate(() => Array.from(CSS.highlights.get("mint") ?? [])[0]?.toString());
  await expect.poll(highlighted).toBe("Sea wind today.");
  await button(page, "Reading settings").click();
  await toggle.check();
  await button(page, "Close").click();
  await expect(paragraph).not.toHaveCSS("text-align", "center");
  await expect(paragraph).toHaveText("Sea wind today.");
  await expect(paragraph.locator("span")).toHaveCount(0);
  await expect.poll(highlighted).toBe("Sea wind today.");
  await expect(end).toHaveAttribute("data-start", "16");
  await expect(end).toHaveCSS("font-weight", "700");
  await page.reload();
  await button(page, "Read EPUB").click();
  await button(page, "Reading settings").click();
  await expect(toggle).toBeChecked();
  await toggle.uncheck();
  await button(page, "Close").click();
  await verify();
});
test("EPUB heading ornaments use bounded book widths and respect the CSS switch", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated&ornaments#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const leaf = page.locator(".reader-stage .leaf").first();
  const icons = leaf.locator("h2 canvas");
  const verify = async () => {
    await expect(leaf.locator(".heading-ornament")).toHaveCount(2);
    await expect(leaf.getByText("New day")).toHaveAttribute("data-start", "2");
    const sizes = await icons.evaluateAll((images) =>
      images.map((image) => {
        const box = image.getBoundingClientRect();
        const heading = image.closest("h2");
        return {
          width: box.width,
          height: box.height,
          line: heading?.getBoundingClientRect().width || 0,
          em: Number.parseFloat(getComputedStyle(image).fontSize),
        };
      }),
    );
    for (const [i, percent, aspect] of [
      [0, 0.15, 1],
      [1, 0.24, 314 / 191],
    ] as const) {
      const size = sizes[i];
      if (!size) throw Error("Missing ornament");
      expect(size.width).toBeCloseTo(Math.min(size.line * percent, 4 * size.em * aspect), 1);
      expect(size.width / size.height).toBeCloseTo(aspect, 2);
      expect(size.height).toBeGreaterThan(size.em);
    }
    await expect(leaf.locator("p canvas")).not.toHaveClass(/heading-ornament/);
  };
  await verify();
  await button(page, "Reading settings").click();
  await page.getByLabel("Ignore book CSS").check();
  await button(page, "Close").click();
  await expect(leaf.locator(".heading-ornament")).toHaveCount(0);
  await expect(leaf.getByText("New day")).toHaveAttribute("data-start", "2");
  await button(page, "Reading settings").click();
  await page.getByLabel("Ignore book CSS").uncheck();
  await page.getByLabel("Fit images to the reading area").check();
  await button(page, "Close").click();
  await verify();
});
test("EPUB chapter image size scales only heading images and survives reopening", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated&ornaments#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const leaf = page.locator(".reader-stage .leaf").first();
  const square = leaf.locator("h2 canvas").first();
  const wide = leaf.locator("h2 canvas").last();
  const glyph = leaf.locator("p canvas");
  const slider = page.getByRole("slider", { name: "Image size in chapter headings" });
  const width = (image: typeof square) => image.evaluate((c) => c.getBoundingClientRect().width);
  const original = [await width(square), await width(wide), await width(glyph)] as const;
  const verify = async (scale: number) => {
    await expect.poll(() => width(square)).toBeCloseTo(original[0] * scale, 1);
    expect(await width(wide)).toBeCloseTo(original[1] * scale, 1);
    expect(await width(glyph)).toBe(original[2]);
    await expect(leaf.getByText("New day")).toHaveAttribute("data-start", "2");
  };
  await button(page, "Reading settings").click();
  await expect(slider).toHaveValue("100");
  await slider.press("End");
  await button(page, "Close").click();
  await verify(2);
  await page.reload();
  await button(page, "Read EPUB").click();
  await verify(2);
  await button(page, "Reading settings").click();
  await expect(slider).toHaveValue("200");
  await slider.press("Home");
  await button(page, "Close").click();
  await verify(0.5);
  await button(page, "Reading settings").click();
  await page.getByLabel("Ignore book CSS").check();
  await button(page, "Close").click();
  await expect(leaf.locator(".heading-ornament")).toHaveCount(0);
  const headingSize = await leaf
    .locator("h2")
    .first()
    .evaluate((h) => parseFloat(getComputedStyle(h).fontSize));
  expect(await width(square)).toBeCloseTo(headingSize / 2, 1);
});
test("EPUB heading icons, glyphs and logos stay small even with image fitting", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated&glyphs#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const leaf = page.locator(".reader-stage .leaf").first();
  const verify = async () => {
    const icon = leaf.locator("h2 canvas");
    const glyphs = leaf.locator("p .inline-icon canvas");
    const logo = leaf.locator(".ornament canvas");
    await expect(icon).toHaveAttribute("height", "256");
    await expect(glyphs).toHaveCount(2);
    await expect(logo).toBeInViewport({ ratio: 1 });
    await expect(leaf.getByText("Following text")).toBeInViewport();
    const heading = leaf.getByText("A new chapter");
    await expect(heading).toHaveAttribute("data-start", "2");
    const title = await heading.boundingBox();
    const marker = await icon.boundingBox();
    const glyph = await glyphs.first().boundingBox();
    const brand = await logo.boundingBox();
    if (!title || !marker || !glyph || !brand) throw Error("missing image or title");
    expect(marker.x + marker.width).toBeLessThanOrEqual(title.x);
    expect(Math.abs(marker.y - title.y)).toBeLessThan(title.height / 2);
    expect(marker.height).toBeLessThanOrEqual(title.height);
    expect(glyph.width).toBeLessThan(glyph.height);
    expect(glyph.height).toBeLessThan(marker.height);
    expect(brand.width).toBeLessThanOrEqual(150);
    expect(brand.width).toBeGreaterThan(marker.width);
    await expect(leaf.locator(".illustration")).toHaveCount(0);
  };
  await verify();
  await button(page, "Reading settings").click();
  await page.getByLabel("Fit images to the reading area").check();
  await button(page, "Close").click();
  await expect(page.locator(".reader-stage")).toHaveClass(/fit-images/);
  await verify();
  await capture(page, "inline-icons");
});
test("EPUB cover fits the reading area and opens a separate zoomable image viewer", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated&coverOnly#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const cover = page.locator(".leaf canvas");
  const stage = page.locator(".reader-stage");
  const viewer = page.getByRole("dialog", { name: "Image viewer" });
  await expect(cover).toHaveAttribute("height", "440");
  await expect(cover).not.toHaveAttribute("role", "button");
  await button(page, "Reading settings").click();
  const fit = page.getByLabel("Fit images to the reading area");
  const enlarge = page.getByLabel("Enlarge images on click or tap");
  await expect(fit).not.toBeChecked();
  await expect(enlarge).not.toBeChecked();
  await fit.check();
  await expect(cover).not.toHaveAttribute("role", "button");
  await enlarge.check();
  await button(page, "Close").click();
  await expect(cover).toHaveAttribute("role", "button");
  await expect(cover).toBeInViewport({ ratio: 0.99 });
  const size = await cover.evaluate((el: HTMLCanvasElement) => {
    const box = el.getBoundingClientRect();
    const leaf = el.closest("article") as HTMLElement;
    return {
      ratio: box.width / box.height,
      aspect: el.width / el.height,
      fraction: Math.max(box.width / leaf.clientWidth, box.height / leaf.clientHeight),
      pages: leaf.scrollWidth / leaf.clientWidth,
    };
  });
  expect(size.ratio).toBeCloseTo(size.aspect, 2);
  expect(size.fraction).toBeGreaterThan(0.86);
  expect(size.pages).toBe(1);
  await capture(page, "cover-fit");
  await tapReadingArea(page);
  await expect(viewer).toBeVisible();
  const image = viewer.getByRole("img", { name: "The coast" });
  await expect(image).toBeInViewport({ ratio: 0.99 });
  const width = await image.evaluate((el) => el.clientWidth);
  await capture(page, "image-viewer");
  await button(page, "Zoom in").click();
  expect(await image.evaluate((el) => el.clientWidth)).toBeGreaterThan(width * 1.4);
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Escape");
  // The dialog loses its accessible role before the queued close event unmounts it.
  await expect(page.locator(".image-viewer")).toHaveCount(0);
  await expect(cover).toBeFocused();
  await cover.press("Enter");
  await expect(viewer).toBeVisible();
  await button(page, "Close").click();
  await expect(viewer).toHaveCount(0);
  await button(page, "Back to book details").click();
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(stage).toHaveClass(/fit-images/);
  await expect(cover).toHaveAttribute("role", "button");
  await button(page, "Reading settings").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("scroll");
  await enlarge.uncheck();
  await button(page, "Close").click();
  await expect(stage).toHaveClass(/scroll/);
  await expect(cover).toBeInViewport({ ratio: 0.99 });
  await cover.click();
  await expect(viewer).toHaveCount(0);
});
test("fitted illustration between paragraphs has its own page and preserves page turns", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated#libraries/lib/id");
  await button(page, "Read EPUB").click();
  await button(page, "Reading settings").click();
  await page.getByLabel("Fit images to the reading area").check();
  await button(page, "Close").click();
  await button(page, "Next page").click();
  const illustration = page.locator(".leaf canvas");
  await expect(illustration).toHaveAttribute("height", "440");
  await expect(illustration).toBeInViewport({ ratio: 0.99 });
  await button(page, "Next page").click();
  await expect(page.locator(".leaf p").filter({ hasText: "Finish" })).toBeInViewport();
  await button(page, "Previous page").click();
  await expect(illustration).toHaveAttribute("height", "440");
  await expect(illustration).toBeInViewport({ ratio: 0.99 });
});
test("the image viewer keeps hidden reader controls reachable", async ({ page }) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?illustrated&coverOnly#libraries/lib/id");
  await button(page, "Read EPUB").click();
  await button(page, "Reading settings").click();
  await page.getByLabel("Enlarge images on click or tap").check();
  await readingTab(page, "Controls").click();
  await page.getByLabel("Hide header and footer when reading").check();
  await button(page, "Close").click();
  // Measure a fresh page after the one-time switch from permanent to overlay bars.
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(page.locator(".reader-footer")).toBeHidden();
  const cover = button(page, "The coast");
  await expect(cover).toBeVisible();
  const image = await cover.elementHandle();
  const bounds = await image.boundingBox();
  await cover.click();
  await button(page, "Show controls").click();
  await expect(page.locator(".reader-footer")).toBeVisible();
  await expect(page.locator(".image-viewer")).toHaveCount(0);
  expect(await image.boundingBox()).toEqual(bounds);
});
test("CBZ uses its existing page fit and can open a page in the image viewer", async ({ page }) => {
  await launch(page, "CBZ");
  await button(page, "Reading settings").click();
  await expect(page.getByLabel("Fit images to the reading area")).toHaveCount(0);
  await page.getByLabel("Enlarge images on click or tap").check();
  await button(page, "Close").click();
  await tapReadingArea(page);
  const viewer = page.getByRole("dialog", { name: "Image viewer" });
  await expect(viewer).toBeVisible();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Escape");
  await expect(viewer).toHaveCount(0);
  await expect(page.locator("canvas[data-page='1']")).toBeVisible();
});
async function illustratedBook(page: Page, broken = false) {
  await prepareReader(page, "EPUB");
  await page.goto(`/?illustrated${broken ? "&broken" : ""}#libraries/lib/id`);
  await button(page, "Read EPUB").click();
  await expect(page.locator(".leaf")).toBeVisible();
  await page.keyboard.press("r");
  await expect(page.locator(".flash")).toHaveText("Start");
}
test("word display pauses on illustrations, tables and preformatted passages", async ({ page }) => {
  await illustratedBook(page);
  await button(page, "Play").click();
  const image = page.locator(".rapid-visual canvas");
  await expect(image).toHaveAttribute("height", "440");
  await expect(image).toHaveAccessibleName("The coast");
  await expect(button(page, "Play")).toBeVisible();
  await capture(page, "illustration");
  await button(page, "Play").click();
  await expect(page.getByRole("table", { name: "Ferry schedule" })).toBeVisible();
  await expect(page.getByRole("columnheader")).toHaveText(["Harbour", "Departure"]);
  await expect(page.getByRole("cell")).toHaveText(["Port North", "09:15", "White Bay", "12:30"]);
  await expect(button(page, "Play")).toBeVisible();
  await capture(page, "table");
  await button(page, "Stop").click();
  await page.keyboard.press("r");
  await expect(page.locator(".rapid-visual table")).toBeVisible();
  await button(page, "Play").click();
  await expect(page.locator(".rapid-visual pre")).toHaveText("A   B");
  await button(page, "Next passage").click();
  await expect(page.locator(".flash")).toHaveText("Finish");
  await button(page, "Previous passage").click();
  await expect(page.locator(".rapid-visual pre")).toBeVisible();
});
test("timed illustrations stay visible and pausing cancels the table timer", async ({ page }) => {
  await page.clock.install();
  await illustratedBook(page);
  await button(page, "Playback settings").click();
  await page.getByRole("combobox", { name: "Images and tables" }).selectOption("visual10");
  await button(page, "Playback settings").click();
  await button(page, "Play").click();
  const image = page.locator(".rapid-visual canvas");
  await expect(image).toHaveAttribute("height", "440");
  await page.clock.fastForward(5000);
  await expect(image).toBeVisible();
  await page.clock.fastForward(5500);
  await expect(page.locator(".rapid-visual table")).toBeVisible();
  await button(page, "Pause").click();
  await page.clock.fastForward(15000);
  await expect(page.locator(".rapid-visual table")).toBeVisible();
});
test("unreadable illustrations show alternative text and allow continuing", async ({ page }) => {
  await illustratedBook(page, true);
  await button(page, "Play").click();
  await expect(page.locator(".rapid-visual [role=alert]")).toContainText("The coast");
  await button(page, "Play").click();
  await expect(page.locator(".rapid-visual table")).toBeVisible();
});
async function guidedWord(page: Page) {
  return page.evaluate(() => {
    const guide = CSS.highlights.get("spoken");
    const stage = document.querySelector(".reader-stage")?.getBoundingClientRect();
    const dock = document.querySelector(".player")?.getBoundingClientRect();
    if (guide?.size !== 1 || !stage || !dock) return null;
    const [range] = guide;
    if (!(range instanceof Range) || !range.startContainer.isConnected) return null;
    const box = range.getBoundingClientRect();
    if (
      box.top < stage.top - 1 ||
      box.bottom > dock.top + 1 ||
      box.left < stage.left - 1 ||
      box.right > stage.right + 1
    )
      return null;
    return range.toString();
  });
}
test("in-text speed reading follows a single word, pauses and restores the book preference", async ({
  page,
}) => {
  await launch(page, "TXT");
  await page.keyboard.press("r");
  await button(page, "In text").click();
  await expect(page.locator(".flash, .sentence")).toHaveCount(0);
  await expect.poll(() => guidedWord(page)).toBe("Dunes");
  await button(page, "Next passage").click();
  await button(page, "Next passage").click();
  await expect.poll(() => guidedWord(page)).toBe("shining");
  await expect(page.locator(".reader-stage")).toContainText("The shining tide swept");
  await capture(page, "in-text");
  await button(page, "Playback settings").click();
  await expect(page.getByRole("slider", { name: "Words at once" })).toHaveCount(0);
  await button(page, "Playback settings").click();
  await button(page, "Play").click();
  await expect.poll(() => guidedWord(page)).toMatch(/^(tide|swept|across|the|old|sea|wall)$/);
  await button(page, "Pause").click();
  await button(page, "Previous passage").click();
  const word = await guidedWord(page);
  expect(word).toBeTruthy();
  await button(page, "Stop").click();
  expect(await page.evaluate(() => CSS.highlights.has("spoken"))).toBe(false);
  await button(page, "Back to book details").click();
  await button(page, "Read TXT").click();
  await expect(page.locator(".leaf").first()).toBeVisible();
  await page.keyboard.press("r");
  await expect(button(page, "In text")).toHaveAttribute("aria-pressed", "true");
  await expect.poll(() => guidedWord(page)).toBe(word);
  await button(page, "Word display").click();
  await expect(page.locator(".flash")).toContainText(word ?? "");
});
test("in-text page pause holds the first highlighted word after a turn", async ({ page }) => {
  const time = new Date("2026-01-01T12:00:00Z");
  await page.clock.install({ time });
  await page.addInitScript(() =>
    localStorage.setItem(
      "strigis.reading.v1",
      JSON.stringify({
        layers: { global: { size: 180, sentence: false, paragraphPause: false } },
      }),
    ),
  );
  await page.setViewportSize({ width: 360, height: 580 });
  await launch(page, "TXT");
  await button(page, "Reading settings").click();
  await readingTab(page, "Speed reading").click();
  const option = page.getByRole("checkbox", { name: "Pause after page turns" });
  await expect(option).toHaveCount(0);
  await page.getByRole("combobox", { name: "Speed reading mode" }).selectOption("inText");
  await expect(option).not.toBeChecked();
  await option.check();
  await page.keyboard.press("Escape");
  await page.keyboard.press("r");
  await button(page, "Playback settings").click();
  await expect(option).toBeChecked();
  await button(page, "Playback settings").click();
  await expect.poll(() => guidedWord(page)).toBe("Dunes");
  await page.clock.pauseAt(new Date(time.getTime() + 60000));
  await button(page, "Play").click();
  const sheet = page.locator(".leaf").first();
  const columnMoved = () => sheet.evaluate((el) => el.scrollLeft !== 0);
  await page.clock.runFor(200);
  expect(await guidedWord(page)).toBe("The");
  for (let i = 0; i < 40 && !(await columnMoved()); i++) await page.clock.runFor(200);
  expect(await columnMoved()).toBe(true);
  const first = await guidedWord(page);
  expect(first).toBeTruthy();
  await page.clock.runFor(599);
  expect(await guidedWord(page)).toBe(first);
  await page.clock.runFor(1);
  expect(await guidedWord(page)).not.toBe(first);
});
for (const flow of ["paged", "scroll"]) {
  test(`in-text guide stays visible across ${flow} boundaries and resize`, async ({ page }) => {
    await page.addInitScript(
      (layout) =>
        localStorage.setItem(
          "strigis.reading.v1",
          JSON.stringify({
            layers: { global: { flow: layout, rapidMode: "inText", group: 5, size: 180 } },
          }),
        ),
      flow,
    );
    await page.setViewportSize({ width: 360, height: 580 });
    await launch(page, "TXT");
    await page.keyboard.press("r");
    await expect.poll(() => guidedWord(page)).toBe("Dunes");
    for (let i = 0; i < 39; i++) await page.keyboard.press("ArrowRight");
    await expect.poll(() => guidedWord(page)).toBe("tide");
    await expect
      .poll(() =>
        page
          .locator(".reader-stage")
          .evaluate(
            (el) => Math.abs(el.scrollTop) + Math.abs(el.querySelector(".leaf")?.scrollLeft ?? 0),
          ),
      )
      .toBeGreaterThan(0);
    const sheet = await page.locator(".leaf").first().elementHandle();
    await page.setViewportSize({ width: 560, height: 430 });
    await page.waitForFunction((el) => !el.isConnected, sheet);
    await expect.poll(() => guidedWord(page)).toBe("tide");
    await page.keyboard.press("Escape");
    await expect(page.locator(".player")).toHaveCount(0);
    expect(await page.evaluate(() => CSS.highlights.has("spoken"))).toBe(false);
  });
}
test("in-text fallback follows the word without changing the book on older WebViews", async ({
  page,
}) => {
  await page.addInitScript(() => Object.defineProperty(CSS, "highlights", { value: undefined }));
  await launch(page, "TXT");
  const text = await page.locator(".leaf").first().textContent();
  await page.keyboard.press("r");
  await button(page, "In text").click();
  const overlay = page.locator(".word-guide");
  await expect(overlay).toBeVisible();
  await button(page, "Next passage").click();
  await expect(overlay).toHaveCount(1);
  await expect(page.locator(".leaf").first()).toHaveText(text ?? "");
  await button(page, "Stop").click();
  await expect(overlay).toHaveCount(0);
});
test("local speech pause, skip, resume and stop discard obsolete playback", async ({ page }) => {
  await page.addInitScript(() => {
    Object.assign(window, {
      AudioContext: class {
        async resume() {}
        async close() {}
        async decodeAudioData() {
          return {};
        }
        createBufferSource() {
          return {
            onended: () => {},
            start() {
              setTimeout(() => this.onended(), 500);
            },
            stop() {
              this.onended();
            },
            connect() {},
            disconnect() {},
          };
        }
      },
    });
  });
  await launch(page, "TXT");
  await page.keyboard.press("t");
  await expect(page.locator(".sentence")).toHaveText("Dunes");
  await button(page, "Play").click();
  await expect(page.locator("body")).toHaveAttribute("data-spoken", "1");
  await button(page, "Pause").click();
  await button(page, "Next passage").click();
  await expect(page.locator(".sentence")).toContainText("shining tide");
  await button(page, "Previous passage").click();
  await button(page, "Play").click();
  await expect(page.locator(".sentence")).toContainText("shining tide");
  await button(page, "Stop").click();
  await expect(page.locator(".player")).toHaveCount(0);
  await expect(page.locator(".reader [role=alert]")).toHaveCount(0);
});

test("control remapping, reset and appearance inheritance in the active reader", async ({
  page,
}) => {
  await launch(page, "EPUB");
  await button(page, "Reading settings").click();
  const scope = page.getByRole("combobox", { name: "Apply changes to" });
  await scope.selectOption("global");
  await readingTab(page, "Colors").click();
  await button(page, "Dark").click();
  await scope.selectOption("EPUB");
  await readingTab(page, "Typography").click();
  await page.getByRole("slider", { name: "Font weight" }).press("End");
  await scope.selectOption("book-id");
  await page.getByRole("slider", { name: "Text size" }).press("Home");
  await expect(page.locator(".reader-stage")).toHaveCSS("font-weight", "900");
  await expect(page.locator(".reader-stage")).toHaveCSS("background-color", "rgb(25, 27, 38)");
  await readingTab(page, "Controls").click();
  await page.getByRole("combobox", { name: "Input device" }).selectOption("keys");
  await page.getByRole("combobox", { name: "Right arrow" }).selectOption("nextChapter");
  await button(page, "Close").click();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator(".leaf h2")).toHaveText("Landfall");
  await button(page, "Reading settings").click();
  await readingTab(page, "Controls").click();
  await button(page, "Reset all controls").click();
  await button(page, "Close").click();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
});
test("fixed readers hide speech and speed reading and handle simulated pinch", async ({ page }) => {
  await launch(page, "CBZ");
  await button(page, "Reading tools").click();
  await expect(button(page, "Speed reading")).toHaveCount(0);
  await expect(button(page, "Text-to-speech")).toHaveCount(0);
  await button(page, "Close").click();
  const stage = page.locator(".reader-stage");
  await stage.evaluate((el) => {
    for (const [type, span] of [
      ["touchstart", 60],
      ["touchmove", 120],
    ] as const) {
      const event = new Event(type, { cancelable: true });
      Object.assign(event, {
        touches: [
          { clientX: 0, clientY: 0 },
          { clientX: span, clientY: 0 },
        ],
      });
      el.dispatchEvent(event);
    }
  });
  await expect.poll(() => stage.evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true);
  await button(page, "Reading settings").click();
  await expect(page.getByRole("slider", { name: "Zoom" })).toHaveValue("2");
  await readingTab(page, "Controls").click();
  await page.getByLabel("Hide header and footer when reading").check();
  await button(page, "Close").click();
  await expect(page.locator(".reader-footer")).toBeHidden();
  await tapReadingArea(page);
  await expect(page.locator(".reader-footer")).toBeVisible();
});

test("font import checks file bytes and optionally restores a private local font", async ({
  page,
}) => {
  await page.goto("/#settings/reader");
  await readingTab(page, "Typography").click();
  const file = page.locator(".studio input[type=file]");
  await file.setInputFiles({
    name: "broken.ttf",
    mimeType: "font/ttf",
    buffer: Buffer.from("invalid"),
  });
  await expect(page.locator(".studio [role=alert]")).toBeVisible();
  if (!process.env.STRIGIS_TEST_FONT) return;
  await file.setInputFiles(process.env.STRIGIS_TEST_FONT);
  await expect(button(page, "Remove imported font")).toBeVisible();
  await page.reload();
  await readingTab(page, "Typography").click();
  await expect(button(page, "Remove imported font")).toBeVisible();
  await expect(page.locator(".type-preview")).toHaveCSS("font-family", /StrigisLocal/);
  await button(page, "Remove imported font").click();
  await expect(button(page, "Remove imported font")).toHaveCount(0);
});

test("the bookmark corner saves a position once and restores it without moving the page", async ({
  page,
}) => {
  await launch(page, "CBZ");
  const stage = page.locator(".reader-stage");
  const before = await stage.boundingBox();
  const add = button(page, "Add bookmark");
  const saved = button(page, "Show saved bookmark");
  const area = await page.locator(".reading-area").boundingBox();
  if (!area) throw Error("Missing reading area");
  const x = area.x + area.width - 4;
  const y = area.y + 4;
  if (test.info().project.use.hasTouch) await page.touchscreen.tap(x, y);
  else await page.mouse.click(x, y);
  await expect(saved).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByText("Bookmark saved")).toBeVisible();
  expect(await stage.boundingBox()).toEqual(before);
  await saved.click();
  await expect(page.locator(".notebook article")).toHaveCount(1);
  await button(page, "Close").click();
  await page.keyboard.press("ArrowRight");
  await expect(add).toBeVisible();
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await button(page, "Go to position").click();
  await expect(saved).toBeVisible();
  await expect(page.locator("canvas[data-page]")).toHaveAttribute("data-page", "1");
  await saved.click();
  await button(page, "Delete").click();
  await button(page, "Delete permanently").click();
  await button(page, "Close").click();
  await expect(add).toBeVisible();
});
test("quick highlights save words and paragraphs across EPUB styles and survive reopening", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?bookCss#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const word = page.locator(".leaf").getByText("wind", { exact: true });
  const tools = page.locator(".selection-tools");
  const painted = (color: string) =>
    page.evaluate((name) => Array.from(CSS.highlights.get(name) ?? [])[0]?.toString(), color);
  await expect(word).toBeVisible();
  const before = await word.boundingBox();
  await word.dblclick();
  await expect(tools).toBeInViewport({ ratio: 1 });
  await capture(page, "quick-selection");
  const gold = button(page, "Highlight in Gold");
  if (test.info().project.use.hasTouch) await gold.tap();
  else await gold.click();
  await expect.poll(() => painted("gold")).toBe("wind");
  expect(await word.boundingBox()).toEqual(before);
  await word.dblclick();
  await button(page, "Highlight in Rose").click();
  await expect.poll(() => painted("rose")).toBe("wind");
  expect(await painted("gold")).toBeUndefined();
  await page
    .locator(".leaf")
    .first()
    .evaluate((el) => {
      const nodes = el.querySelectorAll("[data-start]");
      const a = nodes[0]?.firstChild,
        b = nodes[3]?.firstChild;
      if (!a || !b) throw Error("Missing runs");
      window.getSelection()?.setBaseAndExtent(b, 3, a, 0);
    });
  await button(page, "Highlight in Mint").click();
  await expect(tools).toHaveCount(0);
  await button(page, "Back to book details").click();
  await button(page, "Read EPUB").click();
  await expect.poll(() => painted("mint")).toBe("Sea wind today.End");
  await expect.poll(() => painted("rose")).toBe("wind");
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await expect(page.locator(".notebook article")).toHaveCount(2);
  await expect(page.locator(".notebook .mint")).toHaveText("Sea wind today.\nEnd");
});
test("a selection bookmark retains the full passage, supports retry and restores its position", async ({
  page,
}) => {
  await launch(page, "TXT");
  const text = page.locator(".leaf p").filter({ hasText: "shining" }).first();
  const select = () =>
    text.evaluate((el) => {
      const first = el.firstChild;
      if (!first) throw Error("Missing text");
      window.getSelection()?.setBaseAndExtent(first, 4, first, 16);
      return Number(el.getAttribute("data-start")) + 4;
    });
  const offset = await select();
  const action = button(page, "Bookmark selected text");
  await expect(action).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(action).toBeHidden();
  await select();
  await page.evaluate(() => {
    document.body.dataset.failMark = "yes";
  });
  await action.click();
  await expect(page.locator(".mark-toast[role=alert]")).toBeVisible();
  await page.evaluate(() => {
    delete document.body.dataset.failMark;
  });
  await action.click();
  await expect(page.getByText("Bookmark saved")).toBeVisible();
  const saved = button(page, "Show saved bookmark");
  const quote = () =>
    page.evaluate(() => Array.from(CSS.highlights.get("bookmark-gold") ?? [])[0]?.toString());
  await expect(saved).toBeVisible();
  await expect.poll(quote).toBe("shining tide");
  await capture(page, "saved-passage");
  await page.keyboard.press("ArrowRight");
  await expect(button(page, "Add bookmark")).toBeVisible();
  await button(page, "Back to book details").click();
  await button(page, "Read TXT").click();
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await expect(page.locator(".notebook article")).toHaveCount(1);
  await expect(page.locator(".notebook article .gold")).toHaveText("shining tide");
  await button(page, "Go to position").click();
  await expect(saved).toBeVisible();
  await expect.poll(quote).toBe("shining tide");
  await expect
    .poll(() =>
      page.evaluate(() => JSON.parse(document.body.dataset.checkpoint ?? "{}").anchor?.offset),
    )
    .toBe(offset);
  await saved.click();
  await button(page, "Edit").click();
  await page.getByLabel("Highlight color").selectOption("rose");
  await button(page, "Save").click();
  await expect(page.locator(".notebook article .rose")).toHaveText("shining tide");
  await button(page, "Close").click();
  await expect.poll(quote).toBeUndefined();
  await expect.poll(() => page.evaluate(() => CSS.highlights.get("bookmark-rose")?.size)).toBe(1);
  await saved.click();
  await button(page, "Delete").click();
  await button(page, "Delete permanently").click();
  await expect(page.locator(".notebook article")).toHaveCount(0);
  await button(page, "Close").click();
  await expect(button(page, "Add bookmark")).toBeVisible();
  expect(await page.evaluate(() => CSS.highlights.has("bookmark-rose"))).toBe(false);
});
test("a corner bookmark keeps the selected word through EPUB reflow without replacing its highlight", async ({
  page,
}) => {
  await prepareReader(page, "EPUB");
  await page.goto("/?bookCss#libraries/lib/id");
  await button(page, "Read EPUB").click();
  const word = page.locator(".leaf").getByText("wind", { exact: true });
  await word.dblclick();
  await button(page, "Highlight in Mint").click();
  await expect(page.locator(".selection-tools")).toHaveCount(0);
  await word.dblclick();
  await expect(button(page, "Bookmark selected text")).toBeVisible();
  await button(page, "Add bookmark").click();
  await expect(button(page, "Show saved bookmark")).toBeVisible();
  await button(page, "Reading settings").click();
  await page.getByLabel("Ignore book CSS").check();
  await button(page, "Close").click();
  await expect(word).toHaveCount(0);
  const layers = () =>
    page.evaluate(() =>
      ["bookmark-gold", "mint"].map((name) =>
        Array.from(CSS.highlights.get(name) ?? [])[0]?.toString(),
      ),
    );
  await expect.poll(layers).toEqual(["wind", "wind"]);
  await capture(page, "saved-overlap");
  await button(page, "Show saved bookmark").click();
  const entry = page.locator(".notebook article").filter({ hasText: "Bookmark" });
  await expect(entry.locator("blockquote")).toHaveText("wind");
  await entry.getByRole("button", { name: "Delete", exact: true }).click();
  await button(page, "Delete permanently").click();
  await expect.poll(layers).toEqual([undefined, "wind"]);
});
test("older WebViews keep colored passages aligned after a page turn and reopen", async ({
  page,
}) => {
  await page.addInitScript(() => Object.defineProperty(CSS, "highlights", { value: undefined }));
  await launch(page, "TXT");
  const line = page.locator(".leaf p").filter({ hasText: "shining" }).first();
  const wordBounds = () =>
    line.evaluate((el) => {
      const node = el.firstChild;
      if (!node) throw Error("Missing text");
      const range = new Range();
      range.setStart(node, 4);
      range.setEnd(node, 11);
      return range.getBoundingClientRect().x;
    });
  const before = await line.boundingBox();
  await line.evaluate((el) => {
    if (!el.firstChild || !el.nextElementSibling?.firstChild) throw Error("Missing paragraphs");
    window.getSelection()?.setBaseAndExtent(el.firstChild, 4, el.nextElementSibling.firstChild, 16);
  });
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await button(page, "Bookmark").click();
  await page.getByLabel("Highlight color").selectOption("mint");
  await button(page, "Save").click();
  await expect(page.locator(".notebook article blockquote")).toContainText(
    "wall.\nThe shining tide",
  );
  await button(page, "Close").click();
  const marker = page.locator(".leaf .mark-overlay.mint").first();
  await expect(marker).toBeInViewport();
  await expect(marker).toHaveCSS("background-color", "rgb(152, 230, 198)");
  expect(await line.boundingBox()).toEqual(before);
  await page.keyboard.press("ArrowRight");
  await expect(marker).not.toBeInViewport();
  await page.keyboard.press("ArrowLeft");
  await expect(marker).toBeInViewport();
  await button(page, "Back to book details").click();
  await button(page, "Read TXT").click();
  await expect(marker).toBeInViewport();
  await expect
    .poll(async () => Math.abs(((await marker.boundingBox())?.x ?? -1000) - (await wordBounds())))
    .toBeLessThan(1);
  await capture(page, "saved-fallback");
});
test("select a real passage, annotate it, change layout and revisit the saved offset", async ({
  page,
}) => {
  await launch(page, "EPUB");
  const open = async () => {
    await button(page, "Reading tools").click();
    await button(page, "Bookmarks and notes").click();
  };
  await page
    .locator(".leaf p")
    .first()
    .evaluate((el) => {
      const range = document.createRange();
      range.selectNodeContents(el);
      const selection = window.getSelection();
      selection?.removeAllRanges();
      selection?.addRange(range);
    });
  await open();
  await button(page, "Annotation").click();
  await page.getByLabel("Note text").fill("Return to the island");
  await page.getByLabel("Highlight color").selectOption("mint");
  await button(page, "Save").click();
  await expect(page.locator(".notebook article")).toContainText("Return to the island");
  await expect.poll(() => page.evaluate(() => CSS.highlights.get("mint")?.size)).toBe(1);
  await button(page, "Bookmark").click();
  await page.locator(".notebook form input").fill("Dawn");
  await button(page, "Save").click();
  await page.locator(".notebook input[type=search]").fill("island");
  await page.locator(".notebook select").selectOption("annotation");
  await expect(page.locator(".notebook article")).toHaveCount(1);
  await capture(page, "notebook");
  await button(page, "Edit").click();
  await page.getByLabel("Note text").fill("Meet at dawn");
  await button(page, "Save").click();
  await expect(page.locator(".notebook article")).toHaveCount(2);
  await button(page, "Close").click();
  await button(page, "Next chapter").click();
  await expect(page.locator(".leaf h2")).toHaveText("Landfall");
  await page.setViewportSize({ width: 720, height: 540 });
  await open();
  await page
    .locator(".notebook article")
    .filter({ hasText: "Meet at dawn" })
    .getByRole("button", { name: "Go to position" })
    .click();
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await expect.poll(() => page.evaluate(() => CSS.highlights.get("mint")?.size)).toBe(1);
  await open();
  await button(page, "Delete").first().click();
  await button(page, "Delete permanently").click();
  await expect(page.locator(".notebook article")).toHaveCount(1);
});
test("fixed pages offer bookmarks, progress reset requires confirmation", async ({ page }) => {
  await launch(page, "CBZ");
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await expect(button(page, "Bookmark")).toBeVisible();
  await expect(button(page, "Highlight")).toHaveCount(0);
  await button(page, "Back to book details").click();
  const status = page.getByRole("combobox", { name: "Reading status" });
  const bar = page.getByRole("progressbar", { name: "Reading progress" });
  await expect(bar).toHaveJSProperty("value", 0.4);
  await expect(bar).toHaveAttribute("aria-valuetext", "40%");
  await expect(page.getByText("Furthest 70%")).toBeVisible();
  await status.selectOption("unread");
  await expect(bar).toHaveCount(0);
  await status.selectOption("rereading");
  await expect(bar).toBeVisible();
  await button(page, "Reset progress").click();
  await button(page, "Cancel").click();
  await expect(status).toHaveValue("rereading");
  await expect(bar).toHaveJSProperty("value", 0.4);
  await button(page, "Reset progress").click();
  await button(page, "Confirm reset").click();
  await expect(status).toHaveValue("unread");
  await expect(bar).toHaveCount(0);
});

test("changed annotation stays available without painting unrelated text", async ({ page }) => {
  await launch(page, "TXT");
  await button(page, "Back to book details").click();
  await page.evaluate(() => {
    document.body.dataset.changed = "yes";
  });
  await button(page, "Read TXT").click();
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await button(page, "Go to position").click();
  await expect(page.locator(".notebook [role=alert]")).toContainText("text may have changed");
  await expect(page.locator(".notebook article")).toContainText("Preserved");
  expect(await page.evaluate(() => CSS.highlights.has("mint"))).toBe(false);
});
test("background and desktop shutdown drain the latest revision", async ({ page }) => {
  await launch(page, "EPUB");
  const saved = () =>
    page.evaluate(() => JSON.parse(document.body.dataset.checkpoint ?? "{}").checkpoint);
  await expect.poll(saved).toMatchObject({ state: "active" });
  const first = await saved();
  await button(page, "Next chapter").click();
  await expect(page.locator(".leaf h2")).toHaveText("Landfall");
  await page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
  await expect.poll(saved).toMatchObject({ id: first.id, section: 1, state: "background" });
  await page.evaluate(() => window.dispatchEvent(new Event("pageshow")));
  await page.evaluate(() => window.dispatchEvent(new Event("strigis-close")));
  await expect(page.locator(".reader")).toHaveCount(0);
  expect(await saved()).toMatchObject({ state: "closed", section: 1 });
  expect((await saved()).id).not.toBe(first.id);
});

test("large synthetic PDF keeps the visible canvas count bounded across 20 page turns", async ({
  page,
}) => {
  test.setTimeout(60000);
  const started = Date.now();
  await launch(page, "PDF", false, false, true);
  await expect(page.locator("canvas[data-page='1']")).toBeVisible();
  const opened = Date.now();
  for (let i = 2; i <= 21; i++) {
    await page.keyboard.press("ArrowRight");
    await expect(page.locator(`canvas[data-page='${i}']`)).toBeVisible();
    expect(await page.locator(".reader-stage canvas").count()).toBeLessThanOrEqual(3);
  }
  console.log(
    `PROFILE PDF 1000 pages, launch ${opened - started}ms, 20 turns ${Date.now() - opened}ms`,
  );
});

test("automatic sync follows reading, bookmarks, book close and app exit", async ({ page }) => {
  await prepareReader(page, "EPUB");
  await page.clock.install();
  await page.goto("/?autosync#libraries/lib");
  const body = page.locator("body");
  await expect(body).toHaveAttribute("data-syncs", "1");
  await button(page, "Islands").click();
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await expect(body).toHaveAttribute("data-syncs", "2");
  await page.clock.runFor(61000);
  await expect(body).toHaveAttribute("data-syncs", "3");
  await button(page, "Reading tools").click();
  await button(page, "Bookmarks and notes").click();
  await button(page, "Bookmark").click();
  await page.locator(".notebook form input").fill("Dawn");
  await button(page, "Save").click();
  await expect(body).toHaveAttribute("data-synced-marks", "1");
  await button(page, "Back to books").click();
  await expect(body).toHaveAttribute("data-synced-state", "closed");
  await button(page, "Islands").click();
  await expect(page.locator(".leaf h2")).toHaveText("Departure");
  await page.evaluate(() => window.dispatchEvent(new Event("strigis-close")));
  await expect(body).toHaveAttribute("data-exited", "yes");
  await expect(body).toHaveAttribute("data-syncs", "7");
  await expect(body).toHaveAttribute("data-synced-state", "closed");
});

test("speed reading starts from the toolbar and menu placement survives reload", async ({
  page,
}) => {
  await launch(page, "EPUB");
  const header = page.locator(".reader-shell > .reader-bar");
  const rapid = header.getByRole("button", { name: "Speed reading" });
  await expect(rapid.locator("svg")).toBeVisible();
  await capture(page, "menu-top");
  await rapid.click();
  await expect(page.locator(".player")).toBeVisible();
  await button(page, "Stop").click();
  await button(page, "Reading tools").click();
  await expect(
    page.locator(".reader-panel").getByRole("button", { name: "Speed reading" }),
  ).toHaveCount(0);
  await button(page, "Customize menu").click();
  await button(page, "Move Speed reading to the sidebar").click();
  await button(page, "Move Speed reading up").click();
  await button(page, "Move Bookmarks and notes to the top bar").click();
  await button(page, "Move Bookmarks and notes up").click();
  await button(page, "Move Reading settings to the sidebar").click();
  await capture(page, "menu-editor");
  await page.reload();
  await button(page, "Read EPUB").click();
  await expect(header.getByRole("button", { name: "Bookmarks and notes" })).toBeVisible();
  await expect(rapid).toHaveCount(0);
  await expect(header.getByRole("button", { name: "Reading settings" })).toHaveCount(0);
  await button(page, "Reading tools").click();
  const panel = page.locator(".reader-panel");
  await expect(panel.locator(".reader-tool")).toHaveText([
    "Distraction-free reading",
    "Fullscreen",
    "Speed reading",
    "Text-to-speech",
    "Reading settings",
    "Customize menu",
  ]);
  await button(page, "Reading settings").click();
  await readingTab(page, "Controls").click();
  await page.getByText("Customize menu", { exact: true }).click();
  await button(page, "Reset menu").click();
  await button(page, "Close").click();
  await expect(rapid).toBeVisible();
});

test("Android volume keys turn pages, resize text, scroll and adjust speed", async ({ page }) => {
  await page.addInitScript(() =>
    Object.defineProperty(navigator, "userAgent", { value: "Android" }),
  );
  await launch(page, "EPUB");
  const controls = async () => {
    await readingTab(page, "Controls").click();
    await page.getByLabel("Input device").selectOption("volume");
  };
  const press = async (key: "volumeUp" | "volumeDown") => {
    await expect(page.locator("body")).toHaveAttribute("data-screen", /"volume":true/);
    await page.evaluate((name) => window.dispatchEvent(new Event(name)), key);
  };
  const stage = page.locator(".reader-stage");
  const size = () => stage.evaluate((el) => getComputedStyle(el).fontSize);
  const mapping = page.getByLabel("Button mapping");
  await button(page, "Reading settings").click();
  await controls();
  await expect(mapping).toHaveValue("pages");
  await expect(mapping).toBeDisabled();
  await page.getByLabel("Enable in reader").check();
  await expect(mapping).toBeEnabled();
  await expect(page.locator("body")).toHaveAttribute("data-screen", /"volume":false/);
  await button(page, "Close").click();
  await expect(page.locator("body")).toHaveAttribute("data-screen", /"volume":true/);
  await page.evaluate(() => {
    delete document.body.dataset.screen;
    window.dispatchEvent(new Event("readerResume"));
  });
  await press("volumeDown");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 2");
  await press("volumeUp");
  await expect(page.locator("[data-widget=page]")).toHaveText("Page 1");
  await button(page, "Reading settings").click();
  await controls();
  await page.getByLabel("Volume up").selectOption("larger");
  await expect(mapping).toHaveValue("custom");
  await page.getByLabel("Volume down").selectOption("smaller");
  await expect(mapping).toHaveValue("size");
  await button(page, "Close").click();
  const initial = await size();
  await press("volumeUp");
  await expect.poll(size).not.toBe(initial);
  await press("volumeDown");
  await expect.poll(size).toBe(initial);
  await button(page, "Reading settings").click();
  await readingTab(page, "Layout").click();
  await page.getByRole("combobox", { name: "Layout", exact: true }).selectOption("scroll");
  await controls();
  await mapping.selectOption("scroll");
  await expect(page.getByLabel("Volume up")).toHaveValue("scrollUp");
  await expect(page.getByLabel("Volume down")).toHaveValue("scrollDown");
  await button(page, "Close").click();
  await expect(stage).toHaveClass(/scroll/);
  const offset = () => stage.evaluate((el) => el.scrollTop);
  const start = await offset();
  await press("volumeDown");
  await expect.poll(offset).toBeGreaterThan(start);
  const scrolled = await offset();
  await page.keyboard.press("f");
  await expect(page.locator(".reader-footer")).toBeHidden();
  expect(await offset()).toBe(scrolled);
  await page.keyboard.press("Escape");
  await expect(page.locator(".reader-footer")).toBeVisible();
  expect(await offset()).toBe(scrolled);
  await press("volumeUp");
  await expect.poll(offset).toBeCloseTo(start, 0);
  await page.keyboard.press("r");
  const speed = page.locator(".player .rate input");
  await expect(speed).toHaveValue("300");
  await press("volumeUp");
  await expect(speed).toHaveValue("310");
  await press("volumeDown");
  await expect(speed).toHaveValue("300");
});
