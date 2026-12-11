# Class Studio graduation (2.0.0, item D2) — branch grad-classes

Audit like the map editor / Game Mode / Creature / Plugin Studio graduations, then fixes. Base e7df79e26.

## Template items (did Class Studio take part?)

| Earlier graduation | Class Studio |
|---|---|
| 8918b0f8e / b04ac97a5 Save / Don't save / Cancel on quit, Dock quit, recovery copies, autosave failures shown | Yes: `useSaveOnQuit("classes")`, `useDraft("classes")`, both `classes` and `class-modes` DraftBanners (Classes.tsx) |
| fff9ce007 Windows saves via rename_over | Yes: classes.ini and `<mode>.classes.ini` go through `write_game_text_atomic` (rename_over, make_writable); package writes `write_atomic` |
| e35372566 / 7f9b145d6 / 720bdb029 check messages translatable, shortcuts by platform | **No** (fixed, below). No platform shortcuts are named in Class Studio |
| 77156930c performance at the cap | Covered by the existing "nothing sticks out … (thirty)" spec (30 classes, every tab, 12 widths) |

## Findings

| Finding | Sev | Status |
|---|---|---|
| 30 `tools.classes.*` messages went through a local `msg()` that scripts/i18n-rust.py doesn't collect: not in server.json, never translatable | Med | Fixed: `Msg::new(..).en()` everywhere, server.json regenerated (classes keys only) |
| Class problems carry no `text_key` (they are `weapons::Problem`, derived Serialize) and the UI showed raw `.text` | Med | UI fixed (`serverText(p, "text")` in Problems, the save bar, toasts). The Serialize side is grad-weapons' change to `weapons::Problem` (put_text): **needs that merge** |
| A list's count message rewrote shared English ("a trigger" → "a list"), breaking its template; " and N more" English inside a value | Low | Fixed: own `tools.classes.listCount`; `modelSequencesFew/More` with a count |
| Used-by labels ("the mode X", "your weapon Y") are English inside `{{users}}` | Low | Not fixed: same pattern as weaponkind/creaturekind (shared i18n limit, coordinator's call) |
| `#` and `//` start a comment in the game's files (plugin and app), but weren't refused: "Agent #47" saved as "Agent", lists cut short | Low (data loss) | Fixed: refused in shown text, ability lists, sounds, effects, triggers; tests |
| Uninstalling a package after a remix deleted the model/sounds the remix still used | Med | Fixed: own classes' files count as needed in `drop_block`; round-trip test extended |
| Whole-list Save removed a class a map entity, GMS graph, weapon `classes=` or creature `class:` still names | Low | Fixed: Save refuses with who uses it (modes' own lists excluded: the studio saves them right after) |
| Own class could take a `gb<id>_` name and later merge with a package | Low | Fixed: Save refuses |
| Install / remix could pass 32 classes, then every Save failed | Low | Fixed: both refuse |
| A failed install left copied files behind | Low | Fixed: `take_back` on copy or write failure |
| MCP `class_create "Scout"` edited existing `scout` | Low | Fixed: name lowered first |
| MCP class send refused instead of asking | — | Verified fixed (f96c193da): asks, policy test present |
| ls_fx.inc: model budget counted the map's brush models twice (on maps with ~135+ brush models, the first custom model filled the budget) | Med-High | Fixed (shared file, one line) |
| A class look whose `<m>T.mdl` was left out kept the model (clients can't load it) | Med | Fixed: left out whole |
| Pick menu: 5 two-line items ≈ 550-700 bytes, client shows 512 (last item and Next/Exit cut) | Med | Fixed: items a page by the longest item (1-5) |
| `sv_maxspeed` raised at precache, then server.cfg put 320 back (seen on bench: 320 → raised) | Med | Fixed: `hook_cvar_change` keeps it raised; bench log shows "sv_maxspeed 320 raised to 419" |
| `clear_class` left passives running (double jump/aura after `lsc_set none`, ZP infection) | Med | Fixed: `lsab_reset` + HUD cleared |
| After a Jailbreak last request (suspend off) passives stayed off till respawn | Med | Fixed: passives run again |
| change=now: switching B→A in the first 10 s refilled health and readied abilities (exploit) | Med | Fixed: damage taken is kept; no switch after an ability was used this life |
| Bot given a class by `lsc_set` / Set Class lost it next spawn in menu modes | Low-Med | Fixed: `g_setBy`; bench: bot 3 kept brawler across rounds |
| jump_air fired while swimming | Low | Fixed |
| `allow` list refused floor kevlar/assault suit | Low | Fixed |
| HUD line with ≤3 long names exceeded 68 bytes | Low | Fixed: always breaks at 68 |
| Separator bug in the menu's ability line; `lsc_list` cut at 96 bytes | Low | Fixed |
| HLDS ships no game sounds: every stock ability sound (Scout preset's dash) was refused on dedicated servers (bench: "scout: ability1_snd refused") | Med | Fixed in gm_classes (a .wav straight in a stock folder is taken as the players' on a dedicated server). **gm_customweapons has the same check (lines ~995-1023): coordinator / grad-weapons** |
| `limit` only checked at pick time (two humans can pick a limit-1 class for next spawn) | Low | Open (rare; needs a person-side rule decision) |
| Explode chains stop 3 triggers deep (guard) | Info | By design; documented |
| Engine limits not said in the UI | Med | Fixed: Look ("Imported looks are checked for the player's hitboxes and animations."), Stats (lag note when speed/jump/gravity changed), each ability ("The game's own keys only. Players' own binds: ls_ability N." + lag note for dash/double jump/jetpack/wall climb/speed). Model precache budget stays in the server log (the UI can't know the map) |
| "beta" in Classes.tsx:1, classes.rs:1, docs/CLASSES.md | — | Removed. Left for coordinator: site/docs.html, site/llms-full.txt, **site/llms.txt line 3**, registry/locales/CHANGELOG |
| Spec `the sheets fit a phone` looked for a "Play it" button that's now "Test in Play" | Low | Fixed spec |

Security checked and fine (Rust audit): every write path validates (UI save, MCP `/one`, install's `read_pack`, remix), mode ids via `mode_ok`, package paths `safe_rel`/`inside`, deletes behind `safety::before`, model check bounds-safe, no panics on input, MCP policies right.

## Commits

f9b327d60 bench files test · e4b9970c0 app side · e2bab3feb gm_classes + ls_fx · (UI/docs commit) · (this handover)

Shared files touched: `plugins/scripting/include/ls_fx.inc` (one line: `if (i >= 510 - LSFX_MODEL_ROOM)` in `lsfx_model`, comment above).
`app/ui/src/locales/en/server.json` regenerated (only `tools.classes.*` added). Nothing in weapons.rs / weaponlayer.rs / ls_abilities.inc.

## Tests

- tsc: 0.
- Playwright (own config, Vite 5262, large/small/deck): classes-studio, class-studio-page, studio-classes: 63/69 first run; the 6 failures were the stale phone spec (fixed, passes ×3) and `the picture: each kind of ability has its shot` (3D timing on the loaded Mac: 30 s timeout ×3; with 90 s passes small+deck, large timed out on a click). New: limit notes spec + check-message key spec, 6/6. Screenshots of every tab at the three sizes looked at: no horizontal scroll, notes one or two lines. Final full rerun (after the fixes, Mac lockf): 75/75 passed in 7.8 min, the shot test included. The local config/screenshot spec (app/ui/tests/.grad/) is deleted, never committed.
- cargo on the PC runner: see "Cargo" below.
- Real server (testbench_ubuntu ~/grad-classes, port 27362, cut7 brain, de_dust2 then de_inferno, 10 bots): classes.ini and classic.classes.ini written by the app's own writer (`classes::tests::bench_files`, ignored test: scout, tank, medic, jumper, a 16-ability brawler, an on_death=explode bomber). No AMXX errors in ~12 min. Stats applied (scout 90 hp maxspeed 287.4 gravity 0.89; tank 200/100 armor maxspeed 186.9 with the M249, kb 0.4; jumper gravity 0.69 jump 1.49 (up 297-305 u/s); medic armor 50). Bots chose classes by taste and used Dash, Double jump, Jetpack, Heal aura, Scream, menu slots 4-16 (Climb, Float, Sprint, Fade, Blast, Ignite). Chill (slow time=3 factor=0.4) ran once on an aimed enemy via `lsc_use`. 17 class explodes, 7 bomber death triggers, one chain of two bombers in the same second. Map change kept classes, offer and sv_maxspeed. Slots 0/17/abc refused. Stock sound accepted after the fix.

## Cargo

PC runner (S:\ls-agents\graduate, cg.cmd, below-normal, -j 2).
- First `class` run (bundle at f86e7a014) did not compile: E0451 in classkind.rs `drop_block`, a `cp::Block { .., ..Default::default() }` struct update while `joined` is private to creaturepack. Fixed in e0e3ad85b (Default then set `files`; creaturepack.rs untouched).
- e0e3ad85b, `cargo test -- class mcp_route_coverage typed_tools_are_never_stronger_than_app_call every_question_shows_what_its_route_acts_on areas_cover_their_routes_and_the_new_features_are_described tools_new_in_1_2_0 annotate i18n::` -> RESULT 0: 49 passed, 0 failed, 2 ignored (tools::classes::tests::bench_files, run earlier on the bench; mcp::tests::mcp_route_coverage, see next line). Output: S:\ls-agents\graduate\classes.out. One warning not from this branch (unused `all`, career/coop/nights.rs:200).
- e0e3ad85b, `cargo test -- --ignored mcp_route_coverage --nocapture` -> RESULT 0: 1 passed (every route listed in routes.rs). Output: S:\ls-agents\graduate\classesroutes.out.

## For NEEDS-A-PERSON.md

- Class Studio pick menu (bench or Play): with 6+ classes, each page fits (no last item or "9. Next / 0. Exit" cut), pages turn.
- Class switch in the first 10 s with `change = now`: damage taken stays; after using an ability the switch waits for the next spawn (center message "from your next spawn").
- A class with `speed 1.3`: run speed really above 320 on a dedicated server whose server.cfg says `sv_maxspeed 320`.
- Scout preset's dash sound (player/pl_jump2.wav) plays for players on a dedicated server.
- Play (listen host) vs dedicated: hold-E ability menu, wall climb by hand, the slowed pale glow (slow time=3 factor=0.4), class explode look / falloff / FF on-off / owner unhurt / kill line (still from the earlier list).
- A Jailbreak last request: after it ends, the winner's double jump / aura are back without respawning.
