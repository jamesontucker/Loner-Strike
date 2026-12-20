// The r62 Windows bench fixes (winbench-r62.spec.ts) and the pages they touched (setup, Career's
// week, Host): the app's own page with every request faked, so it needs only Vite, not the Rust
// side. Point LS_API at a closed port so nothing real answers:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/winbench-r62.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["winbench-r62.spec.ts", "firstrun-settings-r4.spec.ts", "onboarding.spec.ts", "career-week.spec.ts", "career.spec.ts", "career-ux.spec.ts", "host-r4b16.spec.ts", "winbench-c13.spec.ts"],
  timeout: 20_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
