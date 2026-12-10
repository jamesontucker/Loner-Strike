// The share dialog's tests (share.spec.ts): share-dev.html with every request faked, so it needs
// only Vite, not the Rust side:
//   npx playwright test -c tests/share.config.ts                 (Chromium)
//   npx playwright test -c tests/share.config.ts --project webkit (the Mac app's engine)
// LS_SHOTS=<folder> also saves pictures of the dialog; LS_SHARE_CARDS=<folder of rendered cards>
// shows real cards in them (cargo test share:: with SHARE_CARDS_OUT writes them).
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["share.spec.ts"],
  timeout: 30_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/share-dev.html`, reuseExistingServer: true },
});
