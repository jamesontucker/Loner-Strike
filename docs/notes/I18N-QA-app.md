# Visual QA of the translations: app pages

Area "app": the app shell, your own game's pages, the library, Settings, Setup, shared dialogs,
toasts, and the empty and load-error states. Method: [I18N-QA.md](I18N-QA.md). 12 languages ×
3 widths (1440, 1024, 390) × 53 screens (the phone More sheet only at 390, the folded sidebar only
on desktop): 1,872 screenshots, each with the automatic layout check, compared with English. Looked
at by eye: every flagged screen, every screen in en-XA, de, zh-CN and en-XB at 1024 and 390
(contact sheets), and samples of uk, ru, tr, pl, pt-BR. No tofu (zh-CN, ru/uk, lv, pl, tr all
render in the app's fonts; non-English h1/h2 switch to "Play" on purpose, styles.css line 48).

Cells: 1440 1024 390. "fixed" = a problem was found and fixed (verified with a before/after
screenshot); nothing is left OPEN in this area's CSS or translations (code-side items below).

| Page | en | en-XA | en-XB | uk | ru | pt-BR | de | zh-CN | tr | es | pl | lv |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| App shell (sidebar, folded groups, top bar, game switcher, update banner, What's new, phone More) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Play: idle + start options | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Play: running | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Bots (live + next game) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rules incl. mode settings list (live + next game) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Fun | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Add-ons | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Rotation & extras (+ empty, load error) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Players (+ no game) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Moderation (+ load error) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Stats (+ empty) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | fixed fixed fixed | ok ok ok |
| Admins (+ empty, load error) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Welcome page (+ load error) | ok ok ok | fixed fixed fixed | ok ok ok | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | ok ok ok | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed |
| Play with friends | ok ok ok | fixed fixed fixed | ok ok ok | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | ok ok ok | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed | fixed fixed fixed |
| Find servers (+ empty, load error) | ok ok ok | fixed fixed ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | fixed fixed ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Maps: cards, filters (+ empty) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Maps: map sheet | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Mods | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Skins & models (+ empty) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Sounds (+ load error) | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Get more (+ empty, load error) | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Settings: every section, language picker | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Settings: Remove everything sheet | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Settings: diagnostics sheet | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Toasts: success, error | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Confirm dialog | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Setup: welcome + language picker | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Setup: game choice | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Setup: What to install (+ pick) | ok ok ok | ok ok ok | fixed fixed fixed | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Setup: Review | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |
| Setup: Installing | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Setup: Done | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed | ok ok fixed |
| Setup: No game found | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok | ok ok ok |

## Issues found

| Page | Language | Width | What | Fix |
|---|---|---|---|---|
| Find servers | de, en-XA | 1440, 1024 | "Keine Antwort" (No reply) cut to "Keine An…" in the 76 px ping column, no tooltip | styles.css: `.browser-row .c-ping` may wrap to two lines |
| Get more | all, en too | 390 | Search box squeezed to nothing, its button one letter per line ("S/u/c/h/e/n") | styles.css: `.gb-search` takes its own row on phones, button `nowrap` |
| Settings (all sheets and toasts on it) | all, en too | 390 | Link buttons (Docs, Report a problem…) had their label at the top of the 44 px touch box, out of line with the real buttons beside them | styles.css: `a.btn` inline-flex centered on phones and touch screens |
| Settings, Game | ru | 390 | "Переключиться на Condition Zero (не установлено)" wrapped to two lines | ru `settings:game.switchTo(NotSetUp)` → "Перейти на …" (noted in I18N-validation-ru.md) |
| Stats | pl | all | Played column "10 godz. 0 min" wrapped, every row two lines tall | pl `common:units.hMin` → "{{h}} h {{min}} min" (noted in I18N-validation-pl.md) |
| Play with friends, Welcome page | every translation | all | Method cards: with descriptions of different lengths the titles sat at different heights (grid rows stretched) | styles.css: `.method { align-content: start }` (English: titles now line up too, a 2-4 px shift on the short cards) |
| Setup: Installing, Done | all, en too | 390 | The setup card grew to 463 px (the Steam-style progress bar's segments set its min width): the radio tip, the steps and the text ran off the right edge | styles.css: `.setup-card { min-width: 0 }` |
| Setup: What to install | en-XB (RTL) | all | The "Game mode"/"Add-on" tag ran into the mode's name on the wrong side | styles.css: `.pick-name small { unicode-bidi: isolate }` |
| Find servers tabs | en-XA only | 390 | Tabs wrap to two centered lines with the 40 % longer pseudo text | Left: no real language wraps them, and two lines read fine |
| Method cards, sidebar tool names | en-XA only | 1440, 1024 | Longer pseudo text: Tools items ("Game Mode Studio") wrap to two lines | Left: no real language does; it wraps cleanly |

Not issues (checked): long player names cut with an ellipsis in Players and Stats are English too
(the stub uses a 41-character name); the What's new card stays in English (the bundled
CHANGELOG); `strip X content` overlaps at 390 are the sticky top bar over scrolled content.

## Needs a change elsewhere

Done 2026-12-02 (all 9 languages translated for the new keys):

- `Players.tsx`: team headers from `players:teamName.*` (the glossary's team names), the Show
  filter from `players:everyone`, `players:whoPeople`, `players:whoBots`.
- `Community.tsx`: the phone stat labels use `moderation:statsTab.*` (the desktop column keys);
  `.cm-name` has a `title` with the full name.
- `Maps.tsx`: the map sheet's buttons use `maps:addToFavorites` (English now reads "Add to
  favorites", matching "Remove from favorites" and the star's tooltip) and the new `maps:hide`.
- `GetMore.tsx` `KIND_NAMES`: Sprays, Sounds, Textures reuse getMore keys, Effects is the new
  `getMore:effects`.
- Dates and times: every `toLocaleDateString/TimeString/String` in app pages (Admins, Players,
  Stats, Backup, HLTV, Share control, Agent settings) goes through `fmtDate`/`fmtNumber` with the
  app's language. Still left in `views/tools/**` (Tools QA owns it): Replay, studio/VersionHistory,
  health/HealthCheck, editor/MapEditor, editor/ProjectPanel, editor/BudgetPanel ("en-US"),
  community/Publish, community/communityApi, spray/StartFrom, common/History, demos/Demos,
  plugins/Help, assets/Models.
- `PBR_Deathmatch`: its GMS_* lines were already in every game file and modeSettings.json; the
  Rules page looked the cvar up as the game sends it (mixed case) while the catalog is lowercase.
  `Settings.tsx` now lowercases the cvar. It was the only mixed-case cvar; no other setting of
  gamemodes.sma's table lacks GMS_* keys.
