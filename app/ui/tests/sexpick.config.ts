// sexpick.spec.ts (Man or woman everywhere a person is made): the app's own page with every request
// faked (Vite only), Chromium at two sizes.
//   npx playwright test -c tests/sexpick.config.ts          (LS_SHOTS=<folder> for pictures, LS_SEXPICK=1 checks)
// LS_VITE_CONFIG: a test copy's own Vite config (one with its own cacheDir, when node_modules is shared)
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

const port = Number(process.env.LS_VITE_PORT) || 5247;
const own = process.env.LS_VITE_CONFIG ? ` --config ${process.env.LS_VITE_CONFIG}` : "";

export default defineConfig({
  ...base,
  testMatch: ["sexpick.spec.ts"],
  timeout: 45_000,
  webServer: { command: `npx vite --port ${port} --strictPort${own}`, cwd: "..", url: `http://localhost:${port}/`, reuseExistingServer: true },
});
