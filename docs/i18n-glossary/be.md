# Belarusian (be) glossary

Locale `be`, AMX Mod X code `be`. Cyrillic, official orthography (наркамаўка, akanne written
out) as Belarusian software, Wikipedia-be and the Belarusian Windows/Android/Firefox
translations use it. Read this before translating anything into Belarusian, and add to it
when you settle a new term.

## Readers

CS 1.6 / CZ players in Belarus. On servers and in Discord they often switch to Russian, and
the gaming words come from that shared slang. The UI is real Belarusian (never Russian or
Ukrainian words or letters), while the gaming terms are the ones players actually say:
бот, мапа, раўнд, фраг, рэспаўн, спаўн, кэмпер, раш, хэдшот, клатч, эка, дэфьюз.

- Letters: і ў ё ы э and the apostrophe '. Never и щ ъ ї є ґ (Russian/Ukrainian letters).
  ў after a vowel (у ўсіх, і ўвесь, Не ўдалося, на ўсё); "у" at the start after a consonant
  or pause.
- Akanne: unstressed о → а, е → я in the syllable before the stress, as written Belarusian
  does: «абнаўленне», «налады», «рэдактар», «каманда», «праграма», «звычайна». Foreign
  words: э after hard consonants (бэта, рэплэй, прэсэт, тэкстура, рэдактар), but «сервер»,
  «тэрмінал»; дз/ц for soft д/т (дзень, цела; «дыск» stays).
- Apostrophe: ASCII ' (as Belarusian keyboards type it): камп'ютар, аб'ект, з'яўляецца,
  аб'яднаць, пад'ехаць.

## Tone

- **ты, not вы.** Loner-Strike talks like a teammate. Imperatives: «Выберы мапу»,
  «Паспрабуй зноў», «Націсні F3», «Адкрый налады», «Правер, ці ўключаны камп'ютар».
- **Buttons, menu items, tabs: infinitive or noun**, as Belarusian software does:
  «Захаваць», «Скасаваць», «Ужыць», «Перазапусціць», «Выдаліць мапу».
- **Busy labels**: verbal noun + «…», never a first-person verb: «Захаванне…»,
  «Загрузка…», «Пошук…», «Чытанне мапы…», «Праверка сервераў…», «Даданне…». With a name:
  «Кік: {{name}}…», «Уключэнне: {{name}}…», «Выдача: {{weapon}} → {{name}}…». The same in
  game («Пераключэнне на %s…»).
- **Results**: impersonal or passive: «Захавана.», «Выдалена: {{name}}», «Не ўдалося
  падключыцца да гульні.» "Couldn't X" = «Не ўдалося X» (never «Не мог»).
- **No gendered forms for the user or another player** (past tense, «адзін/адна»,
  «упэўнены», «рады»): use the present tense («{{name}} выходзіць з гульні»), impersonal
  forms («Цябе забілі», «Табе выдалі AWP»), nouns or colon forms («Выйшаў з гульні:
  {{name}}» → better «Выхад з гульні: {{name}}»). Masculine agreement with a noun is fine
  («Гулец зайшоў», «Бот загінуў»): that's grammar of the word гулец/бот, not the person.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s) are never declined and
  nothing agrees with them: put a noun in front («мапа {{map}}», «на мапе {{map}}», «гульня
  {{game}}», «рэжым {{mode}}», «гулец {{name}}») or use a colon («Выдалена: {{name}}»).
- **UI names and paths in sentences** in «…»; paths «Налады > Праграма > Мова»
  (`&gt;` in markup texts), with a noun in front so the quoted name stays in the
  nominative: «у раздзеле «Мадэрацыя > Баны»», «на ўкладцы «Агляд»», «кнопка «Захаваць»».
- Quotes «…» (inner „…“). Ellipsis «…». Dash « — » with spaces. Decimal comma (44,1 кГц,
  0,5 с). Thousands: non-breaking space (16 000) in prose; keep $16,000 where it's the game's
  own money display.
- Sentence case only («Рэжым гульні», not «Рэжым Гульні»).
- Belarusian runs ~25% longer than English: on tabs, sidebar and buttons pick the shortest
  common word («Налады», «Яшчэ», «Боты»).
- `common:listSep`-style separators: «, »; «і» before the last item where a sentence lists.

## Plurals

CLDR be: one (1, 21, 31… not 11), few (2-4, 22-24…), many (0, 5-20, 25-30…, 11-14), other
(fractions: 1,5). Write all four; `_other` uses the genitive singular like fractions.

| one | few | many | other |
|---|---|---|---|
| 1 бот | 2 боты | 5 ботаў | 1,5 бота |
| 1 гулец | 2 гульцы | 5 гульцоў | 1,5 гульца |
| 1 мапа | 2 мапы | 5 мап | 1,5 мапы |
| 1 раўнд | 2 раўнды | 5 раўндаў | 1,5 раўнда |
| 1 сервер | 2 серверы | 5 сервераў | 1,5 сервера |
| 1 файл | 2 файлы | 5 файлаў | 1,5 файла |
| 1 секунда | 2 секунды | 5 секунд | 1,5 секунды |
| 1 хвіліна | 2 хвіліны | 5 хвілін | 1,5 хвіліны |
| 1 гадзіна | 2 гадзіны | 5 гадзін | 1,5 гадзіны |
| 1 дзень | 2 дні | 5 дзён | 1,5 дня |
| 1 фраг | 2 фрагі | 5 фрагаў | 1,5 фрага |
| 1 вузел | 2 вузлы | 5 вузлоў | 1,5 вузла |
| 1 змена | 2 змены | 5 змен | 1,5 змены |

