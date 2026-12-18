// The radio's stations (radio-stations.spec.ts) in Chromium at two sizes and in WebKit, every request faked
// (app-fakes), so only Vite runs - not the Tools dev server the default config starts (cargo and a game):
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/radio.config.ts
// (LS_RADIO_LIVE=1: the streams play too)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5252;

export default defineConfig({
  testDir: ".",
  testMatch: ["radio-stations.spec.ts"],
  timeout: 45_000,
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
