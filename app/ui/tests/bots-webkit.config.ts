// The fake-app specs (bots.config.ts: every request faked, Vite only) in WebKit, the Mac app's
// engine. Pass the specs to run:
//   npx playwright test -c tests/bots-webkit.config.ts career-locker-deck career-coach
// (npx playwright install webkit once, if it isn't there)
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({
  ...base,
  projects: [{ name: "webkit", use: { browserName: "webkit", viewport: { width: 1440, height: 900 } } }],
});
