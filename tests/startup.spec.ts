import { expect, test } from "@playwright/test";
import type { Action } from "../src/catalog";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const local = { id: "local", name: "Local", hasSources: 1, bookCount: 0 };
    const cloud = { id: "cloud", name: "Cloud shelf", hasSources: 1, bookCount: 0 };
    const libraries = [
      local,
      { id: "empty", name: "Empty", hasSources: 0 },
      { id: "manual", name: "Manual", hasSources: 1, refreshOnStart: 0 },
      { id: "offline", name: "Offline", hasSources: 1 },
      cloud,
    ];
    const scans: string[] = [];
    let release: () => void;
    const pending = new Promise<void>((resolve) => {
      release = resolve;
    });
    let cancelled = false;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud" && r.op === "list") return [];
          if (cmd !== "library") return null;
          switch (r.op) {
            case "list":
              return structuredClone(libraries);
            case "home":
              return { sessions: 0, opened: [], added: [], favorites: [] };
            case "status":
              return { busy: true, startup: true };
            case "books":
              document.body.dataset.shelf = String(local.bookCount);
              return { items: [] };
            case "cancelStartup":
              cancelled = true;
              release();
              return;
            case "scan":
              scans.push(`${r.library}/${r.mode}`);
              document.body.dataset.scans = scans.join(",");
              if (r.library === "local") {
                window.addEventListener("finish-scan", release, { once: true });
                await pending;
                if (cancelled) return { cancelled };
                local.bookCount = 1;
              }
              if (r.library === "offline") throw "network";
              if (r.library === "cloud") cloud.bookCount = 2;
              return { added: 1 };
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/");
  await expect(page.getByText("Refreshing “Local”")).toBeVisible();
  await expect(page.locator("body")).toHaveAttribute("data-scans", "local/startup");
});

test("launch scans survive navigation, update the shelf and continue past offline sources", async ({
  page,
}) => {
  await page.evaluate(() => {
    location.hash = "#libraries/local";
  });
  const body = page.locator("body");
  await expect(body).toHaveAttribute("data-shelf", "0");
  await page.evaluate(() => window.dispatchEvent(new Event("finish-scan")));
  await expect(body).toHaveAttribute("data-shelf", "1");
  await expect(body).toHaveAttribute("data-scans", "local/startup,offline/startup,cloud/startup");
  await expect(page.getByText(/Refresh incomplete.*Offline/)).toBeVisible();
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  await expect(page.locator(".library-overview")).toContainText("2 books");
  await page.getByRole("button", { name: "Close", exact: true }).click();
  await expect(page.getByText(/Refresh incomplete/)).toHaveCount(0);
});

test("cancelling startup also stops the queue", async ({ page }) => {
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(page.getByText(/Local/)).toHaveCount(0);
  await expect(page.locator("body")).toHaveAttribute("data-scans", "local/startup");
});
