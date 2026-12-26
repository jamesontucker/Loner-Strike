# Translating Loner-Strike

Loner-Strike is written in US English, and that stays the source: every other language is
a translation of it, and anything not translated yet shows in English. There are four
places with text people read:

| Where | Files | Format |
|---|---|---|
| The app (and the phone panel) | `app/ui/src/locales/<lang>/*.json` | i18next JSON v4 |
| The Game Mode Studio's nodes | `app/ui/src/locales/<lang>/studio/nodes.json` | the same, keyed by node id |
| Messages the app's backend sends the app | `app/ui/src/locales/<lang>/server.json` | the same |
| In game: menus and chat from our plugins | `plugins/game/addons/amxmodx/data/lang/loner_<code>.txt` | AMX Mod X dictionary |
| Mode settings on the Rules page | the in-game dictionary's `GMS_*` lines, copied to `locales/<lang>/modeSettings.json` | generated |
| What bots say | `plugins/configs/gamemodes/botchat/<lang>/*.ini` (English: `botchat*.ini`) | bot chat lines (see Bot chat) |
| What bots understand | `plugins/configs/gamemodes/orders/<lang>.ini` | phrase table (see Bot chat) |

What the work on the system left to convert, and the plumbing notes, are in
[notes/I18N.md](notes/I18N.md).

## Adding a language

1. **The app.** Make `app/ui/src/locales/<lang>/` with a `_meta.json`:

   ```json
   { "name": "Українська", "english": "Ukrainian", "amxx": "ua" }
   ```

   `<lang>` is the BCP 47 code (`uk`, `lv`, `pt-BR`, `zh-CN`). `name` is what the language
   calls itself (the picker shows that). `dir: "rtl"` for Arabic, Hebrew or Persian.
   `amxx` is the code the game uses when it differs (below). `intl` is the locale for dates
   and numbers when the code alone would pick the wrong script or digits (`sr-Latn`,
   `fa-u-nu-latn`). `gameText` is `"none"` when the game can't draw the language at all and
   `"windows"` when only the Windows client can (CJK): those players get the game in English
   (notes/I18N-SCRIPTS.md).

   Then copy any of `locales/en/*.json` beside it and translate the values. Keys stay as
   they are; a file or key left out falls back to English. That's all: the language shows
   in Settings, App, Language on the next build, and Automatic picks it for people whose
   system is set to it.

