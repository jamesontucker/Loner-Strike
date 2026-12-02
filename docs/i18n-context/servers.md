# servers

The Servers page and each server's own page (tabs Overview, Who can join, Health and more).
The reader is a host: a player who runs a dedicated Counter-Strike 1.6 / Condition Zero
server, either on this computer or on a rented Linux machine (VPS) the app manages over SSH.
They make servers, start/stop/restart them, join them, update them, read the console, and
let friends help run them. Shared servers ("Shared with you") belong to someone else; the
reader is an Admin or Moderator there.

## Terms

- **server**: a dedicated game server (HLDS), not a computer. **machine** = the computer or
  VPS it runs on. "Linux server" = a server on a rented Linux machine. Keep the two apart.
- **host** (`{{host}}`, `{{serverHost}}`): the machine's address or name, e.g. `146.235.20.10`.
  "Hosting" = running a server.
- **this computer / the computer running Loner-Strike**: the owner's desktop with the app.
  Helpers on the phone panel or another app see "the computer running Loner-Strike".
- **join**: connect the game to the server and play. **Join password** = what players type to get
  in (cvar `sv_password`); **console password / RCON** = admin remote-console password. Different things.
- **port**: UDP network port (27015-27020); numbers stay as they are. 27020 is HLTV's.
- **player slots**: how many players fit at once (bots take slots too).
- **listed / unlisted**: shown or not in Steam's in-game server browser.
- **Loner-Strike updates** = the app's plugins and bot brain on the server; **Valve's server
  files** = the game server itself, from Valve (SteamCMD). **bot brain** = Loner-Strike's
  modified game DLL (ReGameDLL fork) that runs the bots.
- **mods / add-ons / modes**: game modes (Classic, Zombie, Surf...) and extras installed on
  the server. "Mode" = the game mode being played.
- **Wipe and rebuild / Reinstall / Repair**: rebuild = delete the server folder on the machine and
  set up again; reinstall = put Loner-Strike's mods back, settings kept.
- **tick rate**: how many times per second the server simulates (sys_ticrate).
- **uptime / Crash-prone module**: Health tab crash tracking. **Ham Sandwich** = an AMX Mod X module (name).
- **mirror** (fastdlMirror): Loner-Strike's own Cloudflare copy of files for fast downloads (only for the
  project's official servers).
- Untranslated: Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, Valve, Steam, SteamCMD, HLTV, RCON,
  HLSW, Metamod-P, AMX Mod X, ReGameDLL, Game Mode Menu, CrossOver, SSH, Ubuntu, Oracle Cloud, Hetzner,
  DigitalOcean, Vultr, OVH, AWS, Discord, Cloudflare, GitHub, playit.gg, `lsctl`, `hlds.exe`,
  `server.cfg`, `users.ini`, `.pub`, `.ssh`, `known_hosts`, command lines (`-pingboost 2`,
  `+sys_ticrate 1000`, `for f in /etc/ssh/...`), map names.

## Keys

- `tabs.*`: tab labels on a server page, many tabs in one row: keep short (1-3 words).
- `actionLabel.*`: a verb shown before the server name in a busy toast: "Starting" + " Friday night frags…".
  The app adds the name and "…", so translate as a progress word that works before a name.
  `servers.workingOn`, `sharedCard.workingOn`, `serverPage.workingOn` are the fallback for the same slot.
- `state.*`, `stateTag.cantReach`: status badge on a server card (short).
- `visibility.thisNetwork / anyoneWithTheAddress / listedOnSteam`: the three "Who finds it" choices
  (labels); `visibility.onlyPeopleOn...` etc. are their one-line explanations.
- `servers.on` / `servers.at` / `servers.port`: pieces on the card's info line after the game name,
  separated by " · ": "on {{serverHost}}" (machine), "at {{serverAddress}}" (public address), "port 27016".
- `useApplyUpdates.playingOnUpdateItNow`: `{{who}}` is one of `onePerson` ("1 person is"),
  `people` ("{{count}} people are") or `lonerStrikeCantTellWhos` ("Loner-Strike can't tell who's").
  The verb sits inside `{{who}}`; translate the three so they complete "{{who}} playing on {{name}}".
- `updateNote.updatesWaiting`: `{{what}}` is a list such as "plugins and bot brain" (`updateNote.botBrain`
  is that list item; "plugins"/"mods" are still English there).
- `serverPage.youre` + `anAdmin`/`aModerator` + `onThisSharedServerWhat`: one sentence built from
  three keys ("You're" "an Admin" "on this shared server..."). Keep the order workable or keep each
  part a complete phrase.
- `maintenance.stopTheServerFirstTo` + "rebuild"/"reinstall" (still English in code) + `maintenance.it`:
  one sentence "Stop the server first to rebuild it." Known limitation.
- `maintenance.reinstallsMetamodPAmxMod` + optional `andTheBuiltInModes` / `extraModes_*` +
  `fixesAServerThatWont`: one sentence assembled in order; each piece starts with a space or ".".
- `serverDetails.withAJoinPassword` (", with a join password") follows a visibility name;
  `changeItThePasswordAnd` starts with ". " and continues that sentence.
- Labels with `<span>…</span>` (e.g. `serverDetails.keepRunningAfterIClose`, `updates.updateByItselfWhenNobodys`):
  text before the span is the switch's label, the span is the small hint under it. Plain versions
  of the same label (`...2`) are the accessible name.
- `newServer.myGame` / `startFresh`: options for "Set it up like" (copy your own game's setup vs the basics).
- `newServer.portUsedBy`: "{{port}} by {{program}}" in a list of used ports; `{{program}}` is a process name (stays).
- `newServer.dontHaveAMachineOr`: `<button>` is a link-style button that opens the hosting guide.
- `wholeNumber`: form validation; `{{what}}` is the field's label (already translated).
- `crashBadge.crashes_*`: small badge, "24 h" = last 24 hours; keep short.
- `crashText.*`: headings inside copied crash text, lowercase, followed by English log lines.
- `consoleLine.*`: scoreboard markers in the live console (team CT/T stay as is; `dead`, `killed` short).
- `consoleLine.gt`: the `&gt;` prompt character, do not translate.
- `uptime.justStarted`: replaces an uptime value ("Up: just started").
- `fastdlMirror.*`: only the project's own servers see it (developer-facing); `and` + number + `more` is one phrase.
- `goodPractice.*`, `whereToHost.*`, `hosts.*`: help cards; normal sentences, no length limit.
- `hookHowto.*`: steps in Discord's own UI; use the names Discord shows in your language
  (Edit Channel, Integrations, Webhooks) if Discord is translated there.
- `here.thisComputer` / `here.theComputerRunningLonerStrike`: fills `{{thisComputer}}`.
- `busy.wrongArch`: `{{arch}}` is a CPU name like aarch64 (stays).
