# kk validation: what was applied

Inputs: two independent reviews of all of Kazakh (app, Studio node catalog, loner_kz.txt):
A with 190 findings, B with 235. Many keys were named by both; where they were, the better
wording won, and some pairs were merged. «сен» stays (both reviewers agreed).

- **Applied: A 187, B 231** (as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below).
- **Rejected as written: A 3, B 4** (below). Each of those keys still got a fix unless the row
  says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A glossary health (HP) | «HP» / «хп» for Health everywhere | «денсаулық» is the stat name the way official Russian builds say «здоровье»; it reads fine in labels, Studio pins and chat, and switching 120+ strings to a Latin abbreviation buys little | kept «денсаулық»; «HP» stays where English says HP |
| A game GM_NOTE_BACK_TO | «Қайтып оралдық: %s» | "we" voice; B's register finding: the server never speaks as "we" | «Қайта қосылды: %s» |
| A game GM_NOTE_SAFE_MODE, B the same | add "while starting" | The note is a 128-byte toast and %s is a mode name; with "while starting" it overflows | «%s режимі серверді екі рет құлатты; «Классика» қосылды» (the «Классика» part applied) |
| B glossary Reset in Studio | «Нөлдеу» for pins and actions | One word for Reset across app and Studio: «Ысыру»; «қалпына келтіру» only where state goes back to how it was | Do Once / Multi Gate pins «Ысыру», «Кулдаунды ысыру» |
| B studio/nodes cd~reset.title | «Кулдаунды нөлдеу» | as above | «Кулдаунды ысыру» |
| B studio/nodes flow~do_once_per_player reset_player | «Ойыншыны нөлдеу» | as above | «Ойыншыны ысыру», help «"Ойыншыны ысыру" әрекетін іске қосады.» |

## Glossary decisions (validator A's proposals)

- Reset «Тастау» → **«Ысыру»** (busy «Ысырылуда…», ask «ысырасың ба?»; «әдепкіге қайтару» when the
  text says "to default"); Studio state restore «Компоненттерді қалпына келтіру», «Өлгенде
  қалпына келтіру». 31 app/game strings + 21 node strings.
- Advanced «Қосымша» → **«Кеңейтілген»** (bots, servers), so it no longer reads as Add-ons.
- Personality levels → **Қарапайым / Жұмсақ / Қалыпты / Күшті / Тым күшті** (bots, rules, game).
- Expert «Сарапшы» → **«Эксперт»** (play, misc, game ×4, Studio bot skill).
- Friendly fire «Өз адамына оқ» → **«Өз командасына оқ»** (play, rules, match, game, 12 nodes).
- Player slang: aim as a skill → **«аим»** («Аимі жақсы», «Скилл және аим», people, rules, games,
  game); skill → **«скилл»** (bots section, people). The verb «нысана алу» and Target «Нысана»
  stay. **хп rejected** (above).
- Also settled: medkit «аптечка», flashlight «фонарик», bind «бинд жасау», shotgun «дробовик»,
  AWPer «авпер», rifle «автомат», donate «донат», engine «движок», Competitive «Турнирлік»,
  thanks «рахмет» (one spelling), built-in «кіріктірілген», spectator «бақылаушы».

## Picks between A and B (and small changes)

- Invites: A's «Шақыруды жою» / «Шақыру жойылды» / «Жойылуда…» over B's «тоқтату» (an invite is
  removed, not stopped); other Canceling… busy labels and canceled runs take «Тоқтатылуда…» /
  «тоқтатылды» (friends, studio results, game SC_START_CANCELED, SC_PAUSE_OFF «Кідірту жойылды»).
- Sound Volume pin: B's «Дыбыс деңгейі» (A: «Қаттылық», which also means hardness); the sound
  helps were swept to match.
- Loot roll: B's «Лутты кездейсоқ таңдау»; Angle To: B's «Бұрылу бұрышы»; Aim Point hit: B's
  «Тиді ме»; Tolerance: A's «Ауытқу шегі»; recoil: A's «секіретінін / секіртуін».
