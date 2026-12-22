// The fixture specs (tests/game-fixtures.mjs): the default config's Tools dev server, over a game
// copy that has what they need written into it first (your own and installed creature types, a
// custom weapon, Career's MVP trim skins). Run it after the default config, against the same dev
// server (the fixtures change what other specs see):
//   LS_TEST_GAME=<the dev server's game copy> LS_APP_DIR=<its app folder> \
//   LS_DEV_BIN=<the test binary that serves it> npx playwright test -c tests/fixtures.config.ts
// LS_DEV_BIN makes the trim skins (the ignored Rust test skintrim::tests::write_trim_skins, the
// function Career calls) for skins2-trim.spec.ts; LS_TRIM_WEAPONS picks them (default ak47,m4a1).
import { defineConfig } from "@playwright/test";
import base from "../playwright.config";
import { FIXTURE_SPECS } from "./game-fixtures.mjs";

export default defineConfig({
  ...base,
  testDir: ".",
  testMatch: FIXTURE_SPECS,
  testIgnore: [],
  globalSetup: "./fixtures.setup.ts",
  // (Chromium at both sizes and WebKit, the Mac app's engine: every fixture spec in each)
  projects: (base.projects ?? []).filter((p) => p.name !== "edge").map((p) => ({ ...p, testMatch: undefined })),
});
