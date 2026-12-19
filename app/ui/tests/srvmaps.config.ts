// srvmaps-120's test (rotation-server-maps.spec.ts): a server's rotation maps it doesn't have,
// copied from your game. Every request faked (the whole fake app behind the page), so only Vite
// runs; point LS_API at a closed port so nothing real answers. Microsoft Edge (installed) draws it:
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/srvmaps.config.ts
// (with the Rotation & extras and server page specs it touches: LS_SPECS=all)
import { defineConfig } from "@playwright/test";

const port = Number(process.env.LS_VITE_PORT) || 5263;

export default defineConfig({
  testDir: ".",
  testMatch: process.env.LS_SPECS === "all" ? ["rotation-server-maps.spec.ts", "extras-rotation-main.spec.ts", "server-sections.spec.ts", "play-page.spec.ts"] : ["rotation-server-maps.spec.ts"],
  timeout: 30_000,
  workers: 1,
  reporter: [["list"]],
  outputDir: process.env.LS_OUT || "../test-results",
  use: { baseURL: `http://localhost:${port}`, headless: true, browserName: "chromium", channel: "msedge" },
  projects: [
    { name: "large", use: { viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { viewport: { width: 1024, height: 680 } } },
  ],
  webServer: { command: `npx vite --port ${port} --strictPort`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
