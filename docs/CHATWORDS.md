# Your own words for chat commands

Rotation & extras > Chat commands (your own game and each server). Saved in
`addons/amxmodx/data/gamemodes/chatwords.ini` (UTF-8), one command a line:

    weapons = guns, buy

- `gm_extras` turns `/guns` or `!guns` (chat or team chat, dead or alive, with anything after it)
  into `/weapons` before any plugin sees it, so it works for every plugin's commands, mods
  included. The original word always works. A save works within 2 seconds, without a map change.
- A word a loaded plugin has as its own command is that plugin's: any registered `say /word`, the
  ones in `configs/gamemodes/chatcmds.ini` (plugins that read all chat; the app is built with this
  list too, add new commands there), and a Game Mode Studio mode's Chat Command nodes (the mode
  registers `ls_chatword /word`; a mode built before 1.2 needs building again for that).
- The app refuses words that are always commands, or used twice, and says where a mode has a word.
- `ls_lang.inc`: text through `ls_tell` / `ls_chat_split`, or `ls_cmd_text(id, KEY, ...)` instead of
  `%L`, shows the host's first word for a command it names. Translations keep the original word.
- Server console: `gm_chatwords` lists the words in use, `gm_chatwords_selftest` tests the reading.
