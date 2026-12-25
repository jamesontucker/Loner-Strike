# Base Builder bot bench: zombie crawl into people's bases, and balance gates

How the 2.0.1 Base Builder bot work was measured: whether zombie bots get into bases people build (sills, crouch
tunnels, steps, towers), and how often the builders win with the bots' new door kinds. Bench only, nothing here ships.

## The server copies (Windows PC, run from a Mac or Linux shell over ssh)
- A dedicated server folder per instance under `BENCH` (`srv`, `srv2`, ... `srv4`): the hlds engine plus a copy of the
  game's `cstrike` from an installed Loner-Strike, in Base Builder mode. In each copy put the rcon password you use in
  `addons/amxmodx/data/gamemodes/panel_rcon.ini` (`RCON`). Never the game folder you play in.
- `startn.ps1 -n N -map M` / `stopn.ps1 -n N` (port 27490+N); `start.ps1` / `stop.ps1` are instance 1 with the stand-in.
  Servers start through Win32_Process Create (a process started from an ssh session dies with it), `-nomaster +sv_lan 1`,
  127.0.0.1, below normal priority.
- `compbb.ps1 -tag T`: compiles `src.tgz` (gm_botbuild.sma and the include folder, tarred) into `builds\gm_botbuild-T.amxx`;
  `usebb.ps1 -tag T` puts a build in instance 1. Keep the shipped build as `builds\gm_botbuild-orig.amxx` for the old arm.
- Settings for the shell scripts: `PC` (ssh name), `BENCH` (`C:\bb-bench`), `BENCH_SCP` (`C:/bb-bench`), `RCON`.

## Crawl runs (`run.sh <shape> <label> 1`)
- `bbt.sma` (compile, add `bbt.amxx` to instance 1's plugins.ini): `bbt_bunker <shape> x y z` builds a person's bunker
  of cloned map blocks (bb_aztec's `*89` 64 crate, `*1` 32 crate, `*125` slab - another map needs its own models) and
  keeps it in place (Base Builder moves every func_wall home at a round's start). Shapes: door, tunnel, turn, sill,
  sillc (sill + crouch gap), stair2 (two 32 steps to a 64 sill), tower (a platform up block stairs).
  `bbt_allz 1` makes every bot a zombie; `bbt_next <shape> x y z` builds it at the next round's start.
- The person is scripts/career-night-tests/standin.py, started by `standin.ps1`. It can't pick a team in Base Builder
  and sends no moves: bbt puts it in, on the CT side, with god mode, and sets it on the ground every half second
  (gm_botbuild's crawl only feels out ground round a person standing on something).
- Measure only the first round of a fresh server: Base Builder's team swap at a round's end breaks the next one.
- `ana.py bbt.log`: zombies near the bunker, who got in and when (seconds after the bunker; release is 60 s in with
  build 40 / prep 20), and for each one that didn't, where it stood most (`NOTIN`).

## Balance gates (`gate.sh N <map> <label> 30`, then `gatesum.sh srvN <label> 6`)
16 bots, `sys_timescale 2`, map locked (`mp_timelimit 0`, no mode vote), 6 warm-up rounds then 24 counted. The summary:
builders' wins, the bases taken, door kinds drawn and built, layered rounds, and per door kind the builders' wins and
how many builders and zombies got in by the base's way in.
