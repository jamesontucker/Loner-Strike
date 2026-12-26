// Weapon Studio's model picker (2.0.1 player report: weapon models listed, replace and remove your
// imports): every request faked, so it needs only Vite. Chromium at two sizes:
//   npx playwright test -c tests/wsmodel201.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5248;

export default defineConfig({
  testDir: ".",
  testMatch: ["weapons-models.spec.ts", "weapons-numbers.spec.ts", "weapons-layer.spec.ts", "weapons-undo-select.spec.ts"],
  timeout: 60_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
