# mods

The Mods page: install, reinstall, repair and remove game modes and add-ons, the user's
own AMX Mod X plugins, and removing Loner-Strike from a game or server.

## Terms

- **mod**: anything installed into the game: a game mode or an add-on. **game mode**: changes how the whole game plays. **add-on**: works on top of any mode (grappling hook, Quake sounds).
- **the basics**: bots, the Game Mode Menu and built-in modes; always installed first.
- **Repair**: put back Loner-Strike's core files. **Run full setup**: open the setup wizard again.
- **build / compile**: plugins are compiled from source (.sma) to .amxx; "didn't build" = compile failed.
- **next map**: changes load when the game moves to another map.
- Mode names (Battle Royale, Duos, Squads, Free for all, Deathmatch, Last Stand, Scoutz & Knivez, Grenade War, Knife arena, Jailbreak, Surf, Quake sounds, Match (5v5)): use the names your CS community knows; many keep them in English. Be consistent with `setup` and `play`.
- **primaries**: primary weapons (rifles, SMGs, shotguns). **Deagle**: Desert Eagle. **AWP**, **Scout**, **HE grenade**: CS weapon names; keep.
- Keep: AMX Mod X, Plugin Studio, laststand.cfg, mappresets.ini, .sma, MR15, /squad, Loner-Strike.

## Keys

- `desc.*`: one-line descriptions on mode cards; `desc.match` "ready up, knife for sides" are match terms (see `match`).
- Texts about the whole install come in two versions: `<key>` with `{{game}}` (the game's name, Counter-Strike 1.6 or Condition Zero) and `<key>Server` for a server ("this server").
- `{{what}}` and `{{name}}`: a mod's name. Installing the basics and removing everything have sentences of their own (`doneInstalledBasics*`, `installFailedBasics`, `doneRemovedAll*`, `removeFailedAll*`).
- `*Next`: the server is running, so the change takes effect on the next map.
- `show`, `sort`: labels before filter/sort dropdowns. `aToZ`, `installedFirst`, `modesFirst`, `bestWithBots`: sort options.
- `addon`, `builtInLabel`: small tags. `installedSuffix`: appended text starting with " · ".
- `playIt`: button to start the mode now.
- `own.*`: "Your own plugins" section; `own.studioSource` tooltip.
- `removeAll`: button "Remove Loner-Strike"; `removeAllAsk` its confirm.
- `notBuilt`: tag on a plugin that failed to compile.
- `noPrimaries`: mode tag meaning no primary weapons allowed.
