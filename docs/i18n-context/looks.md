# looks

The Looks dialog: how a person looks and sounds. It opens from a "Looks" button on Career's
players and league clans, on People › Named bots, on bot friends and on the Models page. Sections:
**Photo** (the picture shown for them in Career; crop it to a square), **Model** (the player model
they wear on Career nights, CT side and T side), **Voice** (which bot voice they speak with) and
**Mic spam** (whether they play music or sound clips on the mic). For the player themselves
("You") some parts differ: their voice is their own microphone. Tone: short, plain, friendly.

## Terms

- **looks**: appearance (photo + player model + voice). The button `button` is one short word.
- **player model**: the 3D character a player wears in the game. Not an AI model.
- **Automatic**: Loner-Strike picks (the clan's model, a voice that fits the name).
- **Game models** (the stock ones), **Skin Studio** (a skin made there; a Studio name, see
  `skins.md`), **Custom models** (files the user added): group names in the model list.
- **CT side** / **T side**: Counter-Terrorists / Terrorists, the short forms players use.
- **Career night**: a Career scrim or match evening. **co-op night**: a Career night with a
  friend hosting; "on the host" = on the hosting player's computer.
- **clan**: the team in Career. **logo**: the clan's emblem on the model.
- **bot voice pack**: a download (Bots page) with the bots' spoken voices.
- **mic spam / mic spammers**: players who blast music or sound clips on voice chat; a Bots
  setting (Bots › Mic spammers). Use your community's word for it.
- **named bot**: a bot with a fixed name and personality (People page). **kind**: a personality
  preset with an age range.

## Keys

- `title`: "{{name}}: looks", dialog title. `you`: "You", used as `{{name}}` for the player.
- `photo.note` / `noteOwn`: which picture is in use. `photo.cropNote`: "256 x 256" pixels, keep.
- `photo.tooBig`, `notPicture`, `tooManyPixels`, `tooSmall`, `unreadable`: file errors; keep
  "PNG, JPG or WebP", "20 MB", "8192", "16".
- `photo.zoom`: a slider label. `photo.cropLabel`: accessible label of the crop square.
- `model.note` vs `model.noteYou`: for someone else vs for the player.
- `model.ctLabel` / `tLabel`: accessible labels of the two pickers.
- `model.skinNote`: `{{base}}` is the original model's name (e.g. "gign"); a skin is worn under its
  own name so the original stays untouched.
- `model.missing`: `{{pick}}` is a model name.
- `model.previewAuto`: Automatic has no picture because it depends on the night.
- `voice.noteM` / `noteF`: voices for a man / a woman who chats in `{{lang}}` (a language name,
  e.g. "German"). Make the gendered word fit your grammar.
- `named.*`: notices when a picked voice no longer fits (sex or age changed). `voiceResetKind_*`:
  plural.
- `micspam.note`: "(Bots › Mic spammers)" is a page path; keep `›`. `micspam.auto` "By
  personality"; `never`, `music`, `sound`: short options.
