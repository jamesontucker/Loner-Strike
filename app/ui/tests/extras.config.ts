// extras-120's tests (extras.spec.ts): Named bots and the BotProfile.db import, Career's stats
// export, what each AI feature needs. Every request faked, so only Vite runs; point LS_API at a
// closed port so nothing real answers:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/extras.config.ts
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5249;

export default defineConfig({
  testDir: ".",
  testMatch: ["extras.spec.ts", "bot-played.spec.ts"],
  timeout: 30_000,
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
