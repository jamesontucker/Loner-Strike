// What the fixture specs expect of their game, written into a scratch copy (never the real game).
// Used by tests/fixtures.config.ts's setup and scripts/recheck.mjs. These change what other specs
// see (creatures-qa4 wants Last Stand's own lineup, no waves.ini), so they run after the rest.
//   creature-picker.spec.ts: your own type my_runner, jo.ghoul installed by a package (mode-77) and
//     Last Stand's waves using my_runner;
//   creature-send.spec.ts: qa_crawler, a type of your own;
//   skin-studio-links.spec.ts: a custom weapon in weapons.ini, [pink_rifle] on the AK-47.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** The specs that need these (and run after everything else, in tests/fixtures.config.ts). */
export const FIXTURE_SPECS = ["creature-picker.spec.ts", "creature-send.spec.ts", "skin-studio-links.spec.ts", "skins2-trim.spec.ts"];

/** Writes the fixtures into `game` (the folder with cstrike/czero in it); each only once. */
export function writeGameFixtures(game, mod = "cstrike") {
  const gm = join(game, mod, "addons/amxmodx/configs/gamemodes");
  mkdirSync(gm, { recursive: true });
  const ini = join(gm, "creatures.ini");
  const had = existsSync(ini) ? readFileSync(ini, "latin1") : "; creatures.ini\n";
  if (!/^\[my_runner\]/m.test(had)) {
    // yours first, then the installed block at the end (as the app keeps them)
    const block = "; >>> from mode-77\n; types: jo.ghoul\n[jo.ghoul]\nbase = zombie\nname = Ghoul\nhp = 333\n; <<< end mode-77\n";
    const at = had.indexOf("; >>> from ");
    const mine = "[my_runner]\nbase = runner\nname = My runner\nhp = 70\n[qa_crawler]\nbase = zombie\nname = QA crawler\nhp = 50\n";
    const text = at < 0 ? `${had.trimEnd()}\n${mine}${block}` : `${had.slice(0, at)}${mine}${had.slice(at)}${block}`;
    writeFileSync(ini, text, "latin1");
  }
  const weapons = join(gm, "weapons.ini");
  const wi = existsSync(weapons) ? readFileSync(weapons, "latin1") : "";
  if (!/^\[pink_rifle\]/m.test(wi)) writeFileSync(weapons, `${wi.trimEnd()}\n[pink_rifle]\nname = Pink Rifle\nbase = ak47\nclass = rifle\n`.trimStart(), "latin1");
  const waves = join(gm, "waves.ini");
  const w = existsSync(waves) ? readFileSync(waves, "latin1") : "; waves.ini\n";
  if (!/my_runner/.test(w)) {
    const text = /^\[laststand\]/m.test(w) ? w.replace(/^\[laststand\]\s*\n/m, (m) => `${m}wave 1+ = my_runner 2\n`) : `${w.trimEnd()}\n[laststand]\nwave 1+ = my_runner 2 zombie 3\n`;
    writeFileSync(waves, text, "latin1");
  }
}
