// The overlay window and its preview (career-overlay.spec.ts) in Chromium (the Windows app's WebView2
// engine) and WebKit (the Mac app's, and WebKitGTK's on Linux), every request faked (app-fakes), so
// only Vite runs - not the Tools dev server the default config starts (cargo and a game):
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/overlay.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5253;

export default defineConfig({
  testDir: ".",
  testMatch: ["career-overlay.spec.ts"],
  timeout: 60_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
  webServer: { command: `node node_modules/vite/bin/vite.js --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
