# plugins: Plugin Studio

Tools, Studios, Plugin Studio: a code editor for AMX Mod X plugins (`.sma`, written in Pawn),
with suggestions, docs on hover, a compiler, the game log, history, and "Try it in my game".
Used by plugin writers (more technical than the Game Mode Studio's users).

## Terms
- **plugin**: an AMX Mod X server plugin. Source file `.sma`, compiled file `.amxx`. Keep the extensions.
- **compile / compiler**: turn the `.sma` into `.amxx`; problems are **errors** (it won't build)
  and **warnings** (it builds; worth a look).
- **include file** (`.inc`): a Pawn header with functions; `loner.inc` and `ls_components.inc` are Loner-Strike's.
- **native, forward, stock, constant**: Pawn/AMX Mod X API kinds. Keep the English words if your
  developer community does (they are search terms in the docs).
- **template / snippet**: starting code for a new plugin / a piece of code to insert.
- **My plugins**: the user's own plugin folder (a name: translate once and use the same everywhere).
- **Loner-Strike's version**: the copy shipped with the app; "reset" puts it back.
- **game log**: AMX Mod X's log lines, shown live.
- **debug mode**: AMX Mod X loads the plugin with debug info, so errors name their line.
- Keep untranslated: code, function names (plugin_init), /hello and /guns (chat commands
  players type), loner.inc, ls_components.inc, ls_*, AMX Mod X, Pawn, GameBanana, AlliedModders.

## Placeholders
- `compiler`: `{{plain}}` the message in plain words, then the compiler's own `{{severity}}
  {{code}}: {{message}}` (English, from the compiler). Keep `\n`.
- `newPlugin`, `template`: `{{pre}}` is "/" or empty (typed at the start of a line); `{{label}}` a template name.
- `problems`: `{{count}}` is " (N)" or empty (tab label).
- `readOnly`: `{{n}}` file name, `{{changed}}` is `changedLonerStrikesVersion` (starts with ", ") or empty.
- `everyTimeIsSavedThe`: `{{file}}` a file name or `file` ("the file").
- `fromIncludeFilesCount_*` / `fromYourIncludeFiles`: `{{nothing}}` is `nothingList_*` or empty.
- `nothingList_*`: `{{join}}` file names; starts with " (".
- `renameToUseLettersNumbers_*`, `thatAFunctionTookOver_*`: `{{count}}` how many files / notes are hidden.
- `wholePlugin`, `fromTemplate`: short gray descriptions beside code completion items.
- `lettersNumbersAndItBecomes`: `{{file}}` the typed name or `nameWord` ("name").
- `searchFunctionsForwardsConstants`: `{{total}}` a formatted number.
- `deprecated`: `{{deprecated}}` the docs' English note. `suggestionsAndDocsArenT`, `errors`: error text.
- `openAtIt`: `{{pop}}` a file name. `lineAlt`: file name and line number. `kb`: starts with a space.
- `amxxGameRebuiltToo`: starts with a space; `{{stemOf}}` the plugin name.
- `putBackLonerStrikes`: `{{part}}` is `copyGameChangedLoner` (starts with a space) or empty.

## Keys
- `compile` (button, verb), `compilerOutput` (tab), `gameLog` (tab), `docs`, `helpDocs`, `guides`: tabs/panels.
- `insert` ("Insert… /"): keep `<kbd>/</kbd>`.
- `checkCompilerCtrlEnter`, `ctrlSSavesCtrl`: keep the key names and ⌘.
- `make` ("Make it") / `making`; `take` ("Take it out") = remove the plugin from the game.
- `tryMyGame`: compile, copy into the game and restart the map. `putMyCode`: insert a snippet.
- `delete` / `deleteAlt` / `deleteNote`, `rename` / `renameNote` / `renameAlt`: aria label with name,
  menu item with "…", and button.
- `start` ("Start from"): label before the template picker.
- `communityShareNote`: `{{show}}` is the "Show in Finder/Explorer/folder" menu item's name; `<studio>` links to the Game Mode Studio.
- Template names and blurbs (`emptyPlugin`, `newGameMode`, `newChatCommand`, `playerKilled`,
  `giveItemsSpawn`, `hudMessage`, `menu`, `timer` and their descriptions): menu items in the
  New plugin picker.
- `smaFilePostYourself`: export option description.
