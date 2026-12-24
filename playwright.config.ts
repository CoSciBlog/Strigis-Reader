import { availableParallelism } from "node:os";
import { defineConfig } from "@playwright/test";
import { testPlan } from "./scripts/test-app";

const baseURL = "http://127.0.0.1:4173";
export default defineConfig({
  testDir: "tests",
  fullyParallel: true,
  workers: testPlan(availableParallelism()).browsers,
  webServer: {
    command: "pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort",
    url: baseURL,
  },
  use: {
    baseURL,
    locale: "en-US",
    colorScheme: "light",
    channel: process.platform === "win32" ? "msedge" : undefined,
  },
  projects: [
    { name: "desktop", use: { viewport: { width: 1440, height: 960 } } },
    {
      name: "phone",
      use: { viewport: { width: 360, height: 740 }, hasTouch: true, isMobile: true },
    },
  ],
});
