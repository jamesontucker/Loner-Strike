// Player-reported fixes for 2.0 (fixes200.spec.ts): the radio saying why a station didn't play, and
// the warning about another bot brain or a bot pack's files. Every request faked, so only Vite runs:
//   npx playwright test -c tests/fixes200.config.ts        (LS_SHOTS=<folder>: pictures too)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5262;

export default defineConfig({
  testDir: ".",
  testMatch: ["fixes200.spec.ts"],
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
  webServer: { command: `node node_modules/vite/bin/vite.js --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
