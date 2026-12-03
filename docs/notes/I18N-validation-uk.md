# uk validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 197 findings, B: 329) and one of
the Studio node catalog (37). 563 findings in all. Many A and B rows name the same key; where they
did, the better wording won.

- **Applied: 537** (as proposed, the better of A/B, or with small wording changes so they fit
  the sweeps below).
- **Rejected as written: 26** (below). Each of those keys still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B game LST_WAVE_A_HOUND_PACK | "зграя псів" | The glossary keeps the Half-Life creature names (гаунд, хедкраб, гарг) | kept "зграя гаундів" |
| B viewer unitsAverage | "{{round}} од." | The glossary settles units = юніти, short "юн." (both reviewers asked for юніти elsewhere) | kept "юн." |
| A misc mute.muting, A moderation useBan.banning, B players banning / banningName (4) | "Мутимо…", "Банимо…" | First-person busy labels, the pattern being swept | "Видача муту…", "Бан…", "Бан гравця {{player}}…" |
| A match pausing, A players busy.send / busy.slap (3) | "Ставимо на паузу…", "Надсилаємо гравцю…", "Даємо ляпаса гравцю…" | Same: first person | "Постановка на паузу…", "Надсилання гравцю {{name}}…", "Ляпас гравцю {{name}}…" |
| A/B people readingBots (2), B creatures checkingGame / lookingServers / lookingModel / readingCreatureTypes / readingWaves (5) | "Читаємо…", "Перевіряємо…", "Шукаємо…" | Same: first person (the reviewers only moved singular to plural) | "Читання даних про ботів…", "Перевірка твоєї гри…", "Пошук моделі…" etc. |
| A navfix busy.naming | "Даємо назву…" | First person | "Присвоєння назв…" |
| A editor compilePanel.gettingTheMapCompiler | "Завантажую компілятор мап" | First person | "Завантаження компілятора мап" |
| B setup games.steam | "Копія Steam" | "Steam install" is which installed Steam to use; "копія" reads as a backup | "Встановлений Steam" |
| B community maker / gameModeStudioModes (2) | maker "автор", "…, автор: {{author}}" | maker is the fallback when the author is unknown, so it would print "автор: автор" | "…, авторство: {{author}}" with maker "автор оригіналу" |
| B toolsCommon rowBreakNoKey | "…(без ключа: Отримати рядок / Створити)" | Would undo the all-language fix: the missing key is the Alt modifier, and the node titles are «Розібрати структуру» / «Створити структуру» | kept |
| N array~contains.out.out | pin «Містить» | The same node's Holds setting is already «Містить», so the pin and the setting would share a name | «Є в масиві» (no "?:" either) |
| A game SC_PAUSED | "Він знімає її через ^4/unpause^1" | Fine, but "Він знімає" still reads as a report, not a permission | "Зняти її може він сам через ^4/unpause^1" |
| B backup prefsNote / prefsList (2) | "сповіщення для помічників" | "Helper notifications" are notifications about helpers (Shared control tab), not sent to them | "сповіщення про вхід гравців і про помічників" |

## Picks between A and B (and small changes)

- GM_HINT_*: A's "Зараз режим %s" over B's "Зараз у грі: %s" (shorter, no "у грі" twice in the app).
- SC_TS_WIN: B's "Раунд за терористів", to match the existing "Раунд за CT" (A rewrote only the T line).
- GMS_GM_BOTCHAT_STOP / _V, GMS_WC3_XP_MULTIPLIER_V: B's forms that agree with the setting name
  ("Чат ботів: Звичайний / Балакучий", "Швидкість прокачування: Звичайна…").
- Welcome line: B's "розважайся" over A's "кайфуй", in game and app.
- Breakables: one term, «ламкий» («Ламке», «Ламкі, пересувні», «Двері й ламкі об'єкти», «ламкий
  об'єкт — це окрема модель»), instead of A's "те, що ламається" and B's "руйновані об'єкти".
- Muted: A's "У тебе мут у чаті й голосі" (B's "…й голосовому" lost the noun); B's "{{name}} має мут,
  доки ти його не знімеш".
- "Nothing to show": every instance is now "нема чого показати / зберігати".
- Report examples: A's "<нік>" (matches the game's GC_REPORT_HOW) over B's "<ім'я>".
- Menu paths: B's "(розділ «Інструменти > Спільнота»)" / "з розділу «…»" for the prefab panel.
- install.errorHelp: B's "запусти встановлення знову" with A's "описано найчастіші причини".
- contentBrowser.entitiesUse: B's "{{count}} ентіті використовує {{name}}" (keeps the EN order).
- Used-by strings (studio inspector, markers, table editor): all four forms rewritten; the
  reviewers' combined "one: … · few/many: …" rows were split per form.

## Patterns swept across all of uk (app, studio/nodes.json, loner_ua.txt)

