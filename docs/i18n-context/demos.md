# demos: Demos

Tools, Watch & inspect, Demos: the player's recorded demos (record / stop in the game
console) and the HLTV demos their servers recorded. Players browse them, see the map and who
was in them, rename, delete and watch them in the game.

## Terms
- **demo**: a recording of a match made by the game (`.dem` file), replayed in the game itself.
- **HLTV**: Half-Life TV, the spectator relay that records whole matches on a server. Keep "HLTV".
- **console**: the game's command line, opened with the ~ key.
- **slots**: how many players the server had room for.
- **Cut short**: the demo ended early (the game closed before `stop`).
- Keep untranslated: console commands inside `<code>` (record mydemo, stop, playdemo),
  file names, `{{FOLDER}}` (Finder / File Explorer / Files, filled by the app), map names.

## Keys
- `about`: heading "About {{name}}" for a demo's detail panel; `{{name}}` is the demo's file name.
- `delete` / `rename` / `watch` / `show`: tooltips or aria labels with the demo name. `deleteAlt`,
  `renameAlt`, `watchAlt`, `showAlt`: the same as short buttons.
- `renameNote`: button "Rename to {{safeName}}": suggests a name with only safe characters.
- `renamePlainNameFirst`: why Watch is disabled: the game can't be told to play names with odd characters.
- `howWatch` / `watchGameOpen`: heading of the box that explains how to watch; the second when
  the game is already running.
- `copyMyGameWatch`: for HLTV demos on a server: copy the file into the game, then watch.
- `game` ("In game"), `server`: where the demo was recorded (column/filter values).
- `demos` ("Which demos"): label of the filter; its options are `kindAll`, `kindMine`, `kindHltv`.
- `hMin`: duration, `{{floor}}` hours, `{{min}}` minutes (numbers).
- `kb` / `mb`: file size; `{{n}}` is a number. `empty`: a file with nothing in it.
- `playersSeen`: `{{count}}` is a number; `{{limit}}` is empty or the text of `first`
  (", the first 64"), so `first` starts with a comma and a space and continues the parentheses.
- `lookedInServersOnOther`: `{{join}}` is a list of folders.
- `recordOneInTheGame`: keep the `<code>` tags around the commands.
