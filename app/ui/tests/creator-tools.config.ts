// Review 4's creator tool fixes (Skin Studio looks, the nav-only map pickers, Tactics at 820x600,
// Community removes, Creature Studio wording): every request faked, so it needs only Vite. Chromium
// at two sizes and WebKit (the Mac app's engine):
//   npx playwright test -c tests/creator-tools.config.ts
// (npx playwright install chromium webkit once, if they aren't there)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5247;

export default defineConfig({
  testDir: ".",
  testMatch: ["skin-reopen-look.spec.ts", "creator-tools-r4.spec.ts"],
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
