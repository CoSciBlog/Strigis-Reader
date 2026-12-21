import { expect, test } from "@playwright/test";
import pkg from "../package.json" with { type: "json" };

const { version } = pkg;

test("launch, localize, change theme and reload offline", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (["warning", "error"].includes(message.type())) errors.push(message.text());
  });
  await page.route("**/*", (route) =>
    route.request().url().startsWith("http://127.0.0.1:4173/") ? route.continue() : route.abort(),
  );
  await page.goto("/");
  await expect(page).toHaveTitle("Strigis Reader");
  await expect(page.getByRole("heading", { name: "Strigis Reader" })).toBeVisible();
  await expect(page.getByText(version)).toBeVisible();
  await expect(page.getByRole("radio", { name: "System" })).toBeChecked();
  const capture = async (state: string) => {
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(
      true,
    );
    if (process.env.STRIGIS_SCREENSHOTS)
      await page.screenshot({
        path: `${process.env.STRIGIS_SCREENSHOTS}/${info.project.name}-${state}.png`,
      });
  };
  await capture("initial");
  await page.getByRole("radio", { name: "Deutsch" }).check();
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  await page.getByRole("radio", { name: "Dunkel" }).check();
  await page.reload();
  await expect(page.getByRole("radio", { name: "Dunkel" })).toBeChecked();
  await expect(page.locator("html")).toHaveCSS("color-scheme", "dark");
  await capture("dark");
  await page.getByRole("radio", { name: "Dunkel" }).press("ArrowLeft");
  await expect(page.getByRole("radio", { name: "Hell" })).toBeChecked();
  expect(errors).toEqual([]);
});

test("recovers from corrupt local preferences", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("strigis.preferences.v1", "{"));
  await page.goto("/");
  await expect(page.getByRole("alert")).toBeVisible();
  await page.getByRole("radio", { name: "Dark" }).check();
  await expect(page.getByRole("alert")).toHaveCount(0);
});
