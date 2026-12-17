// The world in Career (career-regions.spec.ts) in Chromium and WebKit, against Vite alone (every
// request faked):
//   npx playwright test -c tests/regions.config.ts
// (npx playwright install webkit once, if it isn't there)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["career-regions.spec.ts"],
  timeout: 30_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
  webServer: { command: process.env.LS_VITE_CMD || `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
