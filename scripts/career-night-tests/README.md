# Career night tests: a real person joins and plays a night

Before 2026-12-11, every Career night test was bots only, on the hidden server. The person's own game was never part of one. The first real scrim in the person's own game put both clans on T. The person had joined T a second after connecting, before the night's bots came in, and gm_scrim gave their clan the person's side. The rival clan got its default start side, which was also T. These tools exist so a cut can't ship that again.

| file | what it does |
|---|---|
| `standin.py` | A stand-in person: a minimal GoldSrc (protocol 48) client in Python. The server, the game DLL and AMX Mod X see a real player (`STEAM_ID_LAN`), not a bot. It needs no game, window or Steam. It connects, follows map reloads (the server's `reconnect`), spawns, then sends client commands on a timed script (`--script "1:jointeam 1;1.3:joinclass 5;45:say /ready"`), plus every new line written to a `--cmds` file. It doesn't move or draw, so the person stands at spawn and dies; the match goes on around them. It only works on LAN test servers: `+sv_lan 1`, from 127.0.0.1, where ReHLDS/HLDS accepts the empty Steam ticket. |
| `teamcheck.py` | Did the night start with the right teams (both sides the same size)? People: one name, or the host and friends comma-separated (a co-op night's `humans=` friends count for the person's clan too). It checks three separate sources: gm_scrim's `lineup at the start (ok)` line in the AMX log; the game's own kill log over the first half, where each clan must be on one team, the two clans on different teams and the person on their clan's team; and `lineup` in career_result.json / career_live.json. It also fails when someone who isn't one of tonight's players plays (a Quick play leftover bot). |
| `bench_night.py` | One night on a Linux test server (`SRV`, your own copy) with the night's files, `PLUGINS` overlays, `LANG_FILE`, `BRAIN`, leftover saved settings (`LEFTOVER`, as Quick play leaves global.cfg) and a stand-in `PERSON`. It runs teamcheck at the end and puts the server back as it was. |
| app `career/localrun.rs` `local_nights_real` | The real app path, on any OS. First a Quick play start (classic, 15 bots, LAN party style) saves its settings. Then a scrim night and a match night start through `api_play` and `app_api::launch`, exactly as the Career page's Play does. A test-only launcher (steam.rs `TEST_LAUNCH`) starts a server copy (`LS_LOCAL_GAME`) with the game's own options instead of Steam. The stand-in person joins T early and types /ready, `bring_in` brings the result into the career, and teamcheck runs. |

## Rules for every test server

- Use `-nomaster +sv_lan 1 +ip 127.0.0.1`. Without `-nomaster`, a server gets listed on Steam under the home IP.
- Never use the user's own game folder; always run a copy. On the PC, never open a visible window: hlds started over ssh runs in session 0.

## Gate for a cut

Each night must pass teamcheck and come back complete:

```sh
# bench (Linux): scrim, match, co-op (host = the stand-in, hostlocal=1)
PLUGINS=<cut's .amxx> LANG_FILE=<loner_en.txt> BRAIN=<cs.so> PERSON=Tester \
  LEFTOVER='bot_quota "15"|gm_botstyle "9"' python3 bench_night.py <night dir> <label>

# PC / any OS: the real app path (in a build slot)
LS_LOCAL_GAME=<server copy> LS_STANDIN=<this folder> LS_LOCAL_OUT=<out> \
  cargo test local_nights_real -- --ignored --nocapture
```

The three ways to play a night (role.rs), each a whole real night with the stand-in taking part in the calls the way a person does: typed in chat, spoken (the voice helper's speech-to-text result into the game: "heard"/"ask" requests in data/gamemodes/lsvoice), and from the overlay's call box (POST /api/career/:id/call); once with "Bots answer your chat" Off. `standin.py --hear` logs what the game shows the person ("Running <plan>.", `Heard: "..."`, the caller's answers in a Coach's chat).

```sh
# (c) you play and call: local_nights_real ("lets do <plan>" answered and run: picked as called, on your trail)
# (b) you play anchor, the best of your four calls (New career's and Quick start's default): his spot calls and
#     plans, your suggestions answered and counted, one overrule ("fine. your call", its plan run)
cargo test local_botcaller_real -- --ignored --nocapture
# (a) the Coach on Spectator with a bot caller, a whole scrim: half-time notes, suggestions and overrules counted,
#     answered (team chat and the Coach's own chat), the overrules run, the Coach never on a team
cargo test local_bench_night_real -- --ignored --nocapture     # or local_bench_real with LS_BENCH_FULL=1
```

Every one fails on a bot line the game never said (`[botsay] ... not said` in the AMX log, ls_botsay.inc).

For co-op with friends, start a second stand-in (it shows up as `STEAM_ID_LAN`), or list it with `debugpeople=`. A friend listed in `humans=` is matched by SteamID; a stand-in has none, so on a LAN server it's matched by the friend's game name instead. It has to join from another address than the host: gm_scrim takes only 127.0.0.1 as the host's own computer, so start the friend with `--bind 127.0.0.2` (Windows and Linux route all of 127/8 to the loopback; a LAN address can't reach a server bound to 127.0.0.1). A co-op night's server has a join password: `--password`.

```sh
# the app's co-op path (in a build slot): coop::nights::start makes the hidden server from
# LS_COOP_SERVER (a server copy, registered in the test's own app folder) under LS_SERVERS_DIR,
# and the host's join reaches the test launcher: the host's stand-in from 127.0.0.1, Kev's from 127.0.0.2
LS_LOCAL_GAME=<game copy> LS_COOP_SERVER=<server copy> LS_SERVERS_DIR=<empty folder> LS_APP_DIR=<empty folder> \
  LS_STANDIN=<this folder> LS_LOCAL_OUT=<out> cargo test local_coop_real -- --ignored --nocapture
```

Each night's AMX log is also read (`night_lines`): with the game feel on, LIVE ON 3's three restarts must be logged (`+localinfo ls_feel_log 1`), no run time errors; bot voice lines (`gm_botvoice_log 1`) and `[trail]` lines are counted and printed.
