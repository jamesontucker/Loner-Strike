# Career game feel (2.0, approved 2026-12-10)

The thirteen in-game moments of the v7 mockups (`season-mockup/v7`). Server side: **gm_careerfeel.amxx**
(plus the match announcements in gm_scrim). App side: `app/src-tauri/src/career/feel.rs` and the Career
settings. Core content (original, made for Loner-Strike): `plugins/game/models/lonerstrike/career/`,
`plugins/game/sound/lonerstrike/career/`; the generators are in `scripts/career-feel-assets/`.

## Career-only (no bleed into other modes)

- gm_careerfeel is never in a mode's plugin list. The app adds it for one start only, like gm_simrec
  (`StartExtra.plugins`, appended to `plugins-gamemode.ini`, which every mode start rewrites).
- Even when loaded it does nothing unless all of these hold: `+localinfo ls_career <id>`,
  `career_match.ini` and `career_feel.ini` both say `id=<id>`, and the night isn't finished yet
  (no complete `career_result.json` for that id when the map starts).
- It registers no cvars and changes no server cvars. What it changes is undone by itself:
  paused pub plugins (a map change brings them back), its entities (removed at the end and with
  the map), its looping sound (stopped at the end; a map change or disconnect stops it anyway),
  the client's scoreboard (`-showscores` is always sent after `+showscores`, and at disconnect).
- The app deletes `career_feel.ini`, the night's generated sprites and `career_feel_*.json` once
  the night's result is in (and before any other start, see `feel::clear`).

## career_feel.ini (the app writes it; data/gamemodes, next to career_match.ini)

One `key=value` per line, `;` comments, CRLF. Repeated keys are lists. Text values never contain
`|` (it separates fields), `"` or control characters, and are at most 120 bytes.

```
id=<match id>                    the same as career_match.ini
night=league|playoff|final|lan|scrim|cup|tryout|pub
final=0|1                        a final: the trophy if team0 (your clan) wins
big=0|1                          a big match (derby, grudge, playoff, final, LAN): HLTV light shows
tag=<league tag for chat>        "[Lonernet] Restart 1 of 3"
season=<label>                   "Spring 2004"
you=<a person's in-game name>     repeated on co-op nights (up to 5); every human is "a person"
; each feature: off | light | on | full (the Living world preset and the person's switches,
; resolved; "full" = on plus what only the Full preset adds: clutch tension tick, LAN trophy
; fireworks and confetti, full banter in leave lines, small milestone marks)
ritual= report= goodbye= trophy= hltv= clutch= matchinfo= contracts= milestones= lan= quake= salty=
mute=0|1                         mute all match sounds from extras
report_url=<http://127.0.0.1:port/...>   the MOTD page (empty: the text version)
trophy_title=<line>              "BASEMENT HEROES WIN THE OPEN FINAL"
trophy_sub=<line>                "16 - 11 vs Sauna Rush · Spring 2004"
logo=<path in the game folder>   sprites/lonerstrike/career/logo_<n>.spr (made by the app tonight)
banner=<spr path>                repeated, LAN only: event and sponsor banners (made by the app)
spray=<spr path>                 LAN: the clan logo the bots spray (made by the app)
viewers=<base>,<record>          the viewer model's base for tonight and the league record
contract=<kind>|<target>|<who>|<text>|<done text>|<reward text>       at most 2 per person (10)
milestone=<who>|<kind>|<before>|<mark>|<title>|<sub>                   repeated
leave=<bot>|<line>|<second line>|<quit message>                        the order they leave in
leave_lost=<bot>|<line>|<second line>|<quit message>                   the same bot's lines when his clan lost
dead=<bot>|<during>|<won>|<lost>                                       dead chat in a clutch ({n}: the clutcher)
site=<letter>|<x>|<y>|<z>                                              bomb site centers (siteheld)
```

