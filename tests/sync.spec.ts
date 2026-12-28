import { expect, test } from "@playwright/test";
import type { Account, Profile } from "../src/sync/cloud";
import { closeInbox, openInbox } from "./inbox";

test("opt in, inspect a conflict, choose a resolution and forget the binding", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.addInitScript(() => {
    let current: Account | undefined;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          {
            request: r,
          }: {
            request: {
              op: string;
              choice: string;
              config: Profile;
              name: string;
              target: { id?: string; path: string; provider?: string };
            };
          },
        ) {
          if (cmd === "library") return r.op === "browseNetwork" ? { folders: ["Sync"] } : [];
          if (cmd !== "cloud") return null;
          if (r.op === "list") return current ? [current] : [];
          if (r.op === "browse") return { folders: [] };
          if (r.op === "createFolder") {
            if (r.target.id && Object.keys(r.target).length !== 2) throw "networkConfig";
            document.body.dataset.created = [
              r.target.id ?? r.target.provider,
              r.target.path,
              r.name,
            ].join("/");
            return;
          }
          if (r.op === "save") {
            if (r.config.library !== "*" || r.config.directory !== "Sync") throw "config";
            current = {
              config: { ...r.config, id: "abc" },
              pending: 2,
              requested: 0,
              success: null,
              events: [],
              report: {},
              conflicts: [],
              missing: [],
            };
          }
          if (!current) return;
          const at = Date.now();
          if (r.op === "test") {
            current.report = { at, result: "auth", http: 401, retries: 0 };
            current.events.push({ at, result: "auth", http: 401, retries: 0 });
            throw "auth";
          }
          if (r.op === "run") {
            current.report = {
              at,
              result: "review",
              http: 200,
              retries: 1,
              metrics: { uploaded: 2, downloaded: 1, bytes: 1024 },
              duration: 600,
            };
            current.conflicts = [
              {
                key: "progress:same",
                merge: true,
                choice: "",
                revision: 2,
                preferred: "remote",
                here: at - 1000,
                there: at,
                local_deleted: false,
                remote_deleted: false,
                local_summary: { fraction: 0.2 },
                remote_summary: { fraction: 0.5 },
              },
            ];
            current.missing = [
              {
                fingerprint: "other",
                name: "Mountain.epub",
                work: "",
                identifier: "",
                format: "EPUB",
                preview: {
                  progress: { fraction: 0.31, status: "reading" },
                  marks: [
                    { id: "b", kind: "note", title: "Chapter 1", body: "At the summit", quote: "" },
                  ],
                },
              },
            ];
            current.files = [
              {
                id: "uncached",
                title: "Mountain",
                name: "Mountain.epub",
                location: "Books · Network / Fiction/Mountain.epub",
                identity: { fingerprint: "unread", format: "EPUB", identifier: "", work: "" },
              },
              {
                id: "file",
                title: "A winter garden",
                identity: { fingerprint: "same", format: "TXT", identifier: "", work: "" },
              },
            ];
          }
          if (r.op === "choose" && current.conflicts[0]) current.conflicts[0].choice = r.choice;
          if (r.op === "remove") current = undefined;
        },
      },
    });
  });
  await page.goto("/#sync");
  const button = (name: string) => page.getByRole("button", { name, exact: true });
  await button("Add account").click();
  await page.getByLabel("Account name").fill("My reading");
  await page.getByLabel("Provider").selectOption("nextcloud");
  await expect(page.getByText(/Enter the Nextcloud installation/)).toBeVisible();
  await page.getByLabel("Server URL").fill("example.invalid");
  await page.getByLabel("Username").fill("synthetic-user");
  await expect(page.getByLabel("Server URL")).toHaveValue("https://example.invalid");
  const value = crypto.randomUUID();
  await page.getByLabel("Password or app").fill(value);
  await page.getByLabel("Encrypt before").check();
  await page.getByLabel("Encryption passphrase").fill(crypto.randomUUID());
  await expect(page.getByLabel("Sync enabled")).not.toBeChecked();
  await page.getByLabel("Sync enabled").check();
  await page.getByLabel("Allow mobile data").check();
  await page.getByLabel("Wi-Fi only").check();
  await expect(page.getByLabel("Allow mobile data")).not.toBeChecked();
  await expect(page.locator(".kind input:checked")).toHaveCount(3);
  await expect(page.getByLabel("Active profile name")).toHaveCount(0);
  await expect(page.getByRole("spinbutton")).toHaveCount(0);
  await expect(page.getByRole("combobox", { name: "Library" })).toHaveCount(0);
  await button("Browse folders").click();
  await button("New folder").click();
  await page.getByLabel("Folder name").fill(".App");
  await button("Create folder").click();
  await expect(page.locator("body")).toHaveAttribute("data-created", "nextcloud//.App");
  const picker = page.getByRole("dialog", { name: "Sync path" });
  await expect(picker).toContainText("/.App");
  await picker.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("textbox", { name: "Sync path" })).toHaveValue("");
  await button("Browse folders").click();
  await button("Sync").click();
  await button("Use selection").click();
  await expect(page.getByRole("textbox", { name: "Sync path" })).toHaveValue("Sync");
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/sync-form-${test.info().project.name}.png`,
      fullPage: true,
      animations: "disabled",
    });
  await button("Save account").click();
  await expect(page.getByText(/Nextcloud · \/Sync/)).toBeVisible();
  await button("Edit account").click();
  await button("Browse folders").click();
  await button("New folder").click();
  await page.getByLabel("Folder name").fill("Books");
  await button("Create folder").click();
  await expect(page.locator("body")).toHaveAttribute("data-created", "abc/Sync/Books");
  await button("Use selection").click();
  await expect(page.getByRole("textbox", { name: "Sync path" })).toHaveValue("Sync/Books");
  await button("Cancel").last().click();
  await button("Test connection").click();
  await expect(page.getByRole("alert")).toHaveCount(0);
  const panel = await openInbox(page);
  await expect(panel).toContainText("Authentication failed");
  await expect(panel).toContainText("Pending changes");
  await closeInbox(page);
  await button("Sync now").click();
  await expect(page.getByText(/A winter garden/)).toBeVisible();
  await expect(page.getByText("Mountain.epub")).toBeVisible();
  await expect(page.getByText(/31%/)).toBeVisible();
  await page.getByText("Bookmarks and notes", { exact: true }).click();
  await expect(page.getByText("At the summit")).toBeVisible();
  await page.getByRole("button", { name: "Match edition" }).click();
  await expect(page.getByRole("combobox", { name: "Library edition" })).toContainText(
    "Fiction/Mountain.epub",
  );
  await expect(page.getByRole("status")).toHaveText("Changes need review.");
  await openInbox(page);
  await expect(panel.getByRole("link", { name: /Review sync conflicts/ })).toHaveAttribute(
    "href",
    "#settings/sync",
  );
  await closeInbox(page);
  await page.evaluate(() => window.scrollTo(0, 0));
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/stage7-${test.info().project.name}.png`,
      animations: "disabled",
      fullPage: true,
    });
  await button("Merge").click();
  await expect(button("Merge")).toHaveAttribute("aria-pressed", "true");
  await page.getByText("Sync diagnostics and log").click();
  await expect(page.locator(".cloud ol")).toContainText("401");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain(value);
  await button("Remove account").click();
  await button("Confirm removal").click();
  await expect(page.locator(".cloud article")).toHaveCount(0);
  expect(errors).toEqual([]);
});
