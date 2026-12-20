// UX audit group C's flows (2.0): the creator journeys, on the app's own page with every request
// faked in the spec (page.route), the whole fake app's vite server, at 1440 and 1024.
//   npx playwright test -c tests/ux-c.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["ux-c-*.spec.ts"],
  timeout: 90_000,
  workers: 2,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results/ux-c",
  use: { baseURL: `http://127.0.0.1:${port}`, headless: true, actionTimeout: 8000, launchOptions: { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } },
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
  ],
  webServer: {
    command: `node node_modules/vite/bin/vite.js --config tests/fake-app/vite.config.ts --port ${port} --strictPort`,
    cwd: "..",
    url: `http://127.0.0.1:${port}/`,
    reuseExistingServer: false,
    timeout: 240_000,
  },
});
