# Co-op Career (2.0, approved 2026-12-10)

Friends play on the host's clan. Plan: `season-mockup/CAREER-PLAN.md` "Co-op Career"; mockups `season-mockup/v8`.
The host's app owns the save and manages; friends' apps talk straight to it. Nothing goes through our servers.

## Code
- `career/coop/link.rs`: `LSC1.` invites (addresses, port, certificate fingerprint, 16-byte secret, clan, game, host
  name; one person, one day, works once, hash kept), redeeming gives a 32-byte key (hash kept in `coop.json`, a private
  file, never in the career's save or exports), and `guard` for every `/api/coop/` path on shared control's TLS
  listener (control/mod.rs diverts them first). Deny by default (`FRIEND_PATHS`), no query strings, same major.minor
  version, 64 KB bodies, 20 changes a minute per friend, removal ends the key at once.
- `career/coop/mod.rs`: state in `career.extra["coop"]` (settings, ready check, availability, measured levels,
  attendance, the balance shift, votes, suggestions, off-nights, former friends). A friend's player is a normal
  `Player` with `extra.coop = <mate id>`: benched and swapped like anyone. `friend_view` is the only thing a friend
  reads (never the raw save). Host routes: `GET/POST /api/career/:id/coop`.
- `career/coop/friend.rs`: the friend's own app: `coop-joined.json` (private), pinned TLS calls
  (`control::client::endpoint`), the "host offline" cache (next night + own card), ready-check notifications and
  reminders (a 20 s poller from career's ticker), the Hall of Fame copies (`coop-hall.json`). Routes `/api/coop/joined*`.
- `career/coop/nights.rs` + `tools/health.rs` (`start_coop`, `coop_args`): a co-op night runs on the hidden server
  bound to every address, `sv_lan 0`, a random join password (only friends in tonight's five get it over the link,
  only while it runs), real time; the host's game joins at 127.0.0.1. The night is "simulating" with how = "coop".
  Removing someone mid-night bans their SteamID on that server and changes the password.

## career_match.ini (co-op nights only)
`host=<STEAMID>`, `hostlocal=0|1` (1: whoever joins from this computer is the host; 0 when a tunnel agent on the host
would make every friend look local), `humans=<STEAMID>|<game name>|<pos>;...` (up to 4, not in bots0, in the profile
db), `spectators=0|1`, `botping=0|1`. gm_scrim also takes `peoplewait=<secs>` (default 300) and, on a bench only,
`debugpeople=`. Brain: `bot_ls_people` "<name>/<kind>,..." -> `ls_you_t_<i>` / `ls_you_ct_<i>`.

## Result additions (co-op nights only)
`people` (host first, by in-game name), per round `yous` ([w, place] per person), `dropped` ([name, round, left|timeout],
rounds 0-based). `coop::from_result` keeps them on the night; `after_night` drifts each person's stat points toward
their play (one point per skill a night, never past the cap), measures their level, and the Locker room reacts.

## Balance
Between seasons only (`ladder::next_season` -> `coop::season_shift`): new clans come in stronger by the people on the
roster and how they measured; the other clans' in-season growth chance rises a little (`curve.rs`). "Start one division
up" for 3+ people before the first league match. Turning balance off doesn't mark the career (co-op is its own Hall of
Fame tab).

## Living world
Real life, broken PCs, burnout, poaching and benchwarmer morale never target a person's player.
