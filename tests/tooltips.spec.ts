import { expect, test } from "@playwright/test";

test("holding a button or label shows help without activating it", async ({ page }, info) => {
  await page.goto("/#settings/appearance");
  const tip = page.getByRole("tooltip");
  const inbox = page.locator(".inbox-trigger");
  const contrast = page.getByRole("checkbox", { name: "High contrast" });
  const label = page.getByText("High contrast", { exact: true });
  const touch = info.project.name === "phone";
  const client = await page.context().newCDPSession(page);
  const hold = async (target: typeof label) => {
    await target.scrollIntoViewIfNeeded();
    const box = await target.boundingBox();
    if (!box) throw Error("Missing press target");
    const x = box.x + box.width / 2;
    const y = box.y + box.height / 2;
    if (touch) {
      await client.send("Input.dispatchTouchEvent", {
        type: "touchStart",
        touchPoints: [{ x, y }],
      });
    } else {
      await page.mouse.move(x, y);
      await page.mouse.down();
    }
    await expect(tip).toBeInViewport({ ratio: 1 });
    if (touch) await client.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    else await page.mouse.up();
    await expect(tip).toBeVisible();
  };
  await hold(inbox.locator("svg"));
  await expect(tip).toContainText("downloads");
  await expect(inbox).toHaveAttribute("aria-expanded", "false");
  await expect(inbox).toHaveAttribute("aria-describedby", "inbox-count strigis-tooltip");
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/tips-${info.project.name}.png`,
    });
  await page.keyboard.press("Escape");
  await expect(tip).toHaveCount(0);
  await expect(inbox).toHaveAttribute("aria-describedby", "inbox-count");
  await hold(label);
  await expect(contrast).not.toBeChecked();
  await expect(contrast).toHaveAccessibleDescription(/stand out/);
  if (touch) await label.tap();
  else await label.click();
  await expect(contrast).not.toBeChecked();
  if (touch) await contrast.tap();
  else await contrast.click();
  await expect(contrast).toBeChecked();
  await expect(tip).toHaveCount(0);
  await contrast.focus();
  await page.keyboard.press("Shift+Tab");
  const scale = page.getByRole("slider");
  await expect(scale).toBeFocused();
  await expect(tip).toContainText("Resize menus");
  await page.keyboard.press("ArrowRight");
  await expect(scale).toHaveValue("105");
  await expect(tip).toHaveCount(0);
});

test("German label help disappears after release", async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await page.goto("/#settings/general");
  await page.locator(".options").getByText("Sprache", { exact: true }).hover();
  await page.mouse.down();
  const tip = page.getByRole("tooltip");
  await expect(tip).toHaveText("Die Sprache der Menüs und Bedienelemente wählen.");
  await page.mouse.up();
  await expect(tip).toBeVisible();
  await expect(tip).toHaveCount(0);
});

test("moving cancels a hold and keyboard help is dismissible", async ({ page }) => {
  await page.goto("/#settings/general");
  const inbox = page.locator(".inbox-trigger");
  const tip = page.getByRole("tooltip");
  await inbox.hover();
  await page.mouse.down();
  await page.mouse.move(10, 250);
  await page.waitForTimeout(650);
  await expect(tip).toHaveCount(0);
  await page.mouse.up();
  await inbox.focus();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  await expect(inbox).toBeFocused();
  await expect(tip).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tip).toHaveCount(0);
  await expect(inbox).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(inbox).toHaveAttribute("aria-expanded", "true");
});
