// Playwright against a Vite dev server started by hand (no Rust: the specs fake the routes)
import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "/Users/jameson/loner-strike-weapons/app/ui/tests",
  outputDir: "/private/tmp/claude-501/-Users-jameson/a1c85d27-df33-445d-9b50-85a20aff9c24/scratchpad/pw-out",
  timeout: 90_000, workers: 1, reporter: [["list"]],
  use: { baseURL: "http://localhost:5391", browserName: "chromium", headless: true },
  projects: [{ name: "large", use: { viewport: { width: 1440, height: 900 } } }, { name: "small", use: { viewport: { width: 1024, height: 680 } } }],
});
