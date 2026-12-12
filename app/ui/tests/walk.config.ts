// The studio/tools walkthrough (walk-studio.spec.ts): the app's own page with every request faked
// (LS_API at a closed port), screenshots of every studio and tool at the walk's widths:
//   LS_SHOTS=<dir> npx playwright test -c tests/walk.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5311;

export default defineConfig({
  testDir: ".",
  testMatch: process.env.LS_WALK_MATCH ? process.env.LS_WALK_MATCH.split(" ") : ["walk-*.spec.ts"],
  timeout: 300_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true, actionTimeout: 8000 },
  projects: [{ name: "walk", use: { viewport: { width: 1440, height: 900 } } }],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true, timeout: 120_000 },
});