- Busy labels: about 170 values with first-person verbs ("Шукаю…", "Читаємо…", "Кікаємо…",
  "Надсилаю…", "Вмикаємо…") became noun forms ("Пошук…", "Читання…", "Кік гравця {{name}}…",
  "Надсилання на {{count}} сервер…", "Увімкнення…"), including labels without "…" and the in-game
  status lines (GM_SWITCHING_MODE, GM_CHANGING_MAP, GM_NAV_*, EX_LONER_STRIKE_GETTING_YOUR,
  PB_SWITCHING_TO_ON_IN). Thank-you and chat lines ("Дякуємо", "Чекаємо, поки…") stay.
- «замучено / замучений» → «мут» (game GC_MUTED_*, misc, moderation): none left.
- «грається / грались / програється» → «Зараз режим», «(зараз іде)», «на мапі грають»,
  «відтворюється»: none left.
- «руйнівний» → «ламкий»: none left.
- Other calques: «при смерті / при нічиїй / при зміні» (12), «вираховують», «схлопнулася»,
  «виглядає» (seems), «займе N хвилин» (7), «живить», «слідує налаштуванням», «кемпінг»,
  «нічого показати / зберігати / відтворити».
- «Звичайно» as an option value → agreeing adjective or «Як зазвичай» (game and 7 node strings).
- клік → клац (87 strings, as the editor already said); "в один клік" stays.
- «від {{author}}» → «автор — {{author}}» (community, setup, editor).
- Menu paths after a preposition: «у розділі «…»», «на вкладці «…»», «в «Моїх плагінах»».
- Glossary drift: кулдаун, лежачі, апгрейди, юніти, точка закладання, шахівниця, наглядач,
  фаєрвол, «Перезапустити» (not Рестарт), ентіті neuter, «Скинути до стандартного», «Скасувати
  дію», «Правка» / «Вид», спільний сервер, тіммейт, посилання (handle), зона-тригер, колаути,
  пропозиції (callouts suggestions), «виділи» for editor selection (18 backend messages).
- Plurals: `_one` forms with {{count}} or singular wording (hidden-face checks, found files,
  fonts, used-by, removePackAsk), `_many` predicates neuter («готово», «доступно»).
- Studio nodes: «важливіший» → «замість налаштування / мають пріоритет», «X: тип …» → «X: значення
  типу …», Limits names in help → the studio `limits.*` names, тангаж/рискання/крен → pitch/yaw/roll,
  «великі літери не важать» → «регістр не має значення», the stereo-sound sentence (4 nodes).

## Glossary (docs/i18n-glossary/uk.md)

Busy-label rule (no first person, noun + name), mute wording, Undo changes, the teach-bots busy
label, «not типового», click = клац in the Tools table, and a new "Settled in the validation pass"
table: Now playing, breakable, Normal values, cooldown, click, by {{author}}, menu paths, Edit/View
menus, shared server, joins, upload, teammate, handle, hull, Dot, the Holds/variable type helps,
"wins over the setting", Limits names, used-by, suggestions, BSP leaves, bit depth, Old-timer, have
fun, G-Man, the при-calques and other calques, `_one` and `_many` rules.

## Checks

`i18n-check.py uk`: no PROBLEM lines, 100% (app 12183, nodes 8718, game 1290).
`i18n-langcheck.py uk`: 64 hits, the same keys as before the changes.
`i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check` both pass. modeSettings.json was
regenerated from loner_ua.txt.

## Delta review (2026-12-02)

Two reviews (A: 19 rows, B: 19) of the 480 keys added or reworded after the main pass; 28 distinct
findings once the overlaps are merged.

- **Applied: 28.** Both-high first: JB_RULES_2 («удар по охоронцю», «вхід в арсенал чи пультову»; the
  old wording read as the guard hitting). Picks: B's «Використовує всі ядра ({{count}})» and «Усі
  текстури знайдено ({{count}})» for the `_one` forms (A's kept a doubled or awkward count); B's
  «нічого з такою назвою немає»; B's «виходить за межі власної гри» for the risk texts; kick.risk
  says «позначено» like the other risk texts (A), not B's «показує».
- **Rejected: 0.**

Patterns swept across all of uk:
- Jailbreak warden calls to all prisoners are plural now (SIMON_*, PLAIN_*, SIMON_LAST_*, REACT_*),
  not only JB_SIMON_START; «або тебе вб'ють» → «інакше» (JB_WARN, JB_WARN_HUD, JB_ZONE_HUD).
- «змінює більше, ніж власну гру» → «виходить за межі власної гри» (also community modeMoreOwnGame).
- «займе» → «триватиме» (navfix takes, hiddenServerComputerLoads all forms); «од.» → «юн.»; «карта» (map)
  → «мапа»; «показують «…»» → «позначено «…»» in node risk/help (amx~call too).
- `_one` forms read for 21, 31: no «усі/цей» before the count and no pronoun pointing back at the
  counted noun in the next clause: 33 strings (backup, servers, editor, doctor, navfix, toolsCommon,
  creatures, plugins, serverExtras, sounds, studio, and 17 backend messages in server.json: hidden
  faces, callouts named, rmf skipped, restore notes). No «один/одна» wording found.

Checks: i18n-check uk 100%, no PROBLEM lines; i18n-langcheck uk 68 hits, none from these keys;
i18n-studio-nodes --check passes. No GMS_* keys changed.