- `_one` also covers 21, 31…: keep {{count}} in it and don't start a follow-up sentence with
  «Ён / Яна / Гэты» pointing back at the counted noun.
- `_many` predicates in the neuter singular: «5 абнаўленняў гатова».
- Numbers with no plural key: no declined noun after them; use a unit abbreviation or a
  colon form («Боты: {{count}}», «{{count}} с»).
- Ordinals: no suffix forms; write `key_ordinal_other` only («кожная {{count}}-я хваля»).
  In game RC_PLACE = «%d-е» (месца).

## Units and keys

h / min / sec / d / ms = гадз / хв / с / д / мс; KB/MB/GB = КБ/МБ/ГБ; kHz = кГц; Hz = Гц;
units (map) = юніты, short «юн.»; u/s stays; HP stays HP.
Belarusian keyboards print Latin key labels: Ctrl, Shift, Alt, Tab, Esc, Enter, Delete,
Backspace, Page Up/Down, Home, End stay. Space = Прабел; arrows = Уверх / Уніз / Улева /
Управа; mouse = левая / правая / сярэдняя кнопка мышы, кола мышы (Wheel up / down = Кола ўверх / ўніз).

## Names (never translated)

Loner-Strike, Counter-Strike, CS 1.6, Condition Zero, CZ, Tour of Duty, Steam, CrossOver,
Wine, AMX Mod X, AMXX, Metamod, ReGameDLL, ReHLDS, GameBanana, Discord, GitHub, YaPB, PODBot,
SyPB, E-Bot, HLTV, RCON, playit.gg, Tailscale, ZeroTier, map names (de_dust2), chat commands
(/rtv, /menu), console commands, cvars, file names, F-keys.

## CS gameplay

| English | Belarusian | Notes |
|---|---|---|
| round | раўнд | раўнды, раўндаў |
| match | матч | |
| game (a running game; also CS itself) | гульня | "your game" = твая гульня |
| play (the game) | гуляць | Play page/button = «Гуляць» |
| map | мапа | gen. pl. «мап»; map names unchanged |
| map rotation / next map | ратацыя мап / наступная мапа | |
| mode, game mode | рэжым, рэжым гульні | «мод» only for something installed |
| bot / bots | бот / боты | |
| bot difficulty | складанасць ботаў | Лёгкая / Звычайная / Складаная / Эксперт |
| bot style | стыль ботаў | names under "Bot styles" |
| player | гулец | гульца, гульцы, гульцоў |
| human (not a bot) | жывы гулец / чалавек | «жывы» also means alive: use «чалавек» where ambiguous |
| team / side | каманда / бок | |
| Terrorists / Counter-Terrorists | тэрарысты / контртэрарысты (спецназ) | short T / CT stay Latin |
| spectator(s) | глядач / гледачы | |
| bomb / C4 | бомба (C4) | |
| plant / defuse | закласці (паставіць) / абясшкодзіць (дэфьюз) | «дэфьюз» in casual lines |
| bomb site | пункт закладкі (A/B); short «пункт A» | «плэнт» only in chat flavor |
| defuse kit | набор сапёра | kit = набор |
| hostage | закладнік | rescue = выратаваць |
| VIP | VIP | |
| frag / kill | фраг / забойства | stat "kills" = забойствы |
| death(s) | смерць / смерці | |
| headshot | хэдшот | |
| knife / knife round | нож / нажавы раўнд | |
| AWP, AK-47, M4A1, Deagle, Scout | unchanged | weapon names as the game shows them |
| grenade, HE / flash / smoke | граната, HE / флэшка / смок | |
| spawn / respawn | спаўн / рэспаўн (verb: адрадзіць, адрадзіцца) | spawn protection = абарона пасля спаўну |
| revive (downed) | падняць / рэанімаваць | not рэспаўн |
| buy / buy menu / buy time | закупка, купіць / меню закупкі / час закупкі | |
| money / start money | грошы / стартавыя грошы | |
| friendly fire | агонь па сваіх | |
| time limit / round time / freeze time | ліміт часу / час раўнду / час замарозкі | |
| win / loss / draw | перамога / параза / нічыя | |
| score / scoreboard | лік / табліца ліку | |
| clutch, eco, rush, camp | клатч, эка, раш, кэмпіць (кэмп) | camper = кэмпер |
| sniper spot / camp spot | снайперская пазіцыя / кэмп-пазіцыя | |
| warmup / overtime / half-time | размінка / авертайм / змена бакоў (палова) | |
| scrim / pick-up game | скрым / мікс | |
| captain / tactical pause | капітан / тактычная паўза | |
| ping / lag / FPS | пінг / лаг / FPS | |
| slot / reserved slot | слот / зарэзерваваны слот | |
| HUD / crosshair / radar | HUD / прыцэл / радар | |
| nav / navigation mesh | nav, nav-файл / навігацыйная сетка | |
| waypoint(s) | вэйпойнт(ы) | other bot programs' paths |
| hint (bot hint) | падказка | |
| bunnyhop | банігоп / бхоп | |
| teabag | тыбэг | |
| AFK | AFK | |
| pub server | паблік | |
| lobby | лобі | |
| regulars | пастаянныя гульцы / боты | |
| teammate | тымэйт | |
| gravity | гравітацыя | |
| zombie / human (ZP) | зомбі / чалавек (людзі) | |
| vote / rock the vote / nominate | галасаванне / галасаванне RTV (rtv) / намінаваць | typed words rtv, rtm stay |
| God mode / Noclip | Рэжым бога / Noclip | |
| kick / ban / mute | кік, кікнуць / бан, забаніць / мут, замуціць | muted = «у муце», «гульцы з мутам»; never «замучаны» |
| slay / slap / freeze | забіць / аплявуха / замарозіць | |
| report (player) | скарга | |

