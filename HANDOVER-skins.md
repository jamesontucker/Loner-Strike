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
- `8f9655586` skins in backups and restore (`creations.rs`, `studio/skins/<id>.lsskin`), this file.

### 2.0 round 2: stickers, player models, hands, servers, Career (2026-12-09)
- `35d9c65b6` backend: `goldsrc/decal.rs` (box projector from a surface point + normal, every facing
  triangle filled in its own UV space so seams are handled in 3D, 2 texels of padding into unused
  texels, mipmapped 8-bit sticker pictures, bake = overlay over the painted texture, then the
  quantizer; masked textures keep holes, chrome textures get none). `.lsskin` version 2: per model
  `layers` (kind image/text/shape, png ≤1024, point, normal, angle, width, height, mirror, opacity,
  body, text/shape settings), optional `earned`; version 1 still reads. Targets `player:<name>`
  (slot m, models/player/x/x.mdl) and `hands` (hand textures only, merged into every v_ model:
  `hands-applied.json` in the skins folder; a weapon skin's build merges the applied hands; records
  `<hands id>@<weapon>`). Send to a server: `send_to_server` → servercontent (`ls9…` ids, section
  skins/players, player who = its team; VIP, hands and custom weapons refused). `tools/playerskins.rs`:
  ready-made places from the model (Bip01 Spine2 chest/back, L UpperArm, weapon side along its
  thinnest axis), Career API (below), `make_skin`. List service accepts version 2 (formats.py, test).
- `8dc2ee604` memory bounds (security review): one working overlay per texture, ≤4M overlay texels a
  bake then a clear refusal, 8-bit pictures, smaller cache, hostile test.
- `697bb1fdd` UI: StickerPanel.tsx, stickers.ts (`textSticker`, `shapeSticker`, `pictureSticker`,
  `composite`), ModelView `pickRef`/`sticker`/`onDropFile`/`outline` (a press on the model with a
  sticker selected drags it; beside the model the view turns), player models + hands in the picker,
  Servers panel per saved skin, Earned tag. Spec `skin-stickers.spec.ts`.
- `2948a431b` hands revert text; spec applies and reverts pink gloves.

