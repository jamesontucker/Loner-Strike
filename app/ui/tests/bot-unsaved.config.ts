// Review 4 batch 1's spec (bot-unsaved.spec.ts): Bot chat, Bot people and Crosshair & config keep
// unsaved work, in the app's own page with every request faked (Vite only), Chromium at two sizes and
// WebKit (the Mac app's engine):
//   npx playwright test -c tests/bot-unsaved.config.ts          (LS_SHOTS=<folder> for pictures)
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({
  ...base,
  testMatch: ["bot-unsaved.spec.ts"],
  timeout: 45_000,
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
});
