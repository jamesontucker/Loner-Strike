// The Steam Deck's tests (deck.spec.ts) against the whole fake Loner-Strike: tests/fake-app/vite.config.ts,
// whose ?deck / ?gamemode address makes it a Deck. Plain Vite (bots.config.ts) never shows the app's shell
// for them, so they have this config of their own, which starts that server itself:
//   npx playwright test -c tests/deck.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5254;

export default defineConfig({
  testDir: ".",
  testMatch: ["deck.spec.ts"],
  timeout: 30_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results/deck",
  use: { baseURL: `http://127.0.0.1:${port}`, headless: true },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: {
    command: `node node_modules/vite/bin/vite.js --config tests/fake-app/vite.config.ts --port ${port} --strictPort`,
    cwd: "..",
    url: `http://127.0.0.1:${port}/`,
    reuseExistingServer: false,
    timeout: 240_000,
  },
});
