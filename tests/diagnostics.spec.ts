import { expect, type Page, test } from "@playwright/test";
import pkg from "../package.json" with { type: "json" };

async function setup(page: Page) {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.name));
  page.on("console", (m) => {
    if (["error", "warning"].includes(m.type())) errors.push(m.text());
  });
  await page.addInitScript(() => {
    let config = { enabled: false, level: "info", keep: 500, retentionDays: 0 };
    let cleared = false;
    const body = () => document.body.dataset;
    Object.defineProperty(navigator, "clipboard", {
      value: {
        writeText: async (text: string) => {
          body().copy = text;
        },
      },
    });
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          args?: {
            request: {
              op: string;
              config: typeof config;
              confirmed: boolean;
              after: number;
              selection: { ids: number[] };
            };
          },
        ) {
          const r = args?.request;
          if (cmd === "library" && r?.op === "list") return [];
          if (cmd === "diagnostics")
            return {
              runtime: "Tauri 2",
              architecture: "x86_64",
              schema: 7,
              platform: "windows",
              commit: "fixture",
              logLevel: "info",
              database: "strigis.sqlite3",
              dataPath: "$DATA",
            };
          if (cmd === "cloud") {
            if (r?.op === "test" || r?.op === "run") {
              body().sync = r.op;
              return null;
            }
            return [
              {
                config: {
                  id: "a",
                  enabled: true,
                  name: "Fixture",
                  provider: "webdav",
                  server: "https://private.invalid",
                },
                report: { result: "timeout", duration: 20, retries: 1 },
                events: [{ result: "timeout", probe: 0 }],
                pending: 2,
                requested: 1,
                success: null,
                conflicts: [],
                missing: [],
              },
            ];
          }
          if (cmd === "backup") return null;
          if (cmd !== "developer" || !r) return;
          if (r.op === "policy") return config;
          if (r.op === "configure") {
            config = r.config;
            body().retention = String(config.retentionDays);
            return config;
          }
          if (r.op === "logDays") return ["2026-12-23"];
          if (r.op === "logPage")
            return {
              entries: [{ at: Date.now(), level: "info", event: "reader.opened" }],
              before: null,
            };
          if (!config.enabled) {
            body().leak = "true";
            throw Error("disabled");
          }
          switch (r.op) {
            case "logs":
              body().logRequest = JSON.stringify(r);
              return true;
            case "system":
              return {
                built: 1700000000,
                debug: true,
                webview: "138.0",
                osVersion: "11.0",
                features: ["developer"],
                capabilities: ["offline"],
              };
            case "sample":
              return {
                network: "wifi",
                metrics: {
                  last: { parse: 12, query: 3 },
                  tasks: {},
                  slow: [],
                  memory: 10000000,
                  queries: 12,
                  peak: 8,
                },
                entries:
                  r.after || cleared
                    ? []
                    : [
                        {
                          id: 2,
                          at: 1700000000000,
                          event: "ui.exception",
                          level: "error",
                          subsystem: "ui",
                        },
                        {
                          id: 1,
                          at: 1700000000000,
                          event: "sync.failed",
                          level: "warn",
                          subsystem: "synchronization",
                        },
                      ],
              };
            case "signal":
              body().signal = JSON.stringify(r);
              return;
            case "preview":
              return { ticket: "fixture", text: JSON.stringify({ entries: r.selection.ids }) };
            case "save":
              body().saved = "yes";
              return true;
            case "check":
              return { version: 7, target: 7, size: 108000, tables: { books: 3000 }, ok: true };
            case "optimize":
              body().optimized = String(r.confirmed);
              return;
            case "clear":
              cleared = r.confirmed;
              body().cleared = String(cleared);
              return;
          }
        },
      },
    });
  });
  await page.goto("/#settings/advanced");
  await expect(page).toHaveTitle("Strigis Reader");
  await expect(page.getByRole("checkbox", { name: "Developer mode" })).not.toBeChecked();
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await expect(page.locator("body")).not.toHaveAttribute("data-leak");
  const toggle = page.getByRole("checkbox", { name: "Developer mode" });
  await toggle.focus();
  await page.keyboard.press("Space");
  await expect(page.getByRole("heading", { name: "Diagnostics dashboard" })).toBeVisible();
  await expect(page).toHaveURL(/#settings\/advanced$/);
  await expect(page.locator(".diagnostics")).toContainText("138.0");
  await expect(page.locator(".diagnostics")).toContainText(pkg.version);
  return errors;
}
test("read daily logs and configure automatic deletion", async ({ page }) => {
  const errors = await setup(page);
  await page.getByText("Daily logs", { exact: true }).click();
  const daily = page.locator(".daily");
  await expect(daily.getByText("reader.opened")).toBeVisible();
  await daily.getByLabel("Automatically delete old log files").check();
  await daily.getByRole("spinbutton").fill("14");
  await daily.locator('button[type="submit"]').click();
  await expect(page.locator("body")).toHaveAttribute("data-retention", "14");
  await daily.getByLabel("Automatically delete old log files").uncheck();
  await daily.locator('button[type="submit"]').click();
  await expect(page.locator("body")).toHaveAttribute("data-retention", "0");
  expect(errors).toEqual([]);
});

