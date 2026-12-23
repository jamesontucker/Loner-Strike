# editorParity: map editor additions (2.0)

Extra map editor features (Tools > Map editor) that bring it level with Hammer and J.A.C.K.:
making brushes detail (`func_detail`), choosing the sky box with a preview, texture lights
(`info_texlights`), a decal browser and Decal tool, path corner tools (add, insert, reverse),
a "textures used in this map" filter, and compile profiles (each compile stage's switches).
Same readers and terms as `editor.md`: Half-Life mappers. Use the mapping words your
language's mappers use (many keep brush, decal, sky box, func_detail, VIS, RAD).

## Terms

- **brush**, **face**, **texture**, **decal**, **sky box** (six pictures: right, back, left,
  front, up, down), **path corner** / **path_corner**, **detail**: as in `editor.md`.
- **texture light**: a texture that gives off light when the map is compiled.
- **compile** / **compiler** / **compile stage**: CSG, BSP, VIS, RAD are stage names: keep.
  **switch**: a command-line option (`-fast`, `-bounce 4`).
- **compile profile**: a saved set of switches; Fast, Normal and Final are built-in profile
  names (translate as in `editor`'s Compile panel).
- **leak**, **visibility**, **lighting**, **hull**: mapping terms.
- Keep untranslated: `func_detail`, `info_texlights`, `infodecal`, `path_corner`,
  `path_track`, decals.wad, sdhlt.wad, gfx/env, HINT, SKIP, BEVEL, switches and their
  examples (`profiles.example.*`), Hammer, J.A.C.K., {{compiler}} (SDHLT).

## Keys

- `cmd.*`: editor menu commands; `cmd.*Hint`: their tooltips. Commands ending "…" open a
  dialog.
- `decals.tool`: the tool's name in the toolbar (one word). `decals.toolTip`,
  `decals.toolHint`: what to do with it.
- `sky.side.*`: the six sides (Right, Back, Left, Front, Up, Down): single words.
- `sky.fromMap` / `sky.missing` / `sky.incomplete`: tiny tags on a sky tile. The ★ in
  `sky.subtitle` marks the map's own skies: keep it.
- `texlights.guideText`: brightness numbers ("a few hundred to 1,000"): use your number
  formatting but keep the values.
- `textures.usedOnly_*`, `textures.toolWad_*`: filter options with a count.
- `profiles.stage.*`: "CSG (brushes)": keep the stage name, translate the parenthesis.
- `profiles.runRad` "Run RAD (lighting; off: fully bright)".
- `profiles.nameHint`: the listed characters stay as they are.
- `profiles.namePlaceholder` "Lit test", `profiles.notePlaceholder`: examples; translate.
- `profiles.copyOf` "My {{name}}": default name of a copy.
- `profiles.takesRange` / `takesRgb`: what a switch accepts ("r g b" are color channels).
- `paths.addNextHint`: "path1, path2…" are example entity names: keep.