## Game modes

Kept (names players know worldwide): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie
Escape, Zombie, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder,
SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez.

Translated (descriptive): Classic «Класіка», Free for all «Кожны сам за сябе», (Teams) /
(Solo) «(каманды) / (сола)», Match (5v5) «Матч (5 на 5)», Knife Arena «Нажавая арэна»,
Pistols Only «Толькі пісталеты», Deagle Only «Толькі Deagle», AWP Only «Толькі AWP», Knives
only «Толькі нажы», Grenade War «Гранатная вайна», Fun «Фан», Racing «Гонкі», Last Stand
«Апошні рубеж» (in sentences in «…»), Hide and Seek «Хованкі», Duos «дуэты», Squads «атрады»
(Battle Royale: дуэты / атрады), Quake sounds «гукі Quake».
Presets: Competitive 5v5 «Спаборніцкі 5 на 5», Arcade chaos «Аркадны хаос», Sniper duel
«Снайперская дуэль», Knife fight on the Moon «Нажавы бой на Месяцы», Zombie night «Ноч
зомбі», Surf session «Сёрф-сесія», Chill practice «Спакойная трэніроўка».

## Feature names (from feature-names.md)

Nothing of Loner-Strike's own stays in Latin letters (Belarusian players read Cyrillic slang
the way ru/uk do).

| English | Belarusian | Notes |
|---|---|---|
| Game Mode Studio / Studio | Студыя рэжымаў / Студыя | у Студыі рэжымаў, адкрыць Студыю рэжымаў |
| Creature Studio / Plugin Studio | Студыя істот / Студыя плагінаў | |
| Game Mode Menu | меню рэжымаў; title «Меню рэжымаў» | меню is indeclinable |
| Tools | Інструменты | |
| Map viewer | Прагляд мап | |
| Radar maker / Spray maker | Канструктар радара / Канструктар спрэяў | |
| Nav fixer | Выпраўленне nav | neuter: у «Выпраўленні nav» |
| Callouts | Колаўты | |
| Crosshair & config | Прыцэл і канфіг | |
| Replay (tool) | Рэплэй | |
| Demo / Demos | дэма (indeclinable) / tool «Дэма» | |
| Timeline / Custom Event / Event Graph | Таймлайн (m.) / Свая падзея / Граф падзей | |
| Community / Add-ons / Presets | Супольнасць / Дапаўненні / Прэсэты | |
| Kit | набор | defuse kit = набор сапёра |
| Badges / Beta | Значкі / Бэта | |
| Effects, Rotation, Overview, Mods, Skins | Эфекты, Ратацыя, Агляд, Моды, Скіны | |
| AI Conversation | «Размовы з ШІ» | declined in «»: уключэнне «Размоў з ШІ» |

## App terms

