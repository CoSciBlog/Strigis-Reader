import { expect, test } from "@playwright/test";
import type { Action, NetworkSource } from "../src/catalog";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const network: NetworkSource[] = [];
    let evictFinished = false;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(cmd: string, { request: r }: { request: Action }) {
          if (cmd !== "library") throw Error(cmd);
          switch (r.op) {
            case "list":
              return [
                {
                  id: "lib",
                  name: "Books",
                  copy: 0,
                  recursive: 1,
                  evictFinished: Number(evictFinished),
                  network,
                  systemSmb: location.search.includes("android"),
                },
              ];
            case "configure":
              evictFinished = r.evictFinished;
              return;
            case "books":
              return { items: [], collections: [] };
            case "status":
              return { busy: false };
            case "localAccess":
              return true;
            case "browseNetwork": {
              if (r.config.server.endsWith("bad")) throw "networkAuth";
              return {
                folders: r.config.path ? [] : ["Bücher & Meer", "Nord"],
                books: r.config.path ? 2 : 0,
              };
            }
            case "connectNetwork": {
              if (!r.config.path && r.config.provider === "nextcloud") throw "networkFolder";
              network.push({ id: "n1", name: r.name, provider: r.config.provider });
              return { visited: 2, added: 2, busy: false };
            }
            case "disconnectNetwork":
              network.length = 0;
              return;
            default:
              throw Error(r.op);
          }
        },
      },
    });
  });
});

test("browse a network directory, index, reopen and disconnect without retaining passwords", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("/#libraries");
  const button = page.getByRole("button", { name: /Network folders/ });
  await button.click();
  const sheet = page.getByRole("dialog");
  await sheet.getByLabel("Server address").fill("https://cloud.example");
  await sheet.getByLabel("Username").fill("demo");
  await sheet.getByLabel("Password", { exact: true }).fill("synthetic-value");
  await sheet.getByRole("button", { name: "Browse folders" }).click();
  await expect(sheet.getByText(/Books in subfolders/)).toBeVisible();
  await expect(sheet.getByText(/Opening a book downloads it/)).toBeVisible();
  await sheet.getByRole("button", { name: "Bücher & Meer" }).click();
  await expect(sheet.getByRole("textbox", { name: "Subfolder", exact: true })).toHaveValue(
    "Bücher & Meer",
  );
  await expect(sheet.getByText("2 supported files here")).toBeVisible();
  expect(await sheet.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBeTruthy();
  await sheet.getByRole("button", { name: "Up one level" }).click();
  await sheet.getByRole("button", { name: "Nord" }).click();
  await sheet.getByLabel("Display name (optional)").fill("North");
  await sheet.getByRole("button", { name: "Add folder" }).click();
  await expect(sheet).not.toBeVisible();
  await page.getByText("Library settings", { exact: true }).click();
  const evict = page.getByRole("checkbox", { name: /Remove cached network copies/ });
  await expect(evict).not.toBeChecked();
  await evict.check();
  await expect(evict).toBeEnabled();
  await expect(evict).toBeChecked();
  await button.click();
  await expect(sheet.getByText("North", { exact: true })).toBeVisible();
  await sheet.getByText("Add another source").click();
  await expect(sheet.getByLabel("Password", { exact: true })).toHaveValue("");
  await sheet.getByText("Cancel").click();
  await sheet.getByRole("button", { name: "Disconnect" }).click();
  await sheet.getByRole("button", { name: "Disconnect" }).click();
  await expect(sheet.getByRole("combobox", { name: "Provider", exact: true })).toBeVisible();
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain("synthetic-value");
  expect(errors).toEqual([]);
});

test("German provider switching, error handling, FTP consent and the system folder picker", async ({
  page,
}, info) => {
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await page.goto("/?android#libraries");
  const sheet = page.getByRole("dialog");
  await page.getByRole("button", { name: "Netzwerkordner" }).click();
  const provider = sheet.locator("select");
  await provider.selectOption("webdav");
  await sheet.getByLabel("Serveradresse").fill("https://server.bad");
  await sheet.getByRole("button", { name: "Ordner durchsuchen" }).click();
  await expect(sheet.getByRole("alert")).toContainText("Zugriff verweigert");
  await provider.selectOption("ftp");
  await sheet.getByLabel("Serveradresse").fill("ftp://nas.example.org");
  await expect(sheet.getByRole("button", { name: "Ordner durchsuchen" })).toBeDisabled();
  await sheet.getByRole("checkbox").check();
  await sheet.getByText("Zugriff auf das lokale Netzwerk erlauben").click();
  await sheet.getByRole("button", { name: "Ordner durchsuchen" }).click();
  await expect(sheet.getByRole("button", { name: "Nord", exact: true })).toBeVisible();
  expect(await sheet.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBeTruthy();
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/network-${info.project.name}.png`,
    });
  await sheet.getByRole("button", { name: "Verbindung ändern" }).click();
  await provider.selectOption("smb");
  await expect(sheet.getByLabel("Serveradresse")).toHaveCount(0);
  await sheet.getByRole("button", { name: "SMB-Ordner auswählen" }).click();
  await expect(sheet).not.toBeVisible();
  await page.getByRole("button", { name: /Netzwerkordner/ }).click();
  await expect(sheet.getByText("SMB", { exact: true }).first()).toBeVisible();
});
