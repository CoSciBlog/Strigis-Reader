import { expect, type Page } from "@playwright/test";

const name = /^(Notifications|Benachrichtigungen)$/;
export async function openInbox(page: Page) {
  const bell = page.getByRole("button", { name });
  await bell.click();
  const panel = page.getByRole("dialog", { name });
  await expect(panel).toBeVisible();
  return panel;
}
export async function closeInbox(page: Page) {
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog", { name })).toHaveCount(0);
  await expect(page.getByRole("button", { name })).toBeFocused();
}
