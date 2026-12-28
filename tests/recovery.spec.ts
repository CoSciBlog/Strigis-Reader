import { expect, type Page, test } from "@playwright/test";
import pkg from "../package.json" with { type: "json" };
import { closeInbox, openInbox } from "./inbox";

async function setup(page: Page) {
  await page.addInitScript(() => {
    let added = false;
    let cancel: (() => void) | undefined;
    let downloads = 0;
    let size = 2048;
    const book = {
      title: "The wild shore",
      author: "Robin",
      summary: "<img src=x onerror=alert()>",
      formats: [
        { format: "EPUB", token: "epub" },
        { format: "PDF", token: "pdf" },
      ],
    };
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          args: {
            request?: {
              op: string;
              source?: string;
              destination?: string;
              folder?: { connection: string; path: string };
              target?: { connection: string; path: string };
              name?: string;
              config?: { path: string };
              token: string;
              categories: string[];
              credentials: boolean;
              replace: boolean;
              category: string;
              library: string;
            };
          },
        ) {
          const r = args?.request;
          if (cmd === "diagnostics")
            return {
              runtime: "Tauri",
              architecture: "x64",
              platform: "windows",
              commit: "fixture",
            };
          if (cmd === "library" && r?.op === "connections")
            return [
              { id: "dav", provider: "nextcloud", name: "Saved", canSync: true },
              { id: "ftp", provider: "ftp", name: "Unsupported", canSync: false },
            ];
          if (cmd === "library" && r?.op === "browseNetwork")
            return { folders: r.config?.path ? [] : ["Copies"] };
          if (cmd === "library") return [{ id: "lib", name: "Oak shelf" }];
          if (cmd === "cloud" && r?.op === "createFolder") {
            document.body.dataset.created = [r.target?.connection, r.target?.path, r.name].join(
              "/",
            );
            return;
          }
          if (cmd === "cloud") return [];
          if (!r) return;
          if (cmd === "opds") {
            if (r.op === "list")
              return added
                ? [{ id: "shelf", name: "Shore", server: "https://catalog.invalid" }]
                : [];
            if (r.op === "save") {
              added = true;
              return;
            }
            if (r.op === "browse")
              return { title: "Voyages", items: [book], next: "page2", search: "filter" };
            if (r.op === "download") {
              if (r.token !== "pdf" || r.library !== "lib") throw "invalid";
              if (downloads++) return "book";
              return new Promise((_res, reject) => {
                cancel = () => reject("cancelled");
              });
            }
            if (r.op === "cancel") cancel?.();
            if (r.op === "status") return { received: 50, total: 100 };
          }
          if (cmd === "backup") {
            if ((r.destination ?? r.source) === "network") {
              if (r.folder?.connection !== "dav") throw "invalid";
              document.body.dataset.folder = `${r.op}/${r.folder.path}`;
            }
            if (r.op === "list") return { accounts: [], rows: [], retention: 5 };
            if (r.op === "create") {
              if (r.credentials) throw "credentials";
              return 400;
            }
            if (r.op === "inspect")
              return {
                stamp: Date.now(),
                ticket: "demo",
                version: 1,
                categories: ["progress", "bookmarks"],
                credentials: false,
                count: 3,
                shelves: [{ id: "lib", name: "Oak", count: 3, missing: 1 }],
              };
            if (r.op === "restore") {
              if (!r.replace || r.categories.length !== 1 || r.categories[0] !== "progress")
                throw "invalid";
              return { applied: 1, skipped: 1 };
            }
          }
          if (cmd === "storage_info") {
            if (r.op === "clear" && r.category === "covers") size = 0;
            return {
              database: 7654321,
              covers: size,
              downloads: 1234567,
              temporary: 0,
              backups: 4200,
              logs: 290,
              policy: { covers: 32, sections: 3, location: "data" },
              alternate: true,
            };
          }
          return null;
        },
      },
    });
  });
}
const capture = async (page: Page, name: string) => {
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/stage8-${test.info().project.name}-${name}.png`,
      animations: "disabled",
      fullPage: true,
    });
};
test("OPDS opt-in, inert remote markup, format, cancellation and offline link", async ({
  page,
}) => {
  await setup(page);
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  await page.goto("/#catalogs");
  await button("Add catalog").click();
  await page.getByLabel("Catalog name").fill("Shore");
  await page.getByLabel("Server URL").fill("https://catalog.invalid");
  await button("Save catalog").click();
  await button("Browse").click();
  await expect(button("Next page")).toBeVisible();
  await page.getByRole("searchbox").fill("sea");
  await button("Search catalog").click();
  await page.getByRole("button", { name: /The wild shore/ }).click();
  await expect(page.locator("article img")).toHaveCount(0);
  await page.getByLabel("File format").selectOption("pdf");
  await capture(page, "catalog");
  await button("Download book").click();
  await expect(page.getByRole("progressbar")).toHaveAttribute("value", "50");
  await button("Cancel").click();
  await expect(await openInbox(page)).toContainText("Operation cancelled.");
  await closeInbox(page);
  await button("Download book").click();
  await expect(page.getByRole("link", { name: "View in library" })).toHaveAttribute(
    "href",
    "#libraries/lib/book",
  );
});
test("browse a saved network folder for backup and restore without sync", async ({ page }) => {
  await setup(page);
  await page.goto("/#settings/backup");
  const form = page.locator("form");
  async function selectFolder() {
    await form.locator("select").first().selectOption("network");
    const connections = form.getByLabel("Cloud connection");
    await expect(connections.locator("option")).toHaveCount(2);
    await connections.selectOption("dav");
    await form.getByRole("button", { name: "Copies" }).click();
    await expect(form.locator(".path")).toContainText("/Copies");
  }
  await selectFolder();
  await form.getByRole("button", { name: "New folder" }).click();
  await page.getByLabel("Folder name").fill("December");
  await page.getByRole("button", { name: "Create folder" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-created", "dav/Copies/December");
  await expect(form.locator(".path")).toContainText("/Copies/December");
  await form.getByRole("button", { name: "Create backup", exact: true }).click();
  await expect(page.locator("body")).toHaveAttribute("data-folder", "create/Copies/December");
  await page.locator(".tabs").getByText("Restore", { exact: true }).click();
  await selectFolder();
  await expect(form.getByRole("button", { name: "New folder" })).toHaveCount(0);
  await form.getByRole("button", { name: "Verify and preview" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-folder", "inspect/Copies");
  await expect(page.getByText("Verified backup")).toBeVisible();
});

test("backup privacy defaults, selective preview and explicit replacement", async ({ page }) => {
  await setup(page);
  await page.goto("/#settings/backup");
  const button = (name: string) => page.locator("form").getByRole("button", { name, exact: true });
  await expect(page.getByLabel(/Include sync logins/)).toHaveCount(0);
  await page.getByLabel("Encrypt this backup").check();
  await expect(page.getByLabel(/Include sync logins/)).not.toBeChecked();
  await page.getByLabel("Encrypt this backup").uncheck();
  await button("Create backup").click();
  await expect(await openInbox(page)).toContainText("Backup saved");
  await closeInbox(page);
  await page.locator(".tabs").getByText("Restore", { exact: true }).click();
  await button("Verify and preview").click();
  await expect(page.getByText("Verified backup")).toBeVisible();
  await page.getByLabel("Bookmarks", { exact: true }).uncheck();
  await page
    .getByLabel("When data already exists")
    .selectOption({ label: "Replace matching records" });
  await button("Restore").click();
  await expect(page.getByText(/Apply this selection/)).toBeVisible();
  await capture(page, "restore");
  await button("Confirm restore").click();
  await expect(await openInbox(page)).toContainText("Applied 1 · Skipped 1");
});
test("protect downloads, clear thumbnails and check repository links", async ({ page }) => {
  await setup(page);
  await page.goto("/#settings/storage");
  await expect(page.getByText("Downloaded books")).toBeVisible();
  await expect(page.getByRole("button", { name: /Clear · Downloaded/ })).toHaveCount(0);
  await capture(page, "storage");
  await page.getByRole("button", { name: /Clear · Generated/ }).click();
  await page.getByRole("button", { name: "Confirm removal" }).click();
  await expect(await openInbox(page)).toContainText("Cleared the selected data.");
  await page.goto("/#about");
  await expect(page.locator(".project-links a")).toHaveCount(3);
  await expect(page.locator(".project-links a").last()).toHaveAttribute(
    "href",
    `${pkg.repository}/issues`,
  );
  await expect(page.getByText(/Tauri.*fixture/)).toBeVisible();
});
