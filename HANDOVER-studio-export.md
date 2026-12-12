# Handover: Export for any server + mode translations (studio-export-120)

Branch `studio-export-120` off test-120 `e7df79e26`, worktree `~/loner-strike-export`. Local
commits only, nothing pushed.

## 1. Export for any server

**What it is.** Every Studio (Game Mode, Weapon, Class, Creature) has "Export for any server":
one zip that installs on a plain ReHLDS/HLDS + Metamod + AMX Mod X server without Loner-Strike.
Code: `app/src-tauri/src/tools/standalone.rs` (+ `standalone/tests.rs`). UI:
`app/ui/src/views/tools/common/ExportSheet.tsx` (the dialog shows what's in it and what the server
needs before anything is made), opened from Weapon/Class Studio's "More" menu, Creature Studio's
button row and the Game Mode Studio's mode details panel.

Routes: `GET /api/tools/export/plan?kind=&name=` (read), `POST /api/tools/export/standalone`
{kind, name} (change: a zip in `<app dir>/exports/`), `POST /api/tools/export/reveal` {file}
(asks: opens a folder). MCP: routes + policies in `mcp/routes.rs`, typed tools `export_plan` (R)
and `export_standalone` (C) in `mcp/studio_tools.rs`, docs/MCP.md row.

**The zip** (`<name>-<kind>-standalone/`):

| Part | What |
|---|---|
| `cstrike/` (or `czero/`) | copied over the server's game folder as is |
| `merge/cstrike/` | shared lists; the item's part is a marked block (`; >>> from export.<name>` … `; <<< end export.<name>`) or lines needed once |
| `install.sh` / `install.bat` + `install.ps1` | copy + merge (a block replaces its older copy; plugin lists get missing lines only); run twice = same result |
| `README.txt` | needs, Linux and Windows steps (scripts and by hand), how to use it, FastDL, uninstall, license |
| `fastdl.txt`, `<name>.res` | the files players download |
| `loner-strike-export.json` | the plan (machine-readable) |

Per kind (everything below is under `cstrike/` unless "merge"):

