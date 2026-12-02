# serverExtras

The "Rotation & extras" tab of a server (and the daily restart on Health): map rotation, timed
chat messages, away/high-ping kicks, join messages and player votes, what happens when the server
empties, and fast downloads. Read by a host setting up how their server behaves for players.

## Terms

- **rotation / map cycle**: the list of maps played one after another (`mapcycle.txt`). "Main rotation"
  is for everyday maps; a mode can have its "own list".
- **mode**: game mode (Classic, Deathrun, Surf, Zombie...). Mode names stay as the app shows them.
- **map vote / rtv** ("rock the vote"): players say `rtv` to vote for the next map. `nextmap`,
  `rtv`, `/votekick`, `/voteban`, `/donate` are chat commands: never translate.
- **away (AFK) players**: idle players. **ping**: network delay in ms. **kick** = remove from the server
  (can rejoin); **ban** = kept out. **spectator** = watching, not on a team.
- **fast downloads** (FastDL): players download missing maps/sounds/models from a web address
  (`sv_downloadurl`) instead of slowly from the game server.
- **dedicated server**: a server that runs without the game open.
- Untranslated: AMX Mod X, Loner-Strike, playit.gg, Discord, map names, `{nextmap}` and other
  single-brace fill-ins, `http://`, `https://`.

## Keys

- `extrasTabs.*`: sub-tab labels, short.
- `rotation.ownList` / `rotation.playingNow`: appended after a mode name in a picker, start with a space,
  in parentheses.
- `rotation.mainRotationEveryMode`: `{{file}}` is the cycle file name (mapcycle.txt).
- `rotation.removeSOwnListIt`: `{{fallback}}` is `rotation.theMapsMadeForIt` or `rotation.theMainRotation`.
- `rotation.refreshThePageToTry`: `{{error}}` is a translated error sentence.
- `rotation.mapCount_*`: count, then a note: the list saves with the button, the switches save at once.
- `messages.*`: timed chat messages. `messages.server` "[Server]" is the default prefix the players see
  in game chat (an example value, can be translated). `messages.fillIns` = insertable tokens like
  `{hostname}`; `messages.fillsIn` tooltip: `{{field}}` is one of `placeholders.*`.
  `messages.click`/`messages.tap` + `messages.oneToAddItTo`: one sentence ("Click one to add it...");
  click on desktop, tap on the phone panel.
- `examples.*` and `sample.fridayNightFrags`: example chat lines / server name a host can start from.
  Translate them as natural server messages; keep `{nextmap}`, `rtv`, `/donate`, `discord.gg/yourserver`.
- `colors.*`: chat message colors (Red/Blue are the team colors in game).
- `kickers.*`: "Move to spectator after" / "Then kick after" / "Kick after" are field labels followed by a
  time or count picker. `kickers.never` is a picker option. `kickers.youTheHostNeverAre` starts with a space.
- `joinsVotes.*`: "Yes votes needed" is a percentage; "Players needed" is a minimum count.
- `schedule.modeKeepTheModeOr`: label "Mode" + `<span>` hint.
- `dailyRestartSection.atThisComputersTimePick`: "At" is the label before a time field; the span is the hint.
- `fastDownloads.thisAddressWasSetBy` + tab name + `fastDownloads.tabWhichServesTheFiles`: one sentence
  around a tab name ("...set by Fast downloads under the server's [Website, downloads & Discord] tab, which...").
- `fastDownloads.copiedFilesMbUploadThat`: `{{files}}` count, `{{mb}}` size number.
- `labels.*`: screen-reader names for icon buttons (move/remove a map or message).
- `restartNote.*`: shown near the daily restart switch.