2. **In game.** Copy `loner_en.txt` to `loner_<code>.txt` in the same folder, change the
   `[en]` line to `[<code>]` and translate the text after each `=`. UTF-8 without a byte
   order mark, and no comment lines (AMX Mod X rejects them). Keep lines short: chat
   stops at about 190 bytes (about 85 Cyrillic or 55 Chinese letters), menus at 512 per page. Players get it when their game's `lang` setting is that code (setinfo lang),
   with `amx_client_languages 1` (AMX Mod X's default). Play starts the game with
   `+setinfo lang <code>` for the language the app shows (on Automatic, the system's, or
   `en`), every time: the engine saves it in config.cfg, so the game follows the app back too.
   Menus that list config text (modes, add-ons, shop items) fit their pages to the 512
   bytes by themselves (`ls_menu_fit`), but shorter lines keep more on a page.

3. Run `python3 scripts/i18n-check.py <lang>` (placeholders, coverage) and `python3 scripts/i18n-langcheck.py <lang>` (English left in, another language's letters or script)
   : it shows how much is translated and fails
   on a text whose placeholders differ from English's.

### Bot chat

Bots type and understand every language above. Three things per language, all in
`plugins/configs/gamemodes/` (`<lang>` is the app's code: `de`, `pt-BR`, `uk`, `zh-CN`):

- **What bots say:** `botchat/<lang>/` holds a file per English `botchat*.ini`, same name, same
  `[sections]` and the same conditions before the `|`, the text written as a native pub player
  of that country would type it (not translated word for word; local slang, crude where the
  English is). A section or line a language doesn't have falls back to English. `botchat-user.ini` in
  the folder is the host's own lines (the app's Bot chat page; docs/bot-chat-style.md, "Your own
  lines"): never shipped, read last. UTF-8, up to
  100 characters and 180 bytes a line (the game's chat takes about 104 bytes of a bot's line, so a
  longer one is typed in two parts, split at a space). Check with `python3 scripts/botchat-lint.py --lang <lang>`.
- **How bots of that language type:** `botchat/<lang>/style.ini`: `[_laugh]` (their "lol"),
  `[_word]` ("bro"), `[_short]` text-speak (`спасибо=спс`), `[_city]` and `[_job_kid|teen|young|mid|old|elder]` (elder: the rare grandpa or grandma gamer, 72-88)
  (the made-up life a bot answers "where u from" with), `[_hobby]` (`wc3=варик`: Loner-Strike's 16 hobbies;
  a host's own hobbies are named in their `botchat-user.ini`, which Bot people › Hobbies writes, and theirs
  win) and `[_fmt]`
  (bits the plugin writes: `just_now`, `sec_ago` with `#`, `min`, `and`, `man`, `hs`...).
- **What bots understand:** `orders/<lang>.ini`: `phrase = english` lines that put what players
  type into the English the parser reads (orders, fun asks, "for 2 minutes" with `#` for the
  number, "guys", yes/no, questions, greetings, insults, distress), and a `[words]` section of
  words that tell the language apart. Phrases match whole words (Chinese anywhere), without
  diacritics too, longest first. Russian and Ukrainian list Latin translit as well. `en.ini`
  only has `[words]`.

The server's settings (Bots page, Talking): `gm_botlang` (auto = the app's language),
`gm_botlang_mix` (percent from elsewhere) and `gm_botlang_other`. A bot answers in the language
the person wrote in when it speaks it, else in its own or now and then broken English
(`gm_botchat_langs` shows who speaks what). `gm_botchat_selftest` has a few lines per language.
AI Conversation answers in the language the bot speaks: in a game, the person's when the bot speaks it
(above), told to the model as ` · lang <code>` on the `[card]` line; in the app (Career's Locker room,
co-op, Try it) the language the person wrote in, or the app's when the line doesn't tell ("gg", "ok").
Each model writes only the languages the catalog lists for it (`gm_ai_model_langs` in a game: Light
`en`; Full `en zh-CN de es pt-BR uk pl ru`); any other gets the written lines. Its reply keeps every
letter the game's chat draws (Latin with accents, Greek, Cyrillic, Chinese, Japanese, Korean); a reply
with emoji or a script the game can't draw (docs/notes/I18N-SCRIPTS.md) isn't used. A reply is checked
in its own language too: the tables' insults and kys lines put it in English for the filters, and a
reply in another language than the bot's is replaced by the written line. Said on the mic, it goes to
the voice in that language (gm_botvoice: the native voices speak en de es pt fr it ru zh ja ko); other
languages are typed. Outside English the model is shown a few of your `botchat/<lang>/` lines as earlier chat
(smartchat/examples.rs), so good, natural lines there make its replies better too; a reply it wasn't sure of is
dropped for the written line (stricter for Ukrainian and Polish, which the model writes less well).

### Rules for translators

- Keep `{{name}}` placeholders and `<tag>…</tag>` markup exactly (translate the words
  between the tags, move them where the sentence needs them). A lone `<name>` without a closing
  tag isn't markup: it's part of an example (`/report <name> <what happened>`), translate the word. In game, keep `%s`, `%d` and
  `^n` in the same order as English (AMX Mod X fills them by position).
- Plurals: English has `key_one` and `key_other`. Write the forms your language needs
  (`_one`, `_few`, `_many`, `_other` for Ukrainian; `_zero`, `_one`, `_other` for Latvian),
  following the CLDR plural rules. The app picks the form with `Intl.PluralRules`.
  Ordinals ("every 3rd wave") are `key_ordinal_one` / `_two` / `_few` / `_other` in English,
  picked by the ordinal rules (code: `t("key", { count: n, ordinal: true })`); a language without
  ordinal suffixes writes `key_ordinal_other` only.
- In game, a value with choices separated by `|` (`GMS_*_V`: `Off|On`) keeps the same number of
  choices in the same order; the checker counts them.
- Don't translate names: Loner-Strike, Counter-Strike, Condition Zero, map names, mode
  names that players type (de_dust2, `/rtv`), console commands and cvars.
- Match the app's voice: short, plain, friendly; say what happened and what to do.
- Longer text is fine, but buttons and tabs are tight: check them with the app open.

### Key names

Shortcut keys are written the way the player's keyboard labels them: `common:keyNames.*`
(Ctrl, Shift, Alt, Delete, Enter, Esc, Space, Page Up, the mouse buttons...). Translate them
to your keyboards' labels: German `Strg`, `Umschalt`, `Alt`, `Entf`, `Eingabe`; French `Ctrl`,
`Maj`, `Alt`, `Suppr`, `Entrée`; keep the English one where your keyboards print it. On a
Mac the app shows the symbols (⌘ ⌥ ⇧ ⌃) in every language. Shortcuts the app builds
(menus, tooltips, the shortcut lists) use these names by themselves; a key named inside a
sentence of another text ("Ctrl+Z undoes") is part of that text: write it your way there.

### Mode settings (the Rules page)

The Game Mode Menu's settings (Bot chatter: Normal, Minimal, Radio, Off; Spawn protection;
Welcome screen...) are shown in game and on the app's Rules page. They're translated once, in
the game's dictionary: `GMS_<CVAR>` is a setting's name and `GMS_<CVAR>_V` its choices,
separated by `|` (same number, same order as English). The English is gamemodes.sma's
SETTINGS table, mirrored in `loner_en.txt`.

`python3 scripts/i18n-game-to-app.py` copies them into the app as
`locales/<lang>/modeSettings.json` (`{ "<cvar>": { "name", "options": { "0": ... } } }`), for
each `loner_<amxx>.txt` whose code a locale's `_meta.json` names in `"amxx"`. Run it after
changing a `GMS_*` line (`--check` fails when a file is out of date or `loner_en.txt` no
longer matches the plugin's table). Don't edit modeSettings.json by hand, and don't copy it
when adding a language: it's written from the game file. The Rules page shows each setting by
its cvar from there, and the game's own text when a language has none.

### The Game Mode Studio's nodes

The Studio's ~660 nodes (titles, help, pins, settings, choices) are a catalog of their own,
`app/ui/src/locales/<lang>/studio/nodes.json`, keyed by node id ("." in an id is "~":
`event~round_started`). The English source is `locales/en/studio/nodes.json`, written by
`python3 scripts/i18n-studio-nodes.py` from the node files (run it after the nodes change;
`--check` says when it's out of date). Translate the values; keep the ids. A node or field a
language leaves out shows in English. Saved modes and the generated plugin only use ids, so
a translation never changes what a mode does. Any other text that names a node (studio,
toolsCommon: quick add, shortcuts, drop hints) uses the title your nodes.json gives it. Category names are in the studio catalog
(`studio:palette.category.*`).

### A creator's own mode (Game Mode Studio)

A Studio mode's player-facing text (chat, HUD and big HUD text, menus, the info window, votes,
countdowns, NPC lines, kick reasons) can be written in other languages in the mode's details,
Translations. The graph keeps them (`translations`: AMX Mod X code -> English -> text,
tools/studio/texts.rs); installing the mode writes `data/lang/studio_<mode>.txt` (`[en]` plus one
section per language, keys `LSG_<MODE>_<hash>`), and the plugin formats each translated text with
`%L` for the player who reads it, so a message to everyone goes to each player in their language.
Untranslated text, a language a player's game doesn't have, or a server without the file: English.
Languages: the Server language list's (gamemodes.sma LANG_VALUES), the ones the game can draw. Text
built at run time (Format Text, variables) isn't translated. Export for any server takes the file
along. There's no machine suggestion: the app has no local translation tool.

## Quality: translate meaning, then validate twice

Every language ships as a finished translation: there is no "draft" mark. Quality comes
from how it's written and checked:

- **Translate meaning in context, never word for word.** Read the namespace's context note
  first (`docs/i18n-context/<namespace>.md`: what the page is for, what each ambiguous
  word means there; "Play" starts a match, "round" is a CS round). Write what a CS player
  in that language would expect to read on that button or in that sentence.
- **Gaming tone.** Keep the terms players actually use (bomb, AWP, de_dust2, clutch, eco,
  frag, if that's what the community says) and follow the language's glossary
  (`docs/i18n-glossary/<lang>.md`) so the same thing is called the same everywhere.
- **Two separate validators** go over each language afterwards (does it make sense, does it
  read naturally, is it consistent with the glossary, are placeholders and markup intact),
  and their findings are fixed before it ships.
- **Players' reports** after release are fixed like any bug.

## For developers

### In the app

```tsx
import { useT, tr, Trans, serverText } from "../i18n";

const { t } = useT("settings");                    // this file's namespace
t("updates.title")                                  // settings:updates.title
t("common:actions.cancel")                          // another namespace
t("updates.available", { version })                // "Version {{version}} is available."
t("backup.hoursAgo", { count: h })                  // backup.hoursAgo_one / _other
<Trans t={t} k="game.notFoundAsk" components={{ pick: <BusyButton … /> }} />
tr("settings:unreachable")                          // outside components, at call time
toast(serverText(reply), true)                      // a message from the backend
```

- One namespace per page or area (`nav`, `play`, `settings`, ...), shared words in
  `common`. Keys are nested camelCase by section, saying what the text is for, not what it
  says.
- Never build sentences from pieces (`"Switch to " + name`): one key with a placeholder, so
  translators can move the name. Variants (`(not set up)`, Mac vs Windows) are separate keys.
- Never call `tr()` at module load (a constant): the language isn't known yet and it won't
  change with the language. Store keys in constants and translate when rendering.
- Don't compare text to decide things (`if (error.startsWith("No game"))`): compare keys.
- Numbers and dates: `fmtNumber`, `fmtDate`.
- `python3 scripts/us-english-check.py` checks the English files only.

### Messages from the backend (Rust)

The backend still sends English in `error` (the log, the MCP tools and older panels read
it), and for converted messages adds `error_key` and `error_args`:

```rust
use crate::i18n::Msg;
return fail(Msg::new("prefs.openLinkFailed", "Couldn't open the link ({{reason}}).").arg("reason", e));
// a reply that isn't only an error: msg.put(&mut reply, "error")
```

The key and the English are literals in the call; `python3 scripts/i18n-rust.py` collects
them into `locales/en/server.json` (`--check` fails when it's out of date). The panel's
`serverText(reply)` translates by key and falls back to the English. Values passed with
`.arg()` must not be English words that would need translating themselves (pass a key the
UI translates instead). Code that passes errors as `String` keeps working: `Msg` turns
into its English text, so a function can move to `Result<T, Msg>` one at a time.

Most messages are written as a drop-in String, where a `format!` was:

```rust
Err(Msg::new("servers.portInUse", "Port {{port}} is already used.").arg("port", &p).en())
```

The key travels as English text, and the reply middleware (`i18n::annotate`, run by
`diagnostics::log_errors`) recognizes it against the templates in server.json and adds
`<field>_key`/`<field>_args` to the fields `error`, `message`, `note`, `warning`, `detail`,
`label`, `reason`, `hint`, `why`, `summary`, `title`, `help`, `text`, `tip`, `about`, `fix`,
`how`, `desc`, `headline`, `caption`, `line` (at any depth), and `<field>_keys`/`<field>_args`
(one entry per item, null when unknown) to the lists `notes`, `warnings`, `errors`, `hints`,
`tips`, `reasons`, `problems`, `lines`, `insights`. The middleware only reads replies up to
64 KB: a route whose reply can be bigger calls `crate::i18n::annotate` on it itself. The whole
string must be one message: a summary glued from sentences goes out as a list of whole
messages instead (`navs::put_list`, `lines`), and a plural's one-form without `{{count}}`
gets count 1 from annotate. In the panel:
`serverText(reply, "message")`. Don't compare backend English in the UI; compare the key
(`state.reason_key === "game.offline"`).

Counts are plural messages, never a suffix added in code (`file{}` with `"s"`):

```rust
Msg::plural("doctor.filesCopied", "Copied {{count}} file into {{game}}.", "Copied {{count}} files into {{game}}.")
    .count(n).arg("game", &game).en()
```

`.count(n)` fills `{{count}}` and picks the English form. server.json gets `key_one` and
`key_other`; a translation adds the forms its language needs (`_few`, `_many`), and the
args carry `count` as a number so the panel picks the form.

A variant (on CrossOver, with or without a reason, Mac or Linux) is a message of its own,
not an English piece passed in as a value: values are names, paths, numbers and outside
error text. Name placeholders for what they hold (`{{path}}`, `{{port}}`, `{{reason}}`
for an error's text, `{{details}}` for a program's output), and keys for what the message
is about (`servers.portInUse`, not the first words of the English).

Setup's notes start with the game's name; they're sent as `setup.noteForGame`
("{{game}}: {{note}}") with the note's own key in `note_key`/`note_args`, which
`serverText` translates too (any value with `<name>_key` beside it is translated first).

### In game (AMX Mod X)

See [notes/I18N-plugins.md](notes/I18N-plugins.md) for the dictionary layout, the helper
in `ls_lang.inc`, per-player language, the language code table, the plugins still to
convert, and the bot chat design.

### Testing layout: the pseudo-locale

`[Ƥšéûđö Éñĝļîšĥ]` (code `en-XA`) is in the language list in development builds, or in a
release after running `localStorage.setItem("ls.pseudo", "1")` in the web inspector. It
shows English with accents and about 40% longer, in brackets: text without brackets isn't
translatable yet, text cut off or overflowing will be in German or Russian too.

## Scripts other than Latin

- **The app** bundles its fonts. In English, titles use the Counter-Strike font, which has
  English letters only; in every other language headings use Play Bold (Latin with
  diacritics incl. Latvian, Cyrillic, Greek; `public/fonts/play-bold.ttf`, OFL, the original
  file since 'Play' is a Reserved Font Name), while names (the logo, maps) keep the
  Counter-Strike font. Body text is Barlow (Latin only) with Roboto Condensed for Cyrillic
  and Greek (only those subsets, fetched when a page has such letters). Other scripts (Chinese,
  Japanese, Korean, Georgian, Armenian, Thai, Devanagari, Arabic, Hebrew) use the system's UI
  font for the script, listed per language in styles.css (`html:lang(..) { --text }`), with
  headings in the same font bold; Georgian, Armenian, Thai and Devanagari also have a bundled
  Noto subset as the last fallback (a Linux without them). Details: notes/I18N-SCRIPTS.md.
  Checked 2026-12-05 in Chromium and WebKit with sample text in all ten batch 2/3 languages.
- **Right to left**: `_meta.json`'s `dir: "rtl"` sets `<html dir="rtl">`. The app's
  stylesheets use logical properties (`margin-inline-start`, `inset-inline-end`,
  `text-align: start`), so the layout mirrors by itself; write new CSS that way too (never
  `margin-left`, `left:` or `text-align: left` for layout). The few things drawn with a
  physical side have `[dir="rtl"]` rules at the end of `styles.css` (select arrows, the radio's
  volume, folded carets). Play icons and the play triangle don't flip (they don't in RTL apps
  either); switches and sliders do. Menus open from the button's right edge (menu.tsx). Names
  people typed (players, servers, maps, mode descriptions from the game) go in `<bdi>` so an
  English name keeps its order in Arabic text (`[LS] Dozer`, not `Dozer [LS]`); code, cvars,
  `.mono` and the console stay left to right; inputs take the direction of what's typed. The
  Tools pages (3D views, node graphs, the code editor) keep a left-to-right layout, but their
  text runs per paragraph in its own direction. Arrows inside translated text (→, ›) are the
  translator's to turn around (← in Arabic, Persian, Hebrew). Test with the RTL pseudo-locale
  (`[RTL پسودو]`, code `en-XB`: English written with Arabic letters, so it mixes with numbers
  and names like a real translation) and `app/ui/scripts/i18n-shots.mjs`. Known gaps are listed
  in notes/I18N.md (RTL).
- **In game**, the Steam version of Half-Life (since 2013) shows UTF-8 chat, menus and HUD
  text with the system fonts, so Cyrillic and Latin with diacritics (Latvian ā č ē ģ ī ķ ļ
  ņ š ū ž) work there. To check before shipping a language: the chat, a menu (`/menu`), a
  HUD message and a long line (AMX Mod X cuts by bytes, and a Cyrillic letter is 2 bytes,
  so lines get half as long). The client can't draw Arabic, Persian, Hebrew (no bidi, no
  joining), Thai, Devanagari (no shaping), Georgian or Armenian (no glyphs), and the Linux client
  no CJK: those players get the game in English while the app stays translated
  (`gameText` in `_meta.json`; notes/I18N-SCRIPTS.md).
- **Setup writes configs/gamemodes as Latin-1**, so text there can't be Cyrillic or CJK:
  translations go in `data/lang` (copied byte for byte), never in the .ini configs.

## Weblate or Crowdin (later)

Nothing is set up yet. What either would need:

- **The repo**, read and write: they open pull requests with translations (Weblate can push
  to a branch; Crowdin's GitHub integration opens a PR on `l10n_*` branches).
- **Components**, one per file pattern:
  - app: `app/ui/src/locales/*/<namespace>.json`, format "i18next JSON v4", source `en`.
    One component per namespace (`common`, `nav`, `play`, `settings`, `server`, ...).
  - `_meta.json` is not a translation file: leave it out (the `!**/_meta.json` filter).
  - the Studio's nodes: `app/ui/src/locales/*/studio/nodes.json`, the same format, source
    `en` (generated: never edit the English one by hand).
  - in game: `plugins/game/addons/amxmodx/data/lang/loner_*.txt`. Neither tool reads AMX
    Mod X dictionaries; a small script converting them to and from a JSON file per
    language (`KEY = text` lines are a flat key/value map) would make them a normal
    component.
- **Language codes**: the app's folders use BCP 47 (`pt-BR`); the AMX Mod X file names use
  its codes, mapped in `_meta.json` (`amxx`).
- **Review workflow**: both have "needs review" / "approved" per string; that can carry the
  validators' and players' fixes. The context notes (`docs/i18n-context/`) can be loaded as
  string descriptions (Weblate: "Explanation"; Crowdin: "Context").
- **A free plan for open source**: Hosted Weblate has a free Libre plan for GPL projects,
  Crowdin an open source plan; both need a public repo and an application.
- **Glossary**: CS terms that stay English in most communities (bomb site, AWP, clutch,
  eco) are worth a shared glossary there.
