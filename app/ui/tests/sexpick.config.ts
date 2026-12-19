// sexpick.spec.ts (Man or woman everywhere a person is made): the app's own page with every request
// faked (Vite only), Chromium at two sizes.
//   npx playwright test -c tests/sexpick.config.ts          (LS_SHOTS=<folder> for pictures, LS_SEXPICK=1 checks)
import { defineConfig } from "@playwright/test";
import base from "./bots.config";

export default defineConfig({
  ...base,
  testMatch: ["sexpick.spec.ts"],
  timeout: 45_000,
});
