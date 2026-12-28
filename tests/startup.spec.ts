import { expect, type Page, test } from "@playwright/test";
import type { Action } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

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
            case "configure": {
              const library = libraries.find((item) => item.id === r.library);
              if (!library) throw Error("missing library");
              library.name = r.name;
              return;
            }
            case "home":
              return { sessions: 0, opened: [], added: [], favorites: [] };
            case "status":
              return {
                busy: !cancelled || scans.at(-1) === "First/refresh",
                startup: !cancelled,
                visited: 192,
              };
            case "books":
              document.body.dataset.shelf = String(local.bookCount);
              return { items: [] };
            case "pickFolder":
              return { ticket: "choice", label: "Stories" };
            case "createWithSource":
              libraries.push({ id: r.name, name: r.name, hasSources: 1, bookCount: 0 });
              return r.name;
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
              if (r.library === "First") {
                await new Promise<void>((resolve) =>
                  window.addEventListener("release-first", () => resolve(), { once: true }),
                );
                return { busy: false, visited: 1514, failed: 1, networkError: "networkLimit" };
              }
              if (r.library === "offline") throw "networkIo";
              if (r.library === "cloud") cloud.bookCount = 2;
              return { busy: false, visited: 1, added: 1 };
            default:
              return null;
          }
        },
      },
    });
  });
  await page.goto("/");
  await expect(page.getByText("Refreshing “Local”")).toHaveCount(0);
  const panel = await openInbox(page);
  await expect(panel.getByText("Refreshing “Local”")).toBeVisible();
  await expect(panel.getByText("Checked 192")).toBeVisible();
  await closeInbox(page);
  await expect(page.locator("body")).toHaveAttribute("data-scans", "local/startup");
});

test("scan queues leave library menus, editing and navigation available", async ({ page }) => {
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  const menu = (name: string) =>
    page.getByRole("button", { name: `Actions for ${name}`, exact: true });
  const action = (name: string) => page.getByRole("menuitem", { name, exact: true });
  await menu("Local").click();
  await action("Rescan").click();
  await menu("Cloud shelf").click();
  await action("Edit library").click();
  const editor = page.getByRole("dialog");
  await editor.getByLabel("Name", { exact: true }).fill("Renamed");
  await editor.getByRole("button", { name: "Save changes" }).click();
  await menu("Renamed").click();
  await action("Add folder").click();
  const panel = await openInbox(page);
  await expect(panel.getByText("2 libraries waiting to scan")).toBeVisible();
  await closeInbox(page);
  const body = page.locator("body");
  await expect(body).toHaveAttribute("data-scans", "local/startup");
  await menu("Manual").click();
  await page.evaluate(() => window.dispatchEvent(new Event("finish-scan")));
  await expect(body).toHaveAttribute(
    "data-scans",
    "local/startup,offline/startup,cloud/startup,local/rescan,cloud/folder",
  );
  await expect(action("Edit library")).toBeVisible();
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: "Renamed", exact: true }).last().click();
  await expect(page.getByRole("searchbox")).toBeVisible();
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
  const bell = page.getByRole("button", { name: "Notifications" });
  await expect(bell).toHaveAccessibleDescription(/3 unread notifications/);
  const panel = await openInbox(page);
  await expect(bell).not.toHaveAccessibleDescription(/unread/);
  await expect(panel.getByText(/Refresh incomplete.*Offline/)).toBeVisible();
  await expect(panel).toContainText("Connection failed");
  await closeInbox(page);
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  await expect(page.locator(".library-overview")).toContainText("2 books");
  await openInbox(page);
  await panel.getByRole("button", { name: "Clear history" }).click();
  await expect(panel.getByText("No notifications yet")).toBeVisible();
  await expect(page.getByText(/Refresh incomplete/)).toHaveCount(0);
});

async function createFolderLibrary(page: Page, name: string) {
  await page.getByRole("button", { name: "New library", exact: true }).click();
  const editor = page.getByRole("dialog");
  await editor.getByLabel("Name", { exact: true }).fill(name);
  await editor.getByRole("button", { name: "Choose folder" }).click();
  await editor.getByRole("button", { name: "Create library" }).click();
  await expect(page.locator(".library-overview")).toContainText(name);
}

test("libraries save immediately and index in order after cancelling startup, even away from the shelf", async ({
  page,
}) => {
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  const body = page.locator("body");
  for (const name of ["Fiction", "History"]) {
    await createFolderLibrary(page, name);
    await expect(body).toHaveAttribute("data-scans", "local/startup");
  }
  await expect((await openInbox(page)).getByText("2 libraries waiting to scan")).toBeVisible();
  await closeInbox(page);
  await page.evaluate(() => {
    location.hash = "#settings";
  });
  await expect(page.locator(".library-overview")).toHaveCount(0);
  await openInbox(page);
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(body).toHaveAttribute("data-scans", "local/startup,Fiction/refresh,History/refresh");
});

test("a second library can be saved while the first indexes and a partial result stays visible", async ({
  page,
}) => {
  await (await openInbox(page)).getByRole("button", { name: "Cancel", exact: true }).click();
  await closeInbox(page);
  await page.evaluate(() => {
    location.hash = "#libraries";
  });
  const body = page.locator("body");
  for (const name of ["First", "Second"]) {
    await createFolderLibrary(page, name);
    await expect(body).toHaveAttribute("data-scans", "local/startup,First/refresh");
  }
  const panel = await openInbox(page);
  await expect(panel.getByText("1 library waiting to scan")).toBeVisible();
  await panel.getByRole("button", { name: "Clear history" }).click();
  await expect(panel.getByText("1 library waiting to scan")).toBeVisible();
  await expect(panel.getByRole("button", { name: "Cancel" })).toBeVisible();
  await page.evaluate(() => window.dispatchEvent(new Event("release-first")));
  await expect(body).toHaveAttribute("data-scans", "local/startup,First/refresh,Second/refresh");
  await expect(page.getByText(/Scan incomplete.*First/)).toBeVisible();
});

test("cancelling startup also stops the queue", async ({ page }) => {
  await openInbox(page);
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(page.getByText(/Refreshing.*Local/)).toHaveCount(0);
  await expect(page.locator("body")).toHaveAttribute("data-scans", "local/startup");
});