| English | Belarusian | Notes |
|---|---|---|
| app | праграма | |
| computer / phone | камп'ютар / тэлефон | phone panel = панэль на тэлефоне |
| Play / Bots / Rules / Mods / Get more | Гуляць / Боты / Правілы / Моды / Больш кантэнту | Rules = match settings |
| Settings | Налады | Settings, App, Language = «Налады > Праграма > Мова» |
| Servers / Find servers | Серверы / Пошук сервераў | |
| Community / Moderation | Супольнасць / Мадэрацыя | |
| setup (the install job) / set up | усталёўка / наладзіць | Run full setup = «Поўная ўсталёўка» |
| install / reinstall / uninstall | усталяваць / пераўсталяваць / выдаліць | |
| Repair | Паправіць | |
| update | абнаўленне / абнавіць | |
| server / dedicated server | сервер / выдзелены сервер | |
| host / hosting | хосціць / хостынг | |
| machine (VPS / computer a server runs on) | машына | never «сервер» |
| admin / moderator / owner / helper | адмін / мадэратар / уладальнік / памочнік | |
| role | роля | |
| preset / plugin / add-on | прэсэт / плагін / дапаўненне | |
| mod (installed content) | мод | |
| editor / map editor | рэдактар / рэдактар мап | |
| sprite / spray | спрайт / спрэй | |
| skin / player model | скін / мадэль гульца | |
| sound pack / texture pack | гукавы пак / пак тэкстур | |
| backup / restore | рэзервовая копія (бэкап) / аднавіць | |
| defaults | стандартныя (налады) / па змаўчанні | Restore defaults = «Скінуць да стандартных» |
| friends / invite | сябры / запрасіць, запрашэнне | |
| agent / AI agents | агент / ШІ-агенты | |
| console / log | кансоль / журнал | |
| download / upload | спампаваць, спампоўка / запампаваць (адправіць) | |
| folder / file | тэчка / файл | |
| beta | бэта | |
| preview | папярэдні прагляд / прагляд | |
| favorite / hidden | абранае / схаваныя | |
| token / port / router / firewall / relay | токен / порт / роўтар / брандмаўэр / рэтранслятар | |
| bridge | мост | |
| sharing (playit.gg) | доступ (адкрыць / закрыць доступ) | |
| Shared control | Агульнае кіраванне | |
| Shared with you / shared server | Даступныя табе / агульны сервер | |
| Who can join / This network / Anyone with the address / Listed on Steam | Хто можа зайсці / Гэтая сетка / Любы, хто ведае адрас / У спісе Steam | |
| On the Loner-Strike server list | У спісе сервераў Loner-Strike | |
| Join (a server) | Зайсці (busy: Падключэнне…) | |
| join password / console password | пароль для ўваходу / пароль кансолі (RCON) | |
| Overview / Health (tabs) | Агляд / Стан | |
| Spectators & demos | Гледачы і дэма | |
| Website, downloads & Discord | Сайт, спампоўкі і Discord | |
| Fast downloads / mirror | Хуткія спампоўкі / люстэрка | |
| Wipe and rebuild / Reinstall | Сцерці і перасабраць / Пераўсталяваць | |
| Valve's server files | серверныя файлы Valve | |
| bot brain | мозг ботаў | |
| tick rate | цікрэйт | |
| crash | збой | |
| start options | параметры запуску | |
| webhook / service | вэбхук / служба | |
| Daily restart | Штодзённы перазапуск | |
| swear filter | фільтр мату | |
| chat log | журнал чату | |
| claim | замацаваць, замацаванне | |
| supporter | падтрымальнік | |
| perk / ability | перк / здольнасць | |
| report (creation) | скарга / паскардзіцца | |
| catalog | каталог | |
| compile / compiler / build | кампіляваць / кампілятар / сабраць | |
| source (.sma) | зыходны код | |
| include file | include-файл | |
| creation / package / remix / credits | твор / пакет / рэмікс / аўтарства | by {{author}} = «аўтар — {{author}}» |
| publish / unlist | апублікаваць / схаваць з пошуку | |
| Browse / Installed / Yours (tabs) | Агляд / Усталяваныя / Тваё | |
| click / double click / right click | клік, Націсні / Клікні; падвойны клік; правы клік | |
| drag | перацягнуць | |
| screenshot | скрыншот | |
| simulation / recorder | сімуляцыя / рэкордэр | |
| Bot style names | Арыгінал, Лобі навічкоў, Паблік, Змешанае лобі, LAN-паці, Матчмэйкінг, Олды, Ветэраны, У патоку, Боскія, Чытэры | `games:botStyle.*`; Gods = «Боскія», never «Багі» (reads as Russian slang "bugs") |
| Personality (bots) | Характар: Нейтральны / Мяккі / Звычайны / Моцны / Перабольшаны | |
| Old-timer (trait) | Олд | |
| kinds of people / trait | тыпы людзей / рыса | |
| salty / tilty / chill | злуецца / тылтуе / спакойны | |
| rusher, roamer, lurker | рашэр, роўмер, луркер | |

## UI verbs and words

| English | Belarusian |
|---|---|
| Save / Saving… / Saved | Захаваць / Захаванне… / Захавана |
| Cancel / Close / Back / OK | Скасаваць / Закрыць / Назад / ОК |
| Apply / Reset / Refresh | Ужыць / Скінуць / Абнавіць |
| Restart | Перазапусціць |
| Remove / Delete | Прыбраць (from a list) / Выдаліць (gone for good) |
| Add / Edit / Rename | Дадаць / Змяніць (Рэдагаваць) / Перайменаваць |
| Open / Show / Hide | Адкрыць / Паказаць / Схаваць |
| Start / Stop | Запусціць / Спыніць |
| Undo / Redo | Адрабіць / Паўтарыць |
| Try again / Look again | Паспрабаваць зноў / Шукаць зноў |
| Copy / Paste / Cut | Капіяваць / Уставіць / Выразаць |
| Import / Export | Імпарт / Экспарт |
| Enable / Disable; On / Off | Уключыць / Выключыць; Укл. / Выкл. |
| Loading… / Working… | Загрузка… / Выкананне… |
| Search / Show all / More | Пошук / Паказаць усё / Яшчэ |
| Default | Па змаўчанні |
| Unsaved changes | Незахаваныя змены |
| Pick / choose | выбраць / выбраны; "Pick something first" = Спачатку выберы нешта |
| Leave (page) / Leave them (unsaved) | Выйсці / Не захоўваць |

## Option labels in game (GMS_*; quoted in the app)

| English | Belarusian |
|---|---|
| Fixed / Fill server / Per human | Фіксавана / Запаўняць сервер / На кожнага чалавека |
| Normal / Minimal / Radio only / Off (bot_chatter) | Звычайныя / Мінімум / Толькі радыё / Выкл. |
| Keep / Remove (map weapons) | Пакінуць / Прыбраць |
| Players vote / Next on the list / Random from the list | Галасаванне гульцоў / Наступная ў спісе / Выпадковая са спісу |
| Friendly / Normal / Toxic (lobby mood) | Сяброўскі / Звычайны / Таксічны |
| Closet / Mixed / Rage | Схаваны / Змешаны / Рэйдж |
| Rarely / Their own way / Mostly / Always | Рэдка / Па-свойму / Пераважна / Заўсёды |
| Bots can be rude / Bots answer you | Боты могуць грубіяніць / Боты адказваюць табе |
| Spawn protection / Welcome screen | Абарона пасля спаўну / Экран прывітання |
| Normal (option value) | agree with the setting, or «Як звычайна»; never a bare «Звычайна» where it would read "usually" |

## Map editor (`editor`)

