// 2.0 onboarding's tests (onboarding.spec.ts): the app's own page with every request faked, so it
// needs only Vite, not the Rust side. Point LS_API at a closed port so nothing real answers:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/onboarding.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5248;

export default defineConfig({
  testDir: ".",
  testMatch: ["onboarding.spec.ts"],
  timeout: 20_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true },
  projects: [
    { name: "w1280", use: { viewport: { width: 1280, height: 800 } } },
    { name: "small", use: { viewport: { width: 390, height: 844 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
