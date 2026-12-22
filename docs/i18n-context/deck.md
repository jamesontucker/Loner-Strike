# deck

Steam Deck help. Two things: a box on Quick play that tells Steam Deck players how to set the
Deck's buttons for the game in Steam's controller layout (back buttons for the Loner-Strike menu,
voice, buying; the trackpad as a radial menu for menu choices and chat), and an app setting that
opens Steam's on-screen keyboard when you tap a text box. Readers are on a handheld: short,
step-by-step, plain.

## Terms

- **Game Mode**: the Steam Deck's console-like mode (vs Desktop Mode). **Edit Layout**,
  **Keyboard (WASD) and Mouse** (a template), **Radial Menu**, **View button**, **Steam + X**:
  names in Steam's own interface. Use exactly what Steam shows in your language (Steam is
  translated into most languages); if Steam doesn't have your language, keep the English.
- **L4, R4, L5, R5**: the Deck's back buttons; **D-pad**, **trackpad**: keep Steam's names.
- **Loner-Strike menu**: the in-game Game Mode Menu (F3); **Quick menu** (F4). Match the names in
  the `play` and `game` catalogs.
- **Hold to talk on voice**: push to talk.

## Keys

- `controls.title`: box heading. `controls.summary`: one line beside it.
- `controls.where`: the steps to get to Steam's layout editor; ends with a colon before the table.
- `controls.button` / `key` / `does`: table headers.
- `controls.rows.*.button`: which Deck control, with where it is in parentheses.
- `controls.rows.*.key`: **do not translate**. These are the keyboard keys the game is bound to
  (F3, F4, K, B, 1 2 3 4, 5 6 7 8 9 0 Y, Tab). The app splits them at spaces into key caps, so
  keep the exact text and spaces.
- `controls.rows.*.does`: short, what the button does in the game.
- `controls.rows.lpad.does`: "8 back, 9 more, 0 close" are the game menus' number keys.
- `controls.chat`: Y opens chat, Steam + X opens the keyboard, Enter sends. `/commands` = chat
  commands starting with `/`.
- `controls.rest`: a docs link follows it.
- `keyboard.title`: the setting's name and switch label. `keyboard.note` / `noteGameMode`: one line.
