# common

Shared text used across the whole app and the phone panel: standard buttons (Save, Cancel,
OK), loading and error messages, toasts, confirm dialogs, the text-size scale. Every player
sees these, on the computer and on the phone.

## Terms

- **app**: the Loner-Strike desktop app. **game**: Counter-Strike 1.6 or Condition Zero running on the computer.
- **phone**: the phone panel (the app opened in a phone browser on the same Wi-Fi).
- **map**: a CS level (de_dust2). **sprite**, **hint**, **waypoint**, **nav**: map-tool terms (a sprite is a GoldSrc .spr image; a nav is the bots' navigation file; hints are marks for bots like camp/sniper spots; waypoints are other bot programs' path files).
- **Get more**: a sidebar page (downloads more content); translate it, using the same words as the sidebar (`nav:section.more`).
- Keep as-is: Loner-Strike, Go to (a tool field name), file formats (PNG, WAV, .graph, .pwf, .ewp), YaPB, PODBot, SyPB, E-Bot, kHz, MB/GB/KB.

## Keys

- Most flat keys from `aLinkToThisTool` to `yours` are texts from the map tools (map viewer, sprite maker, hint editor, file history). Many aren't used by the current code; translate them plainly, they're low priority.
- `actions.*`, `cancel`, `close`, `save`, `back`, `retry`: buttons; keep short. `retry` reads "Try again".
- `saving`, `working`, `loading`, `reading`, `importing`: busy labels shown next to a spinner on a button; keep short.
- `toast.*`: toast notification text and its Undo/Dismiss buttons; `toast.dismiss` is an icon button's accessible label.
- `shared.*`: short error/status toasts. `onComputerOnly`/`setupOnComputer` appear on the phone: "the computer running Loner-Strike" is the user's PC/Mac.
- `shared.leave`: button in the "leave without saving?" dialog (leave the page).
- `scale.*`: text size options in Settings, App (segmented buttons; keep very short).
- `pageFailed.*`: full-page error when a page's code fails to load.
- `whatsThis`: tooltip/label of a small "?" info button.
- `installed`, `builtIn`: small tags/labels on cards.
- `listSep`, `listLastSep`: what goes between items of a list (", " and " and " before the last). `sentenceSep`: what goes between two sentences shown one after the other (". "; use your language's full stop and spacing).
- `charsLeft_*`: the counter under a server name field in its last 10 bytes: the game stores names in bytes, and a Cyrillic letter takes 2, a Chinese one 3, so it counts bytes.
