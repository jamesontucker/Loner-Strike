# I18N: plugins and bot chat

Working notes for the in-game side of translation (the app side is docs/TRANSLATING.md).

## Dictionaries (built)

- One AMX Mod X dictionary per language:
  `plugins/game/addons/amxmodx/data/lang/loner_<code>.txt`, UTF-8 without a BOM, one `[<code>]`
  section, `KEY = text` lines. English (`loner_en.txt`) is the source.
- Setup copies `plugins/game/**` byte for byte into the mod folder (setup/core.rs `plugins()`,
  `tree()`), so these files stay UTF-8. They must not move under `plugins/configs/gamemodes/`:
  `configs()` writes those as Latin-1 and turns anything past U+00FF into `?`.
- `plugins/scripting/include/ls_lang.inc`: `ls_register_dictionaries()` registers every
  `loner_*.txt` in `<amxx_datadir>/lang` (open_dir), so adding a language is adding a file.
  `register_dictionary` takes a name relative to data/lang, returns -1 when another plugin
  already registered it, and merges keys per language. `ls_lang()` formats a key for one
  player; `ls_tell()` sends a tagged chat line to one player or everyone, each in their own
  language; `ls_chat_split()` splits a long chat line; `ls_lookup()` is LookupLangKey that never ends
  inside a letter.
  setup/core.rs copies it with the other includes.
- Per player: `%L` with the player's id (or `LANG_PLAYER` with id 0: AMX Mod X formats it once per
  receiving player). AMX Mod X takes the language from the client's `setinfo lang` while
  `amx_client_languages` is 1 (its default); otherwise, and for the console, `amx_language`
  (default `en`). Players can pick with `amx_langmenu` (in Admin tools as "Language"; the stock
  multilingual.amxx must be on for players to use /language themselves).
- Missing keys: AMX Mod X 1.10 itself falls back player's language -> server's (`amx_language`)
  -> English, for `%L` and LookupLangKey alike (bench, below). Only a key missing from English
  too prints "ML_NOTFOUND: KEY". A partly translated language is fine on any server.
- Keys are prefixed per plugin: `GM_` gamemodes, `GMS_<CVAR>` / `GMS_<CVAR>_V` the Game Mode
  Menu's settings (name; value labels with `|` between, one per value or the English ones stay).
  Keep `%s`/`%d` in order, `\y \r \d \w` menu colors and `^n` new lines.
- The app's own Play could pass `+setinfo lang <amxx code>` from its language setting (not done).
- Color codes: `^1` `^3` `^4` (chat colors), `^n` and `^t` in a dictionary become the control
  characters, so colors can sit in the translated text (`GC_REPORT_SENT`). Menus' `\y \r \d \w`
  stay as typed and work as in code.

## Bench test (2026-12-01, testbench_ubuntu, AMX Mod X 1.10.0.5487, Linux HLDS)

Server dir `~/sim/I18N` on the bench (copy of C + C-backup.tgz; `src/` has the test plugin
`ls_i18ntest.sma`, sample dictionaries for ua, lv, cn in its data/lang, `src/compile.sh`).
A bot got `setinfo lang ua|lv|cn`; a server command formatted keys for it and printed the
bytes (messages to bots aren't sent, so what a client receives was checked as the strings
AMX Mod X builds, not on the wire).

- Cyrillic, Latvian and Chinese text come out of the dictionaries byte for byte, per player.
- `%L` / format() into a too small buffer cut at the start of a letter: safe.
- LookupLangKey into a too small buffer cut inside a letter (half a Cyrillic letter): fixed
  with `ls_lookup()` (trims the broken end); gamemodes and ls_lang.inc use it.
- Fallback: a key missing in ua and in the server's language (lv) gave the English text;
  a key missing everywhere gave "ML_NOTFOUND: KEY". No fix needed beyond using English as source.
