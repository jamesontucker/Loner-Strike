// botpeople2-120's tests (botchat.spec.ts): Bot chat (the lines bots say, the person's own) and
// Bot people › Hobbies, every request faked from the app's own answers (fixtures/botchat, written by
// botchat.rs the_ui_fixtures_are_what_the_app_answers), so only Vite runs; point LS_API at a closed
// port so nothing real answers:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/botchat.config.ts
// (Chromium at two sizes, and WebKit: --project webkit; LS_SHOTS=<folder> for pictures)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5251;

export default defineConfig({
  testDir: ".",
  testMatch: ["botchat.spec.ts"],
  timeout: 45_000,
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
