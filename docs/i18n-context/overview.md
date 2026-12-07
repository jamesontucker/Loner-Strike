# overview: Radar maker (map overview)

Tools, Map extras, Radar maker: makes a map's overview, the top-down picture spectators and
HLTV viewers see (overview mode and the small map in the corner). Map makers and server
hosts draw one from the map, install it into the game and send it to players.

## Terms
- **overview**: the game's name for the top-down map picture (players often say "radar").
  Use the word your CS community uses; be consistent with doctor.md ("Overview (radar)").
- **nav**: the bots' navigation mesh. "By the nav" colors the drawing by the nav's floors.
- **roof**: map geometry above walkable places; it can hide rooms in a top-down view.
- **spawns, buy zones, bomb sites, hostage rescue, VIP escape**: CS map objectives drawn as marks.
- **.res**: the list of files players download when they join a server.
- **.bak**: the backup copy of the replaced file. Keep file extensions (.bmp, .tga, .res, .bak).
- Keep untranslated: map names in `{{map}}`, HLTV.

## Keys
- `writes` / `writesZoom`: `{{what}}` is `turnNorth` or `turnSideways` (the radar's orientation; also the option labels), or `wayAuto` around one of them; `{{zoom}}` a number.
- `n2WhatSDrawn`, `n3Install`: numbered step headings; keep `<span>2</span>` / `<span>3</span>`.
- `byNav`, `height`: the two choices for which roofs to leave out (by the bot nav, or by height).
- `height`: option label "By height" (color by height), not a measurement.
- `look`, `style`, `marks`, `show`, `turn`, `zoom`: short labels of the options panel (headings, nouns).
- `game`, `clean`, `simple`: names of the three drawing styles (short buttons). Their
  descriptions are `likeGameMapsOwn`, `cleanColorsHeightMaps`, `simpleColorsHeight`.
- `black`, `greenLikeGames`: background color options.
- `overview` ("Has an overview"), `overviewMade`, `installedAlt` (with ✓): status badges in the map list.
- `drawing` vs `drawingAlt`: the first is a busy label ("Drawing…"), the second a status word.
- `fit0DoubleClick`, `zoomNote`, `zoomOutAlt`: tooltips with the key in parentheses; keep the keys.
- `putBack` (button), `putOldOneBack` (button), `putOldOverviewBack` (sentence: done message),
  `putOldOverviewBackAlt` (hint pointing at the More section).
- `sendPlayers` (sentence-case heading) vs `sendPlayersAlt` (button).
- `n256ColorsBmpGames`: explains the two file formats; keep .bmp and .tga.
