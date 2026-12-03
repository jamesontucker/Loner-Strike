# Visual QA of the translations: Tools

Part of the [visual QA](I18N-QA.md). Every Tools page in the 12 languages (en, en-XA, en-XB,
uk, ru, pt-BR, de, zh-CN, tr, es, pl, lv) at 1440×900 and 1024×768.

How: tools-dev.html on a Vite dev server with the API stubbed in Playwright (plausible data for
every route the pages call: maps, doctor report, simulator report and options, callouts and
navfix navs, overview info, people, crosshair config, creatures and waves, plugins, demos,
WADs and models, Community browse/library/mine, Studio graphs (Gun Game Lite and Infection),
history and requirements, and the editor's document: a box brush, two entities, an FGD,
textures, content, checks, budget, history), the 3D views on views/tools/mock.ts (the test
room). The editor's menus, panels and dialogs were opened with its own commands (runCommand),
the Studio's inspector, table editor and versions through its store and buttons. The app
sidebar's tool list was checked on index.html. After each screen settled: the automatic layout
check (clipped text without a title, page overflow, controls wrapping compared with English,
overlapping siblings), then screenshots looked at by eye (every page in en-XA, en-XB, de and
zh-CN at 1024, the flagged screens in every language).

Phone (390): Tools is not on a phone (the sidebar has no Tools on a phone and Community's
library is not asked for there), so every cell's third status is "n/a".

Cells: 1440 1024 390. "fixed": broken before, fixed in this round (checked after).
"OPEN": still off, see the list. Pseudo-locales show their state after the fixes too.

Not rendered without the Rust tools dev server (noted as "needs tools-dev"): the Replay
viewer itself (a recording's trace), the Map simulator while running, the Plugin Studio's
compiler output with real diagnostics, Community item pages (GameBanana details) and the
publish steps after picking a map, the model viewer's 3D model (Textures & models › Models
shows its error card), and the creature model preview. Their start pages, lists and empty or
error states are in the table.

## Pages × languages

| Page | en | en-XA | en-XB | uk | ru | pt-BR | de | zh-CN | tr | es | pl | lv |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Tools home (cards) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| App sidebar tool list | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map viewer (pick, view, keys) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Replay (start, empty) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map doctor (pick, report, error) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map simulator (start, map, report) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Nav fixer (pick, map) | ok ok n/a | ok OPEN n/a | ok ok n/a | ok fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Callouts (pick, map) | ok ok n/a | ok OPEN n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Radar maker (pick, map) | ok ok n/a | ok OPEN n/a | ok ok n/a | ok fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Crosshair & config (5 tabs) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Bot people (4 tabs) | ok ok n/a | ok ok n/a | ok ok n/a | fixed fixed n/a | fixed fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Spray maker | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | fixed fixed n/a | fixed fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Creature Studio (types, waves) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Plugin Studio (list, file) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Textures & models (3 tabs) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Demos (list, detail, error) | ok ok n/a | OPEN OPEN n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Community: browse / installed / publish / yours | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map editor: start, workspace, menus | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map editor: panels (12) | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Map editor: dialogs, palette, tour | ok ok n/a | ok fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Studio: start, tour | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Studio: canvas, inspector, palette, node help | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | fixed fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |
| Studio: results, versions, table, More, delete | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | fixed fixed n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a | ok ok n/a |

## Issues

Fixed (each checked with screenshots after; English compared pixel by pixel before and after
on the same screens: no change apart from animated spinners and the 3D view):

1. Radar maker and Nav fixer, side panel, uk (and other long labels) at 1024: a row with a name
   and a segmented pick (Turn / Поворот, Colors / Кольори) squeezed the name to a few letters
   and clipped the pick's first option. tools.css: in languages other than English the row is
   a wrapping flex row, so the pick drops under the name when both don't fit (English keeps its
   one-line grid).
2. Bot people › How common traits, uk and ru: long values ("Колишній клановий про") were cut with
   an ellipsis and no tooltip. people.css: the value wraps instead.
3. Map editor › Keys cheat sheet, en-XA at 1024: the third column ran out of the dialog (long key
   chips and unbreakable words). p5.css: key chips may wrap inside 70% of the row and the
   description breaks long words.
4. Game Mode Studio › Results, ru (and every language with a long "Warning"): the level and
   "Quick check" ran into the next column with no space ("ПРЕДУПРЕЖДЕНИЕБыстрая проверка").
   studio.css: a 6 px end padding inside the same minimum widths (English unchanged).
5. Tools home, de at 1024: card blurbs are clamped to the three lines the English was written
   for, so "Radar-Maker" lost its last words (no tooltip). tools.css: five lines outside English.
6. Spray maker › layers, zh-CN and tr: the text layer's glyph sample ("汉字 Aa", "Aa Şğ") wrapped
   in its 28 px box and was cut. Shortened to "汉字" and "Şğ" (noted in the two languages'
   validation notes).

