# spray: Spray maker

Tools, Personalize, Spray maker: the player designs their in-game spray (the logo they paint on
walls with T) from pictures, words and stickers on a small canvas, previews it as the game
draws it, and installs it. Used by players.

## Terms
- **spray**: the player's logo decal (tempdecal.wad / pldecal.wad). Use your community's word.
- **design**: the editable project saved in the app; the **spray** is what gets installed.
- **layer**: one picture, words or sticker on the canvas; layers stack (top of the list on top).
- **sticker**: a ready-made shape (star, skull, banner...). **canvas**: the drawing area.
- **template**: a ready-made design to start from.
- **lettering**: the text options (font, outline, shadow). **words**: a text layer.
- **one color / full color**: the game's two spray kinds: one-color sprays take the player's
  chosen color in Options; full color keeps up to 255 colors, each pixel solid or clear.
- **snap**: line up with the middle, edges and other layers while dragging.
- **read-only**: the file is locked so the game's Options don't replace it.
- Keep untranslated: T (the spray key), file names, image format names (PNG, JPEG, GIF, BMP, WebP).

## Placeholders
- `addSticker`: `{{toLowerCase}}` is a sticker name (from the list below) in lowercase.
- `settings`: `{{kindword}}` is `picture2`, `words` or `sticker` ("Picture settings").
- `installedComputerPickAnother`: `{{map}}` a list of font names in quotes, `{{part}}` is `isnt`
  or `arent`, `{{part2}}` is `wordsShow2` or `wordsShow`, `{{fALLBACK}}` a fallback font name.
  One sentence built from those pieces: "“X” isn't installed on this computer, so its words show in Arial".
- `isnTInstalledOnThis`: `{{value}}` a font name, `{{FALLBACK}}` the fallback font.
- `dragToMoveACorner`: `{{gw}}`×`{{gh}}` is the pixel size the game gets.
- `font`: `{{label}}` a font name. `spray2`: `{{label}}` a game name. `saved3`: a date.
- `inGame2`: pixel size. `sprayStillSaysInstall`: `{{replace}}` the template's placeholder text ("YOUR TAG").

## Keys
- `aa` ("Aa"): the font preview sample; use what shows your script's letters.
- `tag` ("YOUR TAG"): placeholder lettering on templates, in capitals; the player replaces it
  (Install warns when it's still there, `sprayStillSaysInstall`).
- `move` ("Move up (])") / `moveDown`: keep the bracket keys. `duplicateModD`, `undoModZ`,
  `redoShiftModZ`, `deleteDelete`: keep the shortcut in parentheses (Mod = Cmd/Ctrl).
- `color2` ("Color it"): a verb (tint a picture). `paint` / `paintLightParts`: color only the light parts.
- `clearBackground`, `makesColorPicturesTop`: make the background color transparent.
- `keep` ("Keep it") / `keepBeingReplaced`, `beingReplacedGamesOptions`, `readGameKeeps`:
  the read-only lock option and its notes.
- `install` ("Install for"): label before the game checkboxes. `installSpray`: main button.
- `drop` ("Drop them"): confirm button to discard unsaved changes.
- `wall`, `plaster`, `sandstone`, `crate`: preview wall surfaces.
- `square`, `wide`, `tall`: canvas shapes. Sticker names (`splat` ... `pixelStar`): short labels.
- Template names (`stencilTag`, `graffitiTag`, `arcade`, `clanEmblem`, `planted`, `niceTry`,
  `noob`, `oneTap`, `terrorist`, `monogram`...) with their one-line descriptions: names in the
  template picker. Gamer slang ("Nice try", "Noob", "One tap"): use what players in your
  language say. The words drawn on the templates themselves (GAME OVER, RIP) stay English in
  the design file.
- `smoothColors` / `smoothPhotoColors` / `fineDotsGoodPhotos`: dithering options.
