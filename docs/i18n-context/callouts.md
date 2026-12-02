# callouts: Callouts (place names)

Tools, Map tools, Callouts: names places on a map ("Long", "Catwalk", "BombsiteA") by painting
them onto the bots' nav areas. Bots then say where they are on the radio ("enemy spotted at
Long") and understand places in bot chat and voice commands. Used by map makers and players
who want bots to talk about a custom map.

## Terms
- **callout**: a short place name players shout ("B site", "Long A"). Use your community's word.
- **place / place name**: the name stored in the nav file; one place covers many areas.
- **area / nav area**: one walkable patch of the bots' nav mesh. **nav**: the bots' navigation file (`.nav`).
- **brush** (here): the paint brush tool that paints the picked name on areas; not a map-editor brush.
- **paint / erase / pick**: the three tools (put a name on areas, take it off, select areas).
- **floor**: one story of a building; the height filter shows one floor at a time.
- **radio voice line**: the bots' recorded voice for the place (🔊). Only names with a recording are spoken;
  others appear in chat only.
- **map doctor**: the Map doctor tool (see doctor.md). **History**: the app's file history (earlier versions).
- Keep untranslated: the place names themselves (`Catwalk`, `BombsiteA`, `Long`): they are
  identifiers the game and bots use (letters, digits, _; max 31). `{{file}}` / `.bak`, map names.

## Placeholders
- `areaNamedYourselfKept_*`: `{{kept}}` a number, `{{names}}` is `nameAlt` ("its name") or `names`
  ("their names"). The text starts with a space: it's added after another message.
- `areasPlaces`: `{{picked}}` is empty or `picked` (" · N picked").
- `nav`: "From {{game}} nav": `{{game}}` is `cs16s` ("CS 1.6's") or `conditionZeros` ("Condition
  Zero's"): the possessive is in those two keys, so word them to fit "From … nav".
- `lookLikeOnePlaceTwo` / `lookLikeOnePlaceMany`: `{{names}}` is a list of place names.
- `namePicked_*`: button "Name it" / "Name them" (count = picked areas).
- `spotsFarApart`, `namesOneSmallArea`, `rename`: `{{p}}` is a place name.
- `redo` / `undoModZ`: `{{what}}` is one of `nameAreas_*` / `takeNameOffAreas_*` (lowercase, a
  phrase that continues "Undo …"). Mod = Cmd on Mac, Ctrl elsewhere.
- `nameAreas_*`: `{{place}}` is a place name (in quotes or with a preposition as your language needs).
- `use`: `{{keep}}` is a place name (button: use this spelling for all).
- `areaHeight`: `{{id}}` area number, `{{round}}` height in units.

## Keys
- `areaHeight`: tooltip fragment, starts with "· " and continues a line.
- `botsSayRadio` (lowercase fragment) / `botsSayRadioAlt` (label) / `radioVoiceLine`, `chat`,
  `chatOnly`, `saidRadio`: badges/filters for whether a name is spoken.
- `botChatKnows`: badge: bot chat understands the name.
- `checks`, `suggestions`, `places`, `floors`: panel headings.
- `bombSitesSpawns`: "From bomb sites and spawns": a source of suggested names.
- `from`, `to`: labels of the floor height range.
- `dragging`: heading "What dragging does" over the drag modes.
- `erase`, `brush`: tool names (nouns/verbs as short buttons).
- `noName` (lowercase, inline) vs `noNameAlt` (label).
- `usualCallouts`: the usual callouts for stock maps, offered as suggestions.
- `placeCount_*`: a badge in the map list ("3 places").
- `toolPick`, `toolPaint`, `toolErase`: the three tool buttons (short, verbs).
- `history*` (`historyRename`, `historyFromMarks`, `historyUsual`, `historyOtherNav`, `historyUse`):
  lowercase descriptions of a change, shown after "Undo"/"Redo" and in History. `{{from}}`/`{{to}}`/
  `{{keep}}` are place names, `{{others}}` a list of names.
