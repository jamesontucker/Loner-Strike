# play

The Play page: the first thing players see. They pick a game mode, a map, bots and a few
rules, then start the game; while a game runs it shows presets, mode switching and map
changing. Also the "no game found" and "not set up" screens.

## Terms

- **Play**: start a match. **mode**: a game mode (Classic, Deathmatch, Zombie Plague…). **map**: a CS level like de_dust2.
- **bots**: computer players. **Bot style**: how bots aim and behave (names like Pub server, Gods are in `games`). **Bot difficulty**: Easy/Normal/Hard/Expert, the bots' smarts.
- **Friendly fire**: CS setting where your bullets hurt teammates; use the usual CS term in your language.
- **preset**: a saved one-click setup (mode + settings + bots).
- **New Game menu**: the game's own main-menu item; use the name the game shows in your language.
- **Game Mode Menu**: Loner-Strike's in-game menu; F3 opens it. Keep F3.
- Keep: Bots, Rules, Add-ons, Mods, Get more, Community (page names; match `nav`), Counter-Strike 1.6, Condition Zero.

## Keys

- `launch.play` / `launch.playMode` / `launch.restartPlay*`: the big start button's label; `{{map}}` is a map name, `{{mode}}` a mode name, `{{game}}` "Counter-Strike 1.6" or "Condition Zero".
- `launch.restartAndStart`: confirm button in the "game is already open" dialog.
- `notSetUp.startWithout`, `notSetUp.stillNotOpen`: one line under the Set it up button; `<start>…</start>` is the link button that starts the game without Loner-Strike ("it" is Loner-Strike's setup) or starts it again. `notSetUp.starting`: what the link says while the game starts.
- `start.or` + `start.openMenu` / `start.openingLower`: "Or open Counter-Strike to its main menu" (lowercase part is a link button).
- `start.fineTune`: keep `<bots>`, `<rules>`, `<addons>` tags (links to those pages).
- `field.*`: form labels; `field.*Info` are tooltips. `field.asMode` = dropdown option "use the mode's own time limit". `field.none` = no time limit. `field.minutes` "{{n}} min".
- `modes.show`: label of a filter ("Show: …"). `modes.note` keep `<nowrap>`.
- `maps.favorite`: accessible label of a ★ marker (lowercase noun). `maps.recentShort`: a narrow tab.
- `live.presetAsk`: `{{name}}` is a preset name. `live.playIt`: confirm button.
- `switch.label`: dialog title "Play {{mode}}"; `switch.keep*`: buttons to stay on the current map.
- `noGame.lookAgain`: button that searches the computer again.
