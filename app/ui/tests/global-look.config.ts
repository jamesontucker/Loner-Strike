// global-look.spec.ts (the fake app, Vite only, as bots.config.ts) in Chromium and WebKit:
//   npx playwright test -c tests/global-look.config.ts
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({
  ...base,
  testMatch: ["global-look.spec.ts"],
  projects: [
    { name: "chromium", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
});
