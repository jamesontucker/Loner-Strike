# AI agents (MCP connector)

Loner-Strike can let coding agents (Claude Code and others) use its Tools over the
[Model Context Protocol](https://modelcontextprotocol.io). They can read maps, check them for bots, build
in the map editor, compile, fix navs, read replays and run the player's own servers.
Code: `app/src-tauri/src/mcp/`. Settings UI: `app/ui/src/views/AgentSettings.tsx`, shown in Settings.

## Safety
- **Off by default.** Settings > AI agents > "Let AI agents connect". While it's off nothing listens.
- **Local only.** It listens on `127.0.0.1:8029/mcp`, or on the port picked in Settings. If that port is
  taken it uses a free one, and Settings says so. This listener is separate from the app window's.
  - A request needs a local `Host` (`127.0.0.1`, `localhost` or `[::1]` with that port).
  - An `Origin` from anywhere else gets 403. That stops web pages, including DNS-rebinding tricks.
- **Token.** Every request needs `Authorization: Bearer <token>`.
  - The token is new each time the app starts, and "New token" makes another one.
  - **"Keep the same token across restarts"** (off by default) is for HTTP setups. It keeps the token in
    `<app dir>/mcp-token`, readable by this user only (`sys::write_private`).
  - **The stdio bridge needs no token in its config.** While the connector listens, the app writes
    `<app dir>/mcp-connection.json` (`{port, token, pid}`).
    - The file is written atomically, readable by this user only, and rewritten when the token or
      port changes. It's deleted when the connector is turned off, or at start if it's off.
    - `<app dir>` is `~/Library/Application Support/Loner-Strike` on the Mac and the per-user
      `%APPDATA%\Loner-Strike` on Windows.
  - The token is compared without stopping at the first difference.
  - It's shown only on the computer's Settings page, never on the phone listener.
- **Read-only unless "Allow changes" is on.**
  - Change tools are refused with a message that points to the setting, and they never reach the app.
  - Turning AI agents off also turns "Allow changes" off.
- **The person is asked** in a native dialog in the app ("An AI agent is asking", Allow / Don't allow) before:
  - saving a nav over the `.nav`;
  - writing a map's `.res`, or copying a map's missing files into the game;
  - saving the editor project over its file;
  - closing an editor map with unsaved changes;
  - stopping a server, or changing its map or mode, while people are on it;
  - downloading the compiler;
  - compiling into the game's maps folder;
  - compiling a Game Mode Studio mode, which installs it into the game;
  - copying the editor map's models, sprites and sounds into the game;
  - saving callouts (place names) into a map's nav;
  - saving a Studio graph or a prefab over one that's there;
  - starting a map simulation (a hidden server for about 6 minutes, heavy on the CPU) or a mode balance
    test (several runs at each skill);
  - saving a map's bot hints, or reading a waypoint file into hints;
  - making a clip from a demo (the game opens to play it);
  - starting the game (playtest).

  If it can't tell, it asks anyway: when it doesn't know who's on, or can't read the editor's state. With
  no window, the answer is no.
- **Files are never pathed by agents.**
  - Maps are names, checked with `maps::safe_arg`.
  - Ids are checked before they go into a route.
  - Open, Save as and Export use the system dialog, so the person picks the file.
- **Server control** only covers the player's own dedicated servers on this computer, plus the game they
  host from Play (`"game"`). Servers on Linux machines and servers shared by friends are out. Passwords and
  folders are left out of answers.
- **Activity log.** Settings lists every tool call this run: time, tool, arguments, and whether it was
  done, refused or failed.

## How it works
- Every tool calls the app's own routes in-process. It uses the same axum router the app window uses,
  through its local guard, with `X-Panel: 1`. So the rules, checks and wording are the tools' own, and no
  logic is copied.
- Big answers are trimmed to about 48 KB: long lists are cut, and a `<key>Omitted` count says how many
  went. The nav fixer's whole-nav state comes back as counts.
- **Protocol:** JSON-RPC 2.0 over Streamable HTTP, written in `rpc.rs` (about 300 lines). It's dual-era:
  - **2026-07-28 (modern):** stateless. `params._meta["io.modelcontextprotocol/protocolVersion"]` is
    checked against the `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers (base64 sentinel
    decoded). A mismatch gets 400 / -32020, and an unknown version gets -32022 with the versions we speak.
    `server/discover` is answered, results carry `resultType: "complete"`, and an unknown method gets
    404 / -32601.
  - **2025-11-25, 2025-06-18, 2025-03-26 (legacy):** `initialize` negotiates the version and returns an
    `Mcp-Session-Id`, which the client sends on later requests. An unknown session gets 404, so the
    client starts again.
  - A request with neither a session nor a modern version gets a plain 400 / -32600. That's what a
    dual-era client falls back on.
  - Answers are always one JSON object. There's no SSE, GET and DELETE get 405, and batches are refused.
- **Why no SDK:** the official Rust SDK, `rmcp` (3.10.0 at the time), would add chrono, tracing,
  indexmap, schemars and second copies of sha2, rand and base64. That's a lot for a size-checked app,
  when the app already has axum and serde. The protocol part we need is small and fully tested.
  `tower` moved from dev-dependencies to dependencies; it was already in the tree through axum.
- **stdio bridge:** `loner-strike --mcp-stdio` (`stdio.rs`, standard library only).
  - It reads JSON-RPC lines on stdin and POSTs each one to the running app. Each answer goes out as one
    line on stdout.
  - The port and token are looked up for every message. `LONER_MCP_TOKEN` and `LONER_MCP_PORT` win if
    they're set; otherwise it reads `mcp-connection.json`. A config of just `<app> --mcp-stdio` keeps
    working across restarts and new tokens.
  - When the app isn't running, or the connector is off, it answers with a JSON-RPC error that says so
    and how to turn it on.
  - It mirrors the modern headers and keeps the legacy session. If the app restarted (its sessions are
    gone, so 404), it re-sends the client's `initialize` and retries, and the client never notices.
  - It's for agents that only start local programs. It checks for its flag before Tauri starts, so it
    never opens a window or trips the single-instance lock.

## What agents can't do
Agents can do anything the person can do in the app. They go through the same routes and the same
handlers, under these rules (`mcp/routes.rs`, tested in `what_agents_may_do_with_each_route` and
`app_call_follows_the_routes_rules`).

**The person's alone.** These are refused even with "Allow changes" on, and the agent is told it's
the person's call:
1. The AI agents settings themselves: turning agents on, Allow changes, the token and the port
   (`/api/mcp*`).
2. App updates, restarting or removing Loner-Strike, and setting up, repairing or removing the game's
   whole setup (`/api/app/update*`, `/api/app/remove-everything*`, `/api/app/restart`;
   `/api/setup/install` with `repair` or no components; `/api/setup/uninstall` with no components).
   Installing or removing *named add-ons* (MonsterMod and the like) is allowed, and asks first.
3. Phone access, shared control (inviting, joining, opening ports) and sharing links
   (`/api/app/phone*`, POST `/api/control/*`, POST `/api/share`).
4. Showing or setting server console passwords and website-status secrets.
5. A server's extra start options (`extra_args`, they can run anything), putting back all of
   Loner-Strike's default files and clearing old backups (`/api/safety/defaults`, `/api/safety/clear`).
   Adding a whole plugin download (`/api/mods/plugins/pick`, `/install`, `/cancel`): the person picks it and
   reads its summary in the app. Adding one plugin (`/add`) still opens a picker and asks.
6. Which game folder Loner-Strike uses, its own game copy or another (`/api/app/game-folder*`).
7. Play voice's microphone: turning it on, its push-to-talk key, which mic and the mic test
   (`/api/playvoice`, `/api/playvoice/meter`). Switching it off (`{mode: "off"}`) and stopping the test
   (`{stop: true}`) are plain changes.
8. Any route not listed in `routes.rs` (default deny), and any path that isn't plain: `.` or `..` parts,
   empty parts, `%` escapes, backslashes, `?`/`#`, non-ASCII (`routes::canonical`; app_call sends
   exactly the checked path, and a query only with GETs). Test `path_tricks_are_refused`.

Routes that hand the game a raw console line or a setting it runs (`/api/servers/:id/console/send`,
`/api/app/mode-settings`) go through the same classifier as `console_send`. No route is weaker through
`app_call` than through its typed tool: `typed_tools_are_never_stronger_than_app_call` runs every typed
tool and classifies each request it makes.

A console line asks when it names a password or key anywhere (quoted, or through another command), is one
kept for a server's owner, or isn't one Loner-Strike knows. Giving or taking a role, sharing a list between
servers and adding a server's folder ask too. Questions are worded through `mcp/prompt.rs`: the person sees
the server, the player and the folder exactly as they're then used, or the request is refused.

   `cargo test mcp_route_coverage -- --ignored` lists any route that isn't classified yet. It skips
   `#[cfg(test)]` items wherever they are in a file (not just everything after the first one), so a router
   below a test module is still checked. Routes left out on purpose are in `routes::LEFT_OUT` with why:
   POST `/api/servers/:id/crashes/discord` (sets a Discord webhook, a secret) and GET `/api/servers/machines`
   (SSH hosts and key paths, the app window's own).

**Every route has a policy someone chose** (test `every_route_has_an_explicit_policy`): a POST that no rule
catches is a plain change only when it's on the reviewed list `routes::CHANGES` (edits to the open map or a nav
session, new things, settings easy to change back); a route added later is asked about until it's reviewed.
Installing into the game (plugins, sounds, radar, spray, a Studio mode, a map's files and `.res`), renaming or
deleting files, throwing away unsaved work, switching the game, copying maps, teaching bots a map
and running a map simulation all ask. Changing the game folder is the person's alone. Applying or dropping a waiting prefab update is the person's alone.

**Asked in the app every time** ("An AI agent is asking", Allow / Don't allow; with no window the answer
is no):
- deleting or removing anything: servers, maps, demos, backups, projects, plugins, prefabs, graphs,
  add-ons, sound packs, presets;
- clearing, resetting and restoring;
- kicking, banning and slaying;
- stopping, restarting, updating or rebuilding a server;
- changing the map while people play;
- starting the game, or closing it to start it again;
- anything public or online: GameBanana installs and community "try it", community publish and
  register, website status and Discord, direct connect and port forwarding, opening URLs or folders,
  SSH to other machines, sending navs or creature types to servers, building a creature for publishing,
  restoring backups;
- downloads: a chat model (`/api/smartchat/download`, and `/api/smartchat/set` with a model that isn't
  downloaded yet), a speech model (`/api/voice/prefs`), the voice add-on, AI Conversation on a server
  (`/api/servers/:id/chatty`, which can set it up on a Linux server's machine), bot voices' pack or
  voice model (`/api/botvoice/download`, and `/api/botvoice/set` turning live lines on without the model);
  removing the bot voice model (`/api/botvoice/remove`); live bot voice lines on a Linux server
  (`/api/servers/:id/botvoice` with `live: true`: the voice model downloads onto the server, the size shown).
  How much bots talk on the mic is the game setting `gm_botvoice_talk` (Talk vs type, through the game settings tools); a Career player's mic habit is
  `career more {do: "mic", player, habit}` and a bot friend's `botfriends update {id, mic}` (plain changes).

**Never shown:** passwords, RCON passwords, tokens, keys, webhooks, Steam ids, invite codes and QR codes.
They're removed from every tool's answer (`routes::redact`, test `secrets_never_reach_agents`), and
from console lines (`hide_passwords`).

**Read-only until "Allow changes":** GETs, the read tools, and a console allowlist. With changes off, the
console takes only:
- `status`, `version`, `stats`;
- `meta list`, `amxx list` / `plugins` / `modules` / `cvars`;
- `ls_mode status`, `ls_creature list` / `status` / `types`, `listmaps`;
- `cvarlist <prefix>`;
- a setting's name on its own to read it (`bot_ls_*`, `ls_creature_*`, `sv_*` except `sv_password`,
  `mp_*`, and `bot_*` settings, not bot commands).

With changes on, any single console line goes and is logged, but `quit`, `exit`, `killserver`, `kick`,
`banid`, `addip`, `amx_kick`, `amx_ban`, `amx_slay`, `writeid`, `writeip`, `sv_password`, `map`,
`changelevel`, `restart`, `exec` and `sv_downloadurl` ask first. Never allowed: `;` chains,
`rcon_password` and `rcon`.

## New in 2.0.0
- **Practice** (Play > Practice): `practice_overview` (R: the kinds of drill (grenades, aim, targets, dm,
  prefire, retake, execute, custom), every drill, the maps with lineups), `practice_lineups` (R: a map's
  grenade lineups: where to stand, where to look, where it lands), `practice_drills` (R: every drill in full),
  `practice_placed` (R: bot spots, spawns and bomb spots saved in the game with F3 > Build a drill here),
  `practice_plans` (R: the plans an execute drill can run on a map), `practice_sessions` and
  `practice_session` (R: results and mistakes); `practice_do` (C: act in the running drill: rethrow, next
  lineup, noclip, more or fewer bots...); `practice_start`, `practice_drill_save` and `practice_offnight`
  (A: a 10+ minute session counted as a Career off-night).
- **Coach** (Play > Match reviews): `coach_reviews`, `coach_review` (R: a review, and with `round` why that
  round was won or lost); `coach_set` (A: record and review the next Classic Quick play games; off by default).
- **A Studio mode's settings** for the game or one of the person's servers: `mode_settings_get` (R: label,
  help, group, type, range, start value and the current value); `mode_settings_set`, `mode_settings_reset` (A).
- **Map editor**: Terrain (`editor_terrain_read` R; `editor_terrain_create`, `editor_terrain_sculpt`,
  `editor_terrain_paint`, `editor_terrain_import` (a heightmap), `editor_terrain_settings` C); `editor_timings`
  (R: seconds from each team's spawns to the bomb sites, hostages and mid, with no compile); the Quick bot test
  (`editor_bot_test` A: compiles, bots play quick rounds; `editor_bot_test_status` R: with the heat map;
  `editor_bot_test_cancel` C); `editor_export` (C: the open map as Hammer's .rmf or J.A.C.K.'s .jmf);
  `editor_triangulate` (C: J.A.C.K.'s Triangulate for invalid solids); `editor_view`, `editor_background` (C:
  view settings and a background picture in a flat view); `editor_portals`, `editor_animated` (R: the compiled
  map's portals and the animated textures it uses).
- **Brain switches** of the 2.0 brain's callers and plans: `bot_ls_caller_read` (how well a caller reads the
  round), `bot_ls_chem` (team chemistry), `bot_ls_plan_rotate`, `bot_ls_plan_fallback`, `bot_ls_plan_cthold`,
  `bot_ls_plan_ctposts`, `bot_ls_plan_trade`, `bot_ls_plan_pairs`.
- **Map hints** (the Hints layer of the Nav fixer and Map editor, `maps/<map>.lsh`): `hints_read` (R),
  `hints_save` (A: the whole list; `[]` removes the file), `hints_import` (A: a SyPB, YaPB, E-Bot or PODBot
  waypoint file, base64, into hints; nothing is saved until `hints_save`). A `base` hint is a Base spot
  (Base Builder), with `w`, `l` and `yaw` for a box of walls. `editor_state` and
  `map_nav_summary` say how many hints the map has, by kind. Routes: GET `/api/tools/hints/:name` (read),
  POST `/save` and `/import` (ask).
- **Mode balance tester**: `balance_start` (A: runs x skills x about minutes+1 of a hidden server),
  `balance_reports` (R). Progress and stop are the map simulator's: `health_progress` (kind `balance`),
  `health_cancel`. Routes: POST `/api/tools/balance/start` (asks), GET `/reports` (read).
- **Demo to clip**: `demo_clip` (A: the game opens to play the demo and records an MP4 or GIF; ffmpeg is
  downloaded the first time), `demo_clip_status` (R). Routes: GET/POST `/api/tools/demos/clip` (read /
  asks), `/cancel` (change), `/reveal` (asks: it opens a folder).
- **Settings**: `settings_list` (R: every setting of gamemodes.sma's table with its choices, page, scope,
  modes and a line about it: the bots', AI chat and bots' language (`gm_botlang*`), `amx_language`, Rules,
  Fun, and the modes' own `gm_ze_*`, `gm_jb_*`, `gm_race_*`, `gm_gg_*`...; `values: true` adds the saved and
  live values), `settings_set` (C: one of its choices, `saved` for the next game through
  `/api/app/saved-settings` or `live` through `/api/cmd gm_set`, both plain changes). `ls_heal_slot`
  (healing items in slot 5, per mode) is in the table now, so it's kept for the next game. The saved
  pages now get every language as choices for `amx_language` and `gm_botlang*` (they were empty before a
  game had run).
- **Map simulator performance**: `health_report` includes `perf`, the bot brain's frame times and costliest
  sections.
- **Brain switches** (`brain_settings`, `brain_set`): `bot_ls_hints`, `bot_ls_ladder_queue`, `bot_ls_ride`,
  `bot_ls_ride_joy`, `bot_ls_drive`, `bot_ls_vcombat`, the Zombie Escape ones (`bot_ls_ze_cover`,
  `bot_ls_ze_ladder_queue`, `bot_ls_ze_fragile_cost`, `bot_ls_ze_gap_cost`, `bot_ls_ze_clip_cost`,
  `bot_ls_ze_steps`, `bot_ls_ze_off`, `bot_ls_ze_safe`), `mp_ls_vehicles`, `mp_ls_mounted_belt`,
  `mp_ls_mounted_reload`, the sniper ones (`bot_ls_snipe`, `bot_ls_snipe_open`, `bot_ls_snipe_edge`,
  `bot_ls_snipe_offangle`, `bot_ls_snipe_trap`, `bot_ls_snipe_gap`, `bot_ls_snipe_flinch`) and the enemy-AWP ones (`bot_ls_awp`, `bot_ls_awp_call`,
  `bot_ls_awp_peek`, `bot_ls_awp_nades`, `bot_ls_awp_lane`, `bot_ls_awp_trade`).
- **AI Conversation and voice** have their own routes now, not the `:action` wildcards: GET
  `/api/servers/:id/chatty` (read), POST (asks); GET `/api/voice/prefs` (read), POST (asks; the page's own
  `app_lang` is the person's); `/api/voice/install` and `/uninstall` ask with their own words. Play voice:
  GET `/api/playvoice` and `/mics` read; turning it on is the person's (above).
- **Bot voices**: GET `/api/botvoice` (read: the voice pack, live lines, where they run and how fast),
  `/api/botvoice/voices` (the voices a card can carry) and `/api/botvoice/preview/:id` (a voice's sample, audio/ogg);
  POST `/set {on, live, device: auto|cpu}` is a plain change unless it turns live lines on without the
  voice model (asks: a 2.3 GB download); `/download {what: pack|model}` and `/remove` ask. Switching live
  lines on is a test first: too slow, they stay off and `live.state` says `slow` with the measured time.
  Once on, they never turn off by themselves: `live.state` `paused` (with `pausedMs`, the game's frame
  time) while a game is busy.
- **Bot voices on a Linux server**: GET `/api/servers/:id/botvoice` (read: the pack, live lines'
  `state` (off, testing, ready, stopped, paused, paused-update, slow, frames, failed), the last test's
  `ms`, frame times and where it ran, and a running setup's step); POST `{pack, live, device: auto|cpu}`
  is a plain change, except `live: true`, which asks with the model's size: it downloads the voice model
  onto the person's server and tests it there before it turns on.
- **Also listed now** (they were refused): Creature Studio's `names`, `used-by`, `servers` (read),
  `send` and `send-modes` (ask: they write to servers), `waves/reset` (asks); `publish-creature` (GET read,
  POST asks), `remix-creature` (change), `remix-updates` (read); `studio/model-points`, `studio/history`
  (read); Plugin Studio `export`, `import/pick` (change: the person picks in a dialog), `import` (asks),
  `reveal` (asks); the Content Browser's `editor/content/*` (folders read; folder, move, copy-to-mine,
  import, export change; delete and reveal ask); `assets/import`, `assets/adopt` (ask: into the game),
  `assets/project-files` (read); `sprites/build` (change: writes nothing); `fastdl/*` (read; prepare and
  check change); `compile/install` (asks), `compile/logs` (read), `compile/logs/open` (asks),
  `compile/playtest-log` (change).

## Tools (258)
R = read (works with changes off). C = needs Allow changes (edits to the open map or draft are undoable).
A = needs Allow changes and may ask the person.

| Area | Tools |
|---|---|
| **The whole app** | `app_routes` (R: every route, what it's for, what an agent may do with it), `app_call` (GET = R; POST under the rules above; `target` aims "the game" routes at one of your servers) |
| Maps | `maps_list`, `map_info`, `map_entities`, `map_nav_summary`, `map_nav_areas`, `map_knowledge`, `map_probe` (R) |
| Map doctor | `map_doctor` (R), `map_doctor_write_res`, `map_doctor_copy_files` (A) |
| Map simulator (was "health check") | `health_options`, `health_progress`, `health_reports`, `health_report` (R: with `perf`, the brain's frame times and costliest sections); `health_cancel` (C); `health_start` (A: a hidden server for about 6 minutes, heavy on the CPU) |
| Mode balance tester | `balance_reports` (R); `balance_start` (A: several runs at each skill); progress and stop: `health_progress`, `health_cancel` |
| Map hints | `hints_read` (R); `hints_save`, `hints_import` (A) |
| Tactics (plans for a map's bots) | `tactics_read` (R); `tactics_builtin` (R: the map's built-in era or mode playbook, read-only, and what each side plays: own, builtin or none); `tactics_save` (A; `replace`: sides or both, what the map's plans replace of the built-in book) |
| Game settings | `settings_list` (R); `settings_set` (C: saved or live) |
| Weapon Studio (weapons, items, power-ups) | `weapon_list`, `weapon_read`, `weapon_schema` (every key, effect kind, behavior, trigger and cap), `weapon_visualize` (spread points, timeline, damage and shots to kill, projectile path), `weapon_check_file`, `weapon_models` (every model a weapon can name: slot, yours, the weapons using it), `weapon_servers`, `weapon_share_check`, `weapon_balance_result` (kills, K/D, time to kill, win share per weapon) (R); `weapon_save` (one weapon, the others kept), `weapon_test_fire` (C); `weapon_delete`, `weapon_remove_model` (a model the person added), `weapon_send`, `weapon_balance` (a custom weapon against stock ones with bots, on a hidden server) (A). A weapon's logic graph is a Studio graph: the `studio_*` tools |
| Class Studio (player classes) | `class_list` (with the schema: ranges, choices, ability keys, triggers, behaviors), `class_read`, `class_check` (with the player-model check), `class_viz` (speed, effective health, jump, knockback against stock and the other classes; the 60 s ability timeline), `class_modes`, `class_servers` (R); `class_create`, `class_update` (one class, the others kept), `class_try`, `class_set_modes` (C); `class_delete`, `class_send` (A). Publishing is done in the app |
| Map editor: files | `editor_state` (brushes, entities, groups, world keys, visgroups and cordon under `editor`), `editor_list_entities`, `editor_history` (R); `editor_export_map`, `editor_history_jump`, `editor_undo`, `editor_redo` (C); `editor_new`, `editor_open`, `editor_import_map`, `editor_save` (A) |
| Map editor: building | `editor_add_box`, `editor_add_cylinder`, `editor_add_shape` (box, cylinder, wedge, spike, cone, sphere, arch, torus with every setting), `editor_add_entity`, `editor_set_key`, `editor_set_keys`, `editor_transform` (move, turn, stretch, pivot, texture lock, scale lock), `editor_move_face`, `editor_extrude_face`, `editor_vertices` (move, split, merge corners), `editor_clip`, `editor_hollow`, `editor_carve`, `editor_merge`, `editor_snap`, `editor_delete`, `editor_duplicate`, `editor_array`, `editor_paste`, `editor_group` (group, ungroup, hide, lock, rename, move into), `editor_tie` (to an entity / back to the world), `editor_world` (WADs and worldspawn keys), `editor_replace`, `editor_arrange` (align, distribute), `editor_settings` (visgroups, cordon), `editor_command` (any editor op) (C); `editor_find` (by text, texture, class, value, touching, inside) (R) |
| Map editor: the selection | `editor_selection` (R: what the person has selected: brush, entity and face ids, each in a few words, bounds, center, tool and view); `editor_select` (C: select things in the person's editor; not an edit, no undo step). Edit tools take `selection: true` (below) |
| Map editor: textures | `editor_textures`, `editor_faces` (each face's index, facing, texture and alignment) (R); `editor_set_texture`, `editor_align_texture` (set, shift, scale, rotate, Fit, Justify, Center, to the world/face/view), `editor_wrap_texture` (C) |
| Map editor: surf ramps | `editor_ramps` (R: every Ramp tool ramp: group, settings, state same/moved/changed, brushes, cost, real angles, joints, seams near it; and the whole map's surf joints: exact ones, steps, off-grid corners), `editor_ramp_preview` (R: what a ramp with these settings would be, nothing changes: faces by role, joints, angles, cost, the map's budget with it, tips; an error says what to change); `editor_ramp_add`, `editor_ramp_edit` (all settings again, from `editor_ramps`; refused after hand edits unless `replace_hand_edits`), `editor_ramp_keep_brushes` (C, one undo step each) |
| Map editor: Checks and Budget | `editor_findings` (R: structured findings: id, kind, severity, message, location, brush/entity/face ids, hint, fixes by `fixId`; the stretched-texture limits as arguments), `editor_checks` (R: the raw panel answer), `editor_budget` (R: every bar with status, the fix and the biggest contributors with ids; precache with the game's share, the modes' creatures and the guard's reserve; red-bar warnings); `editor_apply_fix` (C: one or several fixes by id as one undo step); `editor_io` (R: what triggers what: nodes, links fires/kills/master/names with multi_manager delays, broken links, shared names; `entity` gives its chain down and up), `editor_leak` (R: the last leak line or a loaded pointfile, its hole `{at, index}`, the world brushes round it `nearest [{brush, distance}]`, brush entities near it, the entity it starts at, advice) |
| Content Browser and prefabs | `content_list` (models, sprites, sounds with sources), `content_credits` (who made it, may it be shared), `editor_assets` (files the map names: found or missing), `prefabs_list` (R); `editor_place_asset`, `editor_place_prefab`, `prefab_save` (C; A when replacing); `editor_copy_assets` (A into the game). Recording permission or typing a credit is the person's alone |
| Gameplay panel | `components_library`, `components_pack`, `editor_kits` (R); `components_load_pack`, `editor_place_marker`, `editor_made_for` (C); `components_save_pack` (A) |
| Compile and playtest | `compile_status`, `compile_progress` (R: steps, problems in plain words with brush/entity ids, the leak line) ; `compile_start` (fast, normal, final, or `profile`), `compile_cancel` (C; A with install); `compile_setup`, `playtest` (A) |
| Map editor: Hammer / J.A.C.K. parity | `editor_decals` (decals.wad), `editor_skies` (sky boxes with their sides), `editor_texlights` (the map's texture lights), `compile_profiles` (built-in and saved profiles, every SDHLT switch per stage with ranges), `compile_check_switches` (R); `editor_place_decal`, `editor_path` (path_corner/path_track: add next, insert, reverse), `editor_set_texlights`, `compile_profile_save` (C); `compile_profile_delete` (A). `editor_textures` `used: true` lists only the map's textures; set the sky with `editor_world` `{set: {skyname}}`; func_detail and the compiler's other entities come with the FGD (`editor_tie`, `editor_add_entity`) |
| Map editor: terrain, timings and the Quick bot test | `editor_terrain_read`, `editor_timings`, `editor_bot_test_status` (with the heat map) (R); `editor_terrain_create`, `editor_terrain_sculpt`, `editor_terrain_paint`, `editor_terrain_import`, `editor_terrain_settings`, `editor_bot_test_cancel` (C); `editor_bot_test` (A: compiles the map and runs a hidden server with bots for 2 to 10 minutes) |
| Map editor: extras | `editor_portals`, `editor_animated` (R); `editor_export` (.rmf or .jmf), `editor_triangulate`, `editor_view`, `editor_background` (C) |
| Nav fixer | `nav_open`, `nav_problems`, `nav_reach` (R); `nav_add_area`, `nav_link`, `nav_unlink`, `nav_edit`, `nav_undo`, `nav_redo` (C); `nav_save` (A) |
| Callouts | `callouts_read`, `callouts_suggest` (R); `callouts_save` (A) |
| Replay | `replay_list`, `replay_summary`, `replay_trace` (a bot's trace in a time window; `every` gives its path) (R) |
| Servers and play | `servers_list`, `server_status`, `server_crashes` (R: crashes newest first with the fault, stack and last lines, the 24-hour count, known-bad module warnings such as the official Ham Sandwich; Discord crash alerts are turned on in the app, and through `app_call` they ask); `server_start`, `server_set_bots` (C); `server_stop`, `server_change_map` (A). Everything else (making and configuring servers, rotation, HLTV, admins, the web panel's controls, launching the game) goes through `app_call` |
| **Console and logs** | `console_send` (allowlist above), `console_log` (console / amxx / errors; `contains`, `prefixes`, `errors`; `cursor` to follow) |
| **Bot brain** | `brain_settings`, `brain_trace_read`, `mode_status`, `creatures_list` (R); `brain_set` (typed switches: `bot_ls_trace`, `bot_ls_surf` 0/1/2/3, `bot_ls_surf_build`, `bot_ls_fight`, `bot_ls_hints`, rides, vehicles, Zombie Escape...), `brain_trace` (on/off plus `ls_mark` notes) (C) |
| Practice | `practice_overview`, `practice_lineups`, `practice_drills`, `practice_placed`, `practice_plans`, `practice_sessions`, `practice_session` (R); `practice_do` (C); `practice_start`, `practice_drill_save`, `practice_offnight` (A) |
| Coach (match reviews) | `coach_reviews`, `coach_review` (R); `coach_set` (A) |
| Studio mode settings | `mode_settings_get` (R); `mode_settings_set`, `mode_settings_reset` (A) |
| Recorder | `recording_status` (R), `recording_set` (C: pause or resume gm_simrec where it's loaded) |
| Game Mode Studio: graphs | `studio_status`, `studio_nodes` (the catalog the All Actions palette shows), `studio_node_help` (F1: what a node does, its pins and settings), `studio_graphs`, `studio_graph_read`, `studio_validate` (the quick check), `studio_code` (paged: the plugin made from a graph) (R); `studio_graph_save`, `studio_graph_delete`, `studio_uninstall` (A) |
| Game Mode Studio: editing | `studio_draft` (R: every node with its pins resolved, wires, variables, Functions, Macros, structs, enums, comments, markers, problems); `studio_draft_open` (saved, new or a template), `studio_edit` (add/remove nodes and wires, pin values, breakpoints, variables, Functions, Macros, structs, enums, comments, map markers, mode settings, snippets, event graph tabs, custom events, Timelines; all or nothing, one undo step), `studio_draft_undo`, `studio_draft_redo` (C); `studio_draft_save` (A) |
| Game Mode Studio: build and debug | `studio_debug_events` (cursor, kinds), `studio_test_run_status` (R); `studio_check` (the Compile button: the real compiler, nothing installed, problems tied to nodes), `studio_debug` (breakpoints, vars, resume), `studio_test_run_cancel` (C); `studio_compile` (installs), `studio_playtest`, `studio_test_run` (a hidden server of its own plays the mode with bots, 2 to 5 minutes: pass/warn/fail, run-time errors tied to nodes, crash, cost against the baseline, nodes that never ran) (A). `draft: true` on validate, code, check, compile, playtest and test run uses the open draft |
| Game Mode Studio: reuse | `studio_snippets`, `studio_library`, `studio_kits`, `studio_requirements` (R: the maps a mode plays on and the content it needs, where each comes from, links, what can't be found) ; `studio_requirements_set` (C); saving a snippet or a library piece through `app_call` (asks) |
| Studios: export for any server | `export_plan` (R: what the zip for a mode, weapon, class or creature would hold and what a plain ReHLDS/AMX Mod X server needs, with blockers) ; `export_standalone` (C: builds it in the app's exports folder); showing it in the file manager through `app_call` (asks) |
| Creature Studio | `creature_types`, `creature_type_read`, `creature_waves` (R); `creature_type_save` (types, tiers and enrage), `creature_waves_save`, `creature_apply` (C). Map-placed hazards (barnacle, sentry, mini turret) are entities: `components_library`, `editor_add_entity` |
| Plugin Studio | `plugins_list`, `plugin_read` (paged), `plugin_log` (cursor) (R); `plugin_compile` (C); `plugin_save`, `plugin_delete`, `plugin_try`, `plugin_untry` (A) |
| Publish | `publish_check` (R: a map, mode or prefab); building and registering packages through `app_call` (asks) |
| Safety net | `backups_list` (R), `backup_restore` (A); compare, undo and defaults through `app_call /api/safety/*` |
| Radar and demos | `radar_preview` (R: returns the picture), `demos_list`, `demo_clip_status` (R); `demo_clip` (A: an MP4 or GIF for Discord); install, restore, details, watch and to-replay through `app_call` |
| Docs | `docs_read` (R, paged): components, loner-inc, creatures, bot-people, mcp, gamemodes-plan, studio-nodes |

**Fixing what Checks finds, as an agent.** `editor_findings` gives each finding a short `id` and each one-click
fix a `fixId`, both worked out from what the finding is about (kind, brush, entity, face, texture, place), so they
stay the same while the map changes elsewhere. `editor_apply_fix {fixId}` (or `fixIds` for several in one undo step)
re-reads the checks, finds the fix and sends it the way the Checks panel's button does. Fixes that place something
(a spawn, a light, a mode marker) use `origin`, or the finding's location; "Replace with the current texture" needs
`texture`. The answer says how many findings are left.

**The Budget, as an agent.** `editor_budget` answers what the panel draws, including what the page adds on its
own: the game's share of the precache (197 models, 315 sounds, measured), the creatures of the modes the map is made
for, and the creature guard's reserve (40 models, 60 sounds). Each bar has `status` (green under 75%, yellow, red
over 90%), the usual `fix` and `top` contributors with their brush and entity ids.

**"Change this": the selection.** The editor page tells the app what's selected whenever it changes (150 ms after
the last change: brush and entity ids, picked faces in the Texture tool, the tool and the view; `selectionSync.ts`,
`tools/editor/selection.rs`). `editor_selection` reads it. These tools take `selection: true` and fill their ids
from it (ids given win): `editor_transform`, `editor_delete`, `editor_duplicate`, `editor_array`, `editor_arrange`,
`editor_group`, `editor_find`, `editor_replace`, `prefab_save` (brushes and entities); `editor_hollow`,
`editor_merge`, `editor_snap`, `editor_clip`, `editor_tie`, `editor_faces` (brushes); `editor_set_keys`,
`editor_set_key` (one entity); `editor_set_texture` (picked faces, else every face of the selected brushes);
`editor_align_texture`, `editor_wrap_texture` (picked faces). With nothing selected they say so. `editor_select`
sets the selection (ids; nothing clears it), and the page selects it too within a second, so the person sees what
the agent changed or found (a long look at the app, `?after=<seq>`, not a poll). Selecting isn't a change to the map: no undo step, no question.

**Editing a Studio graph, as an agent.** `studio_draft_open` loads a graph (or a new one, or a template) into a draft
in the app's memory; `studio_edit` takes a list of edits and applies all of them or none (refusing, say, a wire
between pins whose types don't fit), as one undo step; `studio_draft` reads it back with every pin's type and
wires. Nothing is written until `studio_draft_save`, which asks before it replaces a graph file. The Studio page
doesn't show an agent's draft until it's saved.

**Studio types (graph version 4).** `studio_nodes` lists every pin type with its label and color (`pinTypes`) and
every category, the new ones included: Colors and Files.

- **Values and handles.** Beyond Number, Yes/No, Text, Vector, Player, Entity, Team and Timer, pins and variables
  can be Color, Model, Sprite, Sound, Decal, Transform, and the built-in Weapon, Hit Zone and Damage Kind enums. They
  can also be an entity handle: NPC, Creature, Projectile, Trigger Volume, Objective Marker, Component, Sound Loop.
- **What connects.** A handle (and a Player) goes into any Entity pin as it is. The other way needs a cast: As
  Player, As Creature, As NPC, As Projectile, As Trigger Volume, As Objective Marker, As Component. Each has Success
  and Failed outputs.
- **Text conversions.** A Weapon goes into a text pin as its name. Text never becomes a file: pick files with the
  Model, Sprite and Sound nodes or a file variable.
- **Whole numbers.** There is one Number type. Pins marked `whole` round a constant with a fraction, and the checks
  say so.
- **Orphans.** A wire to a pin a node no longer has, or a value of a setting it no longer has, is kept and named by
  an error until it's re-wired or removed (docs/notes/StudioCompat.md).
- **Help.** `studio_node_help` gives each node's help, pins and settings, the new nodes included.

**Custom weapons, classes and bot chat in a graph.** Besides the weapon and class events: `wpn.on_bought`,
`wpn.held`, `wpn.is_holding`, `wpn.has`, `wpn.take`, `wpn.menu`, `cls.menu` and `bot.say`. A weapon setting takes
`lsw:<name>` (that's how sharing a mode knows to bring the weapon); `player.give_weapon` gives one. They do nothing
(and their yes/no output says no) where the plugin isn't running, and `bot.say` is limited to a line per bot every
1.5 s and about one a second overall.

**Powers, map hints and built-in rules in a graph.** `power.apply` / `power.clear` / `power.has` put Class Studio's
timed effects on a player (they need no classes). `hint.nearest` / `hint.random` / `hint.all` read the map's hints
(`hints_read`) as positions. A graph with a `jail.`, `race.` or `ze.` node plays by Jailbreak's, Racing's or Zombie
Escape's rules: compiling it loads that mode's plugins and settings with the graph's own. One of the three at a time.
For a menu behind the mode's own chat word, wire `event.chat_command` into `wpn.menu` or `cls.menu`.

Bot people, the crosshair and config builder, the community browser, the project panel, GetMore / GameBanana, add-ons, sounds, voice, AI Conversation, admins, lists, extras, scrims, the
server browser, backups, map copy and nav learning are all reachable through `app_call`. Use
`app_routes` with a search word to find the route.

**Resources:**
- fixed: `loner://maps`, `loner://editor/doc`, `loner://health/reports`, and `loner://docs/<name>` for
  each doc;
- templates: `loner://map/{map}/info`, `loner://map/{map}/doctor`, `loner://map/{map}/nav`, `loner://health/{id}`.

**Prompts:** `make_small_arena`, `check_map_for_bots`, `debug_bots_on_map`, `make_game_mode`, `fix_map_nav`.

Long answers are cut to about 48 KB. Logs, traces, debugger events and plugin logs take a `cursor`;
docs, code and files take an `offset`.

## Make a weapon with an agent

Weapon Studio's weapons, items and power-ups are one `weapons.ini` section each. An agent makes
them with the same keys the studio's form writes (`weapon_schema` lists them all, with ranges), one
weapon at a time: `weapon_save` changes one and leaves the others alone. Removing one, sending to
servers and publishing ask the person first. Lists of effects and behaviors are written
`kind key=value ... | kind ...` (`|` between entries: weapons.ini takes `;` as a comment).

The translocator, step by step:

1. Start from the example, or from scratch:

   ```json
   weapon_save {"name": "my_transloc", "from": "translocator", "weapon": {"display": "My Translocator"}}
   ```

   or every key by hand:

   ```json
   weapon_save {"name": "my_transloc", "weapon": {
     "display": "My Translocator", "class": "pistol", "base": "usp", "fire_mode": "semi",
     "damage": 0, "clip": 1, "reserve": 0, "rate": 0.6, "cost": 1000,
     "projectile": "grenade", "proj_speed": 900, "proj_gravity": 0.8,
     "more": {
       "role": "movement", "ammo_use": 0,
       "proj_bounces": 4, "proj_elastic": 0.45, "proj_friction": 0.3,
       "proj_sticky": "world", "proj_life": 30, "proj_max": 1,
       "on_secondary": "teleport telefrag=1",
       "fx_trail": "trail color=80,160,255 size=4 life=0.6",
       "fx_bounce": "sparks"
     }}}
   ```

   The answer has the weapon as the game will hold it, and any problems (errors stop the save,
   notes don't). `role: movement` keeps bots from fighting with it; `proj_max: 1` means a new disc
   takes the old one away; `ammo_use: 0` means it never runs out.

2. See how it flies: `weapon_visualize {"name": "my_transloc", "pitch": 15}` gives the disc's path
   in a side view (`bounces`, `events` with each bounce and where it rests).

3. Check a model or sound you want on it: `weapon_check_file {"path": "models/mine/v_disc.mdl",
   "slot": "model_v", "weapon": "my_transloc"}` (a first-person model needs idle, shoot, reload and
   draw like its base's). `weapon_models {"slot": "v"}` lists the models there are; import new
   files with the Content Browser's import first (a fixed-up model under the same name: import it
   with `replace: true`, asks), and `weapon_remove_model` takes out one the person added (asks).

4. Try it: start the game (Play, a map) and `weapon_test_fire {"name": "my_transloc"}` puts it in
   the person's hands. Throw, then alt fire: they land where the disc is (a hull check finds room;
   with `telefrag=1` whoever stands right there dies).

5. Optional logic: anything the settings and behaviors don't cover goes in a logic graph, a Game
   Mode Studio graph with id `lsw_my_transloc` and `mode.weapon: "my_transloc"`, made of weapon
   events (On Weapon Fire, On Projectile Land, On Weapon Hit...) and any Studio node:
   `studio_draft_open`, `studio_edit`, then `studio_compile`. It travels with the weapon when it's
   shared or sent to a server.

6. Offer it in modes (`app_call` POST `/api/tools/weapons/modes/save`), send it to servers
   (`weapon_send`, asks), and check it's ready to share (`weapon_share_check`); publishing is done
   in the app (a preview picture and the person's GameBanana account).

Limits, the same as the studio says: only the game's keys (fire, alt fire, reload, use); alt actions
look right only if the first-person model has the animations; behaviors run on the server, so online
they show a ping late; effects and projectiles have per-shot, per-second and per-server caps.

## Make a class with an agent

Class Studio's player classes are one `classes.ini` section each (docs/CLASSES.md): a player model,
stats, the weapons given, allowed and forbidden, up to 16 abilities on the game's own keys (and an in-game menu) and
passive triggers. An agent makes them with the same keys the studio's form writes (`class_list`
answers with the schema: every range and choice), one class at a time: `class_create` and
`class_update` leave the others alone. Removing one asks the person first, and so does sending
classes to servers (`class_send`, with their files and custom weapons; `class_servers` lists what
each server has), as with weapons. Publishing stays in the app. Abilities are Weapon Studio's behaviors (the same schema:
`dash`, `jetpack`, `heal`, `double_jump`, `wall_climb`, `aura`, `scream`...) and their effects
Weapon Studio's effects, written `kind key=value ... | kind ...` (`|` between entries).

The scout, step by step:

1. Start from the template, or from scratch:

   ```json
   class_create {"name": "my_scout", "from": "scout", "class": {"display": "My Scout"}}
   ```

   or every key by hand:

   ```json
   class_create {"name": "my_scout", "class": {
     "display": "My Scout", "desc": "Fast and light. Dashes and jumps twice.",
     "health": 90, "speed": 1.15, "gravity": 0.9, "jump": 1.2,
     "weapons": "knife usp", "forbid": "awp g3sg1 sg550", "bot": "scout",
     "abilities": [
       {"behaviors": "dash force=700 up=120", "name": "Dash", "key": "flashlight", "cd": 6,
        "snd": "player/pl_jump2.wav", "fx": "trail color=80,200,255 size=6 life=1", "bot": "move"},
       {"behaviors": "double_jump jumps=1 up=300", "name": "Double jump", "key": "jump_air", "cd": 1, "bot": "move"}
     ],
     "triggers": {"on_kill": "heal hps=10", "fx_kill": "light color=80,255,120 size=100 life=0.3"}
   }}
   ```

   The answer has the class as the game will hold it (numbers clamped to the game's ranges) and its
   problems: errors stop the save, notes don't. Keys are the game's own: F (`flashlight`), N
   (`nightvision`), T (`spray`), holding E (`use_hold`), jumping in the air (`jump_air`), `passive`,
   or `menu`. A key holds one ability; the rest are on the in-game ability menu (`menu_key` picks the
   key that opens it, `abilityOn` and `menuOpens` in the answer say where each ended up). A custom weapon is `lsw:<name>` (Weapon Studio's).

2. Check a player model before using it: `class_check {"name": "my_scout", "class": {"model":
   "gb12_scout"}}` reads `models/player/gb12_scout/gb12_scout.mdl`: without the player's hitboxes
   (head, chest, stomach, arms, legs) it's an error (headshots wouldn't count); missing animations
   are named in a note (those show the stock pose).

3. See how it compares: `class_viz {"name": "my_scout"}` gives its run speed (knife 287.5, rifle 254.2),
   effective health against a rifle (and per weapon), jump height (60 units), against a stock player
   and the other classes, and the 60 s timeline (a dash every 6 s, the double jump on every jump).

4. Offer it in a mode: `class_set_modes {"mode": "classic", "pick": "menu", "when": "spawn",
   "classes": [{"class": "my_scout", "team": "any"}]}` (Game Mode Studio modes keep the list in the
   graph's `classes` instead). Without a list a mode offers no classes.

5. Try it: start the game (Play, Classic) and `class_try {"name": "my_scout"}` makes the person a
   scout; press F to dash, jump twice.

Limits, the same as the studio says: abilities only on the game's own keys; no client prediction,
so online a dash or a double jump shows a ping late; the VGUI team menu stays as it is (classes are
picked from the `/class` menu).

## Debugging with an agent
This is what we do ourselves, step by step, with an agent. Example: bots keep falling on surf_ski_2 and
get stuck on cs_rats2.
1. **What's known.** Call `map_doctor`, `map_nav_summary`, `nav_reach` and `map_knowledge`, then
   `health_reports` / `health_report` for earlier checks.
2. **A map simulation.** `health_start {map, minutes: 5, bots: 12}` runs the bots on a hidden server (the person is asked first). Poll
   `health_progress`, then read `health_report`. It lists falls, stuck spots and deaths to the map by
   place, plus console errors.
3. **The recording.** `replay_list`, then `replay_summary {id}` for kills, falls with the drop, and stuck
   spans. Then `replay_trace {id, bot, from, to}` around a fall shows the brain's task, goal, why and
   speed row by row; `every: 5` gives the bot's path.
4. **Live, on the person's game or server** (with their OK for changes):
   - `brain_settings`, then `brain_trace {on: true, note: "before"}`.
   - Let it play, then `brain_trace_read {bot, cursor}` to follow one bot.
   - For surf, `brain_set bot_ls_surf 2` (3: also each bot's move twice a second, `LSSURFB`), then
     `console_log {source: "console", prefixes: ["LSSURF"], cursor}` every ~10 s.
   - Plugin errors: `console_log {source: "errors"}`. Game mode lines: `prefixes: ["[gm_"]`.
   - `mode_status` and `creatures_list` show what the mode told the brain.
5. **Your own mode or plugin.**
   - Game Mode Studio: `studio_playtest {id, map, breakpoints}`, then follow
     `studio_debug_events {mode, from}` (node inputs and results, errors, breakpoint hits). Use
     `studio_debug {vars: true}` for live variables and `studio_debug {resume: true}`.
   - Plugin Studio: `plugin_try`, then follow `plugin_log {name, cursor}`.
6. **Fix and check again.** Use the nav fixer tools, components or brain settings, then run another
   map simulation.

## Connect an agent
1. In Loner-Strike, open Settings > AI agents and turn on "Let AI agents connect". Turn on "Allow changes"
   if the agent should build or fix things.
2. Under **Connect an agent**, pick your client and click **Copy**, then paste it where the line under the
   picker says. These setups use the stdio bridge, need no token, and stay valid. The app binary on a
   Mac is `/Applications/Loner-Strike.app/Contents/MacOS/loner-strike`; the copied setups have the real
   path.

All of these formats were checked against each client's docs on 2026-11-12. Codex, OpenCode, Cursor and
VS Code came from their current pages. The Claude Desktop format came from modelcontextprotocol.io.
Claude Code's `claude mcp add` comes from its CLI.

| Client | Where | stdio setup (preferred) |
|---|---|---|
| Claude Code | terminal | `claude mcp add --scope user --transport stdio loner-strike -- "<app>" --mcp-stdio` |
| Codex | `~/.codex/config.toml` | `[mcp_servers.loner-strike]` / `command = "<app>"` / `args = ["--mcp-stdio"]` |
| OpenCode | `opencode.json` | `"mcp": {"servers": {"loner-strike": {"type": "local", "command": ["<app>", "--mcp-stdio"]}}}` |
| Cursor | `~/.cursor/mcp.json` | `"mcpServers": {"loner-strike": {"type": "stdio", "command": "<app>", "args": ["--mcp-stdio"]}}` |
| Claude Desktop | `claude_desktop_config.json` (Settings > Developer > Edit Config) | `"mcpServers": {"loner-strike": {"command": "<app>", "args": ["--mcp-stdio"]}}` |
| VS Code | `.vscode/mcp.json` or MCP: Open User Configuration | `"servers": {"loner-strike": {"type": "stdio", "command": "<app>", "args": ["--mcp-stdio"]}}` |
| Others (Windsurf…) | the client's MCP config | the `mcpServers` / `command` / `args` shape |

**HTTP instead:** tick "Connect over HTTP with the token instead". For HTTP, turn on "Keep the same token
across restarts" and pick a port that's free, or copy the setup again after each restart.
- Claude Code: `--transport http ... --header "Authorization: Bearer <token>"`.
- Codex: `url` plus `http_headers = { "Authorization" = "Bearer <token>" }`.
- OpenCode: `"type": "remote"`, `"oauth": false` and `headers`.
- Cursor: `url` and `headers`.
- VS Code: `"type": "http"`, `url` and `headers`.
- Claude Desktop's config file only starts local programs, so it uses stdio.

Any other client: `http://127.0.0.1:<port>/mcp` (Streamable HTTP), with the header
`Authorization: Bearer <token>`.

## Manual test recipe
1. **Connect.** Do the steps above, then run `claude mcp list`. `loner-strike` should say "Connected".
   - Turn the setting off: it should fail to connect.
   - With the HTTP setup and a wrong token you should get 401, "Wrong or missing token…".
   - Restart Loner-Strike: the stdio setup should still connect, with no change to the config.
2. **List tools.** In Claude Code, run `/mcp` and pick loner-strike. You should see 207 tools, 10 resources
   and 5 prompts.
3. **Read a map.** Ask: "Use loner-strike to tell me about de_dust2: its spawns, nav and whether bots know
   it". The agent should call `map_info`, `map_nav_summary` and `map_knowledge`. Settings > AI agents >
   "What agents did" lists the calls.
4. **Read-only.** With "Allow changes" off, ask it to add a box in the map editor. The tool should answer
   that changes are off, and the log should say "Not allowed".
5. **Make a box.** Turn on "Allow changes" and open Create > Map editor. Ask: "Start a new map and add a
   128-unit crate in the middle". The agent should call `editor_new` and then `editor_add_box`.
   - The editor page shows the new brush when it refreshes. Reopen the tab if it doesn't redraw, or see
     the request in TOOLS-NOTES.
   - Then ask it to run `editor_checks` and `editor_export_map`. The save dialog appears for you.
6. **Ask first.**
   - Make an unsaved change in the editor, then ask the agent for a new map. A dialog asks you, and
     "Don't allow" leaves the map open.
   - Ask it to save a nav after a `nav_link`: it asks every time.
   - Start one of your servers, join it, then ask the agent to stop it: it asks first.
7. **Prompts.** `/loner-strike:check_map_for_bots cs_rats2` (the name may differ by client) runs the
   read-only check.

**Without the app** (for working on the connector):
```
LONER_MCP_TOKEN=trytoken0123456789abcd LONER_MCP_CHANGES=1 cargo test serve_mcp_for_try -- --ignored --nocapture
```
- This serves the real routes with your game on 127.0.0.1:8029, or the printed port. Questions for the
  person are answered "Don't allow".
- Try it with `curl` (examples in the test), or with the bridge:
  `printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}' | target/debug/loner-strike --mcp-stdio`. It finds the harness through `mcp-connection.json`. That file
  stays behind when the harness is killed, so delete it afterwards; the app removes a stale one at start.

Checked this way on 2026-11-12:
- initialize (legacy), modern tools/list, `map_info` and `map_nav_summary` on the real
  de_dust2 (737 areas);
- `editor_new`, then `editor_add_box`, then `editor_checks` (0 issues), through the stdio bridge, across
  both eras;
- 401 with no token, 403 with a foreign Origin.

Claude Code itself was not run against it here, because adding the server changes the user's Claude
configuration.
