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
- Play passes `+setinfo lang <amxx code>` on every start: the app's language (Automatic: the
  system's, or `en`). The engine writes the setinfo into config.cfg when the game quits, so
  passing it only for a picked language kept the game in that language for good (PC check,
  2026-12-02).
- Color codes: `^1` `^3` `^4` (chat colors), `^n` and `^t` in a dictionary become the control
  characters, so colors can sit in the translated text (`GC_REPORT_SENT`). Menus' `\y \r \d \w`
  stay as typed and work as in code.

## Bench test (2026-12-01, a Linux test machine, AMX Mod X 1.10.0.5487, Linux HLDS)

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
  bytes of the English one, so long titles plus 7 items can get cut at the bottom. Since
  2026-12-02 (PC check: ru/uk mode list cut, and English pages 3-5 too) menus fit themselves:
  see "Menus that fit" below.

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
| Italian | it | it |
| Azerbaijani | az | az (ours) |
| Uzbek | uz | uz (ours) |
| Vietnamese | vi | vi (ours) |
| Indonesian | id | id (ours) |
| Mongolian | mn | mn (ours) |
| Estonian | et | et (ours) |
| Belarusian | be | be (ours) |
| Filipino | fil | tl (ours: ISO 639-1 Tagalog, since AMXX codes are two letters) |
| Malay | ms | ms (ours) |
| Chinese (Traditional) | zh-TW | tw (ours; cn is Simplified) |
| Thai | th | th (ours) |
| Hindi | hi | hi (ours) |
| Georgian | ka | ka (ours) |
| Armenian | hy | hy (ours) |
| Persian | fa | fa (ours) |
| Arabic | ar | ar (ours) |
| Hebrew | he | he (ours; iw, its old code, is treated the same) |

The game can't draw Arabic, Persian, Hebrew, Thai, Hindi, Georgian or Armenian, and the Linux
client no CJK (I18N-SCRIPTS.md): for ar fa he hi th ka hy the plugins don't load the dictionary,
read English (`ls_lang_no_game_text`, `ls_lang_of`) and set such a player's `lang` to `en`
(`ls_fix_game_lang`, from gamemodes.sma); Play sends `en` for them, and for CJK on Linux.

Serbian is written in Latin script (as Serbian players write); its `_meta.json` has
`"intl": "sr-Latn"` so dates and numbers don't come out in Cyrillic.

Before adding a code check it isn't taken (bp vs pt, cz vs cs): the player's `setinfo lang` must
match it.

## Rendering in game (to check)

- Chat (client_print_color / say text) uses the VGUI2 chat in the Steam HL25 client: UTF-8 shows,
  Cyrillic and Latvian diacritics expected to work; CJK depends on the system font.
- Menus (show_menu / newmenus) and HUD text (show_hudmessage) draw with the HUD font; non-Latin
  may show boxes. See the client checklist above.
- Long chat lines are split (ls_chat_split); menus are capped at 512 bytes per page by the client.

Batch 1 font check (2026-12-05, glyph coverage of the fonts the client's schemes name; not yet seen
on a real client): the engine text (chat, console) uses "EngineFont" = Verdana, the HUD messages
and menus "CreditsFont" = Trebuchet MS (valve/resource/TrackerScheme.res).
- Windows 10/11 Verdana 5.x (also macOS's): every batch-1 letter (Romanian ș ț, Vietnamese stacked
  marks, Kazakh ә ғ қ ң ө ұ ү һ і, Mongolian ө ү, Belarusian ў, Greek, Estonian õ, Azerbaijani ə).
- Trebuchet MS 5.x: no Vietnamese stacked marks (ạ ấ ầ ơ ư...), no Kazakh/Mongolian ә ғ қ ң ө ұ ү һ,
  no Azerbaijani ə. HUD messages and menus in vi, kk, mn, az may show boxes for those letters
  unless the client falls back to another font. Romanian, Greek, Belarusian, Estonian are fine.
- Old core fonts (Verdana 2.35 / Trebuchet 1.22, as in CrossOver bottles and Linux msttcorefonts)
  lack ș ț (comma below), ə and the Kazakh letters even in chat.
- Uzbek uses ‘ (U+2018) for o‘ g‘, which every font has (not ʻ U+02BB, missing in Verdana).
On the server side every batch-1 dictionary loads (lang_exists, no invalid lines) and the plural
rules give the right form for 0, 1, 2, 5, 11, 21, 22, 104 (checked on the bench).

## Converted / left

