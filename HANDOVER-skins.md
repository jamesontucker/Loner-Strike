# Skin Studio handover (branch skins-120)

Worktree `~/loner-strike-skins`, branch `skins-120` from `test-120` at ac117a607. Local commits only,
nothing pushed.

## Commits
- `aa1b03df0` backend: MDL texture write in place (`goldsrc/mdl.rs`), 8-bit quantizer with dithering
  and masked rules (`goldsrc/texquant.rs`), skins save/apply/revert/share (`tools/weaponskins.rs`,
  applied through Get more's installer, `content.rs` Records, section `weaponskin`).
- `08e9a3f53` Skin Studio page (Studios group), Change look in Weapon Studio, Skins & models shortcut,
  Playwright spec.
- `9d21a88fa` UV part map budget (security review): texel budget and triangle cap, hostile test.
- `006be8699` Community kind `skin` (app + list service), Publish page, tools-dev `?page=skins`, link specs.
- (last commit) skins in backups and restore (`creations.rs`, `studio/skins/<id>.lsskin`), this file.

## What it does
- Stock weapons (29) and Weapon Studio weapons; v_/p_/w_ models; textures with thumbnails; live 3D
  preview of the exact 8-bit result.
- Tools: picture (stretch / fill and crop), hue/saturation/brightness, tint, Make it pink, color by
  part (UV islands), PNG export/import, dithering, "Same on all 3 models" (hands keep their look).
- Save, apply (client-side model files in the played folder, originals backed up), revert, delete,
  share as `.lsskin`, publish to Community, Get from Community (a shared weapon's skin fetches the weapon).
- Backups: saved skins go in the "creations" part with the player's own game; restore checks each one
  like an opened skin file and keeps a different one already here. Whether a skin was applied isn't
  restored (apply again in Skin Studio).

## Tested
- Rust on the PC (`F:\ls-dev\wt-skins`, target `F:\ls-dev\target-skins`): MDL write round trip
  (fixture and real v_/p_/w_ak47 from a copy of the game, ignored test with LS_TEST_GAME), quantizer (5),
  skin file checks, islands, hostile UVs, community kind, package round trip, backup/restore of skins.
  Full suite: 1497 passed, 7 failed, all environment-only and outside this work (no Python on the PC,
  CrossOver-only compile paths, Windows-specific safety/plugins checks).
- List service: `test_skins.py` (5) plus weapons/classes/creatures/community/formats/publish-check, all OK.
- Playwright (run from the Mac against the PC's dev servers over an SSH tunnel; test game
  `F:\ls-dev\skins-game`, a copy of a few models plus a fixture `[pink_rifle]` weapon):
  `skin-studio.spec.ts` and `skin-studio-links.spec.ts`, 8/8 at both sizes; screenshots checked.
  After apply/revert/delete the test game's models matched the originals byte for byte.
- tsc and the US-English check are clean.

## Needs a person
- In game: apply a skin, start a map, look at it in first person, in other players' hands and on the
  ground; one see-through texture and one chrome texture; once in Condition Zero (czero, then cstrike).
- Community end to end: publish a skin to GameBanana, register it, Get it on another profile, Remove it
  (needs a real page; not run). Also a skin of a shared Weapon Studio weapon (fetches the weapon first).

## Deploy step (not done; the coordinator asks the user at release)
- The list service changes are in `services/serverlist/community.py` and `formats.py` (skin kind,
  `refine_kind`, `.lsskin` check, `skin` copied into index entries). Deploy them to the community list
  server with the usual serverlist deploy (see the ops runbook) before any skin is registered;
  until then Community won't list skins.

## Follow-ups
- Not in Community search facets beyond the kind filter (no per-weapon filter).
- The PC keeps `F:\ls-dev\wt-skins`, `F:\ls-dev\target-skins` and `F:\ls-dev\skins-game` for re-runs.