| Kind | Plugins | Configs | Files | Merge |
|---|---|---|---|---|
| mode | `studio_<id>.amxx` (compiled at export, standalone build) + `.sma` + our includes; `lsx_<id>`; runtime it needs | `plugins-lsx-<id>.ini`, `lsx/<id>.cfg` (its settings, run by the plugin as each map starts when the Game Mode Menu isn't there), `<id>.weapons.ini` / `<id>.classes.ini` + `data/gamemodes/current.txt` when it offers any, `data/lang/studio_<id>.txt` when translated | every non-stock model/sound/sprite its nodes, NPCs, weapons, classes and creature types name | weapons.ini / classes.ini / creatures.ini blocks, plugins-lsw-logic.ini (weapon logic), plugins-lonerstrike.ini |
| weapon | gm_customweapons + `lsx_<name>`; its logic plugin if it has one | `plugins-lsx-<name>.ini` | its models, sounds, sprites, HUD entry, creature types it spawns | weapons.ini block (+ weapons it needs), classic.weapons.ini (`<name> - - buy`: on in the default mode), creatures.ini block if it spawns any |
| class | gm_classes (+ gm_customweapons when it hands out custom weapons) + `lsx_<name>` | `plugins-lsx-<name>.ini` | player model(s), ability sounds and sprites | classes.ini block, classic.classes.ini (menu at spawn), weapons.ini block |
| creature | `lsx_<name>` (loads its types as each map starts via `ls_creature_precache`, admins get `lsx_spawn <type>`) | `plugins-lsx-<name>.ini` | its model and sounds (built-in types: none) | creatures.ini block |

Every bundle also gets Loner-Strike's dictionaries (`data/lang/loner_*.txt`) when a runtime plugin
is in it (their in-game text). The export is refused (blockers in the dialog) when a file the
item names isn't in the game, a runtime plugin isn't compiled, or the graph has errors.

## 2. Dependency findings

Worked out per item from what it really uses (the same code that sends items to servers:
weaponsend/classsend/creaturesrv carry functions, gen::needs, requirements::mode_needs), not a
fixed list. Licenses: everything bundled is ours, GPL-3.0 (CREDITS.md), sources included.

| Piece | Who needs it | In the export? |
|---|---|---|
| AMX Mod X 1.9/1.10 (+ cstrike, fun, fakemeta, hamsandwich, engine; they autoload) on Metamod-R/P, ReHLDS or HLDS | every kind | needed (README links it) |
| gm_customweapons (+ dictionaries) | weapons; modes/classes that use or offer custom weapons | included |
| gm_classes | classes; modes that offer classes | included |
| gm_components | modes with component nodes (zones, loot, waves, NPCs, shops, revive…) | included |
| gm_botnav | modes with NPC Move To / Follow Path | included |
| Loner-Strike's ReGameDLL (bot brain) | creatures (always), weapons/classes that spawn creatures; modes with creature nodes | **needed** (not bundled; README + dialog link github.com/jamesontucker/ReGameDLL_CS/releases; drop in its cs.so / mp.dll) |
| the same brain | modes with bot orders/goals/offers/avoid; bots buying custom weapons | **optional**: without it bots play as usual and ignore them |
| Loner-Strike's Jailbreak / Racing / ZE plugins | modes built on those rules (`gen::ours::rules`) | **needed**, said, not bundled (they need their own maps and files) |
| ReAPI | nothing an export bundles uses it (only gm_laststand does) | not needed |
| gamemodes.amxx (Game Mode Menu) | nothing: a standalone mode runs its own `configs/lsx/<id>.cfg`; weapons/classes are read from `classic.*.ini` (or the mode's list via `data/gamemodes/current.txt`) | not needed |

Degrading on stock ReGameDLL: `lsx_<name>.amxx` logs once what's missing (brain, a runtime
plugin) with the link; creature nodes were already guarded (`ls_creature_ver`); the `ls_bot_*`
orders in loner.inc and the generated follow helper now check `ls_bot_brain()` (cvar
`bot_ls_fight`), so a stock server gets no "Unknown command" spam. Bot hints go through
gm_components, which already asks the brain first.

## 3. Clean-server proof (testbench_ubuntu, ~/lsx, port 27497)

Clean server: `~/lsx/tools/make-clean.sh` builds `~/lsx/<name>` from Valve's own HLDS files only
(hard links of the stock-list files from sim A's untouched copies and `.valve-engine`), official
ReHLDS 3.14.0.857 (+ the ReHLDS repo's libsteam_api.so), ReGameDLL 5.28.0.756, Metamod-R
1.3.0.149, AMX Mod X 1.10.0.5487 base + cstrike. Nothing of Loner-Strike's. `try.sh <zip> <name>
[brain]` makes a fresh one and runs the export's own `install.sh`. Test-only extras (not part of
any export): `bot_enable 1` in game_init.cfg, a BotProfile.db and de_dust2.nav so stock bots
join, and `lsx_tlcheck.amxx` (logs chat messages). Exports were made on the PC by the real export
code (`standalone_export_real`, compiled with AMX Mod X 1.10's amxxpc.exe) from a fixture game
built by `standalone_fixture` (the Studios' examples, saved as the Studios save them).

Exported on the PC (2026-12-10 23:58, branch at 18d84e918's code): King of the Hill (mode),
lsx_langtest (mode), Plasma launcher (`launcher`, weapon, own fire sound), Scout (class), Runner X
(`runner_x`, own creature type with its own model) and the built-in zombie (creature). Each went
on its own fresh clean server with its `install.sh` (`~/lsx/tools/proof.sh`, report `~/lsx/proof.log`):

| Export | Clean stock (ReHLDS 3.14 + ReGameDLL 5.28) | With Loner-Strike's ReGameDLL (5.30.0.814-ls30, only its cs.so swapped) |
|---|---|---|
| weapon `launcher` | starts, no precache/console errors, 0 AMXX error logs; `lsx_launcher`: "Everything it needs is here"; `lsw_list`: launcher offered (buy, $5000); given to 3 stock bots: 26 shots, 26 plasma projectile impacts in 60 s | — |
| class `scout` | starts clean; offered in the default mode (menu at spawn); `lsc_list`: every bot has scout (hp 90, speed 1.14, Dash, Double jump) | — |
| creature `runner_x` | starts clean; the server log says it needs Loner-Strike's ReGameDLL with the link; `lsx_spawn` says no creatures here (graceful) | "Everything it needs is here"; `ls_creature_precache` = runner_x (set by lsx_runner_x); its custom model precached; spawned and chasing a bot |
| creature `zombie` (built-in) | (same message as runner_x) | precached, `lsx_spawn zombie` spawns one |
| mode `king_of_the_hill` | starts clean; studio_king_of_the_hill + gm_components + lsx running; its own cfg ran (`mp_round_infinite 1`, stock 0) | — |
| mode `lsx_langtest` | see §4: kick reasons per bot language | — |

Also checked: `install.sh` and `install.ps1` (Windows PowerShell 5, on the PC in a temp folder)
copy the folder, add missing lists, replace an older copy of the item's block (blocks with a note
after the id too), keep the server's own sections and other exports' blocks, add only missing
plugin lines; a second run changes nothing.

Not checked in game: bots buying the custom weapon (needs the brain), a human seeing the HUD and
menus in their language (bots get no messages from AMX Mod X, so the sim reads the kick reason,
which is formatted the same way), Condition Zero (`czero/` folder name and paths are handled the
same way).

Tests: `standalone::tests` (6 + 2 ignored), `studio::texts::tests` (8), all `studio::`, `mcp::`
(incl. the ignored `mcp_route_coverage`, `every_route_has_an_explicit_policy`,
`every_question_shows_what_its_route_acts_on`, `areas_cover…`) pass on the PC: 288 + 4. Snapshots
were refreshed with only the intended lines changing (the brain guard in the bot follow helper and
the UTF-8 cleaners, 83 files). tsc, us-english-check and `i18n-rust.py --check` clean. The Export
and Translations sheets were screenshot-checked at 1280 and 440 wide (throwaway harness, removed).

## 4. Mode translations

Sim (clean stock server, the exported lsx_langtest mode, round start: team chat, chat, then everyone
kicked with a translated reason): bots set to `lang de`, `ru`, `en` got

    Kick: "Dingo<4>…" (message "Sprachprüfung")
    Kick: "Pixel<5>…" (message "Проверка языка")
    Kick: "Iron<6>…"  (message "Language check")

and bots with no lang set got English. The dictionary file in the export had `[en]`, `[de]` (4
lines) and `[ru]` (3: the CT line falls back to English).

Reuses AMX Mod X's dictionaries and the app's language list; no new mechanism.

- **Data:** `graph.translations` = AMX Mod X code -> English text -> translation (Rust
  `studio/graph.rs`, TS `schema.ts`). Codes: the Server language list (gamemodes.sma
  `LANG_VALUES` minus en, 37 codes; the 7 scripts GoldSrc can't draw are left out). Checked in
  `studio/texts.rs` (`problems`, in `validate`): known code, ≤40 languages, ≤600 texts, ≤900 chars.
- **Which text:** `texts.rs TRANSLATABLE` (mirrored in `translatable.ts`, a test keeps them equal and
  checks each against nodes.json): Show Message, HUD Text, Chat, Team Chat, Big HUD, Colored Chat
  (text + tag), Menu (title + choices), Info Window, Countdown, NPC Say / Choose (speaker, line,
  replies), Start Vote (question + answers), Kick reason. Only a node's own text (or an unwired
  input's): Format Text / variables stay as built. Same English = one key.
- **Install:** `register_mode` writes `addons/amxmodx/data/lang/studio_<mode>.txt` (`[en]` + one
  section per language, keys `LSG_<MODE>_<8 hex of sha256(English)>`, `%` doubled, quotes/carets
  stripped); untranslated or uninstalled: the file goes.
- **Plugin:** with translations, `register_dictionary("studio_<mode>.txt")` and `lsg_tr(who, key,
  english)`: `%L` for that player (their `setinfo lang`, AMX Mod X falls back to the server's then
  English), English when the file or key is missing. A message to everyone becomes one call per
  player (`to_each`); a vote relabels its menu per player (`lsg_ec_vote_tr` before each
  `menu_display`). Graphs without translations generate exactly what they did (snapshots).
- **UI:** mode details panel "Translations" (per-language progress, Translate…) and a sheet: pick
  or add a language (the app's own names), each English text with where it's used, a field per
  text, remove a language, drop translations whose English is gone. Export for any server ships
  the dictionary (and the README says which languages).
- **Suggest translations:** not added. The app has no local translation tool (the app's own
  translations were made offline; AI Conversation is a chat model, not a translator), and the
  brief said no cloud call.
- Fixes found by the sim: AMX Mod X keeps UTF-8 bytes as negative cells, so the kick reason
  cleaner (`lsg_clean`) and Colored Chat's cleaner (`lsg_ec_clean`) dropped or blanked every
  non-ASCII letter. Both keep them now (also fixes Cyrillic typed straight into those nodes).

## 5. Commits

`git log --oneline e7df79e26..studio-export-120` (15 commits, oldest last):

    530ff1a5a Studio snapshots: the UTF-8 cleaner changes, the only change
    18d84e918 Standalone export: the maps and markers a mode needs in the notes, language names in the README, merge/ path
    786b5725c Install scripts: a block's first line may carry a note after its id (the carried blocks do)
    ec5a01909 UTF-8 bytes are negative cells in AMX Mod X: kick reasons and colored chat keep them
    6c4252eba Studio snapshots: kick reasons keep UTF-8 letters, the only change
    de515b0fb Kick reasons keep translated letters (UTF-8); the language test kicks each bot …; a creature export's title from its name
    dd344174d Standalone export: the plugins folder for an item with no runtime plugin
    ede536215 Studio snapshots: the bot follow helper waits for Loner-Strike's brain (ls_bot_brain), the only change
    43aa1ce69 Standalone export: its own safe path join (runtime plugins live under addons/)
    3e0fd7063 TRANSLATING.md: a creator's own mode text
    08d175c9b Standalone export tests: zip 9 names
    e3618e507 Export and Translations sheets: layout fixes from the screenshot check
    a6343817c Standalone export: a graph with problems stops before its code is made
    30a9b5a27 Standalone export: the examples fixture for the clean-server check (ignored test)
    396b40990 Studios: Export for any server … and mode translations

Plus the commit that adds this file.

## 6. Merge notes

- Clean merge expected onto test-120 (branched at e7df79e26). Touches shared files: `studio/gen.rs`,
  `gen/coverage.rs`, `gen/coverage.pawn`, `studio/mod.rs`, `studio/graph.rs`, `kit.rs` (Graph
  literal gets `translations`), `loner.inc`, `mcp/routes.rs`, `mcp/studio_tools.rs`,
  `tools/mod.rs`, `creaturesrv.rs` (`files_of` now `pub(crate)`, new `section_key`), UI
  `Inspector.tsx`, `schema.ts`, `Weapons.tsx`, `Classes.tsx`, `Creatures.tsx`, en locales
  (`toolsCommon.json` export.*, `studio.json` translations.*, `server.json` regenerated).
- If another branch changes generated code, rerun the Studio snapshot/compat tests with
  `UPDATE_SNAPSHOTS=1 UPDATE_COMPAT=1` after the merge: every generated plugin now has
  `ls_bot_brain()` in the follow helper and the UTF-8-keeping cleaners (installed Studio modes
  recompile once after the update, as with any loner.inc change).
- The other 44 languages need the new keys (toolsCommon `export.*`, studio `translations.*`,
  server.json `tools.export.*`, `studio.check.texts.*`) in the usual translation pass.
- Docs: docs/TRANSLATING.md (a creator's own mode text), docs/LONER-INC.md (`ls_bot_brain`),
  docs/MCP.md (export tools row).
- Bench: `~/lsx` on testbench_ubuntu (clean server `clean`, tools, the exports in `zips`,
  `proof.log`); port 27497 (27450 is the practice agent's now). All my servers are stopped.
  PC: `S:\ls-agents\export` (repo clone, fixture game, graphs, the six zips in `out`, scripts);
  the cargo target was deleted.
- For the user to try: Weapon/Class Studio › More › Export for any server; Creature Studio's
  button; Game Mode Studio › mode details › Translations and Export…; the README in a zip.