### Career interface (agreed with the Career UI agent abaf81fdb69823373 and Career-more a99fcee7f6d35df71)
- `playerskins::write_clan_model(g, tag, model, logo_png, PatchSpot, game_dirs) -> Result<name>`
  writes `models/player/lsc<tag><model>/…mdl` into the client and server folders (nothing on error);
  `clan_patch_bytes`, `clan_model_name`, `CT_MODELS`, `T_MODELS`. Career's gm_scrim precaches and sets
  them by clan + team (Career's side, switched off until skins-120 is in test-120).
- `make_skin(g, target, name, &[StickerSpec], earned)`, `apply_skin`, `delete_skin` for earned looks.
- Career needs all skins-120 commits (aa1b03df0^..HEAD): weaponskins.rs only exists here. Neither
  agent cherry-picks; they wait for the merge.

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

## Tested (round 2)
- Rust on the PC: decal (14: frame, projection, seams, facing, orientation/mirror, stacking/opacity,
  masked, padding, smooth shrink, hostile sizes, many layers), skins (layers round trip v1/v2, player
  and hands targets, ids, real w_ak47 sticker), playerskins (names; ignored real test: all 20 CS/CZ
  stock player models get chest/back/arm patches, only texture bytes change). Full suite 1510 passed,
  10 failed: the 8 environment ones plus hull real_rats2 ×2 (LS_TEST_GAME = the skins copy has no rats2).
- Playwright (Mac → PC dev server on 8047 via tunnel, Vite 5183; scripts in F:\ls-dev\sks-*.ps1/.cmd,
  app data F:\ls-dev\skins-appdir): skin-stickers (pink AK + star/text/dropped logo, drag, save, reopen,
  apply, revert; CT GIGN logo on the vest, back/chest, Servers; hands pink gloves apply/revert) and the
  old skin specs, 12/12 at both sizes; screenshots checked. Test game equal to the originals after.
- tsc, US-English check clean. List service test_skins 6 OK.

## Tested (round 1)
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

## Needs a person (round 2)
- In game: a sticker skin on a weapon (first person, p_, w_), a player skin seen on bots (client-side
  apply replaces the stock player model file), pink gloves on a few weapons, then a weapon skin over
  them (merged), revert each; once in Condition Zero (spetsnaz/militia have their own models).
- A player skin and a weapon skin sent to a local server (Servers button): join, see them on bots and
  players; a second client downloads them (FastDL prepare includes models/ls*/ automatically).
- Career night with the clan patch, after the merge (Career's side).

## Needs a person (round 1)
- In game: apply a skin, start a map, look at it in first person, in other players' hands and on the
  ground; one see-through texture and one chrome texture; once in Condition Zero (czero, then cstrike).
- Community end to end: publish a skin to GameBanana, register it, Get it on another profile, Remove it
  (needs a real page; not run). Also a skin of a shared Weapon Studio weapon (fetches the weapon first).

## Deploy step (not done; the coordinator asks the user at release)
- The list service changes are in `services/serverlist/community.py` and `formats.py` (skin kind,
  `refine_kind`, `.lsskin` check, `skin` copied into index entries). Deploy them to the community list
  server with the usual serverlist deploy (see the ops runbook) before any skin is registered;
  until then Community won't list skins.

## Follow-ups (skins2-120, 2026-12-13: all three built, see below)
- Hosted Play servers are the project's; users can send skins only to their own servers.
- The PC keeps `F:\ls-dev\wt-skins`, `F:\ls-dev\target-skins` and `F:\ls-dev\skins-game` for re-runs
  (skins2 used target-skins; its own tree is `S:\ls-agents\skins2`).

## skins2-120 (branch off test-120 dfcbeaa6b; worktree ~/loner-strike-skins2, sparse)
### 1. Player skins per class on servers
- servercontent.rs: an item may carry `class` (urban gsg9 sas gign terror leet arctic guerilla, plus spetsnaz
  militia on a czero server); content.ini line `player <team> <model> <class>`. Items without it (older
  sends, Get more player models) stay team-wide, line unchanged. `set_who(item, who, class, game_dir)`:
  who clears the class, a class sets who = its team; a CZ class on a cstrike server is refused.
  `/api/servercontent/set` takes `class`. Skin Studio's send_to_server sets the skin's own class (a GIGN
  skin is worn by GIGN only); a CZ class's skin to a 1.6 server is refused before anything is touched,
  and `/api/tools/skins/servers` gives `fits` per server (UI: "Condition Zero class", Send disabled).
- gm_content.sma 1.1: reads the class (cs_get_user_team's model), a class line beats a team line; the
  spawn hook is RegisterHamPlayer (RegisterHam on "player" never fired for bots: player models never
  reached bots before, fixed); models are also applied at each new round (HLTV) since the game respawns
  everyone without the spawn hook firing, so a class/team picked since (a swap, a plugin's move) shows
  from the next round; a player who no longer fits any line gets his own model back (only if he still
  wears ours). Old ini files read as before.
- Get more (a server's Library > Skins & models): player models get "One class only" choices
  (`classes` from gamebanana.rs installed list, by the server's game).
- Your own game: client-side apply already rewrites only that class's model file (checked: cstrike gign,
  czero spetsnaz and militia, every other class model byte-identical; revert puts it back).
### 2. Community: weapon skins by weapon
- browse takes `weapon` (ak47, awp, player:gign, hands, custom = any Weapon Studio weapon) and answers
  `skinWeapons` [{weapon, label, count}] (before the filter); rows carry `skin {weapon, label}`; the
  search matches a skin's weapon (AK-47 / ak47 / ak 47, gign, deagle...). Community page: a Weapon select
  when Skins is picked, "For AK-47" on cards.
- The index already carries `skin.weapon` (no index format change). List service (`community.py`,
  `formats_runner.py`): the checker now reports the package's skin file weapon (`skinWeapons`) and a
  listing whose loner-strike.json names another weapon is refused (the filter trusts it). NOT deployed.
### 3. Career MVP trim (mvp_trim)
- tools/skintrim.rs + skintrim.json: per game (cstrike, czero), all 29 stock weapons, v/p/w: the trim
  islands as texture + seed texel (picked by hand from island sheets: sights, barrel, muzzle, bolt,
  charging handle, silencer, scope clamps, grenade caps, knife guard/handle). The islands are computed
  from the player's own model at make time (weaponskins `islands`); a model whose texture names/sizes
  don't match is skipped; the other game's data is tried as a fallback. Recolor = paint.ts colorize
  (hue/saturation of #e6b422, the texel's own lightness), saved as a normal skin (Earned).
- looks.rs: mvp_trim plan entries get `show.trim` (stock guns); sync_skins makes the trim skin and falls
  back to the MVP sticker (the page still draws it) when the trim can't be made; Weapon Studio guns
  keep the sticker. Careers that already made an MVP sticker keep it (not remade).

## skin-recolor-120 (C17 recolor by part, off cut13-120 b8139c2e1; worktree ~/loner-strike-skin-recolor)
- tools/skinparts.rs: a model's parts in plain words (NAMES: barrel, slide, grip, stock, magazine, sights, scope,
  handguard, body, frame, blade, top and pin, case, head, chest, arms, gloves...). A texture named for a part
  (barrel.bmp, DE_slide1.bmp, glock_mag.bmp, view_glove.bmp; `named_part`) is that part whole; one-piece textures
  (p_/w_, Condition Zero's view models) are split per texel by where the texel sits on the gun in 3D (`Frame`: long
  axis = the edges' main direction, muzzle = thinner end, down = where the long things hang; profile along the gun
  gives body height, runs below it = grip then magazine (bullpup: the other way), above = sights (scope only on
  Shape::Sniper/Bullpup/Other), thin front = barrel, behind the grip = stock, in front of the magazine = handguard);
  pistols slide/frame/grip, knives blade/handle, grenades top/body; player models by hit box (mdl.rs now reads
  hitboxes, non-fatal). Labels are u8 per texel, the same numbers across a model's textures (a part can span two).
  Shapes by weapon id (`shape_of`; a Weapon Studio weapon takes its base's).
- Recolor (`recolor`, paint.ts `recolorPx`): Tint (color's hue on the texel's lightness, = MVP trim's colorize,
  now shared with skintrim.rs), Hue (turn), Color (the color itself; detail kept as lighter/darker than the part's
  average, squeezed to fit but never under half: `contrast`), Strength 0-100; see-through texels untouched.
- /api/tools/skins/model now also answers `parts` [{id,name,textures}] and per texture `parts` (base64 u8);
  GET /api/tools/skins/parts?path=&weapon= (agents, lean); POST /api/tools/skins/recolor-part {part, mode, color,
  hue, amount, slot?, weapon+name (new skin) | id (asks)} saves a normal skin (over what the skin already did).
- Saving over a skin keeps its `earned` mark when the body has none (the page never sends it): an MVP gold trim
  skin with a recolored grip stays the earned look Career tracks.
- UI: Color tab "Recolor a part": chips of the model's parts (hover/pick lights the part on the 3D model and the
  texture), a click on the 3D model picks the part under it (not a drag), the texture view picks too; Tint/Hue/Color,
  swatches + color, hue turn, Strength, Clear. "Same colors on In hands and On the ground" carries part recolors by
  part id. Undo: a press's click-made change now belongs to that press (the group closes a tick after the let-go),
  so Gold then Color within 600 ms are two steps.
- Ignored test real_models_get_parts (LS_TEST_GAME, LS_PARTS_SHOW=1) lists every stock model's parts.
- Known: some cstrike rifle textures are named handle.bmp and cover more than the grip (named "Handle").
