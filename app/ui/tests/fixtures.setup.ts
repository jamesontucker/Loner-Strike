// tests/fixtures.config.ts's setup: the fixtures written into the dev server's game copy and app
// folder (never the real game: LS_TEST_GAME is the copy the dev server was started on).
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { writeGameFixtures } from "./game-fixtures.mjs";

export default function setup() {
  const game = process.env.LS_TEST_GAME;
  if (!game || !existsSync(game)) throw new Error("LS_TEST_GAME: the dev server's game copy (the fixtures are written into it)");
  writeGameFixtures(game, process.env.LS_TEST_MOD || "cstrike");
  const bin = process.env.LS_DEV_BIN;
  const app = process.env.LS_APP_DIR;
  if (!bin || !app) {
    console.log("fixtures: no LS_DEV_BIN / LS_APP_DIR, so no MVP trim skins (skins2-trim.spec.ts needs them)");
    return;
  }
  const r = spawnSync(bin, ["tools::skintrim::tests::write_trim_skins", "--ignored", "--exact", "--nocapture", "--test-threads", "1"], {
    env: { ...process.env, LS_TRIM_APP: app, LS_TRIM_WEAPONS: process.env.LS_TRIM_WEAPONS || "ak47,m4a1" },
    encoding: "utf8",
  });
  if (r.status !== 0) throw new Error(`write_trim_skins: ${r.error ?? ""}${r.stdout ?? ""}${r.stderr ?? ""}`.slice(-2000));
}
