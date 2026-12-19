// cz-pass.spec.ts (Condition Zero defaults), the app's own page with every request faked (Vite only), Chromium at two
// sizes and WebKit: npx playwright test -c tests/cz-pass.config.ts (LS_SHOTS=<folder> for pictures)
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({
  ...base,
  testMatch: ["cz-pass.spec.ts"],
  timeout: 45_000,
  projects: [
    { name: "large", use: { browserName: "chromium", viewport: { width: 1440, height: 900 } } },
    { name: "small", use: { browserName: "chromium", viewport: { width: 1024, height: 680 } } },
    { name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } },
  ],
});
