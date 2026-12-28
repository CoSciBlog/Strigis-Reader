import { expect, type Page, test } from "@playwright/test";
import type { Action, CloudConnection } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const saved: CloudConnection[] = [];
    const lib = { id: "one", name: "Books", copy: 0, recursive: 1 };
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd === "cloud") {
            if (r.op === "list") return [];
            const submission = r as unknown as {
              op: string;
              connection?: string;
              target: { connection: string; path: string };
              name: string;
              secret: { password: string };
            };
            if (submission.op === "createFolder") {
              const { target, name } = submission;
              document.body.dataset.created = JSON.stringify({ target, name });
              if (name === "Existing") throw "folderExists";
              if (name === "Denied") throw "folderDenied";
              return;
            }
            if (submission.op === "save" && !submission.secret.password)
              document.body.dataset.sync = submission.connection;
            return;
          }
          if (cmd !== "library") return;
          switch (r.op) {
            case "list":
              return [lib];
            case "connections":
              return structuredClone(saved);
            case "status":
              return { busy: false };
            case "saveConnection":
              document.body.dataset.checked = r.config.server;
              if (r.config.server.startsWith("http://")) throw "networkHttps";
              if (r.config.server.endsWith(".bad")) throw "networkAuth";
              if (r.config.provider === "nextcloud" && r.config.password !== "synthetic-password")
                throw "networkAuth";
              if (saved.some((c) => c.name === r.name)) throw "connectionName";
              saved.push({
                id: r.config.provider,
                provider: r.config.provider,
                name: r.name,
                uses: 0,
                canSync: Number(r.config.provider === "nextcloud"),
              });
              return r.config.provider;
            case "renameConnection": {
              const item = saved.find((c) => c.id === r.id);
              if (item) item.name = r.name;
              return;
            }
            case "removeConnection":
              saved.splice(
                saved.findIndex((c) => c.id === r.id),
                1,
              );
              return;
            case "browseNetwork":
              if (!("connection" in r.config)) {
                document.body.dataset.browsed = r.config.server;
              } else {
                const key = r.config.connection;
                if (!saved.some((c) => c.id === key)) throw "connectionMissing";
              }
              return { folders: r.config.path ? [] : ["Fiction"], books: 1 };
            case "connectNetwork":
            case "createWithSource": {
              if (r.op === "createWithSource" && r.source.kind !== "network") throw "networkConfig";
              const config =
                r.op === "connectNetwork"
                  ? r.config
                  : r.source.kind === "network"
                    ? r.source.config
                    : null;
              if (!config || !("connection" in config) || Object.keys(config).length !== 2)
                throw "networkConfig";
              const match = saved.find((c) => c.id === config.connection);
              if (!match) throw "connectionMissing";
              match.uses++;
              document.body.dataset.link = [r.op, match.id, config.path].join("/");
              return r.op === "connectNetwork" ? { busy: false, visited: 1 } : "new";
            }
            case "scan":
              return { busy: false, visited: 1 };
            default:
              return null;
          }
        },
      },
    });
  });
});
async function nextcloud(page: Page) {
  await page.getByRole("button", { name: "Add connection" }).click();
  const dialog = page.getByRole("dialog", { name: "Add connection" });
  await dialog.getByLabel("Connection name").fill("Personal");
  await dialog.getByLabel("Server address").fill("https://cloud.example");
  await dialog.getByLabel("Username").fill("demo");
  await dialog.getByLabel("Password", { exact: true }).fill("synthetic-password");
  await dialog.getByRole("button", { name: "Check and save" }).click();
  await expect(dialog).toBeHidden();
}
test("create a child in a saved cloud connection and explicitly accept its sync path", async ({
  page,
}) => {
  await page.goto("/#connections");
  await nextcloud(page);
  await page.goto("/#sync");
  await page.getByRole("button", { name: "Add account" }).click();
  await page.getByLabel("Cloud connection").selectOption("nextcloud");
  const browse = page.getByRole("button", { name: "Browse folders" });
  const picker = page.getByRole("dialog", { name: "Sync path" });
  const modal = page.getByRole("dialog", { name: "New folder" });
  const start = picker.getByRole("button", { name: "New folder" });
  const input = modal.getByLabel("Folder name");
  const submit = modal.getByRole("button", { name: "Create folder" });
  await browse.click();
  await picker.getByRole("button", { name: "Fiction" }).click();
  await start.click();
  await expect(input).toBeFocused();
  for (const invalid of ["  ", ".", "..", "a/b", "a\\b", "x?", "x#", "ä".repeat(256)]) {
    await input.fill(invalid);
    await expect(submit).toBeDisabled();
  }
  await modal.getByRole("button", { name: "Cancel" }).click();
  await expect(page.locator("body")).not.toHaveAttribute("data-created");
  await expect(picker).toContainText("/Fiction");
  await start.click();
  await input.fill("Existing");
  await submit.click();
  await expect(modal.getByRole("alert")).toContainText("taken");
  await input.fill("Denied");
  await submit.click();
  await expect(modal.getByRole("alert")).toContainText("write permission");
  await input.fill("  .Bücher + 50%  ");
  await input.press("Enter");
  await expect(modal).toBeHidden();
  await expect(page.locator("body")).toHaveAttribute(
    "data-created",
    JSON.stringify({
      target: { connection: "nextcloud", path: "Fiction" },
      name: ".Bücher + 50%",
    }),
  );
  await expect(picker).toContainText("/Fiction/.Bücher + 50%");
  const path = page.locator(".sync-path > label input");
  await expect(path).toHaveValue("");
  await picker.getByRole("button", { name: "Use selection" }).click();
  await expect(path).toHaveValue("Fiction/.Bücher + 50%");
});