const button = (p: Page, name: string) => p.getByRole("button", { name, exact: true });
async function section(page: Page, name: string) {
  const selector = page.locator(".section-select select");
  if (await selector.isVisible()) await selector.selectOption({ label: name });
  else await button(page, name).click();
}
async function capture(p: Page, name: string) {
  if (process.env.STRIGIS_SCREENSHOTS)
    await p.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/stage9-${test.info().project.name}-${name}.png`,
      animations: "disabled",
    });
}
test("optional collection, sanitized exceptions, filtered selection and local ZIP preview", async ({
  page,
}) => {
  const errors = await setup(page);
  await page.evaluate(() =>
    window.dispatchEvent(
      new ErrorEvent("error", { message: "private note", filename: "https://private.invalid" }),
    ),
  );
  await expect(page.locator("body")).toHaveAttribute(
    "data-signal",
    JSON.stringify({ op: "signal", kind: "exception" }),
  );
  await section(page, "Event log");
  await page.getByRole("searchbox").fill("exception");
  await expect(page.locator(".event")).toHaveCount(1);
  await page.getByLabel("Subsystem").selectOption("ui");
  await expect(button(page, "Save selected as log file")).toBeDisabled();
  await button(page, "Select all matches").click();
  await button(page, "Save selected as log file").click();
  await expect(page.locator("body")).toHaveAttribute(
    "data-log-request",
    JSON.stringify({ op: "logs", ids: [2], text: true }),
  );
  await button(page, "Save selected as JSON").click();
  await expect(page.locator("body")).toHaveAttribute(
    "data-log-request",
    JSON.stringify({ op: "logs", ids: [2], text: false }),
  );
  await button(page, "Copy selected").click();
  await expect(page.locator("body")).toHaveAttribute("data-copy", /ui.exception/);
  await section(page, "Support bundle");
  await button(page, "Preview support bundle").click();
  await expect(page.getByRole("textbox")).toHaveValue('{"entries":[2]}');
  await button(page, "Save ZIP locally").click();
  await expect(page.locator("body")).toHaveAttribute("data-saved", "yes");
  await section(page, "Event log");
  await page.locator(".diagnostics summary").click();
  await button(page, "Delete diagnostic logs").click();
  await expect(page.locator("body")).not.toHaveAttribute("data-cleared");
  await button(page, "Confirm removal").click();
  await expect(page.locator(".event")).toHaveCount(0);
  await page.getByRole("checkbox", { name: "Developer mode" }).uncheck();
  await page.goto("/#settings/developer");
  await expect(page.locator(".diagnostics")).toHaveCount(0);
  expect(errors).toEqual([]);
});
test("maintenance guard, retry, measurement and keyboard targets", async ({ page }) => {
  const errors = await setup(page);
  await section(page, "Database");
  await button(page, "Check database integrity").click();
  await expect(page.getByRole("status")).toContainText("passed");
  await button(page, "Optimize database").click();
  await expect(page.locator("body")).not.toHaveAttribute("data-optimized");
  await button(page, "Confirm optimization").click();
  await expect(page.locator("body")).toHaveAttribute("data-optimized", "true");
  await section(page, "Synchronization");
  await button(page, "Retry synchronization").click();
  await expect(page.locator("body")).toHaveAttribute("data-sync", "run");
  await button(page, "Test connection").click();
  await expect(page.locator("body")).toHaveAttribute("data-sync", "test");
  await section(page, "Performance");
  await expect(page.locator(".diagnostics")).toContainText("12 ms");
  await expect(
    page.locator(".facts div").filter({ hasText: "Mean frame interval" }).locator("dd"),
  ).not.toHaveText("Unavailable");
  await page.evaluate(() => window.scrollTo(0, 0));
  const select = page.locator(".section-select");
  if (await select.isVisible())
    await select.evaluate((el) => el.scrollIntoView({ block: "start" }));
  await capture(page, "performance");
  const targets = await page
    .locator(".diagnostics button:visible, .diagnostics select:visible")
    .evaluateAll((nodes) =>
      nodes.map((el) => [
        el.getBoundingClientRect().height,
        el.getAttribute("aria-label") || el.textContent?.trim(),
      ]),
    );
  expect(targets.every(([h, name]) => Number(h) >= 44 && name)).toBeTruthy();
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  expect(errors).toEqual([]);
});
test("German diagnostics at large text with reduced motion", async ({ page }) => {
  const errors = await setup(page);
  await page.evaluate(() => {
    location.hash = "settings/general";
  });
  await page.locator(".detail select").first().selectOption("de");
  await page.evaluate(() => {
    location.hash = "settings/accessibility";
  });
  await page.getByRole("slider").press("End");
  await page.locator(".detail input[type=checkbox]").last().check();
  await page.evaluate(() => {
    location.hash = "settings/developer";
  });
  await expect(page.locator(".diagnostics")).toContainText("Diagnoseübersicht");
  for (const name of await page.locator(".diagnostics .tabs button").allTextContents()) {
    await section(page, name.trim());
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1)).toBe(
      true,
    );
  }
  expect(errors).toEqual([]);
});
