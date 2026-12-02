# getMore

The Get more page (and the Skins & models page): browse and install content from
GameBanana (maps, weapon skins, player models, sprays, effects, HUD, sounds, texture packs)
into the game or a server, and manage what's installed.

## Terms

- **Get more**: page name (download more content). **skin**: a replacement weapon model/texture. **player model**: a replacement character model. **spray**: the logo players paint on walls. **HUD**: the on-screen display. **texture pack**: replacement wall/floor textures. **effect**: replaced sprites (muzzle flash, smoke).
- **precache**: the engine's limit on models/sounds a map loads (512 each); explain plainly.
- **next map**: when a change on a server takes effect.
- Mode names (Paintball, Hide and Seek, Base Builder, Superhero, Warcraft 3, zombie modes): keep or use community names.
- Keep: GameBanana, Loner-Strike: Community, Counter-Strike 1.6.

## Keys

- `newest`, `mostDownloaded`, `mostLiked`: sort options. `show`/`sort`/`type`: labels before dropdowns.
- `weaponSkin`, `playerModel`, `spray`, `effect`, `sound`, `map`, `texturePack`, `hudMenus`: type names (singular for one item, plural forms for list headings).
- `whoSees`: accessible label of a dropdown with `everyone`, `cts`, `ts`, `adminsOnly` (who sees a skin/model on a server).
- `searchWhat`, `addingFromFile`: `{{what}}` is a `section.*.lower` text (e.g. "weapon skins").
- `section.<id>.name`: the section tabs; `.lower`: the same name as it reads inside a sentence (lowercase in English; write it as your language does mid-sentence); `.one`: what one item of it is, shown on a card without a picture ("Weapon skin", "Effect or sprite").
- `playName` / `stopName`: play/stop a sound preview (audio), not start a match.
- `getName`: button "Get {{name}}" opening the GameBanana browser for that type.
- `removeAsk`: `{{what}}` is a sentence: `originalsBack`, `mapsDeleted_*` (the count of maps), `mapsDeletedUnknown` (the count isn't known) or `offNextMap`.
- `replacesOne` / `replacesFew_*` / `replacesMore_*`: `{{file}}`/`{{list}}` = game file names.
- `fromGameBanana`: `{{more}}` is one of the `note.*` sentences.
- `conflicts`: `{{list}}` = other installed item names.
- `addingFromFile`: `{{what}}` = a type name.
- `virusFlag`: warning tag on an item GameBanana's scanner flagged.
- `downloadingPercent`: `{{percent}}` number.
