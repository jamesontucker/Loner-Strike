# sharing

"Shared control": the owner of a server lets friends who also have Loner-Strike help run it from
their own app, as an Admin or a Moderator. Covers the Shared control tab (people, invites, the port
friends connect on, activity log with Undo), joining a shared server with an invite, and sharing
lists (admins, bans...) across several of your own servers. Read by hosts and by their helpers.

## Terms

- **Shared control**: product feature name; translate as a clear name and use it consistently.
- **helper**: a friend with access. **owner**: the person whose server it is.
- **Admin / Moderator**: Loner-Strike roles (capitalized). Admin changes settings, maps, restarts;
  Moderator kicks, bans up to 7 days, mutes. Use the same words as in admins/moderation.
- **invite**: a one-time code (starts with `LS1`) the owner sends; it works once, for 24 hours.
- **access**: permission to run the server from their app. "Take away access" = revoke.
- **port (TCP)**: the port friends' apps connect to on the owner's computer (27030 by default).
  Game ports 27015-27020 are UDP. **router / forward a port / UPnP**: home networking.
- **virtual LAN address**: an address from a tool like ZeroTier/Tailscale.
- **Cloudflare route / tunnel / published application / hostname / path**: Cloudflare dashboard terms;
  use the names Cloudflare uses in your language, or keep English.
- **SteamID**: `STEAM_0:1:12345`, stays.
- **mute / gag**: stop someone talking (chat and/or voice).
- Untranslated: Loner-Strike, Cloudflare, GameBanana, Discord, SteamID values, `LS1`, cvars and commands.

## Keys

- `describe.*`: lines in the activity log "What people changed", past tense, one per action
  ("Started the server"). `{{settings}}` = list of setting names, `{{command}}` = console text, `{{who}}`
  = player name or `describe.aPlayer`, `{{cvar}}`/`{{value}}` stay, `{{mode}}` = mode name or `describe.aMode`.
- `cmdWords.*`: start of a log line, followed by the command's arguments (map name, mode, text):
  "Changed the map to de_dust2". Keep the argument at the end or make it read as a label ("Map changed: ").
- `cmdWords.set` / `cmdWords.did`: generic "Set <cvar value>" / "Did <action>".
- `roleNote.*`, `roleCan.*`: what each role may do; `roleCan.*` are bullet items (start with a verb).
- `ownerOnly.passwordsAndWebhooksTheMachine`: list of what only the owner can do; fills `{{ownerOnlyNote}}`.
- `inviteModerator.asAnAdminYouCan`: repeats what a Moderator can do (`roleNote.kickBanUpTo7`) inside the sentence; keep the two consistent.
- `addShared.youllJoin` + server name + `addShared.as` + `anAdmin`/`aModerator` + `youllBeAbleTo`: one sentence
  "You'll join <server> as an Admin. You'll be able to:" built from pieces.
- `serverReach.helpersConnectToTheServer2` + address + `soThisComputerCanBe`; `serverReach.helpersAppsCantReachIt`
  + `checkTheWebsiteDownloadsDiscord`: sentences around an address or a status.
- `controlRoute.thenDragItAboveThe` + hostname + `routeWithoutAPathCloudflare`: one sentence.
- `shareControl.added` ("added {{date}} ·"), `lastHere`, `hasntConnectedYet`, `invitedByAnAdmin`,
  `connectsThroughThisComputer`: pieces of one small info line under a helper's name, joined with " · ".
- `shareControl.tcp` "(TCP)" after a port number; `shareControl.onThisComputer` is a label before an address.
- `shareControl.sharedControl2`: lowercase form used inside a sentence.
- `shareControl.undone` (toast) vs `undone2` (badge on a log line) vs `undo` (button).
- `shareListFor.*` / `shareList.*`: `{{label}}` / `{{list}}` is a list name already translated, plural
  ("admins", "bans"), `{{servers}}` a list of server names.
- `timeAgo.*`: no plural forms in the source (always several); pick wording that works for any number.
- `inviteBox.inviteHidden`: accessible name when the invite text is masked.
- `addShared.lsBusy` "LS1.…": placeholder showing how an invite starts; keep as is.
