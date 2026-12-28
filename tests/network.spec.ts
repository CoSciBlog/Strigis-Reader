import { expect, type Page, test } from "@playwright/test";
import type { Status } from "../src/activity/data";
import type { Action, Book, Location, NetworkSource } from "../src/catalog";
import { closeInbox, openInbox } from "./inbox";

async function menu(page: Page, german = false) {
  await page
    .getByRole("button", { name: german ? "Aktionen für Books" : "Actions for Books" })
    .click();
}
async function edit(page: Page) {
  await menu(page);
  await page.getByRole("menuitem", { name: "Edit library" }).click();
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    const network: NetworkSource[] = [];
    let evictFinished = false;
    const managed = location.search.includes("manager");
    if (managed) network.push({ id: "source", name: "North", provider: "nextcloud" });
    if (location.search.includes("multi")) {
      network.push({ id: "south", name: "South", provider: "webdav" });
    }
    const state = {
      network: "wifi",
      used: {},
      pins: [] as { source: string; folder: string; name: string; library: string }[],
      policy: {
        parallel: 1,
        retries: 2,
        wifi: false,
        days: 0,
        reserve: 0,
        interval: 0,
        ahead: 0,
        limits: {} as Record<string, number>,
      },
    };
    let attempts = 0;
    let status: Status = "reading";
    let cancelTransfer: (() => void) | undefined;
    const pending = { downloadTotal: 1, visited: 0, added: 0, unchanged: 0, failed: 0 };
    const online = location.search.includes("online");
    const remote = {
      name: online ? "Shore.epub" : "Shore.txt",
      folder: "North/",
      source: "source",
      relative: "Photo/Rights/",
      managed: 0,
      missing: 0,
      remote: 1,
    };
    const locations: Location[] = online
      ? [remote]
      : [remote, { ...remote, managed: 1, remote: 0, cached: 1 }];
    const book: Book = {
      id: "shore",
      title: "Shore",
      author: "",
      series: "",
      number: "",
      language: "",
      added: 1,
      preferred: "file",
      favorite: 0,
      cover: null,
      tags: [],
      collections: [],
      files: [{ id: "file", size: 7_649_850, format: online ? "EPUB" : "TXT", locations }],
    };
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          ...[cmd, args]:
            | ["library", { request: Action }]
            | [
                "activity",
                { request: { op: "status"; status: Status } | { op: "progress" | "marks" } },
              ]
        ) {
          if (cmd === "activity") {
            const r = args.request;
            if (r.op === "progress") return { status, latest: 0.8, furthest: 0.8 };
            if (r.op === "marks")
              return [
                { id: "m", kind: "bookmark", title: "Beach", body: "Remember this", quote: "" },
              ];
            if (r.op === "status") {
              status = r.status;
              document.body.dataset.readingStatus = status;
              if (evictFinished && status === "finished") locations.splice(1);
            }
            return;
          }
          if (cmd !== "library") throw Error(cmd);
          const r = args.request;
          switch (r.op) {
            case "offlineState":
              return structuredClone(state);
            case "networkKind":
              return state.network;
            case "saveOffline":
              state.policy = JSON.parse(JSON.stringify(r.policy));
              document.body.dataset.parallel = String(r.policy.parallel);
              return structuredClone(state);
            case "offlinePin":
              state.pins = r.enabled
                ? [{ source: r.source, folder: r.folder, name: "North", library: "lib" }]
                : [];
              return structuredClone(state);
            case "offlinePlan":
              return [{ book: "shore", file: "file", library: "lib", size: 500 }];
            case "connections":
              return [];
            case "list":
              return [
                {
                  id: "lib",
                  name: "Books",
                  copy: 0,
                  recursive: 1,
                  evictFinished: Number(evictFinished),
                  collections: [{ id: "c1", name: "Coast", bookCount: book.collections.length }],
                  network,
                  hasSources: Number(location.search.includes("startup")),
                  systemSmb: location.search.includes("android"),
                },
              ];
            case "createWithSource":
              if (
                r.source.kind !== "network" ||
                r.source.config.path !== "Nord" ||
                !("password" in r.source.config) ||
                r.source.config.password !== "synthetic-value"
              )
                throw Error("network");
              document.body.dataset.created = r.name;
              return "new";
            case "scan":
              document.body.dataset.scan = r.library;
              if (r.mode === "startup")
                await new Promise<void>((resolve) =>
                  window.addEventListener("end-startup", () => resolve(), { once: true }),
                );

              return { busy: false, visited: 2 };
            case "configure":
              evictFinished = r.evictFinished;
              for (const [source, enabled] of Object.entries(r.rootPins)) {
                state.pins = state.pins.filter((p) => p.source !== source || p.folder);
                const name = network.find((n) => n.id === source)?.name;
                if (!name) throw "networkFolder";
                if (enabled) state.pins.push({ source, name, folder: "", library: "lib" });
              }
              return Object.keys(r.rootPins).length ? structuredClone(state) : null;
            case "cacheFiles":
              if (
                r.library !== "lib" ||
                r.files.length !== 1 ||
                r.files[0]?.book !== book.id ||
                r.files[0].file !== "file"
              )
                throw Error("wrong download");
              document.body.dataset.download = r.files[0].file;
              if (location.search.includes("delayed") || (managed && !attempts++)) {
                await new Promise<void>((resolve) => {
                  cancelTransfer = resolve;
                });
                cancelTransfer = undefined;
                return { ...pending, busy: false, cancelled: true };
              }
              if (location.search.includes("offline"))
                return {
                  downloadTotal: 1,
                  visited: 1,
                  added: 0,
                  unchanged: 0,
                  failed: 1,
                  networkError: "networkIo",
                };
              locations.push({ ...remote, remote: 0, managed: 1, cached: 1 });
              return { downloadTotal: 1, visited: 1, added: 1, unchanged: 0, failed: 0 };
            case "home": {
              const preview = {
                id: book.id,
                title: book.title,
                library: "lib",
                cover: null,
                remoteFile: null,
              };
              return {
                opened: status === "reading" ? [{ ...preview, progress: 0.8 }] : [],
                added: [preview],
                favorites: book.favorite ? [preview] : [],
              };
            }
            case "readTarget":
              if (r.library !== "lib" || r.book !== book.id) return null;
              document.body.dataset.lookup = r.book;
              return structuredClone(book);
            case "favorite":
              if (r.books[0] !== book.id) throw "missing";
              book.favorite = Number(r.enabled);
              return;
            case "assign":
              if (r.collection !== "c1" || r.books[0] !== book.id) throw "missing";
              book.collections.push(r.collection);
              return;
            case "books":
              return {
                roots: online
                  ? [{ id: "source", name: "North", paths: ["Photo/Rights/"], network: 1 }]
                  : [],
                items: online || location.search.includes("cached") ? [book] : [],
                collections: [],
              };
            case "networkCover":
              if (r.book !== book.id || r.file !== book.preferred) throw Error("wrong preview");
              document.body.dataset.preview = r.book;
              if (location.search.includes("offline")) throw "networkIo";
              return document.createElement("canvas").toDataURL();
            case "details":
              return { title: book.title, tags: "" };
            case "cancel":
              cancelTransfer?.();
              return;
            case "status":
              return cancelTransfer ? { ...pending, busy: true } : { busy: false };
            case "localAccess":
              return true;
            case "driveLogin":
              return { ticket: r.provider, userCode: r.provider === "onedrive" ? "TEST-CODE" : "" };
            case "driveCancel":
              document.body.dataset.aborted = r.ticket;
              return;
            case "driveFinish":
              if (r.ticket === "onedrive") return null;
              if (r.ticket === "dropbox" && r.code !== "sample") throw "networkAuth";
              return {
                provider: r.ticket,
                server: "drive-v1",
                password: "sealed-test",
                user: "test",
                path: "",
                allowPlainFtp: false,
              };
            case "drivePick":
              return {
                provider: r.provider,
                server: "drive-v1",
                password: "sealed-test",
                user: "test",
                path: "",
                allowPlainFtp: false,
              };
            case "browseNetwork": {
              if (
                "provider" in r.config &&
                ["onedrive", "googledrive", "dropbox"].includes(r.config.provider) &&
                r.config.password !== "sealed-test"
              )
                throw "networkAuth";
              if ("connection" in r.config) throw Error("manual");
              if (r.config.server.endsWith("bad")) throw "networkAuth";
              return {
                folders: r.config.path ? [] : ["Bücher & Meer", "Nord"],
                books: r.config.path ? 2 : 0,
              };
            }
            case "connectNetwork": {
              if ("connection" in r.config) throw Error("manual");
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
  const button = page.getByRole("menuitem", { name: /Network folders/ });
  await menu(page);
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
  await edit(page);
  const evict = page.getByRole("checkbox", { name: /Remove cached network copies/ });
  await expect(evict).not.toBeChecked();
  await evict.check();
  await page.getByRole("button", { name: "Save changes" }).click();
  await edit(page);
  await expect(evict).toBeChecked();
  await page.getByRole("button", { name: "Cancel" }).click();
  await menu(page);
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
  await menu(page, true);
  await page.getByRole("menuitem", { name: "Netzwerkordner" }).click();
  const provider = sheet.locator("select");
  await provider.selectOption("webdav");
  await sheet.getByLabel("Serveradresse").fill("server.bad");
  await sheet.getByRole("button", { name: "Ordner durchsuchen" }).click();
  await expect(sheet.getByRole("alert")).toContainText("Zugriff verweigert");
  await expect(sheet.getByLabel("Serveradresse")).toHaveValue("https://server.bad");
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
  await menu(page, true);
  await page.getByRole("menuitem", { name: /Netzwerkordner/ }).click();
  await expect(sheet.getByText("SMB", { exact: true }).first()).toBeVisible();
});

test("German book details show the saved reading position for a cached title", async ({
  page,
}, info) => {
  await page.addInitScript(() => Object.defineProperty(navigator, "language", { value: "de-DE" }));
  await page.goto("/?cached#libraries/lib/shore");
  const details = page.getByRole("dialog", { name: "Shore" });
  await expect(details.getByText("7,65 MB", { exact: true })).toBeVisible();
  const bar = details.getByRole("progressbar", { name: "Lesefortschritt" });
  await expect(bar).toBeInViewport();
  await expect(bar).toHaveJSProperty("value", 0.8);
  await expect(details.getByText("Lesefortschritt 80 %")).toBeVisible();
  await expect(details.getByText(/Am weitesten/)).toHaveCount(0);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/progress-${info.project.name}.png`,
    });
});

test("marking a cached book Finished updates availability without closing its details", async ({
  page,
}) => {
  await page.goto("/?cached#libraries");
  await edit(page);
  const evict = page.getByRole("checkbox", { name: /Remove cached network copies/ });
  await evict.check();
  await page.getByRole("button", { name: "Save changes" }).click();
  await page.getByRole("link", { name: "Books", exact: true }).click();
  const card = page.locator("article").filter({ hasText: "Shore" });
  await expect(card).toContainText("Available offline");
  await card.getByRole("button", { name: "Actions for Shore" }).click();
  await page.getByRole("menuitem", { name: "Book information" }).click();
  const details = page.getByRole("dialog");
  await expect(details.getByText("Available offline", { exact: true })).toBeVisible();
  const status = details.getByRole("combobox", { name: "Reading status" });
  await status.selectOption("finished");
  await expect(status).toHaveValue("finished");
  await expect(details.getByText("Downloads when opened")).toBeVisible();
  await expect(card).toContainText("Network folder");
  await expect(card).not.toContainText("Available offline");
});

test("book menu changes reading status and honors optional cache cleanup", async ({ page }) => {
  await page.goto("/?cached#libraries");
  await edit(page);
  await page.getByRole("checkbox", { name: /Remove cached network copies/ }).check();
  await page.getByRole("button", { name: "Save changes" }).click();
  await page.getByRole("link", { name: "Books", exact: true }).click();
  const card = page.locator("article").filter({ hasText: "Shore" });
  const actions = card.getByRole("button", { name: "Actions for Shore" });
  await expect(card).toContainText("Available offline");
  for (const [label, status] of [
    ["Mark as read", "finished"],
    ["Mark as unread", "unread"],
  ] as const) {
    await actions.click();
    await page.getByRole("menuitem", { name: label }).click();
    await expect(card.getByRole("status")).toHaveText(
      status === "finished" ? "Finished" : "Unread",
    );
    await expect(card).toContainText("Network folder");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await actions.click();
    await page.getByRole("menuitem", { name: "Book information" }).click();
    await expect(page.getByRole("combobox", { name: "Reading status" })).toHaveValue(status);
    await page.getByRole("dialog").getByRole("button", { name: "Close", exact: true }).click();
  }
});

test("stage a network source and commit only when the new library is confirmed", async ({
  page,
}) => {
  await page.goto("/#libraries");
  const create = page.getByRole("dialog", { name: "New library" });
  const sheet = page.getByRole("dialog", { name: "Network folders" });
  await page.getByRole("button", { name: "New library" }).click();
  await create.getByRole("textbox").fill("Travel");
  await create.getByRole("button", { name: "Add network folder" }).click();
  await sheet.getByLabel("Server address").fill("https://cloud.example");
  await sheet.getByLabel("Username").fill("demo");
  await sheet.getByLabel("Password", { exact: true }).fill("synthetic-value");
  await sheet.getByRole("button", { name: "Browse folders" }).click();
  await sheet.getByRole("button", { name: "Nord" }).click();
  await sheet.getByRole("button", { name: "Use selection" }).click();
  await expect(sheet).not.toBeVisible();
  await expect(create).toContainText("Nord");
  await expect(page.locator("body")).not.toHaveAttribute("data-created", /.+/);
  await create.getByRole("button", { name: "Create library" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-created", "Travel");
  await expect(page.locator("body")).toHaveAttribute("data-scan", "new");
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain("synthetic-value");
});

test("an online EPUB shows a cover on the shelf and in details without becoming offline", async ({
  page,
}) => {
  await page.goto("/?online#libraries/lib");
  const card = page.locator("article").filter({ hasText: "Shore" });
  await expect(card.locator(".jacket img")).toHaveJSProperty("naturalWidth", 300);
  await expect(card).toContainText("Network folder");
  await card.getByRole("button", { name: "Actions for Shore" }).click();
  await page.getByRole("menuitem", { name: "Book information" }).click();
  const details = page.getByRole("dialog");
  await expect(details.locator(".jacket img")).toHaveJSProperty("naturalWidth", 300);
  await expect(details.getByText("Downloads when opened")).toBeVisible();
});

test("download from the book menu without opening the reader and show offline availability", async ({
  page,
}) => {
  await page.goto("/?online#libraries/lib");
  const button = page.getByRole("button", { name: "Actions for Shore" });
  await button.click();
  await page.getByRole("menuitem", { name: "Download book" }).click();
  await expect(await openInbox(page)).toContainText("Download complete");
  await closeInbox(page);
  await expect(page.locator("article")).toContainText("Available offline");
  await button.click();
  await expect(page.getByRole("menuitem", { name: "Available offline" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.getByRole("menuitem", { name: "Book information" }).click();
  await expect(page.getByRole("dialog").getByRole("button", { name: "Download book" })).toHaveCount(
    0,
  );
});

test("queue a download during a scan, cancel it and queue again", async ({ page }) => {
  await page.goto("/?online&startup#libraries/lib");
  await expect(page.locator("body")).toHaveAttribute("data-scan", "lib");
  const queue = async () => {
    await page.getByRole("button", { name: "Actions for Shore" }).click();
    await page.getByRole("menuitem", { name: "Download book" }).click();
    await expect(await openInbox(page)).toContainText("Download queued · Shore");
  };
  await queue();
  await page
    .locator(".job")
    .filter({ hasText: "Download queued" })
    .getByRole("button", { name: "Cancel" })
    .click();
  await expect(page.getByText("Download queued · Shore")).toHaveCount(0);
  await closeInbox(page);
  await queue();
  await expect(page.locator("body")).not.toHaveAttribute("data-download", /.+/);
  await page.evaluate(() => window.dispatchEvent(new Event("end-startup")));
  await expect(page.getByText("Download complete")).toBeVisible();
  await closeInbox(page);
  await expect(page.locator("article")).toContainText("Available offline");
});

test("cancel an active download and leave the book online", async ({ page }) => {
  await page.goto("/?online&delayed#libraries/lib");
  const button = page.getByRole("button", { name: "Actions for Shore" });
  await button.click();
  await page.getByRole("menuitem", { name: "Download book" }).click();
  await openInbox(page);
  await expect(page.getByRole("progressbar", { name: "Downloading" })).toBeVisible();
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(page.getByText("Download cancelled · Shore")).toBeVisible();
  await closeInbox(page);
  await expect(page.locator("article")).not.toContainText("Available offline");
  await button.click();
  await expect(page.getByRole("menuitem", { name: "Download book" })).toBeEnabled();
});

test("confirm a nested folder download only after reviewing the selection", async ({ page }) => {
  await page.goto("/?online#libraries/lib");
  await page.locator(".folder-toggle").click();
  await page.locator('.folder-open[title="Photo"]').click();
  const menu = page.getByRole("button", { name: "Actions for Rights" });
  const dialog = page.getByRole("dialog");
  await menu.click();
  await page.getByRole("menuitem", { name: "Download folder" }).click();
  await expect(dialog).toContainText("1 file");
  await expect(dialog).toContainText("7.65 MB");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(page.locator("body")).not.toHaveAttribute("data-download", /.+/);
  await menu.click();
  await page.getByRole("menuitem", { name: "Download folder" }).click();
  await dialog.getByRole("button", { name: "Download folder" }).click();
  await expect(await openInbox(page)).toContainText("Download complete");
  await closeInbox(page);
  await page.locator('.folder-open[title="Rights"]').click();
  await expect(page.locator("article")).toContainText("Available offline");
});

test("online book details expose reading data without requesting the file", async ({ page }) => {
  await page.goto("/?online&offline#libraries/lib");
  await page.getByRole("button", { name: "Actions for Shore" }).click();
  await page.getByRole("menuitem", { name: "Book information" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("progressbar")).toHaveAttribute("aria-valuetext", "80%");
  await dialog.getByText("Bookmarks and notes").click();
  await expect(dialog).toContainText("Remember this");
  await expect(dialog.getByRole("button", { name: "Download book" })).toBeVisible();
  await expect(dialog).not.toContainText("Download incomplete");
});

test("failed downloads in book details can be retried", async ({ page }) => {
  await page.goto("/?online&offline#libraries/lib");
  await page.getByRole("button", { name: "Actions for Shore" }).click();
  await page.getByRole("menuitem", { name: "Book information" }).click();
  const dialog = page.getByRole("dialog");
  const button = dialog.getByRole("button", { name: "Download book" });
  await button.click();
  await expect(dialog).toContainText("Download incomplete");
  await expect(dialog).toContainText("Connection failed");
  await expect(button).toBeEnabled();
});

test("an unavailable preview keeps an online title readable", async ({ page }) => {
  await page.goto("/?online&offline#libraries/lib");
  await expect(page.locator("body")).toHaveAttribute("data-preview", "shore");
  await expect(page.locator("article .jacket strong")).toHaveText("Shore");
});

test("pin a source, pause the queue and resume in the manager", async ({ page }) => {
  await page.goto("/?online&manager#libraries/lib");
  await page.locator(".folder-toggle").click();
  await expect(page.getByRole("button", { name: "Keep offline" })).toHaveCount(0);
  await page.getByRole("button", { name: "Actions for Photo" }).click();
  await expect(page.getByRole("menuitem", { name: /Keep offline/ })).toBeVisible();
  await page.keyboard.press("Escape");
  await page.locator(".shelf-back").click();
  await edit(page);
  const pin = page.getByRole("checkbox", { name: "Keep offline", exact: true });
  await pin.check();
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await edit(page);
  await expect(pin).not.toBeChecked();
  await pin.check();
  await page.getByRole("button", { name: "Save changes" }).click();
  await openInbox(page);
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await page.getByRole("link", { name: /Download manager/ }).click();
  const panel = page.locator(".manager");
  await expect(panel).toContainText("Paused");
  await expect(panel).toContainText("North");
  await panel.getByRole("button", { name: "Resume", exact: true }).click();
  await expect(panel).toContainText("No pending downloads");
  await panel.getByRole("spinbutton", { name: /Parallel files/ }).fill("3");
  await panel.getByRole("button", { name: "Save download rules" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-parallel", "3");
  await panel.getByRole("button", { name: "Stop keeping offline" }).click();
  await expect(panel).not.toContainText("North");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("library settings keep network roots independent", async ({ page }) => {
  await page.goto("/?online&manager&multi#libraries");
  const north = page.getByRole("checkbox", { name: /Keep offline.*North/ });
  const south = page.getByRole("checkbox", { name: /Keep offline.*South/ });
  const save = page.getByRole("button", { name: "Save changes" });
  await edit(page);
  await north.check();
  await save.click();
  await edit(page);
  await expect(north).toBeChecked();
  await expect(south).not.toBeChecked();
  await north.uncheck();
  await south.check();
  await save.click();
  await edit(page);
  await expect(north).not.toBeChecked();
  await expect(south).toBeChecked();
});

test("cloud storage grant browses subfolders and connects the correct provider", async ({
  page,
}) => {
  for (const [provider, label] of [
    ["onedrive", "OneDrive"],
    ["googledrive", "Google Drive"],
    ["dropbox", "Dropbox"],
  ] as const) {
    await page.goto(`/?android&${provider}#libraries`);
    await menu(page);
    await page.getByRole("menuitem", { name: /Network folders/ }).click();
    const sheet = page.getByRole("dialog");
    await sheet.getByRole("combobox", { name: "Provider", exact: true }).selectOption(provider);
    await expect(sheet.getByLabel("Server address")).toHaveCount(0);
    if (provider === "googledrive")
      await expect(sheet.getByText(/Connect directly/)).toHaveCount(0);
    await sheet.getByRole("button", { name: `Choose a ${label} folder` }).click();
    await sheet.getByRole("button", { name: "Browse folders" }).click();
    await sheet.getByRole("button", { name: "Nord" }).click();
    await sheet.getByRole("button", { name: "Add folder" }).click();
    await expect(sheet).not.toBeVisible();
    await menu(page);
    await page.getByRole("menuitem", { name: /Network folders/ }).click();
    await expect(sheet.getByText(`${label} · Nord`, { exact: true })).toBeVisible();
    await expect(sheet).not.toContainText("sealed-test");
    await expect(sheet.getByText(label, { exact: true })).toBeVisible();
  }
});
test("switching drives cancels pending sign-in and only an authorized account can browse", async ({
  page,
}) => {
  await page.goto("/#libraries");
  await menu(page);
  await page.getByRole("menuitem", { name: /Network folders/ }).click();
  const sheet = page.getByRole("dialog");
  const provider = sheet.getByRole("combobox", { name: "Provider", exact: true });
  await provider.selectOption("onedrive");
  await sheet.getByText(/Connect directly/).click();
  await sheet.getByLabel("OAuth client ID").fill("example");
  await sheet.getByRole("button", { name: "Sign in with OneDrive" }).click();
  await expect(sheet.getByText("TEST-CODE")).toBeVisible();
  await provider.selectOption("googledrive");
  await expect(page.locator("body")).toHaveAttribute("data-aborted", "onedrive");
  await sheet.getByText(/Connect directly/).click();
  await expect(sheet.getByLabel("Desktop OAuth client secret")).toBeVisible();
  await provider.selectOption("dropbox");
  await sheet.getByText(/Connect directly/).click();
  await sheet.getByLabel("Dropbox app key").fill("fixture");
  await expect(sheet.getByRole("button", { name: "Browse folders" })).toBeDisabled();
  await sheet.getByRole("button", { name: "Sign in with Dropbox" }).click();
  await sheet.getByLabel("Authorization code from Dropbox").fill("sample");
  await sheet.getByRole("button", { name: "Finish sign-in" }).click();
  await expect(sheet.getByText("Access to Dropbox selected")).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Browse folders" })).toBeEnabled();
  await sheet.getByRole("button", { name: "Change access" }).click();
  await expect(sheet.getByRole("button", { name: "Browse folders" })).toBeDisabled();
  expect(await sheet.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBeTruthy();
});

test("Home book menus update status, downloads, collections and favorites without starting the reader", async ({
  page,
}) => {
  await page.goto("/?online");
  const button = (row: string) =>
    page.locator(`.shelves .${row}`).getByRole("button", { name: "Actions for Shore" });
  const action = (name: string) => page.getByRole("menuitem", { name, exact: true });
  await expect(button("opened")).toBeVisible();
  await expect(page.locator("body")).not.toHaveAttribute("data-lookup", /.+/);
  await button("opened").focus();
  await page.keyboard.press("ArrowDown");
  await expect(action("Book information")).toBeFocused();
  await expect(page.getByRole("menuitem")).toHaveCount(6);
  await expect(action("Add to favorites")).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("Escape");
  await expect(button("opened")).toBeFocused();
  await button("opened").click();
  await action("Download book").click();
  await expect(page.locator("body")).toHaveAttribute("data-download", "file");
  await button("added").click();
  await expect(action("Available offline")).toHaveAttribute("aria-disabled", "true");
  await action("Add to favorites").click();
  await button("favorites").click();
  await action("Remove from favorites").click();
  await expect(button("favorites")).toHaveCount(0);
  await button("added").click();
  await action("Add to collection").click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: "Coast" }).click();
  await expect(dialog).toHaveCount(0);
  await button("opened").click();
  await action("Add to collection").click();
  await expect(dialog.getByRole("button", { name: /Coast/ })).toBeDisabled();
  await page.keyboard.press("Escape");
  await button("opened").click();
  await action("Mark as read").click();
  await expect(page.locator("body")).toHaveAttribute("data-reading-status", "finished");
  await expect(button("opened")).toHaveCount(0);
  await button("added").click();
  await action("Mark as unread").click();
  await expect(page.locator("body")).toHaveAttribute("data-reading-status", "unread");
  await expect(page).toHaveURL(/\?online$/);
  await button("added").click();
  await action("Book information").click();
  await expect(page).toHaveURL(/#libraries\/lib\/shore$/);
  await expect(page.getByRole("dialog", { name: "Shore" })).toBeVisible();
});