- **Contract kinds** (only what the plugin sees for sure): `opening` (your clan's opening kills; who
  empty = anyone), `pistol` (pistol rounds won), `trade` (a teammate's killer killed within 3 s),
  `flashkill` (kills on flashed enemies), `plant`, `defuse`, `clutch` (1vN won, N >= 2), `hs`
  (headshot kills), `multi` (rounds with 3+ kills), `siteheld` (CT rounds won with no plant at site
  `who` = A or B).
- **Milestone kinds**: `kills`, `w:<weapon>` (`w:awp`, `w:ak47`, ...), `hs`, `ace`, `clutch`, `knife`.
  `before` is the career count before tonight, `mark` the count that fires the toast.
- **Night kinds -> features**: `quake=on` on `pub` nights when the person's "Quake sounds on pub
  nights" switch is on, and on league, playoff, final, LAN, cup and scrim nights only when their
  "Quake sounds in league matches" switch is on (off by default; scrims follow it); never when the
  add-on isn't set up. `lan` only on `lan`; `trophy` needs `final=1`.
- **leave / leave_lost** (app, 2026-12-10): the lines are picked before the night, so each bot gets
  two: `leave=` for when his clan won, `leave_lost=` for when it lost (same order, same quit
  message). The plugin types the one that fits the result (a plugin that reads only `leave=` still
  works: it types the win line).
- **dead** (fixed 2026-12-18): the app picks the lines before the night, so "{n}" stays in them for the clutcher;
  gm_careerfeel's dead_chat puts his name in (without the clan tag: "nt Nap"). Only his mates root for him
  (during) and only they say a line with {n}; the other side's {n} lines aren't said. Before the fix the
  plugin never filled it and the bots typed "{n} is a god". Every line the plugin types goes through
  `say_ok` (ls_placeholder.inc): a slot nobody filled in is never typed. `feel_test dead <0|1|2> <clutcher>`
  runs it on a test server; `scripts/placeholder-check.py` checks the banks in feel/lines.rs.
- **Ritual under Lively** (the Standard preset, renamed on screen) is league, playoff, final, LAN and cup nights; the app writes
  `ritual=off` for scrims, tryouts and pubs unless the preset is Full or the person switched it on.
- `report_url` is `http://127.0.0.1:<port>/career-report/<token>` (GET only, the app's local
  listener, no header needed; the token is 32 random letters and digits, the last 40 kept).
- `you=` is the person's Steam name with the clan tag, as `clan::game_name` makes it.

## What the plugin writes (data/gamemodes)

`career_feel_live.json` after every round and every viewer change (overlay and phone):
`{"id":"..","round":n,"hltv":n,"hltv_up":0|1,"contracts":[{"kind","who","text","count","target","done"}]}`

`career_feel_result.json` at the end of the match (written again after the ritual and the report):
```
{"id":"..","complete":1,"ritual":0|1,"trophy":0|1,"report":"url"|"text"|"",
 "contracts":[{"kind","who","target","count","done"}],
 "milestones":[{"who","kind","count","crossed":[mark,..]}],
 "clutches":[{"round","who","team","vs","won"}], "aces":[{"round","who"}],
 "multis":[{"round","who","kills"}], "hltv":{"peak":n,"samples":[[round,count],..]}, "left":n,
 "money":[{"who","earned"}]}            money: optional (the report's Money column; "-" without it)
```

## HUD layout and channel plan

See the header of `plugins/scripting/include/ls_hudplan.inc`: every HUD user audited (AMX Mod X's
default plugins, our plugins, the game's own text), the screen regions, who owns which channel, the
priorities and the queue, and the overlap test that proves it.

## App side (career/feel.rs, 2026-12-10)

- Settings: career extra `living.feel` {set: {feature: off|light|on}, mute, quakeLeague}; a new
  Living world preset clears `set` (more.rs "world"). `resolve` adds "full" for clutch, trophy,
  leave and milestones only under the Full preset (not from a person's own "on").
- `night::write_night` writes career_feel.ini (nothing when every extra is off) and keeps the
  plan with the night (night extra `feel`: features, contracts with the coach's reason, HLTV
  numbers, ladder before). The Career start adds gm_careerfeel.amxx to `StartExtra.plugins` only
  when the plan exists and the .amxx is in the game.
- After the result (mod.rs bring_in): career_feel_result.json -> night extra `feelResult`,
  `feelLooks` (unlocked tonight), `highlights` (Replay playlist), `hof` (Full only), `scrapbook`
  (the TAB card PNG + F5 .bmp converted, in `<career>/scrapbook/`), contract rewards once
  (`feelApplied`, `feelRewards`); then `feel::clear` (ini, career_feel_*.json, sprites).
- `app_api::launch` calls `feel::clear_game` for every start without `ls_career` in its args.
- Routes: POST /api/career/:id/feel (settings: Change; {do: hof}/{do: scrapDelete}: Ask), GET
  /api/career/:id/report?night= (the report HTML), GET /api/career/:id/scrapbook/:name, GET
  /career-report/:token (local listener only, not an MCP route).
