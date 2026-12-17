// The live match page's tests (career-live.spec.ts) in Chromium at two widths and in WebKit (the Mac
// app's engine), every request faked, so it needs only Vite:
//   npx playwright test -c tests/career-live.config.ts       (LS_SHOTS=<folder>: pictures too)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["career-live.spec.ts"],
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
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
