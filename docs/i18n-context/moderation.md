# moderation

The Moderation and Stats tabs of a server: player reports, chat log, mutes and the swear filter,
bans, player history, stats and ranks, and "Loner-Strike roles" (claiming a server in the
Loner-Strike Discord so players can apply to moderate it). Read by the host and by helpers
(Admins/Moderators) keeping a server friendly.

## Terms

- **ban**: keep someone out (by SteamID), for a time or "for good" (permanently). **kick**: remove
  now, they can rejoin. **slay**: kill the player in game. **mute / gag**: stop chat, voice or both.
  Use the words your CS community uses (many keep "ban", "kick").
- **report**: a player's complaint made in game with `/report <name> <what happened>`. In
  `reportsTab.playersReportSomeoneWithReport` and `supporterVip.joinMessageExample`, `<name>` and
  `<what happened>` are words of an example (no closing tag, so not markup): translate them.
- **swear filter / starred out**: bad words replaced with `*` ("Star it out") or the message dropped.
- **stats / rank**: per-player kills, deaths etc. as shown by `/rank` and `/top15` in game.
  **K/D** = kills per death, **HS** = headshot share, **Acc.** = accuracy: keep abbreviations short.
- **claim (a server)**: register it with the Loner-Strike Discord bot so it can take applications.
  **official server**: one run by the Loner-Strike project. **supporter**: someone who supports the
  project; "supporter VIP" is a cosmetic perk. **link (Steam to Discord)**: `/link` command.
- **Admin / Moderator / owner**: same roles as in sharing/admins.
- **LAN player**: someone on a local game without a SteamID (`STEAM_ID_LAN`).
- Untranslated: SteamID values, `/rank`, `/top15`, `/report`, `/link`, `/link code:ABCD-EFGH`,
  `amx_gag`, `amx_ban` and other commands, AMX Mod X, Discord, Loner-Strike, `[VIP]` tag text.

## Keys

- `modTabs.*`, `head.*`: tab labels and page subtitles; tabs short.
- `useBan.banWeek` / `useBan.banGood`: `{{note}}` is `useBan.aTimedBanAlsoEnds` or `useBan.youCanLiftItUnder`
  or `useBan.anAdminOrTheOwner` (a full sentence).
- `statsTab.kD/hs/acc/kills/deaths/played`: table column headers, very short.
- `statsTab.showMoreLeft_*`: a button "Show more (37 left)".
- `statsTab.updated`: `{{time}}` is a clock time; trailing space, followed by `ranksGoByPlayerName`.
- `statsTab.botsLeftOut_*`: appended after a player count, starts with ", ".
- `statsTab.startOverClearsEveryPlayers`: label + `<span>` hint.
- `statDetail.plantedWentOffDefused`: bomb plants / explosions / defuses counts.
- `statDetail.head/chest/...`: body parts where shots hit.
- `chatTab.team` "(team)": marks a team-only chat line. `chatTab.muted`: ` · muted, {{left}}` where
  `{{left}}` is from `timeLeft.*` or `left.untilRemoved`.
- `modTab.clickAWordToRemove` / `tapAWordToRemove`: the same note on the computer (click) and the phone (tap).
- `modTab.isTooShortOrToo`: `{{word}}` is the word the host typed.
- `modTab.adminsAndModeratorsInThe`: `<span>` wraps a command syntax (`amx_gag <name> <minutes> [chat|voice|both]`):
  keep the command text; `&lt;name&gt;` placeholders may be translated, the brackets stay.
- `modTab.swearFilter` "fuck" example inside `wordsThatGetStarredOut`: use a mild local swear word.
- `reportsTab.reported`: "{{from}} reported {{about}}", both player names.
- `status.*`: small tags on chat log lines (lowercase).
- `stateWord.*`: status of a moderator application.
- `rolesCard.oneMoreStep`, `linkHelp.inTheDiscord`: `<link>` is the link to the Loner-Strike Discord; keep `<code>` content.
- `applications.*`: `{{discord_name}}` is a Discord user name, `{{linked_on}}` a server name,
  `{{when}}` a relative time from `time.*`, `{{decided_by}}` a name.
- `supporterVip.reservedSlotsKeptFreeFor`: label + `<span>` hint.
- `timeLeft.*`: "min"/"h" abbreviations; keep short.
- `describeRoles.*`: activity log lines (past tense), same style as sharing:describe.
- `labels.*`: screen-reader names for icon buttons.
