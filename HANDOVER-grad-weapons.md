# Weapon Studio graduation (2.0.0) — branch grad-weapons

Audit, then fixes, for dropping Weapon Studio's Beta label. Base e7df79e26. Local commits only, nothing pushed.

## Commits

| Commit | What |
|---|---|
| c507d4c01 | gm_customweapons runtime at release quality: every flying weapon has a precached model; weapon-spawned creatures capped (lsw_creatures_server 16, lsw_creatures_player 4); trace budget covers the projectile cap (192); homing looks around at most every 0.25 s; the mode's offered weapons precache first; brush models not counted twice against 512; a model missing its T/01 file is left out instead of ending the map; over-long ini lines skipped whole; no charge carried to another weapon; fire sounds compacted; `..` refused; NaN values clamp; a new player in a slot starts clean; bots set off remote charges near enemies and don't fire gadgets' held powers; waiting mines scan at 10 Hz |
| dce259d4d | Jailbreak: a last request duel with each custom weapon the mode offers (guns only), for players and bots; `api_lr_weapons` |
| 23f6d6331 | App side: check, file-check and reply messages translatable (Msg keys, `text_key`/`problems_keys`); the stale "far from its base's pace" note gone; buy-menu limit said in Weapon Studio and Game Mode Studio; values the plugin can't read whole refused; own weapons can't take a `gb<id>_` name; a model's T/01 files travel with it (send, share, bundles, installs, remix); remix copies the maker's files; used-by counts weapons and Game Mode Studio graphs; installs and sends all-or-nothing; server-block safety; atomic writes |
| 37dd6fa48 | docs/WEAPONS.md brought up to the graduation; `weapons-graduation.spec.ts`; ignored cargo test `write_examples_for_a_bench` (writes the app's own weapons.ini + HUD files for a bench) |
| 46290953a | gm_customweapons: stock sounds kept on dedicated servers (same fix as gm_classes e2bab3feb) |
| dc1b23123 | Range check uses the shared `tools.classes.outOfRange` key (duplicate `tools.weapons.check.between` removed); `weapons-layer.schema.json` fixture brought up to the new caps |

## Findings found this round (after the audit commits)

| Finding | Sev | Status |
|---|---|---|
| Use, fire and reload sounds needed the file on disk. A dedicated server has none of the game's sounds, so a weapon using e.g. `weapons/m4a1-1.wav` lost it online | Med | Fixed (46290953a): `sound_ok` takes a `.wav` straight in one of the game's sound folders as stock on a dedicated server, as gm_classes does. Verified on the bench (below) |
| `tools.weapons.check.between` had the exact English of `tools.classes.outOfRange`. Keys are found by matching text, so the classes key always won, and the test failed | Low | Fixed (dc1b23123): one shared key. Same sentence, same translation |
| `weapons-layer.schema.json` UI fixture still had the old caps (tracesFrame 64, no creature caps) | Low | Fixed (dc1b23123) |
| `weaponkind.rs` doc-comment move was interrupted by the full Mac disk | — | Checked: the file equals HEAD, nothing half-applied. The move itself wasn't redone (cosmetic) |

## Tests run

- **tsc** (`npx tsc --noEmit -p .`): 0 errors.
- **Playwright, weapons-graduation.spec.ts**: 3/3 pass (1440x900, 1024x680, Deck 1280x800).
- **Playwright, all weapons specs** (`weapons-*.spec.ts` + `studio-weapon-nodes.spec.ts`, 3 sizes): 76 passed, 2 failed. Both failures were already failing before this branch, and neither spec touches a file this branch changed:
  - `studio-weapon-nodes.spec.ts` (large): the first node's title (`n1` "On Custom Weapon Bought") never appeared within 20 s (`expect(locator).toContainText` / element not found, line 40). The spec fakes all routes and runs on Vite alone. This branch only changed one help line in studio.json there. Not investigated further.
  - `weapons-cross-studio.spec.ts:163`, "map editor: weapon and item spawners show what they hand out in the 2D views": `locator.click` timed out at 30 s. Vite logged repeated `connect ECONNREFUSED 127.0.0.1:8027`. vite.config.ts proxies to the app's own server (port 8027, or `LS_API`, see docs/TOOLS-DEV.md), and the map editor makes calls that the spec's `**/api/**` fakes don't cover. Run it with the app running, or with `npm run tools:dev` and `LS_API` set; Vite alone isn't enough. Likely cause, not confirmed.
- **cargo on the PC runner** (filter `weapon`): first run (23f6d6331) 117 passed, 2 failed (the key and fixture findings above). After the fixes (dc1b23123): **75 run, 72 passed, 0 failed, 3 ignored**, including `the_ui_fixture_is_the_schema` and `graduation_checks_your_names_long_values_and_say_them_by_key`.
- **cargo `i18n`** (after removing a key, at dc1b23123): 4 passed, 0 failed.
- **Plugins**: gm_customweapons and gm_jail compile clean (no warnings) with the bench's Linux amxxpc 1.10.0.5487.

## Bench (testbench_ubuntu, ~/grad-weapons, port 27361, +ip 127.0.0.1, sv_lan 1)

- weapons.ini written by the app's own writer (ignored test above): rifle, launcher, translocator, cluster_grenade (+ cluster_bomblet part), chain_lightning, grappling_hook, sticky_mine, medkit; HUD files beside it.
- **jail_xgames** added (hardlinks from ~/mapchg, plus its overview files). Jailbreak with all 8 offered: `[weapons] mode jailbreak, 9 weapons`, no errors.
- **Stock sounds on a dedicated server** (the server has no `sound/weapons` at all), with a bench-only probe build that logs what was kept:
  - rifle `snd_fire = weapons/m4a1-1.wav weapons/ak47-1.wav`, `snd_reload = weapons/m4a1_boltpull.wav`: all kept.
  - medkit `snd_use = items/smallmedkit1.wav`: kept.
  - launcher `snd_fire = weapons/sub/nope.wav lonerstrike/nope_gw.wav`: both dropped, so it uses its base's sound.
  - The real build was put back afterward.
- **Jailbreak custom duel, bots**: `gm_jb_test_lr 11` + `jb_lastone`. The last prisoner bot (1) and a guard (5) were both given cluster_grenade and fought: shots, bounce, stick, split, impact all logged. 3 minutes of rounds after it: no run time errors, no AMXX error log, no plugin performance warnings.
- **At the 32-weapon cap** (Deathmatch, de_dust2, 16 bots, 32 weapons = the examples + renamed copies, 31 offered):
  - Loads: `[weapons] mode csdm, 32 weapons`. plugin_precache 287 ms once at map load (82 ms with 9).
  - A 33rd weapon is skipped with `[extra33] skipped: 32 weapons at most`; the server is fine.
  - Server FPS at sys_ticrate 100, sampled every 2 s for 60 s:

    | Run | Median FPS | Min FPS |
    |---|---|---|
    | Stock weapons only | 95.5 | 87.2 |
    | 32 custom weapons, bots re-armed with a random one every 8 s | 95.7 | 83.4 |

    One run while other agents compiled on the bench (load 5.5) dipped to 13 FPS. The repeat at normal load didn't, so that was the host, not the plugin.
  - hlds averaged 28.6% of a core (max 38.5%) over 4 minutes and 192 weapon swaps.
  - AMXX timing warnings were rare, single-call spikes (5–13 ms; about 22 in 4 minutes under heavy host load, 1 in 70 s at normal load). No errors, no crash.
- Server stopped and ~/grad-weapons deleted (2026-12-10). The coordinator rechecks the merged plugins from ~/grad-main, since both branches changed ls_fx.inc.

## For the coordinator

- Lines for ~/loner-strike-bench/NEEDS-A-PERSON.md:
  - Weapon Studio: a custom weapon online shows no base animation or sound (Play, and a dedicated server).
  - Weapon Studio: a custom weapon using a stock sound (e.g. `weapons/m4a1-1.wav`) is heard on a dedicated server.
  - Jailbreak: the custom weapon last request duel from a player's own menu (players' side; bots verified on the bench).
  - Weapon Studio: grapple, charge-up, lifesteal and shield feel right as a human player.
- The classes key `tools.classes.outOfRange` is now also Weapon Studio's range message (same sentence). If grad-classes renames it, both need the new name.
- `app/ui/tests/gradweapons.config.ts` is my local, uncommitted Playwright config (Vite only, port 5261).
