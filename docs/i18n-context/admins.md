# admins

The Admins tab of a server: who has admin powers or VIP perks (by SteamID), what each role gets in
game (abilities like double jump, noclip, grappling hook), VIP spawn gear and the donate link, plus
the ban list and player history. Read by a host giving friends and supporters roles on their server.

## Terms

- **admin powers**: AMX Mod X admin rights in game (kick, ban, slay, change map), opened with
  `amxmodmenu` in the console.
- **Roles** (capitalized names in the UI): **Owner** (everything), **Admin**, **Moderator**, **VIP**
  (perks only, no powers). Keep one consistent word for each across admins, sharing and moderation.
- **VIP perks**: cosmetic/gameplay extras for VIPs (spawn gear, chat tag, reserved slot).
- **spawn gear**: armor, defuse kit, grenades given at each spawn (respawn point at round start).
- **reserved slot**: a player slot kept free for VIPs.
- **abilities**: noclip (fly through walls), god mode (can't be hurt), double jump, respawn,
  grappling hook, save and teleport. Use the names CS players use (noclip and god mode are often kept).
- **CT side**: Counter-Terrorists team; CT/T stay as is.
- **mode** names (Zombie, Hide and Seek, Deathrun, Kreedz, Knife arena, Base Builder): game modes;
  follow the glossary.
- **SteamID**: permanent Steam account ID like `STEAM_0:1:12345`; `STEAM_ID_LAN` for LAN players.
- Untranslated: `amxmodmenu`, `status`, `+hook`, `/vip`, `/donate`, `/respawn`, `/noclip`, `/god`,
  `/save`, `/tp`, `[VIP]`, `[MOD]`, `[ADMIN]`, `[OWNER]` (tags shown in game chat), steamid.io,
  Ko-fi, PayPal, Patreon, AMX Mod X, Game Mode Menu, F3/F4 keys.

## Keys

- `tabs.*`: sub-tab labels, short.
- `roles.*`: one-line description under each role name.
- `abilities.*`: pairs: a name (`doubleJump`), a description, and how players use it
  (`pressJumpAgainInThe`, `sayRespawnWhileDead`): the "how" lines go in a narrow table column.
- `powers.*`: short values in the "Admin powers" row of the role table.
- `give.*`: menu options to give someone a role (`VIP for 30 days`).
- `admins.n30Days` "+30 days": a small button that extends a VIP by 30 days.
- `admins.vip` "/vip", `admins.donate` "/donate", `admins.amxmodmenu`, `editor.status`: literal commands, keep.
- Labels with `<span>` (`admins.donateLinkShownWhenSomeone`, `admins.extraMoneyAddedAtThe`): label + hint.
- `admins.someModes`: badge on an ability that's off in some modes.
- `editor.*`: the add/edit person dialog. `editor.forGood` = no end date (permanent). `editor.lastDay`
  label for a date; `editor.untilTheEndOf`: `{{date}}` is a formatted date.
- `editor.likeDonated5OnKo`, `editor.steam0112345`: input placeholders (examples).
- `useBanAsk.banForMinutes/Hours/Days/Weeks_*`: the ban question in the biggest whole unit; `banTimes.*`: the
  choices in the ban list ("30 minutes", "1 week"). `expired`: after a role's badge when its time ran out.
  `useBanAsk.aTimedBanAlsoEnds` starts with a space and follows the question.
- `banList.forGood` "· for good": tag after a ban entry. `banList.unban2` is the confirm question.
  `banList.moderatorsBanForUpTo` starts with a space, appended to `bansForASetTime`.
- `playerHistory.also`: " · also {{names}}" other names the same SteamID used.
- `playerHistory.joined_*` / `lastSeen_*`: info line pieces starting with " · "; `{{ago}}` is a relative time.
- `vip.nowOwner` / `nowModerator` / `nowAdmin` / `now`: toasts after giving a role.
- `busy.*`: progress toasts with a player name.
