# coop: Career co-op

Career > a clan > Co-op. Friends join the player's Career clan as real people from their own
Loner-Strike: the host's app keeps the career and makes the decisions, friends' apps connect
straight to it (no central server). The host invites each friend with a one-time code,
chooses how friends reach this computer, runs a ready check before a match night and starts
the night server; friends see their own view (team, league, locker room, their player) and
can vote, suggest, and log off-nights. Tone: a clan's group chat and a sports-game career
mode, warm and short; networking bits plain and exact.

## Terms

- **Career**: the 2.0 career mode (match `career`). **clan**: the player's team. **night /
  match night**: one league match evening. **season**, **week**, **league**, **division**
  (Open, Main: division names, match `career`), **cup**.
- **the five**: the five players who play tonight; **bench**: the rest. **roster**: everyone
  in the clan. **lineup**: the five picked for a night. **captain**: the host. **officer**: a
  friend who may run the ready check while the host is away.
- **ready check**: asking everyone "Ready / Can't tonight" before a night.
- **off-night**: practice that counts for the clan (aim practice, a pickup game).
- **pickup game**: a casual match with strangers; `#pickup`, `#clan` are chat channels in
  Career: keep the `#` names.
- **ringer**, **tryouts**, **rival curve** (how strong the league's other clans are): career terms.
- Positions (`pos.*`): Entry, AWPer, Support, Lurker, Anchor: CS roles, as in `tactics`.
- **Locker room**: the clan's chat page (tab). **Hall of Fame**.
- **host** = the player whose app runs the career. **invite / code**: a one-time text the
  host sends. **reach**: how a friend's app gets to the host's computer: Direct (router opens
  ports), a playit.gg tunnel, a virtual LAN (Tailscale, ZeroTier, Radmin, Hamachi): keep those
  names. "Play with friends" is a page name (match `friends`).
- **BOT** on the scoreboard: the literal tag the game shows; keep "BOT".
- Keep untranslated: SteamID, TCP, UDP, IP examples, playit.

## Keys

- `tabs.*` (Team, League, Locker room, My player, Scoreboards): tight tabs.
- `league.played` / `won` / `lost` / `diff` (P, W, L, +/-): one- or two-letter column heads
  of the league table; use your language's sports-table abbreviations.
- `th.*`: table heads. `bench`, `online`, `seen {{when}}`, `app {{version}}`: tiny status text.
- `inviteMessage`: a message the host pastes into a chat app; keep the line break before
  `{{code}}`, and "Career, Clans you play in, Join a friend's clan" must match the real page
  and button names (`joined.title`, `join.paste`).
- `invite.sub`: "certificate's fingerprint" and "one-time secret" are security terms: plain.
- `reach.*`: networking help; `reach.notReachable` is a lowercase note after an address.
- `set.*` / `setWhy.*`: co-op settings and why. `set.gameAddressHint`, `s2.aboutHint`,
  `s2.optionsHint`, `s2f.suggestHint`: example placeholders: write examples your players
  would type (keep de_dust2, AWPer).
- `s2.*` (host) and `s2f.*` (friend): votes, suggestions, off-nights. `s2.kind.*` are
  lowercase suggestion kinds.
- `bal.*`: why the league got tougher with more people; `{{shift}}` is a number of points.
- `tonight.*`, `ready.*`, `avail.*`: the night's flow; `avail.ask` "vs {{vs}}, {{when}}: can
  you make it?" (casual).
- `make.*`: making the friend's player (name, country, age, position, gun, bio, points).
- `me.drift`: the ▲ sign stays.
- `scrap.mine`, `league.mine`: "you {{k}}-{{d}}" = kills-deaths; `{{adr}}` damage a round,
  `{{rating}}` a rating number.
- `offAsk_*`, `remove.*`, `leave.*`: confirmations; say clearly what's kept and what goes.
- `back` "‹ Careers": keep the ‹ arrow.
