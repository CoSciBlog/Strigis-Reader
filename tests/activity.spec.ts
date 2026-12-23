import { expect, test } from "@playwright/test";

test.use({ timezoneId: "America/New_York" });
test("statistics split at real local midnights across DST and export the selected library", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const books = ["A", "B"].map((id) => ({
      id,
      title: `Book ${id}`,
      name: `Shelf ${id}`,
      library: id,
      status: "reading",
      started: 1,
    }));
    const span = (id: string, month: number, day: number) => {
      const started = new Date(2024, month, day).getTime(),
        ended = new Date(2024, month, day + 1).getTime();
      return {
        id,
        book: id,
        started,
        ended,
        active: ended - started,
        words: id === "A" ? 13800 : 0,
        pages: id === "B" ? 1500 : 0,
        revision: 1,
        mode: "paged",
      };
    };
    let sessions = [span("A", 2, 10), span("B", 10, 3)];
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (cmd: string, args: { request?: { op: string }; content?: string }) => {
          if (cmd === "export_reading") {
            document.body.dataset.result = args.content;
            return true;
          }
          if (args.request?.op === "snapshot")
            return {
              books,
              sessions,
              goal: 30,
              inventory: [
                { library: "A", count: 16 },
                { library: "B", count: 9 },
              ],
            };
          if (args.request?.op === "clear") sessions = [];
          return null;
        },
      },
    });
  });
  await page.clock.setFixedTime(new Date("2024-11-04T12:00:00Z"));
  await page.goto("/#statistics");
  const total = page.locator(".summary-band strong").first();
  await expect(total).toContainText("48 hr");
  await expect(page.locator(".trend button")).toHaveCount(7);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/stats-${test.info().project.name}.png`,
      fullPage: true,
    });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  const review = page.locator(".review");
  await expect(review.locator(".months button")).toHaveCount(12);
  await expect(review.getByRole("link").first()).toHaveAttribute("href", "#libraries/B/B");
  await expect(review.getByText("60 pages/hr")).toBeVisible();
  await review.getByRole("button", { name: /March 2024/ }).click();
  await expect(review.getByRole("link")).toHaveCount(1);
  await expect(review.getByText("10 words/min")).toBeVisible();
  await expect(page.locator(".calendar strong")).toHaveText("March 2024");
  await review.getByRole("button", { name: /April 2024/ }).click();
  await expect(review.getByText("No reading time recorded for this period.")).toBeVisible();
  await review.getByRole("button", { name: "Full year" }).click();
  await expect(review.getByRole("link")).toHaveCount(2);
  const library = page.getByRole("combobox", { name: "Library", exact: true });
  await library.selectOption("A");
  await expect(total).toContainText("23 hr");
  await library.selectOption("B");
  await expect(total).toContainText("25 hr");
  await page.getByRole("button", { name: "Export to file" }).click();
  await expect(page.getByText("Export saved.")).toBeVisible();
  expect(
    await page.evaluate(() => JSON.parse(document.body.dataset.result ?? "").rows[0].days),
  ).toEqual({ "2024-11-03": 90000000 });
  await page.evaluate(() => {
    location.hash = "history";
  });
  await expect(page.locator(".log-list li")).toHaveCount(2);
  await expect(page.getByRole("link", { name: "Book A", exact: true })).toHaveAttribute(
    "href",
    "#libraries/A/A/read",
  );
  await page.getByRole("button", { name: "Delete history and statistics" }).click();
  await page.getByRole("button", { name: "Delete permanently" }).click();
  await expect(page.locator(".log-list li")).toHaveCount(0);
});

test("year story, calendar, forecasts, groups and personal challenges stay local", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date("2024-01-03T17:00:00Z"));
  await page.addInitScript(() => {
    const started = new Date(2024, 0, 1, 18).getTime();
    const snapshot = {
      books: [
        {
          id: "b",
          name: "Shelf",
          library: "l",
          title: "North",
          status: "reading",
          started,
          fraction: 0.5,
          genres: "Travel",
        },
      ],
      sessions: [
        {
          id: "s",
          book: "b",
          started,
          ended: started + 3600000,
          active: 3600000,
          words: 12000,
          pages: 0,
          device: "private-origin",
          revision: 1,
        },
      ],
      device: "private-origin",
      goal: 0,
      inventory: [{ library: "l", count: 4, unread: 3 }],
    };
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        invoke: async (_: string, args: { request?: { op: string } }) =>
          args?.request?.op === "snapshot" ? snapshot : null,
      },
    });
  });
  await page.goto("/#statistics");
  const calendar = page.locator(".heat button");
  await expect(calendar).toHaveCount(366);
  await calendar.first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(calendar.nth(7)).toBeFocused();
  await page.getByRole("button", { name: "My year in books" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Next highlight").click();
  await expect(dialog).toContainText("North");
  await page.keyboard.press("Escape");
  await page.locator(".months button").first().click();
  await expect(page.locator(".compare")).toContainText("December 2023");
  const panel = page.locator(".insights");
  await expect(panel).toContainText("Travel");
  await expect(panel).toContainText("Jan 6, 2024");
  await expect(panel).toContainText("24 hr");
  await panel.getByRole("combobox").selectOption("device");
  await expect(panel).toContainText("This device");
  await expect(panel).not.toContainText("private-origin");
  await page.getByLabel("Show badges").check();
  await page.getByText("New challenge", { exact: true }).click();
  await page.getByLabel("Challenge name").fill("Winter");
  await page.getByLabel("Start date").fill("2024-01-01");
  await page.getByLabel("Target", { exact: true }).fill("1");
  await page.getByRole("button", { name: "Create challenge" }).click();
  await page.reload();
  await expect(page.getByLabel("Show badges")).toBeChecked();
  await expect(page.locator(".challenge")).toContainText("Achieved");
  await expect(page.locator(".challenge svg")).toHaveCount(2);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.getByRole("button", { name: "Remove challenge Winter" }).click();
  await expect(page.locator(".challenge")).toHaveCount(0);
});