test("a saved connection can be selected in new and existing libraries and in sync", async ({
  page,
}) => {
  await page.goto("/#connections");
  await nextcloud(page);
  await page.getByRole("button", { name: "Check", exact: true }).click();
  await expect(await openInbox(page)).toContainText("“Personal” is reachable.");
  await closeInbox(page);
  await page.getByRole("button", { name: "Rename connection" }).click();
  await page.getByRole("textbox", { name: "Connection name" }).fill("Shared");
  await page.getByRole("button", { name: "Save changes" }).click();
  await expect(page.getByRole("heading", { name: "Shared" })).toBeVisible();
  await page.evaluate(() => {
    location.hash = "libraries";
  });
  await page.getByRole("button", { name: "Actions for Books" }).click();
  await page.getByRole("menuitem", { name: "Network folders" }).click();
  const sheet = page.getByRole("dialog", { name: "Network folders" });
  const choose = async () => {
    await sheet.getByRole("combobox", { name: "Cloud connection" }).selectOption("nextcloud");
    await expect(sheet.getByLabel("Server address")).toHaveCount(0);
    await expect(sheet.locator('input[type="password"]')).toHaveCount(0);
    await sheet.getByRole("button", { name: "Browse folders" }).click();
    await expect(sheet.getByText("Shared", { exact: true })).toBeVisible();
  };
  await choose();
  await sheet.getByRole("button", { name: "Fiction" }).click();
  await sheet.getByRole("button", { name: "Add folder" }).click();
  await expect(page.locator("body")).toHaveAttribute(
    "data-link",
    "connectNetwork/nextcloud/Fiction",
  );
  await page.getByRole("button", { name: "New library" }).click();
  const create = page.getByRole("dialog", { name: "New library" });
  await create.getByRole("textbox").fill("Two");
  await create.getByRole("button", { name: "Add network folder" }).click();
  await choose();
  await sheet.getByRole("button", { name: "Use selection" }).click();
  await create.getByRole("button", { name: "Create library" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-link", "createWithSource/nextcloud/");
  await page.evaluate(() => {
    location.hash = "connections";
  });
  await expect(page.getByText(/2 linked folders/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Remove connection" })).toBeDisabled();
  await page.evaluate(() => {
    location.hash = "sync";
  });
  await page.getByRole("button", { name: "Add account" }).click();
  await page.getByRole("combobox", { name: "Cloud connection" }).selectOption("nextcloud");
  await expect(page.getByLabel("Server URL")).toHaveCount(0);
  await expect(page.getByLabel("Password or app")).toHaveCount(0);
  await page.getByLabel("Account name").fill("My reading");
  await page.getByRole("button", { name: "Browse folders" }).click();
  const picker = page.getByRole("dialog", { name: "Sync path" });
  await picker.getByRole("button", { name: "Fiction" }).click();
  await picker.getByRole("button", { name: "Use selection" }).click();
  await expect(page.getByRole("textbox", { name: "Sync path" })).toHaveValue("Fiction");
  await expect(page.getByLabel("Sync enabled")).not.toBeChecked();
  await page.getByRole("button", { name: "Save account" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-sync", "nextcloud");
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain(
    "synthetic-password",
  );
});
test("German Cloud management supports all providers, errors, consent and confirmed removal", async ({
  page,
}, info) => {
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await page.goto("/#connections");
  const add = page.getByRole("button", { name: "Verbindung hinzufügen" });
  const dialog = page.getByRole("dialog", { name: "Verbindung hinzufügen" });
  const save = dialog.getByRole("button", { name: "Prüfen und speichern" });
  await add.click();
  const provider = dialog.getByRole("combobox", { name: "Anbieter" });
  await expect(provider.locator("option")).toHaveText([
    "Nextcloud",
    "WebDAV",
    "FTP",
    "SMB",
    "OneDrive",
    "Google Drive",
    "Dropbox",
  ]);
  await dialog.getByLabel("Verbindungsname").fill("Archiv");
  for (const label of ["OneDrive", "Google Drive", "Dropbox"]) {
    await provider.selectOption({ label });
    await expect(
      dialog.getByRole("button", { name: `Ordner aus ${label} auswählen` }),
    ).toBeVisible();
    await expect(dialog.getByLabel("Serveradresse")).toHaveCount(0);
    await expect(save).toBeDisabled();
  }
  await provider.selectOption("webdav");
  await dialog.getByLabel("Serveradresse").fill("https://cloud.bad");
  await save.click();
  await expect(dialog.getByRole("alert")).toContainText("Zugriff verweigert");
  await dialog.getByLabel("Serveradresse").fill("https://cloud.example");
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/add-${info.project.name}.png`,
    });
  await save.click();
  await expect(dialog).toBeHidden();
  await add.click();
  await provider.selectOption("ftp");
  await dialog.getByLabel("Verbindungsname").fill("Lesesaal");
  await dialog.getByLabel("Serveradresse").fill("ftp://ftp.example");
  await expect(save).toBeDisabled();
  await dialog.getByRole("checkbox").check();
  await save.click();
  await expect(dialog).toBeHidden();
  await add.click();
  await provider.selectOption("smb");
  await dialog.getByLabel("Verbindungsname").fill("Heimnetz");
  await dialog.getByLabel("Serveradresse").fill("smb://nas/Buecher");
  await save.click();
  await expect(page.getByRole("heading", { name: "Heimnetz" })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/cloud-${info.project.name}.png`,
    });
  const remove = page
    .getByRole("listitem")
    .filter({ hasText: "Heimnetz" })
    .getByRole("button", { name: "Verbindung entfernen" });
  await remove.click();
  await page.getByRole("dialog").getByRole("button", { name: "Abbrechen" }).click();
  await remove.click();
  await page.getByRole("dialog").getByRole("button", { name: "Verbindung entfernen" }).click();
  await expect(page.getByRole("heading", { name: "Heimnetz" })).toHaveCount(0);
});

test("complete a Nextcloud host for browsing and saving without losing the password", async ({
  page,
}) => {
  await page.goto("/#connections");
  await page.getByRole("button", { name: "Add connection" }).click();
  const dialog = page.getByRole("dialog");
  const server = dialog.getByLabel("Server address");
  await dialog.getByLabel("Connection name").fill("Books");
  await server.fill("cloud.example:8443/instance");
  await dialog.getByLabel("Username").fill("reader");
  await expect(server).toHaveValue("https://cloud.example:8443/instance");
  await dialog.getByLabel("Password", { exact: true }).fill("synthetic-password");
  await dialog.getByLabel("Subfolder", { exact: true }).fill("/40Bücher");
  await dialog.getByRole("button", { name: "Browse folders" }).click();
  const body = page.locator("body");
  await expect(body).toHaveAttribute("data-browsed", "https://cloud.example:8443/instance");
  await dialog.getByRole("button", { name: "Check and save" }).click();
  await expect(dialog).toBeHidden();
  await expect(body).toHaveAttribute("data-checked", "https://cloud.example:8443/instance");
});

test("WebDAV checks a bare host on Enter and leaves explicit HTTP unchanged", async ({ page }) => {
  await page.goto("/#connections");
  await page.getByRole("button", { name: "Add connection" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Connection name").fill("Archive");
  await dialog.getByLabel("Provider").selectOption("webdav");
  const server = dialog.getByLabel("Server address");
  await server.fill("http://dav.example");
  await server.press("Enter");
  await expect(dialog.getByRole("alert")).toContainText("require HTTPS");
  await expect(server).toHaveValue("http://dav.example");
  await server.fill("dav.bad");
  await server.press("Enter");
  await expect(server).toHaveValue("https://dav.bad");
  await expect(page.locator("body")).toHaveAttribute("data-checked", "https://dav.bad");
  await expect(dialog.getByRole("alert")).toBeVisible();
  await server.fill("dav.example/Books/");
  await server.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(page.locator("body")).toHaveAttribute("data-checked", "https://dav.example/Books/");
});
