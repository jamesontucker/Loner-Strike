// 2.0's translation pass, the pictures (i18n-200-shots.spec.ts): the main 2.0 pages in a list of
// languages at 1440x900 and 1024x680, against the whole fake Loner-Strike (tests/fake-app):
//   LS_SHOTS=<folder> LS_SHOT_LANGS="en de ar" npx playwright test -c tests/i18n-shots.config.ts
// (LS_VITE_PORT: the fake app's port; a server already up there is used)
import { rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5263;
export const SHOTS = process.env.LS_SHOTS || join(dirname(fileURLToPath(import.meta.url)), "..", "test-results", "i18n-200-shots");
// (a fresh overflow.txt each run: the main process only, the workers load this file too)
if (process.env.TEST_WORKER_INDEX === undefined) rmSync(join(SHOTS, "overflow.txt"), { force: true });

export default defineConfig({
  testDir: ".",
  testMatch: ["i18n-200-shots.spec.ts"],
  timeout: 60_000,
  workers: 2,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results/i18n-shots",
  use: { baseURL: `http://127.0.0.1:${port}`, headless: true, browserName: "chromium", actionTimeout: 10_000 },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: {
    command: `node node_modules/vite/bin/vite.js --config tests/fake-app/vite.config.ts --port ${port} --strictPort`,
    cwd: "..",
    url: `http://127.0.0.1:${port}/`,
    reuseExistingServer: true,
    timeout: 240_000,
  },
});
