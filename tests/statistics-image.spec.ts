import { expect, test } from "@playwright/test";

test("share a scoped JPEG, persist its resolution and keep the preview after cancel or failure", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const started = new Date(2024, 2, 7, 10).getTime();
    const books = [
      { id: "A", title: "April Light", library: "L", name: "Shelf", status: "reading", started },
    ];
    const sessions = [
      {
        id: "sample",
        book: "A",
        started,
        ended: started + 3600000,
        active: 3600000,
        words: 12000,
        pages: 0,
        revision: 1,
      },
    ];
    let saves = 0;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          args: { request?: { op: string }; content?: string; share?: boolean },
        ) {
          if (cmd === "export_statistics_image") {
            const same =
              document.querySelector<HTMLImageElement>(".statistics-card img")?.src ===
              `data:image/jpeg;base64,${args.content}`;
            if (!same) throw Error("different JPEG");
            if (args.share) {
              document.body.dataset.shared = "yes";
              return true;
            }
            if (++saves === 2) throw Error("access");
            return saves > 2;
          }
          switch (args?.request?.op) {
            case "snapshot":
              return { books, sessions, goal: 0 };
            case "list":
              return [];
            case "readTarget":
              return {
                ...books[0],
                progress: 0.65,
                author: "Lea Witt",
                series: "Poems",
                number: "1",
                language: "en",
                cover: "red",
                files: [{ id: "f", format: "EPUB" }],
              };
            case "image": {
              const canvas = document.createElement("canvas");
              canvas.width = 180;
              canvas.height = 240;
              const ctx = canvas.getContext("2d");
              if (ctx) {
                ctx.fillStyle = "red";
                ctx.fillRect(0, 0, 180, 240);
              }
              return canvas.toDataURL("image/jpeg");
            }
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/#settings/general");
  const width = page.getByLabel("Statistics image resolution (JPG)");
  await expect(width).toHaveValue("1080");
  await width.selectOption("720");
  await page.reload();
  await expect(width).toHaveValue("720");
  await page.goto("/#statistics");
  const open = page.getByRole("button", { name: "Share statistics as an image" });
  const dialog = page.locator("dialog.statistics-card");
  const img = dialog.locator("img");
  await page
    .getByRole("button", { name: /March 2024/ })
    .first()
    .click();
  await open.click();
  await expect(img).toHaveAttribute("alt", /March 2024.*My reading statistics/);
  await expect(img).not.toHaveAttribute("alt", /April Light|Shelf/);
  await expect(img).toHaveAttribute("src", /^data:image\/jpeg;base64,\/9j/);
  await expect
    .poll(() => img.evaluate((el: HTMLImageElement) => [el.naturalWidth, el.naturalHeight]))
    .toEqual([720, 900]);
  if (process.env.STRIGIS_SCREENSHOTS)
    await dialog.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/global-${test.info().project.name}.png`,
    });
  const designs = new Set([await img.getAttribute("src")]);
  for (const design of ["forest", "sunset"]) {
    await dialog.getByLabel("Image design").selectOption(design);
    await expect(img).toHaveAttribute("src", /^data:image\/jpeg/);
    designs.add(await img.getAttribute("src"));
  }
  expect(designs.size).toBe(3);
  await dialog.getByLabel("Period").selectOption("year");
  await expect(img).toHaveAttribute("alt", /2024 · My reading statistics/);
  const save = dialog.getByRole("button", { name: "Save JPG" });
  await save.click();
  await expect(dialog.getByRole("status")).toContainText("cancel");
  await save.click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  await save.click();
  await expect(dialog.getByRole("status")).toContainText("Export saved");
  await dialog.getByRole("button", { name: "Close" }).click();
  await page.getByRole("combobox", { name: "Book", exact: true }).selectOption("A");
  await open.click();
  await expect(img).toHaveAttribute("alt", /EPUB.*April Light.*Lea Witt.*65%/);
  if (process.env.STRIGIS_SCREENSHOTS)
    await dialog.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/book-${test.info().project.name}.png`,
    });
  const pixel = await img.evaluate(async (el: HTMLImageElement) => {
    await el.decode();
    const canvas = document.createElement("canvas");
    const ctx = canvas.getContext("2d");
    ctx?.drawImage(el, 0, 0, 270, 338);
    return Array.from(ctx?.getImageData(50, 90, 1, 1).data ?? []);
  });
  expect(pixel[0]).toBeGreaterThan(240);
  expect(pixel[1]).toBeLessThan(12);
  await dialog.getByRole("button", { name: "Share", exact: true }).click();
  await expect(page.locator("body")).toHaveAttribute("data-shared", "yes");
  expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
  await dialog.getByRole("button", { name: "Close" }).click();
  await page.goto("/#settings/general");
  await width.selectOption("2160");
  await page.goto("/#statistics");
  await open.click();
  await expect
    .poll(() => img.evaluate((el: HTMLImageElement) => [el.naturalWidth, el.naturalHeight]))
    .toEqual([2160, 2700]);
});
