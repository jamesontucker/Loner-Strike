# misc

Shared pieces used on several pages: the Add-ons list, Modes in the vote, Mode settings,
job progress bars, the mute dialog, "What you can tell the bots", docs links, the server
console box, the Welcome page editor, bot voice commands, the "Updates waiting" bar, the
in-game Quick bar (quick actions while playing), and the built-in Radio.

## Terms

- **mode**: a game mode. **add-on**: an extra on top of any mode. **map restart**: reloading the current map so changes apply.
- **rock the vote / rtv / rtm**: the classic CS chat vote to change map (rtv) or mode (rtm). Keep `rtv`, `rtm`, `/welcome` as typed commands; "rock the vote" can be the phrase your CS community uses.
- **nominate**: suggest a map/mode for the next vote.
- **round**: a CS round. **demo**: a recorded game replay file (.dem); `viewdemo` is a console command, keep it.
- **God mode**, **Noclip**: classic cheats (invulnerable, fly through walls); many communities keep "noclip".
- **Peaceful bots**: bots that don't move or shoot.
- **callouts**: short team calls ("two long", "rush b"). Keep quoted examples in English only if your players say them that way; they're examples of what bots understand, and bots understand English.
- **Zombie Plague, Deathrun, Base Builder**: mode names; keep.
- Keep: Loner-Strike, Discord, SomaFM, PsyMusic UK, DEF CON, HTML, GitHub Pages, Carrd, AWP, ReGameDLL, status / changelevel de_inferno (console commands), $16,000.

## Keys

- `addons.builtIn`: small tag; `addons.builtInTitle`: its tooltip.
- `addons.onInSounds`/`offInSounds`: status line for the round-end music add-on.
- `modeVote.asZp`: shown after a mode name that appears as Zombie Plague in the vote.
- `modeSettings.what`: lowercase noun used inside a generic message ("Couldn't save mode settings"). `modeSettings.notDefault`, `backTo`: `{{value}}` is the default value. `yes`/`no`: values of on/off settings (lowercase).
- `job.stopped`, `job.unbuiltTitle`: `{{name}}` is the job's own title as shown on the bar ("Restoring", "Copying maps"), without its "…".
- `job.*`: progress bar texts. `job.phase.*`: lowercase pieces after "Updating:"; `job.minutesLeft_*`: about how many minutes are left (a plural). `job.updates`: `{{what}}` lists parts.
- `mute.time.<minutes>`: keys are durations in minutes (0 = until removed). `mute.kind.*`: what to mute.
- `botCommands.group.*`: short group headings.
- `botCommands.note`: bots understand English chat commands only; "Bots answer you" is a Rules setting, write it as the Rules page names it.
- `botCommands.lines.*`: the example commands under each heading, comma separated: write what players of your language really type to bots in team chat (the same kinds of orders; keep callouts and slang your players use, like "rush b" or "eco"). Today gm_botchat only understands English; teaching it each language's phrases is queued (notes/I18N.md), so list every phrase in your glossary.
- `docs.referenceLabel` / `docsLabel`: tiny link buttons; `docs.reference` / `docs.docs` are their tooltips with `{{what}}` = topic name.
- `console.placeholder`: keep the commands in it. `console.setting`: tiny tag on a suggestion meaning "cvar".
- `welcome.placeholder.*`: the tooltip of each `{server}`-style chip, saying what it fills in. `welcome.pageInfo`: keep `{map}` with single braces (game-side placeholder, not i18n).
- `welcome.messagePlaceholder`: "gl hf" = good luck, have fun; use the gamer greeting of your language.
- `welcome.messageNote_*`: `{{count}}` characters left. `welcome.size`: bytes.
- `voice.note`: the quoted lines are examples of spoken commands bots understand (English speech).
- `voiceChoice.*`: the language a player talks to the bots in, and the speech model (Whisper). "Base" and "Small" are the models' names: keep them. `auto` shows the app's language name in `{{name}}`. `recommended` is the same tag as AI Conversation's Light/Full choice. `voice.outdated` / `voice.update`: a Linux server whose voice was set up with the language or model picked before, and the button that sets it up again.
- `files.and`: joins a list; `{{list}}` = comma list, `{{last}}` = last item. `files.ofN`: "(2 of 5)". `files.waiting`: `{{whose}}` = names of games/servers.
- `files.core` / `files.foundation`: names of updatable parts.
- `quick.*`: compact Quick bar buttons; keep very short. `quick.stopRec` keeps the ● dot. `quick.more2`: "More" button. `quick.you`/`round`/`map`/`bots`: tiny group labels. `quick.theDifficulty`/`theStyle` fill `{{what}}` in `quick.changing`.
- `quick.botOptions*`: accessible label; `{{note}}` is a style or difficulty name.
- `quick.money`: give the player $16,000 (the CS max money).
- `radio.desc.<n>`: one-line genre description for each station (genre names often stay English).
- `radio.state.*`: player status. `radio.chill`: label of a calm-stations filter. `radio.support`: link to donate to SomaFM. `radio.button`: the radio toggle button.
