// Every station live in headless Edge (Windows' WebView2 engine): radio-live-all.spec.ts. Vite only,
// every app request faked; run it on the Windows PC. The page is at 127.0.0.1 as the app's is: SomaFM
// turns away a localhost Referer (and a "HeadlessChrome" user agent; WebView2's is a plain Edge one).
//   set LS_API=http://127.0.0.1:9&& npx playwright test -c tests/radio-live.config.ts
import { defineConfig } from "@playwright/test";
const port = Number(process.env.LS_VITE_PORT) || 5262;
export default defineConfig({
  testDir: ".",
  testMatch: ["radio-live-all.spec.ts", "radio-soak.spec.ts"],
  timeout: 45_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results-radio",
  use: { baseURL: `http://127.0.0.1:${port}`, headless: true, launchOptions: { args: ["--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36 Edg/159.0.0.0"] } },
  projects: [{ name: "edge", use: { browserName: "chromium", channel: "msedge", viewport: { width: 1440, height: 900 } } }],
  webServer: { command: `node node_modules/vite/bin/vite.js --host 127.0.0.1 --port ${port} --strictPort`, cwd: "..", url: `http://127.0.0.1:${port}/`, reuseExistingServer: false, timeout: 120_000 },
});
