import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    let finish: ((saved: boolean) => void) | undefined;
    Object.assign(window, {
      isTauri: true,
      __TAURI_INTERNALS__: {
        async invoke(
          cmd: string,
          args: {
            request?: {
              op: string;
              token?: string;
              previews?: boolean;
              version?: string;
              digest?: string;
              prepare?: boolean;
            };
            page?: string;
          } = {},
        ) {
          const r = args.request;
          if (cmd === "diagnostics")
            return { platform: "Windows", architecture: "x64", runtime: "WebView2" };
          if (cmd === "project_link") {
            document.body.dataset.destination = args.page;
            return;
          }
          if (cmd !== "updates" || !r) return null;
          const recording = document.body.dataset;
          const pkg = {
            name: location.search.includes("android")
              ? "Strigis-Reader-0.2.0-android-arm64-signed.apk"
              : "Strigis-Reader-0.2.0-windows-x64-portable.zip",
            size: 2097152,
            digest: "abc",
          };
          switch (r.op) {
            case "check":
              recording.checks = String(Number(recording.checks ?? 0) + 1);
              if (!r.previews) return null;
              if (location.search.includes("private") && r.token !== "example") throw "access";
              return {
                version: "0.2.0",
                preview: false,
                package: location.search.includes("missing") ? null : pkg,
              };
            case "download":
              recording.downloads = String(Number(recording.downloads ?? 0) + 1);
              recording.prepare = String(r.prepare);
              if (
                r.digest !== pkg.digest ||
                r.version !== "0.2.0" ||
                !r.previews ||
                (location.search.includes("private") && r.token !== "example")
              )
                throw "changed";
              if (location.search.includes("slow"))
                return new Promise<boolean>((resolve) => {
                  finish = resolve;
                });
              return true;
            case "install":
              if (!recording.prepare || r.digest !== pkg.digest || r.token !== undefined)
                throw "invalid";
              recording.installs = String(Number(recording.installs ?? 0) + 1);
              if (location.search.includes("expired")) throw "expired";
              if (recording.installs === "1") throw "denied";
              return;
            case "cancel":
              finish?.(false);
              return;
            case "progress":
              return pkg.size / 2;
            default:
              throw Error(r.op);
          }
        },
      },
    });
  });
});

test("Android asks for access only on install and can retry the same verified APK", async ({
  page,
}) => {
  await page.goto("/?android#about");
  await page.getByRole("button", { name: "Check for updates" }).click();
  const body = page.locator("body");
  const install = page.getByRole("button", { name: "Install update" });
  await expect(install).toHaveCount(0);
  await page.getByRole("button", { name: "Download update" }).click();
  await expect(body).toHaveAttribute("data-prepare", "true");
  await expect(page.getByText(/Download verified/)).toBeVisible();
  expect(await body.getAttribute("data-installs")).toBeNull();
  await install.click();
  await expect(page.locator(".updates [role=alert]")).toContainText("not allowed");
  await install.click();
  await expect(page.getByText(/Confirm the installation/)).toBeVisible();
  await expect(body).toHaveAttribute("data-downloads", "1");
  await expect(body).toHaveAttribute("data-installs", "2");
  await expect(page.locator(".updates [role=alert]")).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("Android can recover from a missing APK or just save it", async ({ page }) => {
  await page.goto("/?android&expired#settings/general");
  await page.getByRole("button", { name: "Check for updates" }).click();
  await page.getByRole("button", { name: "Download update" }).click();
  await page.getByRole("button", { name: "Install update" }).click();
  await expect(page.locator(".updates [role=alert]")).toContainText("no longer available");
  await page.getByRole("button", { name: "Save APK separately" }).click();
  await expect(page.getByText(/SHA-256 verified/)).toBeVisible();
  await expect(page.locator("body")).toHaveAttribute("data-prepare", "false");
  await expect(page.locator("body")).toHaveAttribute("data-installs", "1");
});

test("private release check is explicit, selects a channel and saves only after confirmation", async ({
  page,
}) => {
  await page.goto("/?private#about");
  const check = page.getByRole("button", { name: "Check for updates" });
  await expect(check).toBeVisible();
  expect(await page.locator("body").getAttribute("data-checks")).toBeNull();
  await check.click();
  await expect(page.locator(".updates [role=alert]")).toContainText("Cannot access");
  await page.getByText("Access private releases").click();
  await page.getByLabel("GitHub token").fill("example");
  await check.click();
  await expect(page.getByText("Version 0.2.0 is available")).toBeVisible();
  await page.getByRole("button", { name: "Download update" }).click();
  await expect(page.getByText(/SHA-256 verified/)).toBeVisible();
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain("example");
  await page.getByLabel("Include pre-releases").uncheck();
  await check.click();
  await expect(page.getByText(/No newer version/)).toBeVisible();
  await page.getByRole("link", { name: "Releases on GitHub" }).click();
  await expect(page.locator("body")).toHaveAttribute("data-destination", "releases");
});

test("settings show progress, allow cancellation and handle missing packages", async ({ page }) => {
  await page.goto("/?slow#settings/general");
  await page.getByRole("button", { name: "Check for updates" }).click();
  await page.getByRole("button", { name: "Download update" }).click();
  await expect(page.getByText("Downloading 50%")).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  if (process.env.STRIGIS_SCREENSHOTS)
    await page.screenshot({
      path: `${process.env.STRIGIS_SCREENSHOTS}/updates-${test.info().project.name}.png`,
      animations: "disabled",
    });
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(page.getByText("Download cancelled.")).toBeVisible();
  await page.goto("/?missing#about");
  await page.getByRole("button", { name: "Check for updates" }).click();
  await expect(page.getByText(/No matching package/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Download update" })).toHaveCount(0);
});