- Editor Final: B's «Финалдық»; Flip: A's «Аудару» (B «айналы аудару» is long for a button).
- Storage: B's «Дискідегі орын»; What's new: «Жаңалықтар» (A's own alternative).
- Competitive 5v5: A's «Турнирлік 5v5»; Rogue bots: A's «Бағынбайтын боттар»; Bots show off:
  B's «Боттар өзін көрсетеді»; G-Man: B's «Оян да... нұрлан.»; SC_HUD_LIVE: A's
  «LIVE^nСәттілік! gl hf».
- Mute what: A's «Мут түрі»; peopleOfSlots: A's «{{slots}} слоттан {{count}} адам»; girlfriend:
  A's «қыз досы»; youTheHostNeverAre: A's wording with «шығармайды» (the sentence before is about
  kicking); navs.stoppedBotsLearnedMaps: A's «Боттар үйренген карталар: {{learned}} / {{count}}».
- Overtime SC_TIED: A's «4-еуін бірінші алған жеңеді, әркімде $%d»; ZE_INFECTION_IN: A's
  «Инфекцияға дейін: %d с».
- setup radioTip: B's fix, with the ablative corrected to «транстан».

## Patterns swept across all of kk (app, studio/nodes, loner_kz.txt)

- Words with the wrong sense: «бос» for boss (game, tools, nodes), «болдыр-» passives (all gone),
  «Раунд жеңілгенде», «Жарыс» for competitive, «тірі» for live (studio, tools, editor, server
  budget lines), «секіру» for nav drops (navfix ×13, tools, toolsCommon), «Жад» for disk storage,
  «Неге мут», «құлдилар», «аң аулау», «үй» for a creature's spot, «қаріпі» → «қарпі».
- Shared Studio labels split by node sense: Volume, Pitch, Round, Clear, Map, Dot, Cross, Key, On,
  Normal (7 choices + 6 helps), Item/Items (array nodes), Open, Keep, Box, Tolerance, Solid,
  Do (8 nodes), Defuser, From, Hit, Done (4 collision nodes), Every, Line, Freeze, each with its
  "X: …" help line. Renamed node titles were updated where other helps quote them (Strip Weapons,
  Set Timer by Function/Event, Clear Timer, Loop Sound, Kill Feed Line, Is Valid, …).
- «Үміт үзілген соң» on every spawn node's Failed pin (10) → «Әрекеттер тоқтаған соң».
- Postpositions after placeholders/numbers (дейін, кейін, кем): game countdowns (6), sounds,
  editor ranges, admins/players dates, fgd lines, webStatus; no «}} дейін/кейін» or glued suffix
  left.
- Quoted UI names as objects now carry a helper noun («"Модтар" бетін ашу», «"Коллауттар" құралын
  ашу», «"Жеке желі" нұсқасын таңда», «"Жылдам жүктеулер" баптауын қос»): 14 beyond the findings.
- Editor "Pick something first to X": 19 commands reordered to «X үшін алдымен бірдеңе белгіле.»
- Removing… «Алынуда…» → «Алып тасталуда…» (6), «алынды» → «алып тасталды».
- Consistency: «кірістірілген» → «кіріктірілген» (studio, toolsCommon, 6 nodes), «көрермен» →
  «бақылаушы» for spectators (servers, hltv, server), «сынатын» → «сынғыш» (panels, editor,
  server, nodes), «Ротация және т.б.» → «Ротация және басқалар» (tabs and the quote in mapCopy),
  «бот адамдары» → «бот тұлғалары», «авапер» → «авпер», «шотган» → «дробовик», «бан беру» →
  «бан салу», «рақмет» → «рахмет».
- In game: first-person-plural server lines rewritten neutral (SC_BACK_TO_WARMUP, SC_PAUSE_ENDED,
  PB_STAYING_ON, PB_KEEPING_NOW_VOTE_FOR, PB_SWITCHING_TO_ON_IN); JB_HIDE_SEEK keeps
  «келе жатырмыз» (a spoken game call).
