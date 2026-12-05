# bg validation: what was applied

Inputs: two independent reviews of all text. A: 263 findings (69 of them on Studio nodes). B: 207
(93 on the app and game, 55 on Studio nodes, 59 on the editor and tools). Many findings cover
several keys, and about 70 strings were named by both reviewers. In those cases the better wording
won, and some pairs were merged. One visual QA finding was added: the sidebar item nav:welcome
wrapped to two lines.

- **Applied: A 262, B 206.** Some went in as proposed, some as the better of A/B or a merge, and
  some with small wording changes so they fit the sweeps below.
- **Rejected as written: A 1, B 1** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A glossary face (editor) | Rename face „стена“ to „фейс“ or „лице“ | The term is used in hundreds of editor and compiler strings and the glossary settled it. The hollow/arch clash is rare, and context makes it clear | Kept „стена“ |
| B assets pictureBecomesTextureWad | „сините ѝ части“ | The English "clear parts" means the transparent areas, not blue ones | A's „за да запази прозрачните си части“ |

## Picks between A and B (and small changes)

- Ban confirmations (players banAsk.*, admins useBanAsk.*, moderation useBan.*): B's gender-free
  „Веднага получава и кик“ / „Ако играе, получава и кик“. A's „ще бъде кикнат“ still genders the player.
- players seen / aka: B's noun forms („{{count}} посещения, първото на …“, „Други имена: …“).
- servers counterStrikeIsOpenRestart: A's „Да го рестартираш ли и да влезеш…“. B's first-person
  „рестартирам“ breaks the ти voice.
- community notSaying: A's „Без оценка“ (B: „Без отговор“).
- community sayWhetherMadeMap / mapUsesGamesOwn: B's aorist „дали ти направи“, which matches makeMap.
- community madeOtherGameMay / modeMoreOwnGame: B's „ще те пита“ has no subject and A's „ще те
  попитаме“ adds a "we" the app never uses, so it's „Преди инсталиране ще се поиска потвърждение“.
- community pickedMapsOwnMade: „Играчите ги виждат до нея в каталога“. A's „картичката“ and B's
  „описанието“ both name the wrong thing.
- servers goodPractice keepItSafe / keepItRunningSmoothly: kept imperatives like the sibling
  headings („Пази сървъра“, „Грижи се да работи гладко“).
- moderation statsTab.countGamesAgainstBots: „Игрите срещу ботове се броят“, a statement for a switch.
- game PB_WANTS_TO_KEEP: A's word order („иска ^4%s^1 да остане“).
- Studio nodes: Set Weather „Задай атмосферно време“ (better than both „метео“ and „навън“),
  Gag Chat „Гагни в чата“, Smoke grenade „Смоук“, NPC neuter.
- Editor/tools: Precache „Предзареждане“ instead of keeping English. Choices are „Варианти“.

## Visual QA

- nav section.welcome „Страница за добре дошли“ wrapped in the sidebar at 1440 px. The page is now
  „Приветствие“ everywhere it is named: nav, misc welcome.* (title, saving, preview, note pronouns),
  servers tabs.welcomePage and newServer.shownInTheServerBrowser, sharing listName.welcome and
  describe.changedTheWelcomePage, and backup part.settings. The in-game setting keeps „Екран за
  добре дошли“.

## Patterns swept across all of bg (app, nodes.json, loner_bg.txt)

- Wrong word senses: „панират“, „хаундаи“, „Бани“ (bans), „избори“, „тир“, „Разбий“,
  „Зрител“ for Viewer (it stays for Spectator), „Зона“ for sound Volume, „Ключ“ for a keyboard key,
  „Карта“ for a key→value Map („Речник“), „се отказва“ for refused, „Няма връзка с Valve“, a UI card
  as „карта“ (Play, Community, common cards → „Плочки“, VPS sign-up „банкова карта“),
  „не слуша“ (network), „стигат до компютъра“, „остават за“, „Обновявай сам“.
- Gendered forms for the user or other players: none left. This covered „си направил/добавил/
  инсталирал/копирал/изградил/играл/избрал/получил“, „сам“ (copy it yourself, forward the port
  yourself, the about tagline → „соло“), „сигурен“, „питан“, „Добре дошъл“ (app and game),
  „Кикнат е“, „Виждан“, „влязъл/видян“, „банат“, „Вече си готов“ / „%s е готов“, and
  „%s е повален/преместен/кикнат/изгонен“ in game.
- Participles agreeing with a bare {{name}}/{{map}}/{{game}}/{{what}}: now a noun before the
  name or the colon form (community, server, editor, nav waiting.*).
- Counts without a plural key: colon form or „ед.“.
- Glossary drift: shotgun „пушка“ → „помпа“ (game, people, players, nodes), supply drop „груз“ →
  „еърдроп“, „сниппет“ → „фрагмент“, „спавн“ → „спаун“, „Димка“ → „смоук“, „бомб сайт“ →
  „бомбсайт“, „коментатор“ → „говорител“, „фрийз тайм“ → „време за замразяване“ in nodes,
  „кика“ → „киква“, „банеш“ → „баннеш“, bind „биндни клавиш на“, zombie neuter.
- Calques and imperatives describing what the server or app does (serverExtras schedule.*,
  servers updates.*, rules „в задачата“, „живеят на машината“, „ги започвай като“, „rock the vote“).
- Callouts: the doubled „На“ that an inserted value repeated.
