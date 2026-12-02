# assets: Textures & models

Tools, Watch & inspect, Textures & models: browse every texture (in WAD files and inside maps)
and every model in the game, add your own, and make a texture from a picture. Used by map
makers looking for textures and by players curious about models.

## Terms
- **texture**: an image painted on map surfaces, stored in a **WAD** file (texture package).
  Keep "WAD". Maps can also carry textures inside themselves (`insideMaps`).
- **decal**: a texture the game stamps on walls (bullet holes, sprays); `{` names.
- **model**: a 3D object file (`.mdl`): player models, weapons, hostages, props.
- **skin**: an alternative texture set of a model (a "look"); **part** (body group): a swappable
  piece of a model; **bones**: the skeleton; **animation** (sequence).
- **see-through where it's blue**: GoldSrc textures whose names start with `{` show pure blue
  (0,0,255) as transparent.
- **water, sky, special, animated, random tiling**: texture kinds by name prefix (`!`, `sky`, `+0`, `-0`).
- **GameBanana**: the community site for mods; keep the name.
- Keep untranslated: texture names (max 15 characters), file extensions (.wad, .mdl, .bmp), folder names (cstrike).

## Placeholders
- `choice`, `part`, `skinAlt`: `{{number}}` is a number. `showMoreLeft`: `{{left}}` a number.
- `comes`: the resulting texture size in pixels. `shownBigger`: `{{zoom}}` a number.
- `looks`: `{{skins}}` a number of skins ("3 looks"). `model`: "{{count}} in this model".
- `mapCount_*`: "N maps" (used after "Used by"). `textureFileCanTBe_*`: N unreadable WAD files.
- `matching`: fragment after a count, `{{q}}` the search text, `{{inWords}}` where it searched.
- `empty`, `texture`, `removed`, `removeAddedBrowserFile`: `{{name}}` a file or texture name.

## Keys
- `decal`, `yours`, `cantRead`: fragments starting with "· " appended after a name.
- `pictureBecomesTextureWad`: help text; the cut-off sentence explains the `{` / `!` name prefixes.
- `makeClearPartsSee`: continues a sentence ("Start the name with { …to make its clear parts see-through").
- `save` ("Save…") opens a menu; `saveAlt` ("Save in") labels the WAD picker; `saveTexture` is the button.
- `placed` ("Placed in"), `used` ("Used by", followed by a count of maps), `inside` ("Inside {{maps}}"):
  labels in the texture detail panel.
- `play` / `pause` / `loop` / `speed` / `normalSpeed`: animation player controls.
- `all`, `playerModels`, `weaponsHand` (view models), `weaponsCarried` (models on the player's
  back/belt), `weaponsGround` (world models), `hostages`, `props`: model filter chips.
- `whereFrom` / `from` / `gamebanana`: where a model came from.
- `wireframe`, `modelsTriangles`: a toggle and its note.
- `n15LettersDigits`: input hint for a texture name.
