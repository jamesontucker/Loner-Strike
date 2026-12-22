# skins

Skin Studio (Tools) and the skin bits around the app. Skin Studio puts the player's own look on a
weapon, a player model or the first-person hands: replace a texture with a picture, tint or
recolor parts (barrel, slide, stock...), and place stickers (pictures, text, shapes) on the 3D
model. Only the look changes, never how anything plays. A skin goes into the player's own game as
model files, can be saved as a `.lsskin` file to send, published to Community (GameBanana), or
sent to one of their servers so every player there sees it. Career can award skins ("Earned").
Users are players, not 3D artists: keep it plain, like a phone photo editor.

## Terms

- **skin**: a custom look for a weapon or model. "Skins" is native in every language (feature-names
  glossary). **Skin Studio**: a Studio name; name it the way your glossary names the other Studios
  (Creature Studio, Game Mode Studio) and use it the same everywhere.
- **Weapon Studio**: another Studio (custom weapons); group name in the weapon list.
- **texture**: a picture on the model's surface. Textures have only **256 colors** (the game's
  limit), hence **dithering** (mixing nearby colors so gradients don't band).
- **see-through parts** (`masked`): parts drawn transparent via the game's blue key color.
- **model slots** (`slot.*`): **First person** (the view model, the gun in your hands on your
  screen), **In hands** (how others see it held), **On the ground** (dropped), **Player model**.
- **hands**: the first-person arms; a hands skin shows in every first-person weapon.
- **tint** (keep the part's shading, add a color), **hue** (turn colors round the color wheel),
  **color** (fully recolor, keeping scratches and shading): three recolor modes; keep them distinct.
- **sticker**: a decal placed on the model's surface. **Mirror**: flip it (needed for text on
  first-person models, which the game draws mirrored).
- **apply** / **put in my game**: install the skin into the game. **take out** / **revert**:
  remove it, the original look comes back.
- **Send to my server** / **Take off**: put the skin on / remove it from a server.
  **fast downloads**: FastDL, the faster file download for players joining a server.
- **Community**: Loner-Strike's sharing page (GameBanana behind it). **Publish**: share there.
- **CT** / **T**, **GIGN**, **VIP**: CS teams and classes; **Condition Zero class**: a player class
  only CZ has.

## Keys

- `whatIsIt`: page intro; `{{game}}` is "Counter-Strike 1.6" or "Condition Zero".
- `slot.*`, `cat.*`, `tab.*`, `status.*`, `view.*`: short labels, tabs and badges; tight.
- `view.game` / `view.360`: preview modes. `view.360Note`: mouse controls.
- `previewNote`: `{{file}}` is a model file name (`v_ak47.mdl`).
- `size`: "{{w}}×{{h}}" pixels; keep the ×.
- `colors_*`, `changedCount_*`, `stickersOn_*`, `yourSkinsCount_*`, `tab.stickersCount_*`: plurals.
- `quickColor.*`: color names for one-click tints (Desert tan, Olive drab: military paint names).
- `namePlaceholder`: "My {{weapon}}", default skin name; `{{weapon}}` is a weapon name (AK-47).
- `appliedSome`: `{{skipped}}` lists what couldn't be applied.
- `reverted`: "The {{weapon}} has its own look again." `takeOutWeapon`: `{{weapon}}` a weapon name.
- `undoKey` / `redoKey`: keep "Ctrl+Z" / "Ctrl+Shift+Z", or write your keyboards' names (see
  TRANSLATING.md, Key names).
- `busy.*`: busy labels ending in `…`.
- `stickers.defaultText`: "YOUR TEXT", the text a new text sticker starts with: capitals, short.
- `stickers.shape.*`, `stickers.spot.*` (Chest, Back, Arm, Side, Other side: where on a player
  model), `stickers.kind.*`: short options.
- `stickers.up` / `down`: layer order (drawn on top / underneath).
- `recolor.*`: `{{part}}` is a `partName.*` word. `recolor.state.hue`: "Hue {{deg}}°".
  `recolor.note.*`: one line per mode; keep the three modes clearly different.
- `partName.*`: parts of guns, the C4, the shield and player models. Use the gun words your
  players (or your army) use: slide, bolt, handguard, receiver, magazine, stock, bipod, scope mounts.
  `top` "Top and pin" and `spoon` are grenade parts (the fuse top, pin and lever). `case`, `timer`,
  `keypad`, `wires`: the C4. `skin`: bare skin on a player model (not "a skin").
- `servers.*`: `{{server}}` is a server name. `servers.czOnly` / `czOnlyWhy`: a class that only
  exists in Condition Zero. `servers.note`: a weapon skin is for everyone; a player model only for
  its class.
- `shareKind`: "{{weapon}} skin" (a share card's type). `shareFacts.*`: card labels.
- `play.*`: "try it" flow: puts the skin on and starts the game with that weapon in hand.
  `{{weapon}}` is a weapon name.
- `barWhere`, `putInGameBar`: Skin Studio's save bar at the bottom: where skins are kept, and
  its button (short). `bar`: a one-word label "Skin".
- `earned`: a group of skins won in Career.