- Chat: the game cuts a chat message at about 190 bytes, which is ~85 Cyrillic letters or ~55
  Chinese ones with the [tag]. `ls_chat_split()` (used by gamemodes' notices and `ls_tell()`) splits a
  long line at a space into two or three chat lines (checked: every piece valid UTF-8, <= 180 bytes).
- Menus: the client keeps 512 bytes of a menu. A Cyrillic menu page takes about twice the
  bytes of the English one, so long titles plus 7 items can get cut at the bottom: keep menu
  items short in translations, and check full menus once a language is in.

Needs a real client (the user): join a server with `setinfo lang ua` (and lv, cn), then check
1. chat: `/menu` as a non-admin (GM_MENU_ADMINS_ONLY), a long notice split over two lines,
   colors (^3 names) in GC_ lines, e.g. `/report nobody`;
2. a menu (`/menu` as admin): Cyrillic/Latvian titles and items, the \y \r colors, nothing cut;
3. a HUD message (round summary or Battle Royale's placement) and a center print (Race laps);
4. CJK in all three: chat (VGUI2) likely shows, the HUD/menu font may show boxes. If it does,
   CJK stays app-only (TRANSLATING.md).

## AMX Mod X language codes

AMX Mod X codes are two letters (`get_lang(id, name[3])`); several differ from the app's
BCP-47 codes. Put the AMX Mod X code in the app's `locales/<lang>/_meta.json` as `"amxx"` when it
differs. Codes AMX Mod X 1.10 ships with (data/lang/*.txt), and ours for new ones:

| Language | App | AMXX |
|---|---|---|
| English | en | en |
| German | de | de |
| Swedish | sv | sv |
| French | fr | fr |
| Spanish | es | es |
| Polish | pl | pl |
| Dutch | nl | nl |
| Portuguese (Brazil) | pt-BR | bp |
| Russian | ru | ru |
| Turkish | tr | tr |
| Danish | da | da |
| Czech | cs | cz |
| Finnish | fi | fi |
| Bulgarian | bg | bg |
| Romanian | ro | ro |
| Hungarian | hu | hu |
| Lithuanian | lt | lt |
| Slovak | sk | sk |
| Macedonian | mk | mk |
| Croatian | hr | hr |
| Serbian | sr | sr |
| Chinese (Simplified) | zh-CN | cn |
| Portuguese (Portugal) | pt | pt |
| Ukrainian | uk | ua (community convention; "uk" isn't used) |
| Latvian | lv | lv |
| Kazakh | kk | kz (ours; AMXX has none) |
| Japanese | ja | jp (ours) |
| Korean | ko | ko |
| Greek | el | gr (common in AMXX plugins) |

Before adding a code check it isn't taken (bp vs pt, cz vs cs): the player's `setinfo lang` must
match it.

## Rendering in game (to check)

- Chat (client_print_color / say text) uses the VGUI2 chat in the Steam HL25 client: UTF-8 shows,
  Cyrillic and Latvian diacritics expected to work; CJK depends on the system font.
- Menus (show_menu / newmenus) and HUD text (show_hudmessage) draw with the HUD font; non-Latin
  may show boxes. See the client checklist above.
- Long chat lines are split (ls_chat_split); menus are capped at 512 bytes per page by the client.

## Converted / left

Converted: gamemodes.sma: every menu (titles, items, back/next/close), chat notices (gm_print),
HUD lines (round summary, nav batch, bots learning), the reload notes, setting names and value
labels. Left English on purpose: server console, logs, the app's event text (server language),
cvar values.

Still from data, not the dictionary: mode names and descriptions (modes.ini), add-on names and
descriptions (addons), preset names (presets.ini), help.txt (MOTD). These need per-language
copies of those files (or name keys in the dictionary) later.

Other plugins of ours, not converted yet (rough count of player-facing calls):

| Plugin | Calls |
|---|---|
| gm_components.sma | ~90 (Studio components' messages: shared with generated plugins, do with the Studio) |
| gm_pubserver.sma | ~60 |
| gm_extras.sma | ~45 |
| gm_vip.sma | ~35 |
| gm_jail.sma | ~20 |
| gm_community.sma | ~17 |
| gm_laststand.sma | ~17 |
| gm_battleroyale.sma | ~7 |
| gm_deathmatch.sma | ~7 |
| gm_botchat.sma | ~6 (its own notices; bot lines are below) |
| gm_race.sma | ~5 |
| gm_scrim.sma | ~4 |
| gm_atmosphere.sma | ~1 (and its adverts file) |

Third-party mods (Zombie Plague, GunGame, WC3, Superhero...) ship their own dictionaries; leave them.

## Bot chat in other languages (design, not built)

Today: gm_botchat reads `configs/gamemodes/botchat.ini` and every `botchat-*.ini` beside it,
English only, "plain ascii".

Plan:
- Files: English stays where it is. Other languages go in
  `configs/gamemodes/botchat-lang/<amxx code>/botchat*.ini`, same sections and format. A section
  missing in a language falls back to English for that bot (better than silence), except slang
  sections, which stay silent.
- Each bot gets a `lang` trait in gm_people (`lang=ru`), picked when the person is created:
  `gm_bot_languages "en:70 ru:20 pl:10"` (weights, server setting; default `en`). A person keeps
  it for life, like their other traits. Clanmates mostly share a language.
- Mixed servers: a bot answers in its own language; a bot that speaks only another language
  sometimes says it doesn't understand ("?", "no english") instead of an answer; English stays
  the common language most bots fall back to when replying to a human who wrote English.
  The human's language can be guessed from their `setinfo lang`.
- Memory: lines are pooled per section today; per language that's one pool per (section,
  language). Load only the languages some bot has (cvar weights > 0) to keep memory down.
- Encoding: botchat files are config files, which setup writes as Latin-1 (`configs()` /
  `shape_config()`): Cyrillic would become `?`. Before shipping non-Latin lines, either install
  `botchat-lang/` through the byte-for-byte path (`plugins/game/`, like the dictionaries) or make
  `configs()` keep UTF-8 for that folder. botchat-lint.py's ascii rule becomes "ascii for en".
- Slang: each language needs its own (Russian "изи", Polish "ez"...); the `x` (not their first
  language) personality should write English with the bot's language's habits.
- The chatty model (gm_ai_model) already has a `lang` field in its generator: pass the bot's.
