// ux-b-120's specs (hostux-*.spec.ts: the Overview's status card, a stopped server set up before
// it starts, whose settings a page changes, a mode switch's missing maps, GameBanana plugins), with
// the server-page specs they touch (LS_SPECS=all). Every request faked, so only Vite runs; point
// LS_API at a closed port:   LS_API=http://127.0.0.1:9 npx playwright test -c tests/hostux.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5268;
const touched = ["server-sections.spec.ts", "host-r4b16.spec.ts", "rotation-server-maps.spec.ts", "extras-rotation-main.spec.ts", "side-nav.spec.ts", "server-moved-links.spec.ts", "play-page.spec.ts", "nav-hubs.spec.ts", "small-screens.spec.ts", "micspam.spec.ts", "bots-tabs.spec.ts", "server-bot-voices.spec.ts", "browser-join-restart.spec.ts"];

export default defineConfig({
  testDir: ".",
  testMatch: ["hostux-*.spec.ts", ...(process.env.LS_SPECS === "all" ? touched : [])],
  timeout: 30_000,
  workers: Number(process.env.LS_WORKERS) || 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  // (a click that can't land fails in 10 s with its step named, not as the test's 30 s timeout)
  use: { baseURL: `http://localhost:${port}`, headless: true, actionTimeout: 10_000 },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
