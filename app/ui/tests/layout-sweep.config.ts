// The layout sweep (layout-sweep.spec.ts): every main page, Career page and studio/tool in the
// app's own page with every request faked (Vite only, no Rust server), at the window widths where
// grids squeeze (900 to 1920), in Chromium and WebKit:
//   npx playwright test -c tests/layout-sweep.config.ts [--project chromium|webkit]
//   LS_SHOTS=<dir>: pictures of what it flags (LS_SWEEP_SHOTS=all: of every page at every width)
//   LS_SWEEP_MATCH="career-team.spec.ts ...": run other fake-only specs here instead (their
//   projects: large 1440 and small 1024, Chromium and WebKit)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5321;
const match = process.env.LS_SWEEP_MATCH ? process.env.LS_SWEEP_MATCH.split(" ") : ["layout-sweep.spec.ts"];
const sweep = !process.env.LS_SWEEP_MATCH;

export default defineConfig({
  testDir: ".",
  testMatch: match,
  timeout: 600_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results/layout-sweep",
  use: { baseURL: `http://localhost:${port}`, headless: true, actionTimeout: 10_000 },
  projects: sweep
    ? [
        { name: "chromium", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
        { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
      ]
    : [
        { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
        { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
        { name: "wk-large", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
        { name: "wk-small", use: { browserName: "webkit", viewport: { width: 1024, height: 680 } } },
      ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true, timeout: 180_000 },
});
