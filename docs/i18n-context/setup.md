# setup

The first-run installer wizard: welcome screen, pick the game (and Steam install), pick what
to install, review, progress, done. New users read it, often their first contact with the
app; the language picker is on the first screen.

## Terms

- **Set it up / setup**: install Loner-Strike's mods into the game.
- **mode / game mode**: a way to play (Deathmatch, Surf, Jailbreak…). **add-on**: an extra that works on top of any mode.
- **the basics**: the minimum set always installed.
- **bots**: computer players. **Game Mode Menu**: the in-game menu opened with F3; F4 is the quick menu. Keep the keys.
- **CrossOver bottle**, **Parallels**: Mac tools to run Windows programs; keep names.
- **server code / ReGameDLL**: the game's server library that holds the bot "brain".
- Keep: Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, GameBanana, Metamod-P, AMX Mod X, ReGameDLL, cstrike, czero, Half-Life, Mods/Settings/Tools/Servers (page names).
- Mode names in `basics` (Classic, Deathmatch, Free for all, Jailbreak, Surf, Last Stand, Battle Royale…): use the same names as the mode list (`mods`). Many communities keep them in English.

## Keys

- `steps.*`: narrow step labels in the wizard header.
- `welcome.tagline`: the app's slogan (a joke about playing alone); keep `<br/>`.
- `welcome.start`: main button. `welcome.later`: button to skip setup.
- `radioTip`: offer to play internet radio during install; `listen` / `noThanks` are its buttons.
- `games.bottle`: `{{bottle}}` is a bottle name, `{{path}}` a folder path.
- `games.alreadySetUp`/`foreign`/`ready`/`notInstalled`: small status lines under each game choice.
- `content.everything`: "Everything (24)". `content.selected`: keep `<b>`.
- `review.game_one`/`_other`, `mods`, `ls`, `modes`: labels ending in a colon, followed by the matching `*Text`.
- `review.gamesJoin`: joins two game names.
- `review.modesPlus`: `{{list}}` is a comma list of mode names.
- `install.foot`: "Just like it used to." is a nostalgic joke about slow 2000s installs.
- `done.*Key`: short bold labels (Maps, Make, Phone, Games) before each tip.
- `done.failedCompiles`: `{{list}}` = plugin names.
- `brain.title`: "Loner-Strike's brain" = its bot AI.
- `noGame.nativeMac`, `noGame.needsMac`: keep `<how>` (a link).
