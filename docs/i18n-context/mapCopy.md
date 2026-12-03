# mapCopy

Dialogs that copy maps to a server: from a map's page ("Copy de_dust2 to a server") or from a
server's Maps tab ("Copy maps from your game"). A map goes with the files it needs (textures, sky,
models, sounds, the bots' nav file). Read by a host filling their server with maps.

## Terms

- **map**: a CS level (de_dust2). Map names never translate.
- **your game**: the CS 1.6 / Condition Zero install on this computer.
- **the bots' file**: the `.nav` navigation file bots use to know the map.
- **Condition Zero map**: a map from CZ; usually works on CS 1.6.
- **Fast downloads**: see serverExtras.md; "Rotation & extras, Fast downloads" names a tab and section.

## Keys

- `copyToServers.hasIt` / `notInYourGame`: short status tags next to a server in the list.
- `copyToServers.copyToServers_*`: button label with a count.
- `copyFromGame.conditionZero` "Condition Zero · ": tag before a map's size, keep the trailing " · ".
- `copyFromGame.pickedSize_*`: "{{count}} maps, {{size}}" where `{{size}}` is like "120 MB".
- `copyFromGame.selectAll` / `clear`: buttons acting on the picked maps.
- `cats.*`: map category filters (chips), short. `cats.surf` = surf maps (mode name).
- `busy.copyingMap`: progress toast.
