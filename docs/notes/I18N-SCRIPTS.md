# Scripts in game and in the app (batch 2 and 3, 2026-12)

What the Counter-Strike 1.6 client (Steam, the 25th anniversary build) can draw for the ten
languages of batches 2 and 3, and what Loner-Strike does about the ones it can't. Batch 1 and
the first nine languages are Latin, Cyrillic, Greek or Simplified Chinese: see I18N-plugins.md.

## Short answer

| Language | Script | In game, Windows | In game, Linux client | Decision for in-game text |
|---|---|---|---|---|
| Traditional Chinese `zh-TW` (`tw`) | Han | shows (Valve ships the client in Traditional Chinese) | blank or boxes (#3622, #1269) | translated; Linux players get English |
| Japanese `ja` (`jp`) | kana + kanji | shows, like Chinese (same CJK fonts); typing with the IME can crash (#2695) | blank or boxes | translated; Linux players get English |
| Korean `ko` (`ko`) | Hangul | shows (Valve ships the client in Korean) | blank or boxes | translated; Linux players get English |
| Georgian `ka` (`ka`) | Georgian | boxes (#957) | boxes (#957) | English in game |
| Armenian `hy` (`hy`) | Armenian | boxes (#957) | boxes (#957) | English in game |
| Thai `th` (`th`) | Thai | failed (#957); marks wouldn't stack even with glyphs | failed | English in game |
| Hindi `hi` (`hi`) | Devanagari | failed (#957); no conjuncts or vowel reordering | failed | English in game |
| Persian `fa` (`fa`) | Arabic script, RTL | reversed and unjoined (#2507, open) | same | English in game |
| Arabic `ar` (`ar`) | Arabic, RTL | reversed and unjoined (#2507, open) | same | English in game |
| Hebrew `he` (`he`) | Hebrew, RTL | reversed (#2507) | same | English in game |

The app (Tauri: WebView2 on Windows, WKWebView on the Mac, WebKitGTK on Linux) shows all ten
properly, with system fonts and a few bundled ones (below). Only the text the game draws (chat,
center and HUD messages, AMX Mod X menus) falls back.

The Mac runs the Windows client under CrossOver, so it draws what Windows draws as far as the
bottle's fonts go: CJK needs a CJK font in the bottle (Wine's font fallback). Not checked yet;
see "To check" below.

## What the client does with text

- Since the 2013 Steam update the client takes UTF-8 for chat, HUD messages, center prints and
  menus and draws them with system TrueType fonts through VGUI2 (Tahoma, Verdana; Arial and
  Trebuchet in the HL25 schemes). That's why Cyrillic, Latvian and Chinese work (I18N-plugins.md
  bench test, players' reports).
- It draws a string one character at a time from a glyph cache: no text shaping (no
  HarfBuzz/Uniscribe/CoreText layout) and no bidi algorithm. So:
  - **Right to left** comes out in memory order, left to right: Hebrew reads backwards, Arabic and
    Persian backwards and with every letter in its isolated form (not joined). Reported in
    #2507 (2019, chat and VGUI menus, Arabic/Persian; Hebrew added 2021), still open, no Valve
    reply. Pre-reversing the text in the plugin would fix plain Hebrew lines but breaks with
    numbers, names and line wrapping, and doesn't join Arabic letters: not worth it.
  - **Thai** puts vowel signs and tone marks above and below the consonant (ที่, น้ำ): drawn one
    by one, the marks don't stack or move up over a vowel sign, and with zero-width glyphs they
    can land on the next letter. In the 2013 test (#957) Thai didn't render at all.
  - **Devanagari** needs shaping: ि is typed after the consonant but drawn before it, and
    consonant clusters (क्ष, स्ट्र) become conjunct glyphs. Without shaping it's unreadable even
    with the glyphs. Failed in #957.
  - **Georgian and Armenian** need no shaping (simple left-to-right alphabets); they failed in
    #957 for missing glyphs: the fonts the client uses (Tahoma, Verdana, Arial) have neither
    script, and the client doesn't fall back to a font that does. HL25 kept the system-font
    approach and its fallback list (#3474: non-English text switches to a "safer" fallback font,
    Tahoma), so this is very likely unchanged, but nobody has re-reported it since 2013.
- **CJK on Windows** works: Valve ships the client's own text in Simplified and Traditional
  Chinese and Korean (#3457 compares the HL25 tchinese and koreana menus), and the Chinese CS 1.6
  scene uses Chinese chat and AMX Mod X menus on Steam servers. Japanese uses the same CJK font
  path (Windows links Japanese fonts like the Chinese ones); typing Japanese can crash with the
  IME on (#2695), which concerns players typing, not our text.
- **CJK on the Linux client** shows boxes (2013, #1269) or, since HL25, nothing at all (#3622,
  2023, reports through 2026-10; fontconfig aliases to Noto CJK stopped helping with HL25). The
  console also drops some CJK characters on both systems (#3159), which doesn't affect chat.
- Byte budgets (AMX Mod X counts bytes; I18N-plugins.md): a CJK, Thai, Devanagari or Georgian
  letter is 3 bytes in UTF-8, Armenian, Hebrew and Arabic 2. Chat stops at ~190 bytes (~55 CJK
  characters), a menu page at 512 bytes; `ls_chat_split` and `ls_menu_fit` already handle it.

Sources (read 2026-12-05):
- ValveSoftware/halflife #957 "UTF8 support/rendering issue" (2013, open): a test list where
  Georgian, Armenian, Hindi, Marathi, Thai, Persian, Arabic, Hebrew and others fail to render.
- #2507 "Right-To-Left languages not displayed properly (Arabic/Persian..)" (2019, open):
  "Characters in game are written Left-to-right and they're not connected with each other. This
  happens in chat and in VGUI menus"; Hebrew "writes it in reverse" (2021).
- #1269 "No chinese characters, only squares" (Linux, 2013): Valve: "Counter-Strike and CZ
  should have full Chinese support"; 2024 and 2026 comments: Linux now shows nothing.
- #3622 "[HL25] Still unable to render Chinese glyphs on Linux" (2023, open, reports to 2026-10).
- #3159 "Console problems in displaying some Chinese characters" (chat list fine, console drops
  characters; Windows and Linux).
- #3474 "[HL25] Wrong font in non-English localizations" (the fallback font for non-Latin text).
- #3457 "[HL25] Missing Chinese and Korean translations" (the client ships in tchinese/koreana).
- #2695 "Japanese IME crashes the game".
- AlliedModders threads didn't add anything newer for these scripts (searched); the CJK servers'
  practice is the evidence for Chinese on Windows.

## A bot's line through the game's say (bench, 2026-12-16)

What the server sends a real client (a Linux test machine, ReHLDS + the c13 brain, AMX Mod X 1.10, standin.py
as the player; the SayText messages it was sent, read with register_message):

- A bot's chat goes through Host_Say -> SendSayMessage, which puts it in a 128-byte buffer after its format
  ("#Cstrike_Chat_All" 17 bytes, "#Cstrike_Chat_AllDead" 21): 108 bytes of text alive, 104 dead (fewer in team
  chat with a place name: Condition Zero, location_area_info 2+), cut byte by byte.
- A line cut on a letter's edge arrives shortened (a 123-byte Chinese line: 108 bytes, whole UTF-8). A line
  whose cut falls inside a letter (169-byte Russian, 121-byte Polish/German, 125-byte Cyrillic, 127-byte
  Chinese): with the stand-in on a team every one arrived ending in half a letter (not valid UTF-8, so what the
  client draws at the end isn't defined); with the stand-in still unassigned none of them arrived at all (the
  edge-cut and short ones did).
- A 4-byte character (emoji) is taken out by the server ("nice 🔥 shot" arrives as "nice  shot"); Korean
  jamo and syllables (ㅋㅋㅋ 잘했어) arrive as they are.
- A player's second line within 0.66 s is dropped (Host_Say's flood check).

So gm_botchat types a bot's line in parts that fit (bot_type: split at a space, or between Chinese and
Japanese letters; the next part 0.75 s later, and a bot's next line waits 0.7 s after its last), and the AI
reply cleaners keep to what the chat draws (game_char in gm_botchat, shown() in smartchat/reply.rs).

## The fallback: the app translated, the game in English

A language's `_meta.json` says what the game can do with it (`gameText`, app/ui/src/i18n):

- `"none"`: the game can't draw it anywhere. ar, fa, he, th, hi, ka, hy.
- `"windows"`: the Windows client draws it (the Mac's CrossOver client too), the Linux client
  doesn't. zh-TW, ja, ko, and zh-CN (the same Linux bug).
- unset: everywhere (Latin, Cyrillic, Greek).

How it's applied:

1. **Play** (`gameLanguage()` in i18n/index.ts) sends the game `setinfo lang en` instead of the
   language's code when `gameDraws()` says no for this machine (Linux is read from the web view's
   user agent). The app stays in the picked language. Settings, App, Language shows a line under
   the picker when that happens ("The game itself shows its text in English...").
2. **The plugins** (plugins/scripting/include/ls_lang.inc), for someone who typed
   `setinfo lang ar` themselves or joins a dedicated server from another app:
   - `ls_lang_no_game_text(code)` lists ar fa he iw hi th ka hy;
   - `ls_register_dictionaries()` doesn't load `loner_<code>.txt` for them;
   - `ls_lang_of()` reads English for them (plural forms, `ls_pkey`);
   - gamemodes.sma's `client_putinserver` / `client_infochanged` call `ls_fix_game_lang(id)`,
     which sets the player's server-side `lang` to `en`, so AMX Mod X's `%L` gives English and
     not the server's `amx_language` (the default fallback for a language without a dictionary).
   The Linux-only CJK case can't be seen from the server (it doesn't know the client's system),
   so that one is the app's job (1.).
3. **Bots** speak by `gm_botlang`; auto follows the host's game language, which is `en` for
   these (and `jp`/`ko`/`tw`, which have no bot chat yet, fall back to amx_language as before).

The translators of a `"none"` language still write `loner_<code>.txt`, but only the keys the
app reads from it: the Rules page's setting names (`GMS_*`) and the mode, add-on and preset texts
(`GM_MODE_DESC_*`, `GM_ADDON_NAME_*`, `GM_ADDON_DESC_*`, `GM_PRESET_NAME_*`, `GM_PRESET_DESC_*`),
which `scripts/i18n-game-to-app.py` copies into the app. The rest of the in-game text isn't
needed (i18n-check shows low game coverage for them; that's expected).

To change a decision (say Georgian shows after all): remove the code from
`ls_lang_no_game_text` and the `gameText` line from `_meta.json`, translate the rest of
`loner_<code>.txt`.

## To check with a real client

On a Windows PC with the Steam client (and once on the Mac's CrossOver, and the Linux client),
join a local server with the test plugin from I18N-plugins.md's bench and `setinfo lang <code>`,
or just `say` these lines:

- ka `ბოტები შეუერთდნენ თამაშს` (should be boxes: if it shows, ka can go back in)
- hy `Բոտերը միացան խաղին` (same)
- th `บอทเข้าร่วมเกมแล้ว ที่นี่น้ำ` (glyphs, and whether ที่ น้ำ stack)
- hi `बॉट्स खेल में शामिल हो गए क्षेत्र सिंह` (ि placement, क्ष)
- he `הבוטים הצטרפו למשחק`, ar `انضمت الروبوتات`, fa `ربات‌ها وارد شدند` (reversed? joined?)
- zh-TW `機器人已加入遊戲`, ja `ボットがゲームに参加しました`, ko `봇이 게임에 참가했습니다`
  in chat, a `/menu` page and a HUD message (Windows: expected fine; CrossOver: unknown; Linux:
  expected blank).

Write the results here and change `gameText` / the plugin list to match.

## The app

- **Fonts** (styles.css, after the heading rules): per language a `--text` list: Barlow for Latin
  letters and digits (the app's look), then the platform's UI font for the script: macOS (SF
  Georgian/Armenian/Arabic/Hebrew, Sukhumvit Set/Thonburi, Kohinoor Devanagari, Hiragino, Apple SD
  Gothic Neo, PingFang), Windows (Segoe UI, Sylfaen, Leelawadee UI, Nirmala UI, Yu Gothic UI/Meiryo
  UI, Malgun Gothic, Microsoft JhengHei/YaHei, Tahoma), then the Noto families desktop Linux ships
  (Ubuntu's testbench has DejaVu for Georgian, Armenian, Arabic, Hebrew; Garuda/Loma for Thai;
  Gargi for Devanagari; Noto CJK). Headings use the same list in bold (Play would mix fonts letter
  by letter).
- **Bundled** (public/fonts, OFL-Noto.txt): Noto Sans Georgian, Armenian, Thai and Devanagari,
  variable weight, script subsets only (27-121 KB each, 216 KB together), last in their lists: a
  Linux without those scripts (a minimal Arch) still gets a matching sans. They load only when a
  page shows such letters and no font earlier in the list has them. CJK isn't bundled (megabytes
  even subset); a Linux user reading CJK has Noto CJK or WenQuanYi, and if not, the system
  fallback still draws something.
- Checked 2026-12-05 in Chromium and WebKit (Playwright, macOS): every script renders with the
  stacks above, Thai marks stack, Devanagari conjuncts form, Arabic joins, an IP address and
  `de_dust2` stay in one piece inside Arabic, Persian and Hebrew sentences.
- **Right to left**: see TRANSLATING.md and I18N.md (RTL). Screenshots: `node
  scripts/i18n-shots.mjs <dir> en-XB` in app/ui with vite running (the RTL pseudo-locale writes
  English with Arabic letters).
- Dates and numbers: Persian uses `"intl": "fa-u-nu-latn"` (the Persian calendar, Latin digits,
  so a date matches the counts, ports and addresses around it); Arabic's default is Latin digits
  already; Thai shows Buddhist-era years (2569), which is what Thai users expect; Hindi groups
  digits Indian style (12,34,567).
