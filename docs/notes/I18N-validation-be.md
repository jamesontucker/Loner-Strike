# be validation: what was applied

Inputs: two independent reviews of all Belarusian text: A (260 findings) and B (184 blocks,
including its Studio node helper's 46). Many blocks name a pattern with several keys. Where A and B
flagged the same string, the better wording won.

- **A: applied 256, rejected 4.**
- **B: applied 180, rejected 4** (one of them only in part).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A serverBrowser removingFromFavorites, admins removingName / admins.removing, sharing shareControl.removing | «Прыбіранне…» | «прыбіранне» means house cleaning (A itself flagged it in plugins:taking) | Kept «Выдаленне…»; servers.removing → «Выдаленне са спісу…» |
| B players tag.frozen | «замарожаны» | The glossary keeps player state tags as neutral nouns, so they never take a gender | Kept «замарозка» |
| B panels deadTag / dead | «мёртвы» | Same rule: the dead tag is «смерць» (A asked for the same in servers consoleLine.dead) | Kept «смерць»; servers consoleLine.dead → «смерць» |
| B match live | «Матч ідзе» | The nav strip and the game both say LIVE, and CS players say it too | «LIVE» (A) |
| B pattern: declined UI names in quotes («у «Дапаўненнях»») | add a noun everywhere | Declined forms are grammatical. Only the undeclined nominatives after a preposition were wrong | Fixed the listed undeclined ones (plugins ×7, mods, getMore, hltv, server, studio) |

## Picks between A and B

- GM_MODE_DESC_PAINTBALL: «Адно трапленне — вылет; вяртаешся, калі выб'юць твайго забойцу» (A's
  «вылет» with B's «трапленне»).
- GMS_GM_AUTORESPAWN: B's «Імгненны рэспаўн для мяне».
- pauseLeft: B's «Праз N секунду/секунды/секунд паўзу зможа скончыць любы».
- serverBrowser peopleOfSlots: A's «N чалавек з {{slots}} слотаў».
- toolsCommon overview: A's «Ёсць агляд» (tool name Overview = Агляд).
- tools registry.radar.blurb: «Зрабі агляд мапы (радар): … гледачы на серверы і ў HLTV …».
- people friendlyWarmOneSays: B's «халодны нават не напіша».
- navfix busy.naming: B's «Прысваенне назвы…». navfix dragBoxFloorPlayers: A's «рамку»
  (the glossary's word for a box selection).
- community modeMoreOwnGame / risk.question / trust.settingsRisky.note: A's «выходзіць за межы
  сваёй гульні».
- CP_PK_QUICK_REVIVE_T «ХУ» → «УЗД» (from «ўздым»).
- Gods bot style: A's «Боскія» (games, GMS_GM_BOTSTYLE_V, rules notes.gm_hb_bhop).
- Map editor leak: «уцечка» (лінія ўцечкі, Да ўцечкі). «дзірка» already means the hole the line
  leads to.
- Studio nodes: radio From/To «Ад каго»/«Каму»; Viewer «Каму бачна» (every quote updated);
  Clear Timer «Скасаваць таймер»; Glow shell «Эфект: свячэнне абалонкі»; creature~on_idle B's
  «калі гэта ўключана»; flow~gate A's «на «Уваход»».

## Patterns swept across all of be (app, nodes.json, loner_be.txt)

- Russianisms: броня → браня (6 app + 17 node keys); урон → шкода (4 game); спіса → спісу (22);
  экіпіроўка → рыштунак (plugins, moderation; nodes); устаноўка/настройка → усталёўка/налады;
  дубліраваць → дубляваць (4); адкрапіць → адмацаваць (5); клановы → кланавы (3); перасборка →
  перабудова (5); назначэнне, выпендрываюцца, вышыбалы, непаслух, схлопнулася, капіраванне,
  Аўтадробавік, Пераробіць, Застаемся, гульнёвы, мапмейкер (4), «ўстануць» for "get installed" (3),
  «спаўняць» for spawn (4), «Дазволены толькі» (nodes).
- Studio help: pitch/yaw/roll → тангаж/рыск/крэн in 37 node keys; nested «…«…»» → „…“ (8 nodes + 5
  community); «X: тып, зададзены ў «Змяшчае»» → «значэнне тыпу, …» (19); «(важнейшы за наладу)» →
  «(замест налады)» (7).
- Normal: bare «Звычайна» → «(N — норма)» in 19 node helps, agreeing adjectives or «Як звычайна» in
  node choices and GMS_BOT_CHATTER_V / GMS_GM_BOTCHAT_V / GMS_GM_JB_SPECIAL_CHANCE_V /
  GMS_GM_JB_REBELS_V, «100% — норма», «1 — норма». The adverb scale in GMS_WC3_XP_MULTIPLIER_V
  stays.
- Mouse wheel: колца → кола (26 strings + glossary); pan «панарама» → «зрух» (12).
- Number: «лічба» → «лік» where a value is meant (4 editor).
- Durations: «даўжыня» → «працягласць» (pause, round ×2, ban).
- Angles: «пасуць / пасці» → «трымаюць / трымаць» (4).
- UI paths written «A», «B» → «A > B» with a noun in front (14 strings), «у «Праграмы»» → «у тэчку
  «Праграмы»» (8), «у «Мае плагіны»» → «у тэчцы «Мае плагіны»» (7).
- Dangling «стандартнага/стандартных Loner-Strike» → «стандартнай версіі / стандартных версій
  Loner-Strike» (toolsCommon ×13, backup ×9); Backups & defaults page = «Копіі і стандартныя
  файлы» and every path to it.
- Inserted names: busy labels on servers switched to the colon form (18 keys + serverBrowser ×2);
  «На {{name}} гуляе» → «На серверы {{name}} гуляе» (12); file/map/server nouns put in front in
  server, mapCopy, creatures, playercfg, spray, assets, editor, studio.
- «да {{when}}» with «праз N хвілін» → «сканчаецца {{when}}» (3).
- Push to talk → «голас па кнопцы» (6); «Людзі-боты» → «Асобы ботаў» (5); «брашаў» → «брашоў» (9);
  BSP «лісты» → «лісце (leaves)» (3); hound «гаўнд» → «хаўнд» (3 + game LST_WAVE_A_HOUND_PACK);
  football «брама» → «вароты» (2); kart «Карты» → «картынг» (mods, GM_MODE_DESC_RACE).
- Live: nav strip.live and match.live → «LIVE»; HLTV «наўжыва» → «наўпрост» (2).
- Gendered user forms: «ты … даслаў», «ты звязаны», «зрабіў сам», «апрацоўваеш сам», JB_WHY_DIDNT_FOLLOW.

## Glossary (docs/i18n-glossary/be.md)

Changed: кола мышы, Gods = «Боскія», bot_chatter values, leak = уцечка, Hollow/Carve commands,
адмацаваць, out = выбыў, LIVE, the УЗД tag, літспік. Added a "Settled by the validation" table
(the terms above) and a Studio nodes table (Viewer, radio From/To, Clear Timer, falloff,
Holds type, pin-wins labels, event and action titles, team score, decimals, wildcard type).

## Checks

`i18n-check.py be`: no PROBLEM lines, 100% (app 13514, nodes 8718, game 1521).
`i18n-langcheck.py be --max 200`: 65 hits, all expected (radio lines, soundtrack names, mode
names, Shift+Mod+Z). `i18n-studio-nodes.py --check` passes. GMS_*/GM_MODE_* lines changed, so
`i18n-game-to-app.py` was run; only be modeSettings.json / gameText.json are committed.
