// stab-fix-app-120 (2.0 stability review fixes): its own spec plus the specs of the areas it touches
// (Mic spammers, a server's rotation maps and copies, the Rules page, Jump to), every request faked,
// so only Vite runs; point LS_API at a closed port so nothing real answers:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/stab-fix.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5472;
const ALL = ["stab-fix.spec.ts", "micspam.spec.ts", "rotation-server-maps.spec.ts", "extras-rotation-main.spec.ts", "server-sections.spec.ts", "nav-hubs.spec.ts", "botmemory.spec.ts", "side-nav.spec.ts"];

export default defineConfig({
  testDir: ".",
  testMatch: process.env.LS_SPECS ? process.env.LS_SPECS.split(",") : ALL,
  timeout: 45_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true, screenshot: "only-on-failure" },
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
