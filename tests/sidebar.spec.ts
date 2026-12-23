import { expect, type Page, test } from "@playwright/test";

async function capture(page: Page, name: string) {
  await expect
    .poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    .toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS) {
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/sidebar-${test.info().project.name}-${name}.png`,
      animations: "disabled",
    });
  }
}

test("desktop and tablet sidebars remember independent choices across rotation and reload", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1198, height: 838 });
  await page.goto("/");
  const nav = page.getByRole("navigation");
  const button = nav.getByRole("button");
  const brand = nav.getByRole("link", { name: "Strigis Reader", exact: true });
  const logo = brand.locator("img");
  const main = page.getByRole("main");
  await expect(brand).toHaveText("Strigis Reader");
  await expect(logo).toBeInViewport();
  await expect(button).toHaveAccessibleName("Collapse sidebar");
  await expect(button).toHaveAttribute("aria-expanded", "true");
  const about = nav.locator('a[href="#about"]');
  await expect(about).toHaveCount(0);
  await capture(page, "wide");
  const before = (await main.boundingBox())?.width ?? 0;
  await button.press("Enter");
  await expect(button).toBeFocused();
  await expect(button).toHaveAccessibleName("Expand sidebar");
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await expect.poll(async () => (await main.boundingBox())?.width).toBeGreaterThan(before + 120);
  const favorites = nav.getByRole("link", { name: "Favorites" });
  await expect(favorites).toHaveAttribute("title", "Favorites");
  await favorites.click();
  await page.reload();
  await expect(favorites).toHaveAttribute("aria-current", "page");
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await expect(about).toHaveCount(0);
  await capture(page, "rail");
  await expect(brand).toHaveText("");
  await expect(logo).toBeInViewport({ ratio: 1 });
  await expect
    .poll(() => logo.evaluate((img: HTMLImageElement) => img.naturalWidth))
    .toBeGreaterThan(0);
  await page.setViewportSize({ width: 800, height: 390 });
  await expect(logo).toBeInViewport({ ratio: 1 });
  await brand.click();
  await expect(page).toHaveURL(/#home$/);
  await button.click();
  await expect(button).toHaveAttribute("aria-expanded", "true");
  await expect(brand).toHaveText("Strigis Reader");
  await expect(nav.getByText("Favorites", { exact: true })).toBeVisible();
  await capture(page, "tablet");
  await page.setViewportSize({ width: 1200, height: 800 });
  await expect(button).toHaveAttribute("aria-expanded", "false");
  await button.click();
  await expect(button).toHaveAttribute("aria-expanded", "true");
  await page.setViewportSize({ width: 768, height: 1024 });
  await page.reload();
  await expect(button).toHaveAttribute("aria-expanded", "true");
});

test("mobile drawer supports dismissal, route selection and resizing while open", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.addInitScript(() =>
    localStorage.setItem(
      "strigis.preferences",
      JSON.stringify({
        version: 2,
        settings: { language: "de", reducedMotion: true },
      }),
    ),
  );
  await page.goto("/");
  const open = page.getByRole("button", { name: "Seitenleiste ausklappen" });
  const drawer = page.getByRole("dialog", { name: "Navigation" });
  await capture(page, "phone");
  await open.click();
  await expect(drawer).toBeVisible();
  await expect(drawer.getByRole("link", { name: "Startseite" })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await capture(page, "drawer");
  await page.keyboard.press("Escape");
  await expect(open).toBeFocused();
  await open.click();
  await page.mouse.click(352, 310);
  await expect(drawer).toBeHidden();
  await open.click();
  await drawer.getByRole("button", { name: "Seitenleiste einklappen" }).click();
  await expect(open).toHaveAttribute("aria-expanded", "false");
  await page.getByRole("button", { name: "Mehr" }).click();
  await drawer.getByRole("link", { name: "Favoriten" }).click();
  await expect(page.getByRole("heading", { name: "Favoriten" })).toBeVisible();
  await expect(drawer).toBeHidden();
  await open.click();
  await page.setViewportSize({ width: 820, height: 390 });
  await expect(drawer).toHaveCount(0);
  await expect(page.locator("body")).not.toHaveCSS("overflow", "hidden");
  await page.setViewportSize({ width: 320, height: 680 });
  await expect(open).toHaveAttribute("aria-expanded", "false");
  await page.evaluate(() => {
    document.documentElement.style.fontSize = "150%";
  });
  await open.click();
  await expect(drawer.getByRole("link", { name: "Über die App" })).toHaveCount(0);
  await expect(drawer.getByRole("link", { name: "Einstellungen" })).toBeVisible();
  await expect(
    drawer.locator("#sidebar-links").evaluate((el) => el.scrollWidth <= el.clientWidth),
  ).resolves.toBeTruthy();
  await capture(page, "large");
});
