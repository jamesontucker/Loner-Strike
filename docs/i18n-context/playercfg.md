# playercfg: Crosshair & config

Tools, Personalize, Crosshair & config: a builder for the player's own game settings: the
crosshair (drawn live as the game draws it), keys, mouse, network rates, video/HUD and sound.
It writes the lines into the game's `userconfig.cfg`. Used by players.

## Terms
- **crosshair**: the aiming mark in the middle of the screen. "Opens up" = it grows while moving
  and shooting (dynamic crosshair).
- **userconfig.cfg**: the game's config file the builder writes to; keep the name. "Lines" = config lines.
- **preset**: a ready-made set of settings (`gamesOwn`, `pro`, `classic2004`; `fastConnection`,
  `normal`, `slowFarAway` for the network).
- **rate / cl_updaterate / cl_cmdrate / ex_interp**: network cvars. Keep the cvar names as
  they are; translate the explanation after the colon.
- **sensitivity / zoomed sensitivity**: mouse speed, and while scoped (AWP/Scout zoom).
- **raw mouse input / smoothing**: mouse settings (`m_rawinput`, `m_filter`).
- **net graph**: the game's ping/fps overlay (`net_graph`); keep the term your players use.
- **bind / key**: a keyboard key, mouse button or wheel assigned to a command.
- **quick switch, AWP quick switch**: switching to the last weapon and back to skip the bolt animation.
- Weapon and item names (AK-47, M4A1, AWP, Desert Eagle, HE, flashbang, smoke, defuse kit,
  night vision): use the names the game shows in your language (CS 1.6 itself only ships
  a few languages; most communities keep the English names).
- Keep untranslated: cvars, `userconfig.cfg`, `exec userconfig.cfg`, key names (F3, F4, Esc), CS 1.6.

## Placeholders
- `{{label}}` in `theLinesLonerStrikePuts`, `takeBuildersSettingsOwn`, `putBackUserconfigCfg`:
  the game name (Counter-Strike / Condition Zero). In `pressChooseKey`, `takeKeyOff`, `number`:
  the name of an action or setting.
- `pressChooseKey`: `{{key}}` is the current key's name or `noKey`. It's a screen-reader label.
- `aLineOfYourOwn`: `{{join}}` is a list of cvar names.
- `opensPickAnotherKey`: `{{keyLabel}}` a key name; `{{reserved}}` is English for now ("the Game
  Mode Menu" / "the quick menu"; known gap).
- `replaces`: `{{commandWords}}` is the list of action words below (`walkForward`, `buyMenu2`...).
- `rateS`: `{{rate}}` a number, `{{cl_updaterate}}` a number per second.

## Keys
- Lowercase action names (`walkForward`, `stepLeft`, `secondFire`, `walkQuietly`, `pushTalk2`,
  `dropWeapon2`, `lastWeapon2`, `buyMenu2`, `equipmentMenu`, `buyAmmo`, `buyPistolAmmo`,
  `chooseTeam`, `teamChat`, `nightVision`, `autoBuy`, `previousWeapon`, `nextWeapon`, `weapon1`,
  `weapon2`, `console`): what a key already does, inserted into `replaces`. Lowercase fragments.
- Capitalized `jump`, `duck`, `use`, `buyMenu`, `chatEveryone`... are names of the key rows (labels);
  the sentence under each (`getsOntoHigherBoxes`, `secondJumpKeyOften`...) is its help.
- `crosshair`, `keys`, `mouse`, `network`, `videoHud`, `soundVoice`: tabs (short).
- `crosshair2` ("Your crosshair"), `connection` ("Your connection"), `getsSaved`: section headings.
- `moves` ("Moves when you do"): crosshair option: the crosshair opens up as you move.
- `custom` ("Custom…"): opens a color picker. `cs16`: badge, keep "CS 1.6".
- `setting` ("Each setting"), `youreDoing` ("What you're doing"): column headers of the network table.
- `take`, `taken`, `taking`: "Take out" = remove Loner-Strike's lines from the file (verb, button).
- `putBack`, `putBack2`, `putBackPreviousFile`, `puttingBack`: restore the previous file.
- `moving` ("Moving"), `weapons`, `talking`, `buying`, `other`: headings of key groups.
- `namesMiddle` ("Names in the middle"): show the aimed-at player's name in the middle of the screen.
- `pressKeysButtonKey`: F3 and F4 are reserved for Loner-Strike's in-game menus.