Helpers (ls_lang.inc):
- `ls_tell(id, color, tagkey, key, ...)`: a tagged chat line, each player in their language (id 0:
  everyone), split when long.
- `ls_t(id, key)`: a key's words for one person as a value (`"%s: %s", ls_t(id, "CP_PK_TOUGH"), why`);
  several in one call are fine (each returns its own copy; checked on the bench).
- `#KEY#` inside a value is translated per player (`ls_expand`): for words passed around as values
  (a reason, an order, a shop item's name, a component's label). gm_components expands them in
  toasts, shop titles, item names and descriptions, hints, greetings, `ls_shop_why` reasons and
  labels in its messages (`label_for`).
- `ls_pkey(id, base, n)`: the plural key for a count in a person's language (2026-12-02):
  `base_ZERO/_ONE/_TWO/_FEW/_MANY/_OTHER` by the CLDR rule of their language (`ls_plural_form`: en de
  es tr ka and most others one/other, bp fr hy hi fa 0-1 one, ar zero/one/two/few/many/other,
  he one/two/other, ru ua be pl one/few/many, sr hr cz sk lt ro one/few/other,
  tl one/other (Filipino's rule), lv zero/one/other, cn tw jp ko th vi id ms other), falling back
  to `base_OTHER`, then the older `base_1`/`base_N`. `%L` with `LANG_PLAYER` uses one key for
  everyone, so a count line to everyone loops over the players (pubserver's vote results,
  extras' restart warning). Used for the vote results, turrets, creatures left, restart, mute
  time; other "%d seconds" lines are still single keys. Compiled; the rule itself isn't
  run on the bench yet.
- `ls_keyed(out, len, key, a1..a4)` / `ls_unkey(id, text, out, len)`: a key with up to 4 text
  values packed into one string, for text made once and shown later to several people
  (`ls_feed`, `ls_match_hud_text`). The dictionary text takes `%s` for every value, numbers too.
- gm_components `announce_l(id, r, g, b, secs, key, ...)`: a toast with values, per person.
- Toasts (DHUD) show at most 128 bytes: about 60 Cyrillic letters. Keep those translations short
  (point taken, wave, zone warnings, meetings).
- Menus shown to several players are made per player (scrim's side vote, extras' vote kick/ban,
  Pub server's map, mode and mode-then-map votes; each person's menu is destroyed when the vote ends).

The dictionary has no comment syntax: AMX Mod X 1.10 logs "Invalid multi-lingual line" for every
`;`, `//` or `#` line (checked on the bench), so the files are only `[xx]` and `KEY = text`. Notes
for translators live here: `RC_PLACE` is how a race place is written (`%d.` and the like); `-`
keeps English 1st, 2nd, 3rd. Empty values count as missing. `CP_PK_*_D` and similar texts with a
bare `%` (`+50% max health`) are shown as values, never formatted: keep the `%` as typed there.

Converted (all compiled with AMX Mod X 1.10.0.5487; 1,370 keys in loner_en.txt):
- gamemodes.sma (GM_, GMS_): menus, chat notices, HUD, setting names and labels.
- gm_community (GC_), gm_deathmatch (DM_), gm_race (RC_), gm_scrim (SC_), gm_vip (VP_),
  gm_jail (JB_), gm_extras (EX_), gm_ze (ZE_), gm_botchat's own notices (BC_): all player text.
- gm_pubserver (PB_): chat, nominations, replies, the map/mode votes (a menu per person) and the
  built-in /welcome page (the host's own welcome.html / welcome_url.txt / welcome_note.txt stay
  as written).
- gm_laststand (LST_): chat, toasts, HUD (wave line, team list, gates), grenade prints, the
  armory (name, hint, greetings, items and their descriptions, reasons).
- gm_battleroyale (BR_): toasts, chat, end screen, supply drop directions, the phase text in the
  match HUD and its kill feed lines.
- gm_components (CP_): menus, center prints, HUD hints, toasts, and the texts it used to build
  once for everyone: point taken, zone warnings, waves, extraction, meetings and votes, the match
  HUD (alive/kills, zone timer, zone lines, compass points, outside-the-zone warning), kill feed,
  squad lobby and squad list, squad menus, gear panel and rarities, healing items, crate titles,
  perks (names, effects, tags), upgrade bench, traps, the shop menu and its reasons, keeper lines,
  NPC defaults. The kill feed keeps kills as their parts and each person reads them in their
  language; compass words are looked up per person every 10 s (a language change shows within that).

Jailbreak round 3 (merged from main 2026-12-02; for review): gm_jail's TX table became dictionary
keys; reasons stay English in code and log and get their keys from `why_key()`; `say_all_n()` picks a
plural key per player, `big_call()` / `warden_call()` show calls per player.
- Changed (re-translated in all 9): `JB_RULES_2` (KOS list), `JB_RULES_3` ("orders and games"),
  `JB_HUD_REBELS` ("KOS: %s"). Removed: `JB_REBEL` (now `JB_KOS`).
- New orders and duels: `JB_ORDER_SIMON`, `JB_ORDER_REDLIGHT`, `JB_ORDER_REACT`, `JB_ORDER_HIDE`,
  `JB_DUEL_S4S`, `JB_DUEL_TOSS`, `JB_DUEL_NOSCOPE`, `JB_DUEL_HE`, `JB_DUEL_ROULETTE`, `JB_DUEL_RACE`.
- New reasons: `JB_WHY_ARMORY`, `JB_WHY_CONTROL`, `JB_WHY_VENT`, `JB_WHY_FOOLED`, `JB_WHY_MISSED`,
  `JB_WHY_LAST_JUMP`, `JB_WHY_LAST_STAND`, `JB_WHY_LAST_CROUCH`, `JB_WHY_RED`, `JB_WHY_RL_LAST`,
  `JB_WHY_DIDNT_DO`, `JB_WHY_FOUND`.
- KOS, warnings, zones: `JB_KOS`, `JB_OUT`, `JB_WARN`, `JB_WARN_HUD`, `JB_ZONE_WARN_ARMORY`,
  `JB_ZONE_WARN_CONTROL`, `JB_ZONE_HUD`, `JB_ZONE_ARMORY`, `JB_ZONE_CONTROL`.
- Games: `JB_SIMON_START`, `JB_SIMON_CROUCH`, `JB_SIMON_STAND`, `JB_SIMON_JUMP`, `JB_PLAIN_CROUCH`,
  `JB_PLAIN_STAND`, `JB_PLAIN_JUMP`, `JB_SIMON_LAST_JUMP`, `JB_SIMON_LAST_STAND`, `JB_RL_START`, `JB_GREEN`,
  `JB_RED`, `JB_REACT_START`, `JB_REACT_CROUCH`, `JB_REACT_JUMP`, `JB_HIDE_START_*`, `JB_HIDE_SEEK`,
  `JB_HIDE_END`, `JB_HIDE_EYES_*`, `JB_GAME_OVER_*`, `JB_GAME_NONE_OUT`, `JB_RULES_SIMON`.
- Warden and freedays: `JB_TAKEOVER_*`, `JB_FD_NO_WARDEN`, `JB_FD_NO_ORDERS_*`.
- Special days: `JB_WARDAY`, `JB_WARDAY_BIG`, `JB_HNSDAY_*`, `JB_SPECIAL_CAP`, `JB_SPECIAL_LATE`,
  `JB_HUD_DAY_WARDAY`, `JB_HUD_DAY_HNS`.
- Duels: `JB_S4S_TURN`, `JB_TOSS_START`, `JB_TOSS_WIN`, `JB_TOSS_NONE`, `JB_RR_CLICK`, `JB_RR_BANG`,
  `JB_RR_TURN`, `JB_RACE_START`, `JB_RACE_GO`.
- Menus and HUD: `JB_MENU_GAMES`, `JB_MENU_SPECIAL`, `JB_MENU_WARDAY`, `JB_MENU_HNSDAY`, `JB_GAMES_MENU`,
  `JB_SPECIAL_MENU`, `JB_WM_REDLIGHT`, `JB_HUD_GAME_OUT_*`.
- Choices worth a reviewer's look: KOS per language (uk/ru "вбивати/убивать на месте", pl "do odstrzału",
  lv "šaut uz vietas", tr "görüldüğü yerde vurulur", es "matar a la vista", pt-BR "marcado para morrer",
  de "zum Abschuss frei", zh "格杀勿论"); Simon Says as the local game (pt-BR "O mestre mandou", red light
  "Batatinha frita 1, 2, 3"; pl "Szymon mówi"); a special day on the HUD replaces "(freeday)".
  Compiled (AMX Mod X 1.10, 0 errors/warnings); not yet run in a round with a real client.

Left (not ours, or data):
- Component labels and texts a map or mode config writes (a map's own shop items, NPC lines, a
  mystery box's `name=`): host content, shown as written; a mode can write `#KEY#`s there.
- Pub server's built-in vote name "Zombie Plague" (a mode name) and the "Condition Zero" fallback
  title (a game name).
- Weapon names (`AK47`, ammo types) and compass letters' layout in the strip stay as the game has them.
- Not checked in a full Battle Royale / Last Stand round on the bench (compiled, and the helpers
  run on a server: `ls_t`, `ls_keyed`/`ls_unkey`, `#KEY#` items, the new keys in en and a sample ua).
  A real-client check of the match HUD and Last Stand's right block in Cyrillic is still worth it
  (HUD messages show about 480 bytes: the team list and gates take about twice the bytes there).

Not ours to translate: gm_atmosphere's adverts (the host's own text in a config file), the
admin-written welcome/advert templates in gm_extras, mode/add-on/preset names from configs,
help.txt. Bot hints, logs, the server console and the app's events stay English.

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

## Menus that fit, config text (2026-12-02, after the PC check)

- `ls_menu_fit(menu, title, back, next, exit, maxper, extra)` (ls_lang.inc) counts every page the
  way AMX Mod X's newmenus draw it (checked against the PC's cut ru/uk pages: same byte where it
  stops) and shows fewer items a page until each page is at most 500 bytes. Fewer than 7: the menu
  is made again (`ls_menu_repack`) with blank lines after each page's items, so back/next/exit
  stay on 8/9/0 (PC recheck: players pressed 9 on a 5-a-page menu); the handle changes, so the
  helpers take the menu by reference and need the handler's name, and a handler must read an
  item's info, not count on its number (blank lines are items). It also wraps any run of text
  past 76 bytes at a word (the HL client draws each run between color codes or line breaks
  through an 80-byte buffer: JB_WM_REDLIGHT and GM_ADDONS_TITLE's second line were cut in ru/uk).
  `ls_menu_ready(menu, id, title, handler, maxper, exitkey, exitmode)` sets back/next/exit from
  GM_MENU_* and fits. gamemodes: every menu goes through `gm_menu()` (remembers title and
  handler) and `menu_nav()`; handlers reopen at `item / 7`. A menu with menu_addtext lines
  (presets) isn't made again. Not run on a server from the bench (compile only): check on the PC. Also fitted: gm_jail's warden, games,
  special-day and last-request menus, gm_components' shop, crate and NPC reply menus.
- The mode list shortens a description to what a line may take at 4 modes a page
  (`ls_utf8_shorten`, at a word, with "…"); still under 4 a page: names only.
- Mode descriptions and add-on names/descriptions: `GM_MODE_DESC_<ID>`, `GM_ADDON_NAME_<ID>`,
  `GM_ADDON_DESC_<ID>` (ls_cfg_text / ls_mode_desc: the config's own text for ids the dictionary
  doesn't know, nothing when the config has none). Used in the mode list, the add-ons menu and
  the /welcome page. The app shows the same words from `locales/<lang>/gameText.json`, written by
  scripts/i18n-game-to-app.py, which also checks that loner_en.txt matches modes.ini/addons.ini.
- Mode names and the built-in presets: `GM_MODE_NAME_<ID>`, `GM_PRESET_NAME_<ID>`, `GM_PRESET_DESC_<ID>`
  (2026-12-03). The app shows them (gameText.json `modeNames`, `presets`; checked against
  modes.ini / presets.ini); the plugins don't use them yet (they print g_ModeName / the preset's
  name as written). Per-player menus could use ls_cfg_text; messages to everyone (gm_print(0, ...),
  set_reload_note) would need the name looked up per player.
- gm_jail's top-left HUD steps aside (cleared) while the player has any menu open. The warden,
  games and special-day menus, and the Game Mode Menu's main page, close with 0: menus without
  pages get blank lines up to 9 and MEXIT_FORCE (ls_menu_fit).
- ru GM_MENU_PREV/NEXT are Предыдущая/Следующая (Back stays Назад); uk Попередня/Наступна;
  uk and tr now translate the Game Mode Menu (Меню режимів, Mod Menüsü), in the app too.
- Not done: adverts.ini (host text); in game, mode and preset names still show as modes.ini / presets.ini write them.

Server language (amx_language, the Game Mode Menu's match settings): its 38 choices are too long for
the SETTINGS table's fields, so the row says "@lang" and setting_choices() fills in LANG_VALUES /
LANG_LABELS (gamemodes.sma). Adding a language the game can draw: add its code and native name
there and to GMS_AMX_LANGUAGE_V in every loner_*.txt (same order), then run i18n-game-to-app.py.
