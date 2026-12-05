# Brief for translation agents

You translate part of Loner-Strike into one language. Loner-Strike is a desktop app (and its
in-game plugins) for Counter-Strike 1.6 and Condition Zero: it sets the game up with bots
that play like people, community game modes, servers, and tools (map editor, Game Mode
Studio). Its users are CS 1.6 players, many of them in Eastern Europe, Turkey, Latin America
and Asia. US English is the source.

Read first: `docs/TRANSLATING.md` (rules), the context note of every namespace you translate
(`docs/i18n-context/<namespace>.md`), and your language's glossary
(`docs/i18n-glossary/<lang>.md`; the first agent of a language writes it).

## How to write it

- Final quality, not a draft. Translate meaning in context, never word for word: read the
  context note, look at the code where a key is used when it's unclear (grep the key), and
  write what a CS player of that language expects to read on that button or in that toast.
- Gaming tone: friendly, short, direct; the words the community actually uses. Keep CS terms
  players keep in English or transliterate (bomb, AWP, de_dust2, clutch, eco, frag, rush, camp,
  CT/T) the way the glossary says. Don't translate names: Loner-Strike, Counter-Strike,
  Condition Zero, Steam, CrossOver, AMX Mod X, ReGameDLL, GameBanana, Discord, map names,
  console commands, cvars, file names, key names in `{{...}}`.
- Same thing, same word: follow the glossary; add to it when you settle a new term.
- Placeholders `{{name}}` and markup `<tag>…</tag>`, `<br/>` stay exactly; move them where the
  sentence needs them. In game, `%s %d %i %f %L` keep their order; `^n`, `^1..^4`, `\y \r \w \d`
  stay. No comment lines in the game file.
- Plurals: write the forms your language needs (CLDR): `key_one`, `key_few`, `key_many`,
  `key_other` (uk, ru, pl: one/few/many/other; lv: zero/one/other; zh/tr: other only;
  de/es/pt-BR: one/other, es/pt-BR also many). Ordinals (`key_ordinal_*`) the same way.
- Length: buttons, tabs, sidebar items and menu items are tight; keep them short. In game,
  chat lines stop at ~190 bytes (Cyrillic and CJK letters are 2-3 bytes), toasts at 128
  bytes, a menu page at 512 bytes.
- Typography of your language (quotes „…“ « » 「」, non-breaking spaces before : ? ! in
  French-like conventions if your language uses them, decimal commas), US English spelling
  rules don't apply to you.

## Files

- App: `app/ui/src/locales/<lang>/<namespace>.json`, same nested keys as
  `app/ui/src/locales/en/<namespace>.json` (plural keys per your language). Write valid JSON,
  UTF-8, 2-space indent, keys in the English order.
- Language file: `app/ui/src/locales/<lang>/_meta.json` = `{"name": "<own name>", "english":
  "<English name>", "amxx": "<code>"}` (only the first agent of a language).
- In game: `plugins/game/addons/amxmodx/data/lang/loner_<amxx>.txt`: copy `loner_en.txt`'s
  layout, first line `[<amxx>]`, then `KEY = text` for every key, UTF-8 without BOM.
- Mode setting names (Rules page): only in the game file (`GMS_<CVAR>` name, `GMS_<CVAR>_V`
  choices); `locales/<lang>/modeSettings.json` is generated from it by
  `python3 scripts/i18n-game-to-app.py` (run it after writing the game file; never edit or copy
  modeSettings.json by hand).
- Studio nodes: `app/ui/src/locales/<lang>/studio/nodes.json`, same shape as
  `app/ui/src/locales/en/studio/nodes.json` (the English template); merge your part into the
  file with a small script (read, add your ids, write) since several parts go into one file.

Codes: Ukrainian `uk` (amxx `ua`), Russian `ru` (`ru`), Brazilian Portuguese `pt-BR` (`bp`),
Polish `pl` (`pl`), Turkish `tr` (`tr`), Spanish `es` (`es`), German `de` (`de`), Latvian `lv`
(`lv`), Simplified Chinese `zh-CN` (`cn`). Batch 1 (2026-12): Romanian `ro`, Bulgarian `bg`, Serbian
`sr` (Latin script), Croatian `hr`, Czech `cs` (`cz`), Slovak `sk`, Hungarian `hu`, Lithuanian `lt`,
French `fr`, Italian `it`, Portuguese (Portugal) `pt-PT` (`pt`), Kazakh `kk` (`kz`), Azerbaijani `az`,
Uzbek `uz` (Latin; o‘ g‘ with ‘ U+2018), Vietnamese `vi`, Indonesian `id`, Mongolian `mn` (Cyrillic),
Greek `el` (`gr`), Dutch `nl`, Swedish `sv`, Finnish `fi`, Estonian `et`, Belarusian `be`,
Filipino `fil` (`tl`), Malay `ms`.

## Check and commit

- `python3 scripts/i18n-check.py <lang>` must show no PROBLEM lines for your files (coverage
  of your namespaces 100%).
- Work in batches: write a namespace, check, move on. Don't load huge English files whole
  into your reply; read them in parts.
- Commit only your files: `git add <your files> && git commit -m "i18n(<lang>): <what>"`;
  if git says index.lock exists, wait a few seconds and retry. No Co-Authored-By. Never push.
- Temporary files: use your own folder, e.g. `mktemp -d` or a path with your language code and namespace in it (`/tmp/claude-501/.../i18n-<lang>-<ns>/`). Other translators run at the same time; never reuse generic names like `part1.json`.
- Light work only on this Mac: no builds needed (JSON only); never `rm -r`.
- Report in 3 lines: files written, glossary terms added, anything in the English that was
  unclear or seemed wrong (don't change the English yourself).
