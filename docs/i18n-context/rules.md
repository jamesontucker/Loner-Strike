# rules

The Rules and Fun & effects pages: every match setting (round time, teams, money, voting,
respawn) and fun/bot behavior setting, per game mode. Hosts and solo players read the short
notes under each setting to decide what to change.

## Terms

- **Rules**: match settings, not legal rules. **Fun & effects**: fun game modifiers.
- **mode**: a game mode; settings can be saved for one mode or for "Every mode".
- **round**, **freeze time** (seconds at round start for buying), **spawn / respawn**, **friendly fire**, **deathmatch**, **bunnyhop / bhop**, **spray** (graffiti logo; also spraying bullets), **teabagging** (crouch spam over a body), **tilt** (playing worse when frustrated), **lurker**, **AFK**, **ping**, **scoreboard**, **clan tag**, **pub server**: use the gaming words players use.
- **rock the vote / rtv / rtm / nominate**: classic chat map/mode vote. Keep `rtv`, `rtm`, `/welcome`, `nominate <map>`, `drop pls`, `rush b` as typed.
- **hackers**: cheating bots (a bot style); **closet hacker** hides it, **rage** is blatant.
- Mode and race names: Zombie Plague, Nemesis, Survivor, Warcraft 3 (wc3), Chameleon, Base Builder, Superhero. Keep or use the community's names.
- Keys under `notes` and `info` are cvar names (`bot_quota_mode`, `gm_hb_aim`): never translate keys; cvar names in text stay as-is.

## Keys

- `notes.<cvar>`: one-line description under a setting. `info.<cvar>`: tooltip with more detail.
- Option names quoted inside notes must match the option labels shown in the app: Fixed, Fill server, Per human (bot_quota_mode); Minimal, Radio; None; Remove; Players vote, Next on the list, Random from the list; Toxic, Friendly (lobby mood); Plain (personality); "Bots can be rude"; "Spawn protection"; Mostly, Always, "Their own way". Translate them the same way as the options.
- `notes.gm_hack_level`: Closet, Mixed, Rage are option names.
- `tabs.*`: narrow tabs.
- `savedFor` / `savedForOnly` / `playingNow` / `changingFor` / `resetAsk`: `{{mode}}` is a mode name.
- `thisMode`: fallback used in place of `{{mode}}` ("this mode").
- `everyMode`: small tag on a setting shared by all modes; `everyModeInfo` its tooltip.
- `settingsFor`: label before a mode dropdown ("Settings for [mode]").
- `filter`: search box placeholder; `{{count}}` = number of settings, `{{example}}` = one of `filterExamples.*` (quoted search words; translate them to words a user would search in your language).
- `sections`: accessible label, `{{title}}` = page title.
- `restartRound`, `endRound`, `addTime`, `modeVote`, `reset`: buttons; `*ing` keys: their busy labels.
- `moodOff`: tooltip on the lobby mood setting.
