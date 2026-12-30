// Screenshot tests for the Tools pages (tests/tools.spec.ts, docs/TOOLS-DEV.md):
//   npm run test:tools          (starts `npm run tools:dev` if it isn't running)
// They load every tool page on tools-dev.html against your real game files and fail on
// console errors, crashes, or a page wider than the window. Screenshots land in test-results/.
//
// Every spec under tests/ runs here except the ones that need another server or game state, which
// their own configs run (so `npx playwright test` with this config is the whole suite's first half):
//   deck.spec.ts            tests/deck.config.ts       (the fake app: ?deck / ?gamemode)
//   i18n-200-shots.spec.ts  tests/i18n-shots.config.ts (the fake app: every language's pictures)
//   site-*.spec.ts          tests/site.config.ts       (the website, a static server over site/)
//   walk-*.spec.ts          tests/walk.config.ts       (the walkthroughs, Vite only, every request faked)
//   local-key.spec.ts       tests/local-key.config.ts  (a server started with the window key, by hand)
//   radio-live-all.spec.ts, radio-soak.spec.ts  tests/radio-live.config.ts  (headless Edge, the live stations)
//   radio-site-edge.spec.ts tests/radio-site-edge.config.ts  (headless Edge, the website over a static server)
//   tests/game-fixtures.mjs's FIXTURE_SPECS  tests/fixtures.config.ts  (after this one, on the same
//                           dev server: it writes creature types, a custom weapon and trim skins in)
import { defineConfig } from "@playwright/test";
import { FIXTURE_SPECS } from "./tests/game-fixtures.mjs";

const port = Number(process.env.LS_VITE_PORT) || 5173;

/** Specs another config runs (above). */
export const ELSEWHERE = ["deck.spec.ts", "i18n-200-shots.spec.ts", "site-*.spec.ts", "walk-*.spec.ts", "local-key.spec.ts", "radio-live-all.spec.ts", "radio-soak.spec.ts", "radio-site-edge.spec.ts", ...FIXTURE_SPECS];

export default defineConfig({
  testDir: "tests",
  testIgnore: ELSEWHERE.map((f) => `**/${f}`),
  timeout: 90_000,
  workers: 1,
  reporter: [["list"]],
  use: { baseURL: `http://localhost:${port}`, browserName: "chromium", headless: true },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
    // WebKit (the Mac app's engine) for the specs listed here (`--project webkit`;
    // `npx playwright install webkit` once)
    // (LS_WEBKIT_ALL=1, the combined re-check: every spec in WebKit too)
    // Microsoft Edge (Windows): Chromium drawing on the GPU, as the Windows app's WebView2 does
    // (Playwright's own headless Chromium draws WebGL in software); the perf specs listed here
    // (`--project edge`; LS_EDGE_ALL=1: every spec)
    { name: "edge", testMatch: process.env.LS_EDGE_ALL ? undefined : ["editor-flatperf.spec.ts", "studio-cap-perf.spec.ts", "studio-graph-drag-undo.spec.ts"], use: { browserName: "chromium", channel: "msedge", viewport: { width: 1440, height: 900 } } },
    { name: "webkit", testMatch: process.env.LS_WEBKIT_ALL ? undefined : ["callouts.spec.ts", "qa4-t2-fixes.spec.ts", "studio-help.spec.ts", "studio-ux.spec.ts", "editor-filequeue.spec.ts", "community-remix.spec.ts", "qa4-t1-plugins-demos.spec.ts", "qa4-core.spec.ts", "community-gb-credits.spec.ts", "server-name-bytes.spec.ts", "editor-stock-entities.spec.ts", "editor-popout-hold.spec.ts", "skin-recolor-part.spec.ts", "editor-extras.spec.ts", "radio-stations.spec.ts", "editor-r4b11.spec.ts", "sim-failed.spec.ts"], use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
  webServer: {
    command: "node scripts/tools-dev.mjs",
    url: `http://localhost:${port}/api/tools/dev`,
    reuseExistingServer: true,
    // (the first run builds the Rust side)
    timeout: 900_000,
    stdout: "ignore",
  },
});
