# ru validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 278 findings, B: 129) and one of
the Studio node catalog (71). 478 findings in all. Many A and B rows name the same key (or the
same group of busy labels); where they did, the better wording won.

- **Applied: 474** (as proposed, the better of A/B, or with small wording changes so they fit
  the sweeps below). Rows for `modeSettings` were applied to the `GMS_*` lines of
  loner_ru.txt and modeSettings.json regenerated; it was never edited by hand.
- **Rejected as written: 4** (below). Each of those keys still got a fix unless the row says
  "kept".

First fix (high): the editor's discard button «Оставить» read as "keep". menuBar.leave,
mapEditor.leave, projectPanel.leave are now «Не сохранять», and the five unsaved-changes
questions say «Не сохранять их и открыть…?». Every other «Оставить» in ru really means keep;
the other "Leave without saving" dialogs already said «Уйти» / «Выйти».

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A servers.serversHaveLonerStrikeUpdates_one | «{{count}} сервер ждёт обновлений… Он получит их сам…» | `_one` also covers 21, 31: «21 сервер… Он» breaks | «{{count}} сервер ждёт обновлений Loner-Strike и получит их сам…»; few/many rewritten the same way («2 сервера ждут…») |
| B tools.texturesMissingList_one | «Не хватает текстуры: … Она показана…» | Breaks for 21; «Они» already agrees with the plural «текстур ({{count}})» | kept |
| A editor contentBrowser.alreadyInProject_one | «под новым именем» | Breaks for 21 names | kept («под новыми именами») |
| A editor contentBrowser.propsAndModelsWeaponSkins | props = «объекты» | The glossary says «проп» / «пропсы» | GameBanana category names in English applied (Weapon skins › Map props), «Пропсы» kept |

## Picks between A and B (and small changes)

- panels.play (Replay timeline): A's «Воспроизвести» over B's «Пуск»; panels.hidingSpots:
  B's «Укрытия» (glossary) over A's «Точки укрытия»; panels.replay «Replay» (tool name).
- BR_FEED_KNOCKED: B's «%s сбивает с ног %s» over A's «кладёт».
- doctor.nothingNeedsLook: B's «Ничего не требует внимания.»
- match.pauseLeft_*: B's «Через {{count}} секунду её сможет снять любой» in every form.
- moderation.supporterVip.joinMessageExample: B's text, the real in-game line.
- GMS_LST_OVERRUN «Падение базы через» (a label that reads with its value) over «База
  падёт через»; GMS_GM_BOTCHAT_STOP A's «Боты стоят, пока пишут» over «Боты замирают…»;
  GMS_ZP_LIGHTING «Темнота в ZP»; GMS_GM_HB_BHOP «Про-боты бхопят»; GMS_GM_HACK_RECOIL /
  SPREAD «Без отдачи» / «Без разброса»; GMS_BOT_JOIN_TEAM «Команда ботов: Любая |
  Террористы | Спецназ».
- server editor.checks leafs: A's «листы (leafs)».
- toolsCommon quickAdd* and rowBreakNoKey were already right (all-language commit); kept.
- B's toolsCommon.updatingPreview «…»: the English has no ellipsis, so none added.

## Patterns swept across all of ru (app, studio/nodes.json, loner_ru.txt)

- **Busy labels**: every first-person value («Читаю…», «Сохраняю…», «Проверяем…», «Ищем…»,
  «Кикаю {{name}}…») is now a verbal noun («Чтение…», «Сохранение…», «Проверка…», «Поиск…»,
  «Кик: {{name}}…»): about 265 strings in 30 files, found by a scan of every value ending in
  «…» or starting with a 1st-person verb, plus three in-game lines («Переключение на %s…»,
  «Получение кода привязки…», PB_RTV_* «Запуск голосования…»).
- «Замученный» for muted: «Игроки с мутом», «Игрок с мутом», «Мутов нет».
- Play vs playback: Replay «Воспроизвести»; «Прогнать режим» / «запускает режим» for the test
  run; sounds «воспроизводит» / «звучит» (contentBrowser hover, CZ tracks, MP3 note, missing
  sounds, sound-loop nodes).
- English node names in shortcut, tour and help text → Russian node titles: Get/Set/Add →
  «Получить» / «Задать» / «Прибавить», Delay → «Задержка», Call / Macro → «Вызов» /
  «Макрос», Entity / Creature pins → «Энтити» / «Существо», «каст» → «приведение типа».
  Renamed node titles («Задать здоровье баррикады», «Отправить в нокдаун», «Характер бота»…)
  updated in every example that quotes them.