7. Every language, also English, at 1024: the viewer status bars (Radar maker, Map editor,
   Callouts, Nav fixer) cut their middle text with an ellipsis and no tooltip. Code round: the
   middle text is a ClipText (common/ClipText.tsx), which shows its full text as the tooltip
   only while it is cut (English layout unchanged); the editor's "N picked · size" has it too.

Open:

- en-XA only (pseudo text runs longer than any language): Radar maker and Nav fixer rows keep
  English's grid (fix 1 is scoped to other languages), so the pseudo label is squeezed; Demos'
  Size column cuts "[1.4 MB ·]"; Callouts' status line ("36 areas · 2 places") is cut at 1024. No
  real language hits these.
- Long editor menu items (View › "Next drawing style for the active pane", Select › "Go to brush
  or entity number…") and Studio's My mode section headings (ru "Таблицы данных", pt-BR, es, lv
  at 1024) wrap to two lines. They stay readable and aligned; left as is.
- The automatic check also reports the Plugin Studio and Bot people action bar overlapping the
  page in every language at 1440: it's the sticky bar the page scrolls under (by design).

Seen while looking, not layout (untranslated English in the Tools code; for whoever owns the
code, listed under "Needs a change elsewhere").

## Code round (done)

The leftovers listed here were fixed in views/tools (each new key in all 9 languages):

- English that ignored the language: Demos' table headers and "x ago" times (now
  common/when.ts: Intl.RelativeTimeFormat and fmtDate in the app's language, not the system's);
  the History button on every tool page; the editor's Checks tab, Inspect heading, Checks filters,
  dialog Cancel/Close/Done, Map information › Size, view names (3D, Top, Front, Side, and
  "… view" in the menu, palette and cheat sheet), Content browser folders, Justify buttons,
  Transform tabs, hover readouts (Turn/Scale/Slide/Move), shape names, mode kit marker keys,
  prefab/project toasts; the Studio's "N nodes" (plural) and the example modes' names and blurbs
  (display only: ids and saved names still come from the English), tour buttons and step count,
  Favorites, table column types, graph edit errors, table and CSV messages, the debugger's log,
  pin/variable messages, attachment names; Creature Studio's field names, move buttons and "used
  by" kinds; Map doctor's Check button and file kinds; Map simulator's "Problems"; compass
  directions; crosshair swatch names; spray default layer names; Map browser's Open.
- Busy labels: run("Saving…") and friends now use the translated text, so the action bar's
  status and the buttons' spinners show (and match) in every language (People, Crosshair &
  config, waves, hints, Community, Creature Studio, Spray maker).
- Every toLocale*/en-US date and number in views/tools is fmtDate/fmtNumber (History, Replay,
  Map simulator, Studio versions, editor autosave/project/budget, Community, Spray maker).
- History's tool filter goes back to the backend's English tool names (the i18n pass had
  translated them, so History found nothing outside English); the names are shown translated.
- tools-dev.html, editor-dev.html and render-dev.html start the language runtime like main.tsx
  (dev/devI18n.tsx; ?lang=de picks a language for the page); tools-dev's group names are
  translated.

Left in English on purpose: the Plugin Studio's code templates, snippets and AMX Mod X guide
links (they describe English-only docs and Pawn code), the Studio's built-in enum values and
the default names of new Functions/Structs/Enums/pins/comments (saved into the graph and used
as identifiers), and the backend's change reasons in History (Rust).

## Needs a change elsewhere

All fixed in the code round above. As found (views/tools, outside the CSS this round may change):

- Demos (demos/Demos.tsx): the table headers "Length", "Recorded", "Size" are literal English
  (`head("seconds", "Length", …)`); the keys demos:length / recorded / size exist. The relative
  times use `Intl.RelativeTimeFormat(undefined)` (the system's locale, not the app's language)
  and "just now" is literal.
- Tool title rows: the "History" button label is the default `label = "History"` in
  common/History.tsx (HistoryButton), English in every language.
- Map editor: the Checks tab label `Checks (${n})` (dockPanels.tsx checksCount); the Inspect
  heading "1 brush and 2 entities" built in Panels.tsx (the key editor:…brushesAndEntities and
  the count keys exist); the Checks panel filters "All N / Problems N / Warnings N / Notes N"
  (ChecksPanel.tsx); "Size" in Map information (P5Dialogs.tsx); the dialogs' default close label
  `closeLabel = "Cancel"` (EditorDialog.tsx, seen in Map properties) and `closeLabel="Close"`
  (Dialogs.tsx, the Entity report); the View commands "3D view / Top view / Front view / Side
  view" (commands.ts, built from the view ids; shown in the menu, palette and cheat sheet).
- Game Mode Studio: Your modes cards say "`${n} nodes`" (YourModes.tsx); the example modes'
  titles and blurbs (examples.ts: Infection, Gun Game Lite, …) are English in every language.
- tools-dev.html (dev only): it never calls initI18n, so it always shows English; this QA
  started the language from the page. Its own sidebar group names are English (dev page only).

styles.css (owned by the app area): nothing needed. The app sidebar's tool list wraps
"Game Mode Studio" to two lines only in en-XA.
