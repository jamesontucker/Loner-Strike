// left-out-banner.spec.ts (the studios, faked; Vite only, as bots.config.ts):
//   npx playwright test -c tests/left-out.config.ts
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({ ...base, testMatch: ["left-out-banner.spec.ts"], timeout: 60_000 });