| English | Belarusian | Notes |
|---|---|---|
| brush / face / entity | браш / грань / энтыці | энтыці is indeclinable, neuter |
| world brushes / brush entity / point entity | сусветныя брашы / браш-энтыці / кропкавае энтыці | |
| vertex / edge | вяршыня / рабро | |
| key / value (entity) | ключ / значэнне | keyboard key = клавіша |
| texture / WAD / prefab | тэкстура / WAD / прэфаб | |
| grid / snap to grid | сетка / прывязка да сеткі | |
| view: 3D / Top / Front / Side | 3D-выгляд / Зверху / Спераду / Збоку | |
| Edit / View menus | Праўка / Выгляд | |
| Inspect / Outline / Content | Інспектар / Структура / Кантэнт | |
| Checks / Problem / Warning / Note | Праверкі / Праблема / Папярэджанне / Заўвага | |
| compile / Playtest / Publish | кампіляцыя / Плэйтэст / Апублікаваць | |
| leak / leak line / Go to leak / pointfile | уцечка / лінія ўцечкі / Да ўцечкі / pointfile | never «лік» (= number, score); the hole itself = дзірка, gap = шчыліна |
| cordon | кардон | |
| Hollow / Carve / Clip | command «Зрабіць полым» (tour tick «Пустата») / «Выразаць брашам» (Cut = Выразаць) / Разрэз | |
| tool names | Вылучэнне, Рух, Паварот, Маштаб, Вяршыні, Скрыня, Разрэз, Энтыці, Тэкстура, Вымярэнне, Падказка | |
| render modes | Тэкстуры, Плоска, Каркас, Калізія | |
| roll / pitch / yaw | крэн / тангаж / рыск (рысканне) | |
| units | юніты, «юн.» | |
| frame (camera) | паказаць | Frame selection = Паказаць вылучанае |
| select / selection | вылучыць / вылучанае | |
| breakable | ломкі («Ломкае», «ломкія аб'екты») | |

## Game Mode Studio (`studio`, `studio/nodes`, `toolsCommon`)

| English | Belarusian | Notes |
|---|---|---|
| node / pin / wire / flow | вузел / пін / сувязь / паток | |
| event / variable / local variable | падзея / зменная / лакальная зменная | |
| Function / Pure Function / Macro | функцыя / чыстая функцыя / макрас | |
| struct / enum / array / map (collection) | структура / пералік / масіў / слоўнік | |
| array item vs game item | элемент vs прадмет | |
| canvas / minimap / comment / breakpoint | палатно / мінімапа / каментарый / кропка спынення | |
| reroute | кропка перанакіравання | |
| cooldown | кулдаўн | |
| handle | спасылка | |
| debugger | адладчык | |
| Compile / Test run / Playtest / Install | Кампіляваць / Тэставы запуск (Тэст) / Плэйтэст / Усталяваць | |

Node titles: sentence case, short, no final period.
- Events: a short past statement: Round Started «Раўнд пачаўся», Player Killed «Гульца
  забіта», Player Spawned «Гулец заспаўніўся», Player Joined / Left «Гулец зайшоў / выйшаў»,
  Bomb Planted «Бомбу закладзена», Player Hurt «Гульца паранена».
- Actions: infinitive. Set X «Задаць X» (never «Усталяваць» = install), Give «Даць», Spawn
  «Заспаўніць», Remove «Прыбраць», Find «Знайсці», Make/Create «Стварыць», Start/Stop
  «Пачаць/Спыніць», Show «Паказаць», Play Sound «Прайграць гук», Respawn «Адрадзіць», Revive
  «Падняць», Kill «Забіць».
- Getters "X Of": «Здароўе гульца», «Каманда гульца»; "Get X" «Атрымаць X».
- Questions: «Жывы?», «Бот?», «Мае зброю?», «Існуе?».
- Flow: Branch «Разгалінаванне», Delay «Затрымка», Sequence «Паслядоўнасць», Do Once «Адзін
  раз», Do N «N разоў», Gate «Шлюз», Flip Flop «Перамыкач», For Loop «Цыкл For», While Loop
  «Цыкл While», For Each «Для кожнага», Switch on X «Switch па X», Then «Далей», Done
  «Гатова», True / False «Так» / «Не», Completed «Завершана», Loop Body «Цела цыкла».
- Short labels: Round (math) «Акругліць» vs round «раўнд»; Volume (sound) «Гучнасць» vs
  trigger volume «зона-трыгер»; Pitch (sound) «Вышыня» vs pitch (rotation) «Тангаж»; Dot «A·B»,
  Cross «A×B»; Clear «Ачысціць»; Item «Элемент» (array) / «Прадмет» (game).
- Help pins: "Runs this node." «Запускае гэты вузел.»; "Goes on when it's done." «Ідзе далей,
  калі гатова.»; "Needs a wire." «Патрэбна сувязь.»; "Optional." «Неабавязкова.»; Who «Хто»,
  Value «Значэнне», Amount «Колькасць», Seconds «Секунды», Result «Вынік».
- Units in labels: «(с)», not «(секунд)».

## In game (`loner_be.txt`)

| English | Belarusian | Notes |
|---|---|---|
| warden / prisoner / guard | наглядчык / вязень / ахоўнік | Jailbreak |
| freeday / freekill / rebel | фрыдэй / фрыкіл / бунтар | |
| last request | апошняе жаданне | /lr stays |
| squad / solo / duos | атрад / сола / дуэты | |
| loot / crate | лут / скрыня | |
| down / out / revive | ляжыць / выбыў / падняць | |
| wave | хваля | |
| perk / upgrade / mystery box | перк / апгрэйд / таямнічая скрыня | |
| rarity | Звычайнае, Незвычайнае, Рэдкае, Эпічнае, Легендарнае | |
| compass N NE E SE S SW W NW | Пн ПнУ У ПдУ Пд ПдЗ З ПнЗ | |
| GO! | НАПЕРАД! | |

Bytes: Cyrillic letters are 2 bytes; chat ~190 bytes ≈ 85 letters, toasts 128 bytes ≈ 55
letters. Be concise in game. Radio lines, Quake announcer words, Half-Life soundtrack names
and bot command examples (go b, rush a) stay English.

Cheats (bot people, mode settings): ВХ (волхак), аімбот, трыгербот, спінбот, без аддачы,
антыфлэш, прастрэлы, бхоп, без раскіду, бэктрэк.

## Settled while translating


| English | Belarusian | Notes |
|---|---|---|
| Map doctor / Map simulator | Доктар мап / Сімулятар мап | tool names in «…»: у «Доктары мап» |
| Activity log lines ("Started the server", "Banned X for 5 minutes") | noun forms: «Запуск сервера», «Бан на 5 хвілін: {{who}}», «Змена налад сервера: …» | never a gendered past verb |
| Busy labels with a name | colon form: «Кік: {{name}}…», «Выдаленне: {{name}}…» | |
| Results with a name | «Выдалена: {{name}}», «Бан на 1 гадзіну: {{name}}» | |
| verb + inserted player name | add a noun: «Забаніць гульца {{player}}», «Зрабіць памочніка {{name}} адмінам» | |
| yourself / by hand | уручную / самастойна / уласнаручна | never «сам», «самому», «аднаму» for the user |
| Are you sure? | Дакладна? | not «Упэўнены?» |
| You're set / done | Усё гатова | |
| alone (tagline) | у адзіночку | |
| Lost track of X | Не ўдалося адсачыць X | |
| player events in feeds / logs | present tense or noun: «{{killer}} забівае {{victim}}», «{{victim}}: падзенне з вышыні {{drop}} юн.», «смерць» | dead tag = «смерць» |
| joined (chat example) | «Alex (Германія) заходзіць» | present tense |
| Live (badge, match state) / LIVE (match start) | LIVE / LIVE; watch live (HLTV) = наўпрост | in game «LIVE^nУдачы і добрай гульні» |
| Windows / Mac UI names | «Параметры > Сетка і інтэрнэт», «Прыватная сетка», «Сістэмныя налады > Сетка > Брандмаўэр», «Дазволіць», Кошык, Праваднік (Explorer), Finder | iOS: «Абагуліць» > «На экран „Дадому“» |
| CrossOver bottle | «бутэлька» CrossOver | |
| Find Servers / LAN / New Game (game window) | Find Servers / LAN / New Game | CS 1.6 has no Belarusian UI |
| swear filter example | «бля» ловіць і «блядзь» | authentic, not sanitized |
| push to talk | голас па кнопцы | |
| quick switch / rates | квік-світч / рэйты | |
| Tools UI labels quoted on server pages | «Новы сервер», «Linux-сервер (VPS)», «Праверыць машыну», «Наладзіць як», «Мая гульня», «З нуля», «Сцерці і перасабраць», «Бяспека і стан», «Аднавіць з копіі», «Дадаць агульны сервер», «Абнавіць зараз» | |
| locked in (bot style) | У патоку | |
| Pause / tactical pause | паўза / тактычная паўза | |
| scoreboard columns K/D, HS, Acc. | K/D, HS, Дакл. | |

### Game Mode Studio nodes (helper notes, studio/nodes)

| English | Belarusian | Notes |
|---|---|---|
| Runs this node. / Goes on when it's done. | Запускае гэты вузел. / Ідзе далей, калі гатова. | |
| Leave it empty to use the setting. | Калі пуста, бярэцца налада вузла. | |
| A wire into the pin of the same name is used instead. | Калі да аднайменнага піна падведзена сувязь, бярэцца значэнне з яе. | |
| Needs a wire. / Optional. / Pick one: / On or off. | Патрэбна сувязь. / Неабавязкова. / Выберы: / Укл. ці выкл. | |
| X: a number / yes or no / text / a player / an entity | X: лік / так ці не / тэкст / гулец / энтыці (аб'ект на мапе) | |
| pin types | Паток, Так/Не, Што заўгодна, Структура, Пералік, Зона-трыгер, Маркер мэты, Гукавы цыкл, Снарад, Дэкаль | |
| Attacker / Victim / Killer / Headshot / Team kill | Нападнік / Ахвяра / Забойца / Хэдшот / Тымкіл | |
| Spawned / Failed / Success / Failure reason | Заспаўнена / Не ўдалося / Поспех / Прычына няўдачы | reason values stay English |
| flow pins Each, Then, Done, Found, None, Break, True/False | Кожны раз, Далей, Гатова, Знойдзена, Няма, Перапыніць, Так/Не | |
| Item (array) / Item (game) | Элемент / Прадмет | |
| X Of (player getters) | Здароўе гульца, Каманда гульца, Грошы гульца… | |
| questions | Жывы?, Бот?, У камандзе?, Мае ролю?, Існуе? | |
| Strip / Give / Drop / Remove / Switch To Weapon | Раззброіць / Даць зброю / Выкінуць зброю / Забраць зброю / Пераключыць на зброю | |
| Respawn / Kill / Freeze / Teleport | Адрадзіць / Забіць / Замарозіць / Тэлепартаваць | |
| knocked down / downed / bleed out / revive | збіты з ног / ляжыць / сцякае крывёй / рэанімаваць, падняць | |
| Custom Event nodes | Свая падзея / Выклікаць сваю падзею / Запусціць сваю падзею / Таймер на функцыю | |
| Sequence, Do Once, Do N, Gate, Flip Flop, Multi Gate, For Loop, While Loop, Switch on X | Паслядоўнасць, Адзін раз, N разоў, Шлюз, Перамыкач, Мультышлюз, Цыкл For, Цыкл While, Switch па … | |
| map (collection) / data table cell, column | Слоўнік / ячэйка, слупок | |
| trigger volume / sound Volume / sound Pitch / rotation Pitch, Yaw | зона-трыгер / Гучнасць / Вышыня / Тангаж, Рыск | |
| cooldown / ability | кулдаўн / здольнасць | |
| Dot / Cross Product | Скалярны / Вектарны здабытак; pins A·B / A×B | |
| Round (math) / Truncate | Акругліць / Адкінуць дробавую частку | |
| Handle | Спасылка | |
| Voice Override | Голас: асобнае правіла | |
| Limits named in node help | as `studio:limits.*`: «Выкарыстанняў „Каманды гульца“ ў секунду», «Месцаў у „Топе гульцоў“», «Зон-трыгераў адначасова», «Зацыкленых гукаў адначасова» | |

### Map editor and in game (helper notes)

| English | Belarusian | Notes |
|---|---|---|
| Content browser / drawer; Mine | Браўзер кантэнту / Шуфляда кантэнту; Маё | |
| Budget / Precache | Бюджэт / Прэкэш | |
| seal (cordon) / texture lock / scale lock | заглушка / фіксацыя тэкстур / фіксацыя маштабу | |
| dock / float; box select | замацаваць / адмацаваць (never «адкрапіць»); рамка | Box tool «Скрыня»; a dragged nav area box = рамка |
| gap / hole (leak) | шчыліна / дзірка | |
| keys cheat sheet / props | шпаргалка клавіш / аб'екты | |
| creature guard (reserve) | ахоўнік істот | |
| Simon Says / KOS / warday / ring (Jailbreak) | Сайман кажа / забіваць на месцы (HUD «Забіваць: %s») / вардэй / рынг | |
| downed HUD tags | ЛЯЖЫЦЬ / выбыў | «па-за» = outside, only for zones | |
| gear / vest / bandage / energy drink (BR) | рыштунак / камізэлька / бінт / энергетык | |
| extraction / meeting; armory; shopkeeper | эвакуацыя / сход; збраёўня; гандляр | |
| rarity tags C U R E L | З Н Р Э Л | |
| perks Tough / Quick hands / Double tap / Quick revive / Light feet | Трывалы / Хуткія рукі / Двайны стрэл / Хуткі ўздым / Лёгкія ногі | tags ТРВ ХР ДС УЗД ЛН (never «ХУ») |

### Community and bot people (helper notes)

| English | Belarusian | Notes |
|---|---|---|
| Works with bots / Checked with bots / Featured / Made with Loner-Strike | Працуе з ботамі / Праверана з ботамі / Рэкамендаванае / Зроблена ў Loner-Strike | badges |
| Try it / Get / Get everything | Паспрабаваць / Атрымаць / Атрымаць усё |
| unlist / list again | схаваць з пошуку / вярнуць у спіс |
| cover card / picture | вокладка / выява (здымак for "take the picture") |
| editable source | зыходнікі для рэдагавання |
| Did you make this map? / Made by me / you / Not saying | Гэтая мапа — твая работа? / Мая праца / Твая праца / Не скажу | avoids gendered «зрабіў» |
| permissions yes / askFirst / offerSameRights / no | Так / Спачатку спытаць / Толькі калі даеш тыя ж правы / Не |
| Map doctor / Map simulator / Radar maker | «Доктар мап» / «Сімулятар мап» / «Канструктар радара» | as other be namespaces have them |
| kind of people / regular / passing through / admin wannabe / often away | тып людзей / пастаянны / выпадковы госць / хоча ў адміны / часта AFK | people |
| trait names: Temper, Warmth, Humor, Ego, Talk, Skill, Hobby, Role | Тэмперамент, Прыязнасць, Гумар, Эга, Балбатлівасць, Уменне, Хобі, Роля на серверы |
| hacker levels closet / mixed / rage | схаваны / змешаны / рэйдж |
| cheat names (people) | ВХ, аімбот, трыгербот, спінбот, без аддачы, антыфлэш, прастрэлы, бхоп, без раскіду, бэктрэк | glossary list, not English |
| slang archetypes | AWP-шлюха, задрот статыстыкі/мувменту, дыванны трэнер, трайхард, колер, рэйджар, лагер, літспік, грамар-нацы, олд | kept authentic |

Cheat names in «As a hacker» lines come from `people:cheat.*`, so they use the Belarusian words above (ВХ, аімбот…). "AWP whore" = «AWP-шлюха» (authentic slang, kept).

## Settled by the validation (be-A / be-B)

| English | Belarusian | Notes |
|---|---|---|
| damage | шкода (лічбы шкоды, шкода ад падзення, +25% шкоды) | never «урон» |
| armor | браня (бранёй, брані) | never «броня» |
| gear / loadout | рыштунак | never «экіпіроўка» |
| list (gen.) | спісу («са спісу», «служба спісу»); instr. «спісам» | never «спіса» |
| setup / install (noun) | усталёўка; settings = налады, наладка | never «устаноўка», «настройка» |
| Duplicate | Дубляваць | never «дубліраваць» |
| rebuild (noun) | перабудова | never «перасборка»; verb «перасабраць» stays |
| hit (bullet) | трапленне | never «пападанне» |
| spawn (verb, creatures) | выпускаць / з'яўляцца; noun спаўн | «спаўняць» = to fulfil |
| hound (Half-Life) | хаўнд, хаўнды | never «гаўнд» |
| ex-clan / clan member | былы кланавы / сябра клана | |
| number (value) / digit | лік / лічба | «Увядзі лік», «Гэта не лік» |
| duration (pause, round, ban) | працягласць | «даўжыня» only for physical length |
| pan (camera) | зрух; label «Зрух выгляду» | never «панарама» |
| watch an angle | трымаць кут | never «пасці» |
| Bold (text) | Тлусты | |
| BSP leaves | лісце (leaves) | «лісты» = letters |
| brushes gen. pl. | брашоў | 5 брашоў |
| kart | картынг | «карты» = cards/maps |
| football goal | вароты | Last Stand gates = брамы |
| push to talk | голас па кнопцы; key = «Клавіша голасу па кнопцы» | |
| Normal (option value) | agree with the noun («Звычайны», «Звычайнае», «Звычайныя»), «Як звычайна», or «(800 — норма)» in helps | never a bare «Звычайна» |
| real player (not a bot) | чалавек, людзі (не боты) | «жывы гулец» = alive in the round |
| state tags (dead / frozen) | смерць / замарозка | neutral nouns, no gender |
| ends {{when}} (= «праз 5 хвілін») | сканчаецца {{when}} | never «да {{when}}» |
| busy label with a server name | colon form: «Запуск: {{name}}…», «Падключэнне: {{name}}…» | |
| Removing… (busy) | Выдаленне… | «прыбіранне» = house cleaning |
| Loner-Strike's default(s) | стандартная версія / стандартныя версіі Loner-Strike | no dangling «стандартнага» |
| Backups & defaults (page) | «Копіі і стандартныя файлы» | path «Налады > Копіі і стандартныя файлы» |
| UI paths | «A > B» with a noun in front: «у раздзеле «Налады > Даведка»», «у тэчку «Праграмы»», «у тэчцы «Мае плагіны»» | inner quotes „…“ |
| Bot people (tool) | Асобы ботаў | not «людзі-боты» |
| does more than its own game (risk) | выходзіць за межы сваёй гульні | |
| Must fix (badge) | Трэба выправіць | |
| bot calls in chat | заклікі | «колы» = wheels |
| Quick revive tag | УЗД | |

### Studio nodes (validation)

| English | Belarusian | Notes |
|---|---|---|
| pitch, yaw, roll (helps) | тангаж, рыск, крэн | never English in help text |
| Viewer (one player who sees an icon/blip) | Каму бачна | not «Глядач» (= spectator) |
| From / To (radio) | Ад каго / Каму | spatial From/To stay Адкуль / Куды |
| Clear Timer | Скасаваць таймер | Stop Timer = Спыніць таймер |
| Normal / Far (large) / Close by (small) (sound falloff) | Звычайны радыус / Далёка (вялікі радыус) / Побач (малы радыус) | |
| X: the type set in Holds | X: значэнне тыпу, зададзенага ў «Змяшчае» | Value: the variable's type = Значэнне: таго ж тыпу, што і зменная |
| (wins over the setting) / (separate pins win) | (замест налады) / (асобныя піны маюць перавагу) | |
| Effect: Glow shell / Fade out slowly | Эфект: свячэнне абалонкі / павольнае згасанне | |
| Bot Nature / Bot Free | Характар бота / Бот: адпусціць | |
| Bled Out / Landed (events) | Гулец сцёк крывёй / Гулец прызямліўся | event titles name the subject |
| Slap / Fire Trap / View From | Даць аплявуху / Запусціць пастку / Выгляд з пункта | |
| Use (E) / Duck (button choices) | Выкарыстанне (E) / Прысяданне | |
| Score (team) | Лік каманды | player frags stay «Ачкі» |
| Decimals | Знакаў пасля кропкі | |
| Hit (yes/no output) / Alive (count) | Трапіў / Жывых | |
| any type (wildcard pin) | тып «Што заўгодна» | |

## Studio checks, compiler hints, drafts (2026-12-06)

| English | Belarusian | Notes |
|---|---|---|
| bad or repeated id | няправільны або паўторны id | |
| plain punctuation | простыя знакі прыпынку | «да 30 сімвалаў: літары, лічбы, прабелы або простыя знакі прыпынку» |
| small letters (ids) | малыя лацінскія літары | |
| orphaned (pin/value) | асірацелы / асірацелае | |
| counts in Problems text | «вузлоў: {{count}}», «радкоў: {{count}}» | colon form |
| run-time error | памылка выканання | |
| deprecated | састарэла | |
| always true / always false (compiler) | «заўсёды дае адзін і той жа вынік», «умова ніколі не спраўджваецца» | avoids «хлусны» |
| hidden server | схаваны сервер | as in server.json |
| track (Timeline) | дарожка | |
| recovery copy / draft | копія для аднаўлення / чарнавік | Recover «Аднавіць», Discard «Адкінуць», Untitled «Без назвы» |
| unsaved changes (quit dialog) | незахаваныя змены | where.* in the locative: «у рэдактары мап», «у Студыі рэжымаў» |
| `{{what}}` = The Function / Macro / struct / Custom Event | Функцыя / Макрас / Структура / Свая падзея | always at the start: «{{what}} «{{name}}»: …» |
| keeps spawning (entities) | стварае аб'екты без спынку | not «спаўніць» in prose |