- Node units: «(секунд)» / «(секунды)» → «(с)» in ~40 labels and their help echoes;
  (pitch, yaw, roll) → (тангаж, рыскание, крен) in ~35 strings; «Маркер цели» → «Метка цели»;
  «сосквадник» → «товарищ по отряду»; bot difficulty choices feminine.
- In game: «Скажи ^3/cmd» → «Напиши ^3/cmd» (11 lines); hyphen « - » → « — » (72 lines; scores
  «%d - %d» kept).
- Editor errors: «Сначала выбери…» → «Сначала выдели…» (selection) in server.json.
- UI paths: «в «X», «Y»» → «в разделе «X» → «Y»» / «в «Параметрах» → «Сеть и Интернет»».
- Other listed patterns: «живой игрок» for a human → «реальный игрок (не бот)»; «бомбсайт» →
  «точка закладки бомбы»; «обычные позиции» → «коллауты»; «(больше)» → «(или уже удалён)»;
  «Loner-Strike нужен» → «Для Loner-Strike нужен»; «{{value}} процентов» → «{{value}}%»;
  decimal commas in playercfg prose; «10 080», «100 000».

## Glossary (docs/i18n-glossary/ru.md)

Busy-label rule rewritten (noun, «Действие: имя…», no 1st person); UI paths with «→»; «(с)»
in Studio labels; the `_one` = 21 rule; muted «с мутом» (never «замученный»); «напиши /cmd»;
play vs playback («Играть» only for the game); Leave them = «Не сохранять»; real player vs
«живой»; knocked down «сбить с ног / нокдаун»; Replay «Укрытия»; cheat setting names; a new
section with the node-title rules (action titles for setters, Russian titles outside
nodes.json, «Метка цели», тангаж/рыскание/крен, feminine difficulties, radio lines), BSP
leafs, callouts, bombsite in sentences, and the in-game dash.

## Checks

`i18n-check.py ru`: no PROBLEM lines, 100% (app 12183, nodes 8718, game 1290).
`i18n-langcheck.py ru`: 42 hits, 2 fewer than before (SC_LIVE, SC_HUD_LIVE now Russian), none
new. `i18n-studio-nodes.py --check` passes. modeSettings.json regenerated from loner_ru.txt
(only ru's output committed).

## For the English side

- editor `iOPanel.nothingHasThisName` starts with a closing ” because IOPanel.tsx hardcodes
  the opening “; languages that use «» can't fix the pair. The quotes belong in the string.

## QA

- App (visual QA): `settings:game.switchTo` and `switchToNotSetUp` „Переключиться на …” → „Перейти на …”: the button wrapped to two lines at phone width (Settings, Game).

## Delta review (2026-12-02)

Two reviews (A: 14 rows, B: 19) of the 480 keys added or reworded after the main pass; 24 distinct
findings once the overlaps are merged.

- **Applied: 24.** Picks: JB_RULES_2 B's (adds «подобранное оружие» and «заход в арсенал или
  пультовую», matching the JB_WHY_* reasons); B's «выходит за рамки своей игры» for the risk texts;
  B's «Использует все ядра ({{count}})» and «Все текстуры найдены ({{count}})» (A's kept a doubled or
  awkward count); A's «сняла эту работу … её» for trust.pulled.note; B's «ограничитель существ» in
  all four budgetPanel forms.
- **Rejected: 0.**

Patterns swept across all of ru:
- Jailbreak: only JB_SIMON_START mixed ты/вы; the Simon/plain/react commands are infinitives
  (glossary), neutral for a crowd, so they stay. «, или тебя убьют» → «, иначе» (JB_WARN, JB_WARN_HUD,
  JB_ZONE_HUD); «ед.» → «юн.».
- «меняет больше, чем свою игру» → «выходит за рамки своей игры» (also community modeMoreOwnGame).
- `_one` forms read for 21, 31: no «все/этот» before the count, no pronoun pointing back at the
  counted noun, and {{count}} added where it was missing (toolsCommon filesChange_one, creatures
  fromCommunityReadOnly_one): 29 strings, 11 of them backend messages in server.json (hidden faces,
  rmf skipped, restore notes, missing sounds/textures). No «один/одна» wording found.

Checks: i18n-check ru 100%, no PROBLEM lines; i18n-langcheck ru 46 hits, none from these keys;
i18n-studio-nodes --check passes. No GMS_* keys changed.
