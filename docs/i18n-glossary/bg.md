# Bulgarian (bg) glossary

AMX Mod X code `bg` (file `loner_bg.txt`). Readers: Bulgarian CS 1.6 / CZ players (old pubs,
clan servers, internet clubs and LAN parties, forums and Discords, YouTube). Write what they say
in game and on forums, not textbook Bulgarian: English CS words in Cyrillic with Bulgarian grammar
on top (ботове, рунд, фраг, респаун, кемпер, кикна, банна, ръшвай). Bulgarian Cyrillic only:
never ы, э, ё, і, ї, є (that's Russian/Ukrainian); ъ and ь are Bulgarian (ъ is a vowel: „сървър“,
„ръш“).

## Tone and typography

- Address the user as **ти** (informal singular: ти, твоят, теб), lowercase, never „Вие“.
  Bulgarian servers, plugins and Discords all talk „ти“.
- **Buttons and menu items: imperative singular or a noun**, as Bulgarian Windows, macOS and Steam
  do (Bulgarian has no infinitive): „Запази“, „Отказ“, „Затвори“, „Изтрий“, „Играй“, „Инсталирай“,
  „Настройки“. **Instructions in sentences: imperative ти** („Избери карта“, „Натисни F3“,
  „Кликни върху…“).
- **Busy labels**: verbal noun + „…“, never first person („Запазване…“, not „Запазвам…“):
  „Зареждане…“, „Записване…“, „Инсталиране…“, „Изтегляне…“, „Копиране…“, „Свързване…“,
  „Проверка…“, „Рестарт на картата…“. With a name, colon form: „Изтриване: {{name}}…“,
  „Кик: {{name}}…“. Where the code adds „…“ itself (match `busy.*`), don't.
- **No gendered past tense for the user or other people** („запазил си“ / „запазила си“): use
  passive/impersonal („Запазено“, „Не успя да се запази“, „Готово“, „Изтрито“) or present
  („%s влиза в сървъра“, „%s гласува“). Same in game.
- **Definite article** done right: full article (-ът/-ят) on a masculine noun that is the
  subject („Сървърът е спрян“, „Ботът стреля“), short (-а/-я) everywhere else (object, after a
  preposition: „Спри сървъра“, „на сървъра“, „от бота“). Labels and headings take no article
  („Сървър“, „Име на картата“).
- **Inserted names** ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}): Bulgarian doesn't
  decline nouns, but don't make adjectives or participles agree with a name whose gender we don't
  know. Put a noun before it that carries the gender: „картата {{map}} е заредена“, „режимът
  {{modeName}}“, „сървърът {{server}} е спрян“, „играта {{game}} е отворена“; or a colon form
  („Изтриване: {{name}}…“). Loner-Strike as a subject: present tense („Loner-Strike работи“) or
  „приложението Loner-Strike е затворено“.
- **UI names in sentences** go in quotes: „Натисни „Запази““, „в раздела „Модерация“ → „Банове““,
  „избери „Всеки с адреса““. A tab is „раздел“, a button „бутон“.
- Quotes „…“ (Bulgarian low-high), nested quotes the same „…“ (or ‚…‘ inside if it's unclear).
  Dash: „ – “ (en dash with spaces). Decimal comma („4,2 МБ“, „0,5 с“). Thousands with a space
  in prose („16 000“); keep „$16,000“ where the text shows the game's own money.
- Sentence case for labels and headings (only the first word capitalized), as Bulgarian UIs do.
- `common:listSep` „, “, `listLastSep` „ и “.
- Units: КБ, МБ, ГБ, мс, с (сек.), мин, ч, д (дни), Гц, кГц, FPS, % („30%“ without a space is
  common in Bulgarian UIs; either is fine, be consistent: no space).
- **"Lost track of X"**: „Състоянието на X вече не е известно.“ / „Не знаем как е завършила тази
  задача.“ „Lost touch with the compiler“: „Компилаторът не отговаря.“ „and N more“: „и още N“.

### Plurals (CLDR bg: `_one` = exactly 1, `_other` = everything else, incl. 0 and 21)

- Masculine non-person nouns after a number take the **count form** (-а/-я): „1 бот“, „2 бота“,
  „5 бота“, „0 бота“, „21 бота“ (never „5 ботове“; „ботове“ is the plain plural without a number:
  „Добави ботове“). The same: „3 рунда“, „10 фрага“, „4 сървъра“, „12 файла“, „2 нода“, „6 пина“,
  „3 плъгина“, „5 реда“, „8 слота“, „2 часа“, „3 дни“ (ден → дни is irregular).
- Masculine persons take the normal plural: „5 играчи“, „3 админи“, „2 модератори“ („двама
  играчи“ only where the number is written as a word).
- Feminine and neuter: plain plural („5 карти“, „3 секунди“, „10 минути“, „2 вълни“, „4 ентитита“,
  „3 демота“).
- A number with no plural key never gets a counted noun after it („{{n}} единици“): use a colon
  form („щети: {{damage}}“) or an abbreviation that fits any number (ед., с, мин, ч, бр.).
- Ordinals: bg has only `_ordinal_other`. Bulgarian ordinal suffixes depend on the number and the
  gender (1-ви, 2-ри, 3-ти, 7-ми; 1-ва, 2-ра…), so avoid a suffix after a placeholder: "every Nth
  wave" = „на всеки {{count}} вълни“, a place = „място № {{count}}“ / „№ {{count}}“.

### Key names (Bulgarian keyboards print the English labels)

Ctrl, Shift, Alt, Delete (Del), Enter, Esc, Tab, Insert, Home, End, Page Up, Page Down, Caps Lock,
Backspace stay English. Space „Интервал“. Arrows „Стрелка нагоре/надолу/наляво/надясно“. Mouse:
„Ляв бутон на мишката“, „Десен бутон на мишката“, „Среден бутон на мишката“, „Колелце“, „Колелце
нагоре/надолу“, „Мишка 4/5“. Numeric keypad „Num“ („Num Enter“).

### In game (`loner_bg.txt`)

Cyrillic letters are 2 bytes in UTF-8: a chat line (~190 bytes) holds ~85 letters, a toast (128
bytes) ~55, so in-game lines are short and use slang where it's shorter („респаун“, „кик“, „HP“).
Player actions in present tense („%s заложи бомбата“ is past: prefer „%s залага бомбата“).

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Tour of Duty, Steam, CrossOver, AMX Mod X,
Metamod(-P), ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, playit.gg, Tailscale,
ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`, `nominate`), cvars,
file names, key names in `{{...}}`, MR12/MR15, HLTV, RCON, UPnP, SteamID, FastDL, HUD, FPS.

## CS gameplay

| English | Български | Notes |
|---|---|---|
| round | рунд | рундът / рунда, „3 рунда“, рундове |
| match | мач | Match mode = режим „Мач“ (5v5) |
| map | карта | картата, „5 карти“; players also say „мапа“ in chat: OK in bot lines, UI says карта |
| game mode / mode | режим | „мод“ only for installed mods |
| mod | мод (модове) | installed content |
| bot | бот | ботът / бота, „2 бота“, ботове (no number); never „компютър“ |
| bot style | стил на ботовете | |
| difficulty | трудност | Easy Лесна, Normal Нормална, Hard Трудна, Expert Експерт (agree with „трудност“) |
| personality | характер | how strongly quirks show |
| Terrorists / T | Терористи / T | short T as players write |
| Counter-Terrorists / CT | Контратерористи / CT | players say „контри“ in chat lines |
| team / side | отбор / страна | |
| frag / kill | фраг / убийство | фрагове on scoreboards; verb „убий“ |
| death | смърт | deaths column „Смърти“ |
| headshot | хедшот (HS) | |
| spawn / respawn | спаун / респаун | „спаун точка“, verb „респаунва се“; admin action „съживи“ |
| spawn protection | защита при респаун | |
| buy / buy time / buy menu | купуване / време за купуване / меню за купуване | |
| money | пари | $16,000 kept |
| freeze time | време за замразяване (freeze time) | `mp_freezetime`. Labels (the setting, Studio nodes): „Време за замразяване“; in running text players say „freeze time“ (Latin), as in „при следващото freeze time“ |
| round time / time limit | време на рунда / лимит на времето | |
| warmup | загрявка | |
| knife / knife round | нож / рунд на нож | Knife arena „Арена с ножове“ |
| AWP, Scout, Deagle, Kevlar | AWP, Scout, Deagle, кевлар (жилетка) | weapon names as players say them |
| HE / flashbang / smoke | HE граната / флашка / смоук | |
| primaries | основни оръжия | |
| bomb / plant / defuse | бомба / заложи (планта) / обезвреди (дефюзни) | UI: заложи, обезвреди |
| bombsite | бомбсайт / сайт A | „бомбата е на B“ |
| defuse kit | дефюз кит | |
| hostage | заложник | |
| friendly fire | огън по своите (FF) | |
| bunnyhop / bhop | бъни хоп / bhop | |
| spray (logo) | спрей | spraying bullets also „спрей“ |
| clutch, eco, rush, camp, lurker | клъч, еко, ръш (ръшвай), кемпене / кемпи, лъркър | camper „кемпер“ |
| half-time / overtime | полувреме (смяна на страните) / продължение (овъртайм) | |
| ready / pause / tactical pause | готов / пауза / тактическа пауза | `/ready` kept |
| draw | равенство | |
| scoreboard | таблица с резултати | |
| spectate / spectator | наблюдавай / наблюдател (спек) | |
| ping / FPS / HUD | пинг / FPS / HUD | |
| crosshair | мерник | |
| radar | радар | |
| AFK / lobby | AFK / лоби | |
| regular (returning player/bot) | редовен (редовни) | |
| pub server | паблик | „паблик сървър“ |
| scrim / clan war | скрим / клан вар (CW) | |
| hacker / cheater | хакер / читър | wallhack „WH“, aimbot „аимбот“, spinbot, triggerbot „тригербот“ |
| God mode / noclip | God mode (безсмъртие) / noclip | |
| callouts | калаути | |
| rock the vote / rtv | гласуване за карта (rtv) | rtm = гласуване за режим |
| nominate | номинирай | |
| next map / map restart | следваща карта / рестарт на картата | |
| kick / ban / mute / gag | кик, кикни / бан, банни / мют, мютни / гаг | unban „махни бана“ |
| slay / slap / freeze | убий (slay) / шамаросай (slap) / замрази | |
| admin | админ (админи) | |
| server | сървър | сървърът / сървъра, „3 сървъра“ |
| nav / navigation mesh | nav (навигационна мрежа) | „nav файл“ (.nav) |
| teach a map / learn a map | научи ботовете на картата / научи картата | builds the .nav |
| waypoint | уейпойнт | other bot programs' paths |
| teabag | тийбег | |
| tilt | тилт | |

## Game modes

Kept: Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape, Surf, Warcraft 3, Paintball,
Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez,
Nemesis, Survivor. Translated: Classic „Класика“ · Free for all „Всеки срещу всеки“ · Gun Game
(Teams/Solo) „Gun Game (отбори/соло)“ · Match (5v5) „Мач (5v5)“ · Knife Arena „Арена с ножове“ ·
Pistols Only „Само пистолети“ · Deagle Only „Само Deagle“ · AWP Only „Само AWP“ · Grenade War
„Гранатна война“ · Fun „Забава“ · Racing „Състезания“ · Last Stand „Последна защита“ (in sentences
in quotes) · Hide and Seek „Криеница“ · Kreedz (climb) „Kreedz (катерене)“ · Battle Royale duos /
squads „дуо / отряди“ · zombie modes „зомби режими“. Roll the Dice „Хвърли зара“.

## The app

| English | Български | Notes |
|---|---|---|
| app | приложение | |
| Play (page/button) | Играй | only for playing the game; playback „Пусни“ / „Възпроизвеждане“ |
| Rules (page) | Правила | |
| Fun & effects | Забава и ефекти | |
| Add-ons | Добавки | |
| Mods | Модове | |
| plugin | плъгин | плъгинът, „3 плъгина“, плъгини |
| Get more | Още съдържание | page name |
| Community | Общност | |
| Moderation | Модерация | |
| Players / Admins | Играчи / Админи | |
| Servers / server | Сървъри / сървър | dedicated „дедикейтед сървър“ → „самостоятелен сървър“ |
| host / hosting | хоствай / хостване | |
| machine (rented Linux) | машина | |
| player slot | слот | |
| setup / set up | инсталация / настрой | Run full setup „Пълна инсталация“ |
| Repair | Поправи | |
| settings | настройки | |
| preset | пресет | Presets „Пресети“ |
| rotation | ротация | Rotation & extras „Ротация и още“ |
| Tools | Инструменти | |
| editor / map editor | редактор / редактор на карти | |
| Quick bar | Бърза лента | |
| skin / player model | скин / модел на играча | |
| sound pack / pack | звуков пакет / пакет | |
| backup / restore | резервно копие (бекъп) / възстанови | |
| defaults | по подразбиране | Restore defaults „Възстанови по подразбиране“ |
| install / reinstall / remove | инсталирай / преинсталирай / премахни | |
| update | актуализация / обнови | |
| download | изтегли / изтегляне | |
| folder / file / log | папка / файл / лог | |
| build / compile | изгради / компилирай | „не се компилира“ |
| roles: Owner, Admin, Moderator, VIP | Собственик, Админ, Модератор, VIP | |
| phone panel | панел на телефона | |
| sign out (phones) | изключи | not an account logout |
| AI Conversation | „Разговор с ИИ“ | feature name, in quotes in sentences |
| AI agent / model | ИИ агент / модел | |
| port / router / firewall / relay | порт / рутер / защитна стена (firewall) / препредаване (relay) | |
| invite | покана / покани | |
| favorite / hidden | любими / скрити | |
| token | токен | |
| human / real player | истински играч | „жив“ means alive in CS |
| Leave them (unsaved changes) | Не ги запазвай | |
| knocked down (revive modes) | повален | |

## UI verbs

Save „Запази“ · Cancel „Отказ“ · Close „Затвори“ · Back „Назад“ · OK „OK“ · Try again „Опитай
пак“ · Undo „Отмени“ · Redo „Повтори“ · Delete „Изтрий“ · Rename „Преименувай“ · Add „Добави“ ·
Remove „Премахни“ · Copy „Копирай“ · Open „Отвори“ · Start „Стартирай“ · Stop „Спри“ · Restart
„Рестартирай“ · Change „Промени“ · Pick „Избери“ · Show „Покажи“ · Hide „Скрий“ · Search „Търси“
· Apply „Приложи“ · Reset „Нулирай“ · Install „Инсталирай“ · Send „Изпрати“ · Import „Импортирай“
· Export „Експортирай“ · Dismiss „Затвори“ · Loading… „Зареждане…“ · Saving… „Запазване…“ ·
Working… „Работи се…“.

## Feature names (docs/i18n-glossary/feature-names.md)

Nothing kept in Latin letters except brands; the players' own words in Cyrillic.

| English | Български |
|---|---|
| Game Mode Studio / Studio | Студио за режими / Студио (в Студиото, „Отвори Студиото за режими“) |
| Creature Studio / Plugin Studio | Студио за същества / Студио за плъгини |
| Game Mode Menu (in game) | менюто с режими |
| Tools | Инструменти |
| Map viewer / Radar maker / Spray maker / Nav fixer | Преглед на карти / Създаване на радар / Създаване на спрейове / Поправка на nav |
| Callouts / Crosshair & config | Калаути / Мерник и конфиг |
| Replay / Demo(s) | Реплей / демо, демота (tool „Демота“) |
| Timeline / Custom Event | Таймлайн / Собствено събитие |
| Community / Add-ons / Presets | Общност / Добавки / Пресети |
| Kit | комплект (mode kit, turret kit); defuse kit „дефюз кит“ |
| Badges | Значки |

## Editor and Studio terms

| English | Български | Notes |
|---|---|---|
| node / pin / wire | нод / пин / жица | нодът, „2 нода“, нодове; пинове; жици |
| flow (pins) | поток (пинове на потока) | |
| event / Event Graph | събитие / Граф на събитията | |
| Function / Pure / Macro | функция / чиста функция / макрос | |
| variable / local variable | променлива / локална променлива | |
| struct / enum / array / map (collection) | структура / изброяване / масив / речник | „речник“ so it never reads as a game map |
| canvas | платно | |
| entity | ентити | neuter: ентитито, ентитита |
| brush / face / vertex / edge | бръш / стена / връх / ръб | бръшове |
| texture / WAD / prefab / classname | текстура / WAD / префаб / classname | |
| grid / snapping | мрежа / прилепване към мрежата | |
| playtest | тест в играта (плейтест) | |
| compile / compiler / warning | компилирай / компилатор / предупреждение | |
| leak / pointfile | теч (leak) / pointfile | |
| breakpoint / debugger | точка на прекъсване / дебъгер | |
| creature | същество | съществата |
| wave / turret / perk / loot / crate | вълна / турела / пърк / лут / сандък | |
| overview (radar picture) | обзорна карта | |
| sprite / frame | спрайт / кадър | |
| roll / pitch / yaw | наклон / тангаж / завой | in angle lists: „(тангаж, завой, наклон)“ |
| unit(s) | единици, „ед.“ after numbers | |
| hint (bot map hint) | подсказка | |

Studio node titles: short, sentence case. Events as a statement („Рундът започна“, „Играч е
убит“), actions as imperatives („Задай здраве“, „Дай оръжие“, „Създай…“, „Премахни…“), getters as
nouns („Здраве на играча“), questions end with „?“ („Жив ли е?“, „Бот ли е?“). Pins: Then „След
това“, True / False „Да“ / „Не“, Each „Всеки път“, Done „Готово“, Result „Резултат“, Value
„Стойност“. Inside sentences node, pin and choice names go in „…“.

## Settled while translating (app namespaces)

| English | Български | Notes |
|---|---|---|
| Couldn't <do X> ({{reason}}) | „X не можа да се <направи> ({{reason}})“ / „Не можа да се запише {{path}}“ | aorist „не можа“ is gender-free; reason stays in parentheses |
| Couldn't reach <app/host> | „Няма връзка с …“ | |
| Lost track of X | „Състоянието на X вече не е известно.“ | |
| Bulgarian aorist past (3rd sg) is gender-free | „%s стартира мача“, „%s уби“ | use it for people's actions; avoid perfect participles („е направил“) |
| activity log lines (sharing describe.*) | impersonal passive: „Сървърът е стартиран“, „Бан за {{who}} за 5 минути“ | |
| busy label with a name | „Бан: {{name}}…“, „Лекуване: {{name}}…“, „Изтегляне на {{what}}“ | |
| ban / kick / mute (actions) | бан, банни / кик, кикни / мют, мютни; „Перманентен бан“; „Махни бана“ | |
| in mute (state) | „Имаш мют в чата“, „в мют“ | |
| people count | „1 човек играе“ / „5 души играят“ | |
| Shared control | Общо управление | |
| helper | помощник | |
| claim (server) | регистрирай / регистрация | |
| supporter | поддръжник | |
| Who can join / This network / Anyone with the address / Listed on Steam | Кой може да влиза / Тази мрежа / Всеки с адреса / В списъка на Steam | |
| Overview / Health (server tabs) | Преглед / Състояние | |
| Website, downloads & Discord | Сайт, изтегляния и Discord | |
| Spectators & demos | Зрители и демота | |
| Fast downloads | Бързи изтегляния | |
| dedicated server | самостоятелен сървър | |
| machine | машина | |
| bot brain | мозъкът на ботовете | |
| Valve's server files | сървърните файлове на Valve | |
| start options | параметри за стартиране | |
| tick rate | тикрейт | |
| join password / console password | парола за влизане / парола за конзолата (RCON) | |
| Join (server) | Влез | |
| Wipe and rebuild | Изтрий и изгради наново | |
| Repair / Reinstall | Поправи / Преинсталирай | |
| Run full setup | Пълна инсталация | |
| the basics | основното | |
| Backups & defaults | Резервни копия и версии по подразбиране | |
| Applications (macOS) | „Програми“ | |
| hidden server | скрит сървър | |
| map knowledge | знания за картата | |
| creation (community) | творение | |
| Browse / Installed / Publish / Yours | Разгледай / Инсталирани / Публикувай / Твое | |
| badges: Works with bots, Checked with bots, Featured, Made with Loner-Strike, Must fix, Worth a look | Работи с ботове, Проверено с ботове, Препоръчано, Направено с Loner-Strike, Задължително, Струва си да се погледне | |
| credits / credit | автори / посочи автора | |
| remix | ремикс, ремиксирай | |
| editable source | редактируем изходник | |
| GameBanana UI words (Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) | kept in English | |
| kinds of people (archetypes) | типажи | |
| trait / weight | черта / тежест | |
| regular / passing through | редовен / минава случайно | |
| AWP whore etc. (archetype nicknames) | authentic slang kept („AWP курва“, „Нервак“, „Диванен треньор“) | |
| Bot styles | Оригинал, Лоби за нубове, Паблик сървър, Смесено лоби, LAN парти, Мачмейкинг, Ветерани, Олдтаймъри, Във форма, Богове, Хакери | |
| Option labels (GMS_*) quoted in app | Фиксирано / Запълни сървъра / За всеки човек; Нормално / Минимално / Само радио / Изкл.; Понякога / Никакви; Остави / Махни; Случайно / Спаунове на отборите; Гласуване на играчите / Следващ от списъка / Случаен от списъка; Дружелюбно / Нормално / Токсично; Равен / Лек / Нормален / Силен / Преувеличен; Рядко / Посвоему / Почти винаги / Винаги; Скрито / Смесено / Рейдж | keep loner_bg.txt the same |
| Bots can be rude / Bots answer your chat / Spawn protection / Welcome screen | Ботовете могат да са груби / Ботовете отговарят на чата ти / Защита при респаун / Екран за добре дошли | |
| bot commands examples (misc botCommands.lines) | kept in English | bots only understand English (no orders/bg.ini yet) |
| radar / overview | обзорна карта; tool „Създаване на радар“ | |
| Map doctor / Map simulator | Доктор за карти / Симулатор на карти | |
| Bot people (tool) | Хората на ботовете | |
| crosshair / sensitivity | мерник / чувствителност | |
| quick switch | квик свич | |
| net graph / raw input / rate | net graph / raw input / rate | |
| Studio panels | „Подробности“ (Details), „Моят режим“ (My mode); Custom events „Собствени събития“, Data tables „Таблици с данни“, Enums „Изброявания“, Structs „Структури“, Timelines „Таймлайни“, Variables „Променливи“, Map markers „Маркери на картата“ | |
| Quick add node titles | Разклонение (Branch), Забавяне (Delay), N пъти (Do N), Веднъж (Do Once), За всеки играч (For Each Player), Цикъл For, Порта (Gate), Изведи низ (Print String), Повтаряй (Repeat), Последователност (Sequence), Цикъл While | must match studio/nodes.json titles |
| editor tools | Избор, Местене, Завъртане, Мащаб, Върхове, Кутия, Разрязване, Ентити, Текстура, Линийка, Подсказка | |
| set off (trigger) | задейства; Sets off „Задейства“, Set off by „Задейства се от“ | |
| hollow / carve / extrude / shear | изпразни / издълбай / изтегли / изкриви | |
| playtest | тест в играта | |
| frame (camera verb) | покажи | |
| dock / float | закачи / откачи | |
| leak / leak line | теч / линия на теча | |
| Content browser / drawer / Mine | браузър на съдържание / чекмедже със съдържание / „Моите“ | |
| mode kit / component / marker | комплект на режима / компонент / маркер | |

## In game (loner_bg.txt)

| English | Български | Notes |
|---|---|---|
| Game Mode Menu (title) | Меню с режими | |
| warden / prisoner / guard | началник / затворник / пазач | |
| rebel / freekill / freeday / last request | бунтар / фрикил / фридей / последно желание (LR) | |
| kill on sight (KOS) | за отстрел („%n е за отстрел“) | |
| Simon Says / Red light, green light | Саймън казва / Червена, зелена | JB_SIMON_* start with „Саймън казва“ |
| warday / hide and seek day | ден на войната / ден на криеницата | |
| armory / control room / vent | арсенал / пулт / отдушник | |
| down / out (revive) | повален / вън | |
| squad / loot up / crate / supply drop | отряд / лутвай / сандък / еърдроп | „груз“ reads Russian |
| rarity | Обикновен / Необичаен / Рядък / Епичен / Легендарен (О Н Р Е Л) | |
| compass | С СИ И ЮИ Ю ЮЗ З СЗ; zone „Зн“ | |
| place (race) | `RC_PLACE = №%d` | |
| mode settings values | „Вкл.|Изкл.“, seconds „5 с“, decimals „1,5x“ | |

## Settled while translating (Studio and its nodes)

Stock phrases in node help: "Runs this node." „Изпълнява този нод.“ · "Goes on when it's done."
„Продължава, когато е готово.“ · "Needs a wire." „Трябва жица.“ · "Optional." „По желание.“ ·
"Leave it empty to use the setting." „Остави празно, за да се ползва настройката.“ · "A wire into the
pin of the same name is used instead." „Ако има жица в едноименния пин, се ползва тя.“ · "Pick one: a,
b." „Избери: a, b.“ · "On or off." „Вкл. или изкл.“ · "A number from 0.1 to 60." „Число от 0,1 до 60.“ ·
"X: an entity (a thing in the map)" „X: ентити (нещо в картата)“ · examples „Когато започне рунд, се
изпълнява „X“.“, „Когато играч се спауне, „X“ се прочита и извежда в конзолата на сървъра.“, „„X“
извежда в конзолата на сървъра всичко, което дава.“

| English | Български | Notes |
|---|---|---|
| Round Started / Ended, Player Killed / Spawned / Joined / Left / Hurt | Рундът започна / свърши, Играч е убит / се спауна / влезе / излезе / е ранен | events as statements |
| Get / Set / Add To (variable) | Вземи / Задай / Прибави към | `nodeName.get` „Вземи {{name}}“ |
| Make X / Break X | Създай X / Разглоби X | |
| Call / Custom Event / Set Timer by Event | Извикай / Собствено събитие / Таймер за събитие | |
| Branch, Sequence, Delay, Repeat, Do Once, Do N, Gate, Flip Flop, Multi Gate | Разклонение, Последователност, Забавяне, Повтаряй, Веднъж, N пъти, Порта, Флип-флоп, Мулти порта | |
| For Each Player / Entity / Creature / Row / (array) | За всеки играч / За всяко ентити / За всяко същество / За всеки ред / За всеки | |
| Switch on X | Превключвател по X | |
| Is X (questions) | „Жив ли е?“, „Бот ли е?“, „Валиден ли е?“ | getters end with „?“ |
| pins Then / True / False / Each / Done / Completed / Loop Body / Index / Break | След това / Да / Не / Всеки път / Готово / Завършено / Тяло на цикъла / Индекс / Прекъсни | Sequence pins „След това 0“, Multi Gate „Изход 0“ |
| Spawned / Failed / Success / Moved / Failure reason | Спаунато / Неуспех / Успех / Преместено / Причина за неуспеха | Failure reason values stay English |
| At entity / At position / Local offset | При ентити / На позиция / Локално отместване | |
| spawn collision choices | Спауни винаги, без значение от колизии · Опитай място наблизо, но спауни винаги · Опитай място наблизо, не спаунвай, ако пак е заето · Не спаунвай, ако е заето · Опитвай пак на всеки N секунди, до M опита | Unreal names stay in parentheses |
| casting / handle | проверка на типа / указател | „Като играч“, „Като същество“ |
| Bots: X / Bot X / Creature X / NPC X | Ботове: x / Бот: x / Същество: x / NPC: x | „Бот: иди до“, „Същество: свой ИИ“ |
| knocked down / downed / revive | повален / повален (чака вдигане) / вдигни | „Повали“, „Вдигни“, „Играч стана“ |
| pickup / perk / cooldown / trigger volume / objective marker | бонус / пърк / кулдаун / тригер зона / маркер на цел | |
| Personality influence | Влияние на характера | |
| test run / quick check / full check | пробно пускане / бърза проверка / пълна проверка | |
| snippet | фрагмент | |
| Pitch (sound) / Volume | височина / сила | |
| Radio lines, soundtrack track names | kept in English | the game's radio VO is English; „Говорител:“ prefix for announcer lines |

## Settled by the validator review

| English | Bulgarian | Note |
|---|---|---|
| shotgun / auto shotgun | помпа / автоматична помпа | „пушка“ reads as any rifle; M3 „Помпа M3“, XM1014 „Автоматична помпа XM1014“ |
| panic (bots) | се паникьосват | never „панират“ (that's breading food) |
| rebel | се бунтуват | reflexive |
| hound | хрътка | |
| zombie | зомби (neuter) | „първото зомби“, „едно зомби“, „зомбитата“ |
| smoke grenade | смоук | not „Димка“ |
| rock the vote (verb) | пусни rtv | never an English verb phrase in a Bulgarian sentence |
| bind a key to X | биндни клавиш на X | verb, not „бинд на клавиш към“ |
| Welcome page (the app page) | Приветствие | short for the sidebar; in-game setting stays „Екран за добре дошли“ |
| Welcome, %s / Welcome | Здравей, %s / Добре дошли | not „Добре дошъл“ |
| UI card | rephrase („при всеки режим“), view toggle „Плочки“ | „карта“ means a game map |
| Not affiliated with | Не е свързан с | „Няма връзка с“ is the network-error wording |
| isn't listening (network) | не приема връзки | not „не слуша“ |
| friends reach this computer | приятелите се свързват с този компютър | |
| stays with the owner / you | остава само при собственика / при теб | „остава за“ = is left for |
| Update by itself (switch) | Автоматично обновяване | not the imperative „Обновявай сам“ |
| Ban X? They're kicked | Бан за X? Веднага получава и кик / Ако играе, получава и кик | no „Кикнат е“ |
| X was kicked / moved / is down (in game) | X получи кик / X отива при зрителите / X падна | no participles agreeing with a player name |
| copy it yourself | копирай ръчно | no „сам“ for the user |
| You're asked before it installs | Преди инсталиране ще се поиска потвърждение | |
| bans (plural) / ban (verb) | банове / банна, баннеш, банне | never „бани“ |
| kick (verb, imperfective) | киква, кикват | not „кика“ |
| announcer | говорител | not „коментатор“ |
| compiled away | изчезват при компилирането | |
| leak (sentence) | картата има теч (leak) | not „картата тече“ |
| Sore loser / Lagger | Не може да губи / Лагващ | |
| Viewer (pin) | Гледащ, „Само гледащия“ | „Зрител“ stays Spectator |
| NPC | neuter (NPC-то) | |
| weather | атмосферно време | „време“ alone clashes with time |
| render amount / glow | непрозрачност (renderamt) / светене | |
| Holds (collection type) / Item(s) (array) | Съдържа / Елемент(и) | |
| Key (keyboard) / key (data) | клавиш / ключ | |
| Map (key→value) | Речник | on map~ nodes |
| refused | се отхвърля | not „се отказва“ (gives up) |
| clear line (between points) | пряка видимост | |
| scope / armory | оптика / арсенал | |
| Gag Chat / God Mode | Гагни в чата / God mode (безсмъртие) | |
| choices | варианти (named options); FGD „възможни стойности (choices)“ | never „избори“ (elections) |
| tier | ниво | „тир“ reads as a truck |
| hosts (people) / map makers | хостове / мапъри | |
| spawner | спаунер (спаунери) | |
| precache | предзареждане | |
| alt fire (+attack2) | алтернативна стрелба | |
| wallbang / one tap | уолбенг (стрелба през стени) / уан тап | |
| texture across / down | хоризонтално / вертикално | |
| spiral staircase | вито стълбище | |
| Discard changes | „Не ги запазвай“; question „Да отхвърлиш…“ | |

## Settled in the tools graduation batch (checks, compiler, drafts)

| English | Български | Note |
|---|---|---|
| bad or repeated id | невалидно или повторено ID | Studio checks |
| orphaned (pin/setting) | осиротял / осиротяла | as in `ops.orphaned*` |
| recovery copy / draft | копие за възстановяване / чернова | Recover „Възстанови“, Discard „Отхвърли“ |
| Unsaved changes in X (quit dialog) | Незапазени промени в X | `where.*` in the locative form: „редактора на карти“, „Студиото за режими“ |
| Don't save / Quit without saving | Не запазвай / Излез без запазване | |
| interactable | интерактивен обект | |
| deprecated (Pawn) | остаряло | |
| tag / tag mismatch (Pawn) | таг / типът (тагът) не съвпада | |
| include file | include файл | |
| run-time error | грешка при изпълнение | |
| stock maps | стандартни карти | |
| gibs | парчета (gibs) | |
| `{{what}}` in `studio.check.what.the*` | Функцията / Макросът / Структурата / Собственото събитие | definite, capitalized: starts the sentence |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar,
tabs, sentences, server.json, Studio nodes, loner_bg.txt. Inflect like any noun.

- Career → **Career** (name, Latin letters, never „кариера“; no article on it, treat as feminine like „кариера“: „Нова Career“, „твоята Career“, „в Career“); where grammar needs a noun: „режим Career“, „настройките на Career“
- Careers (list) → **Твоите Career** (list title); in sentences „списъкът с Career“, „всички Career“
- New career → **Нова Career**
- Home (career tab) → **Начало**
- The week / Week → **Седмица** („Тази седмица“)
- Locker room → **Съблекалня** (the clan's IRC chat; the team's own room in sport)
- Team (tab) → **Отбор**
- League → **Лига**
- Web (in-app browser) → **Интернет** (clan sites, forum, news)
- Career settings → **Настройки на Career**
- Living world → **Жив свят**; presets Focused / Lively / Full → Сдържан / Оживен / Пълен
- Custom world → **Собствен свят** (пясъчник: без лимит на точките, извън Залата на славата)
- clan → **клан** (кланът / клана, „3 клана“, кланове; never „клуб“, „гилдия“)
- clan tag → **клан таг** (glossary)
- clan fund → **касата на клана** (header short: „Каса“); chip in → „дават пари в касата“
- night → **вечер** (feminine: вечерта; one evening's game, never „нощ“): вечер с мач, вечер със скрим, вечер с купа
- match night → **вечер с мач** (league match, counts for the table)
- scrim → **скрим** (glossary; скримове, „3 скрима“)
- rest night / free day → **свободна вечер / почивен ден**
- Play it / Watch / Let bots play → **Играй / Гледай / Остави на ботовете** (three ways a night goes; „Играй“ = start the match)
- hidden server → **скрит сървър** (glossary)
- Match simulation → **Симулация на мачовете**; Quick / Light / Balanced / Full → Бърза / Лека / Балансирана / Пълна
- Tryouts → **Проби** (page; „на пробите“, „пробна вечер“; sports word for trying out players)
- Transfers → **Трансфери** (трансфер)
- roster lock → **заключен състав** („съставът е заключен“)
- ringer → **гост-играч** (short „гост“; one night only, when you're a player short)
- bench → **резерва** (the player: „резервата“; „на пейката“); tab label „Резерва“
- Captain / Coach (role) → **Капитан / Треньор**
- caller / in-game leader (IGL) → **колър / лидер в играта (IGL)**; short „колър“, „IGL“
- Entry, AWPer, Lurker, Support, Anchor → **Ентри, AWP-ър, Лъркър, Съпорт, Анкър** (BG CS role words in Cyrillic, AWP stays Latin)
- morale / form / nerve → **морал / форма / нерви**; on fire / steady / a bit cold → в огън / стабилно / в спад (gender-free: a player can be a woman)
- Played together (chemistry) → **Сработеност** (sports word for players who know each other's game)
- Scrim reputation → **Репутация в скримовете**
- rival / Rival skill → **съперник** („вечен съперник“) / **Сила на съперниците**; Gentle / Normal / Steep → Мека / Нормална / Висока
- Consequences → **Последици**; Relaxed / Standard / Hardcore → Леки / Стандартни / Хардкор
- Pace → **Темпо**; Your own pace / Real time → Твое темпо / Реално време
- Open, Main, Premier, Invite → **kept** (division names, Latin letters)
- playoffs / semifinal / final / table → **плейофи / полуфинал / финал / класиране** („в класирането“)
- Weekend cup / Regional cups → **Купа за уикенда / Регионални купи**
- World Cyber Gathering → **kept**
- Hall of Fame / Legacy / finale → **Зала на славата / Наследство / последен сезон** („финал“ is the final match)
- Trophy cabinet / Scoreboards → **Витрина с трофеи / Таблици с резултати** (glossary scoreboard)
- Gear (era hardware from the fund) → **Хардуер** (CRT, мишка, слушалки; „екипировка“ is in-game gear)
- Away → **Отсъстващи** (person: „отсъства“: изпити, работа, местене)
- Make a player → **Създай играч**
- Co-op / officer → **Кооп / заместник** (friend with admin rights in the clan: „заместник на капитана“, short „зам.“)
- ready check (co-op) → **проверка за готовност**
- Practice → **Тренировка** (section and Career practice)
- Drills → **Упражнения**
- Dry run → **Проба на сухо** (your five walk the plans, nobody shoots back)
- Practice match / sparring clan → **Тренировъчен мач / спаринг клан**
- Lineup library / Jump throw key → **Библиотека с лайнъпи / клавиш за хвърляне в скок** (лайнъп = точно място и мерене за граната)
- Tactics (tool) → **Тактики**
- plan / Playbook / Saved throws → **план / План за мача / Запазени хвърляния**
- Plan trail → **Следа на плана**
- Quick play → **Бърза игра**
- Match reviews / the coach → **Анализи на мачовете / треньорът**; a review → „анализ“
- Quick bot test → **Бърз тест с ботове**
- test range → **стрелбище**
- Weapon Studio / Class Studio / Skin Studio → **Студио за оръжия / Студио за класове / Студио за скинове** (like Студио за същества; „в Студиото за оръжия“)
- Weapons & items → **Оръжия и предмети**
- base weapon → **базово оръжие**
- class → **клас** (класът / класа, „3 класа“)
- power / ability → **сила / способност** (a способност fires up to 4 сили)
- sticker / recolor → **стикер / пребоядисване** (пребоядисай)
- Mode balance / Bot people / Bot chat → **Баланс на режим (shipped label) / Хората на ботовете (glossary) / Чат на ботовете**
- AI Conversation → **„Разговор с ИИ“** (glossary; in quotes in sentences; never Chatty bots / Smarter chat)
- Bot voices → **Гласове на ботовете**
- voice pack / pack lines / live lines → **гласов пакет / реплики от пакета / живи реплики**
- Talk vs type → **Глас или чат**
- Mic spammers → **Спамъри на микрофона** (music and sound clips on the mic)
- Men and women → **Мъже и жени**
- Memory / Bots remember you → **Памет / Ботовете те помнят**
- Bot friends → **Приятели ботове**
- looks (Photo, Model, Voice) → **Визия (Снимка, Модел, Глас)**
- AI & voice (server tab) → **ИИ и глас** (shipped)
- Overlay / overlay key → **Овърлей / клавиш за овърлея**
- In-game menu → **Меню в играта**
- Phone page / Use on your phone → **От телефона / Използвай от телефона** (shipped settings title)
- borderless window → **прозорец без рамка**
- Share / share card → **Сподели / картичка** („картичка с резултата“; „карта“ is a game map)
- Steam Deck controls → **Управление на Steam Deck**
- Get maps & more (sidebar, was Get more „Още съдържание“) → **Карти и още**
- Create / Host / Library (hub sections) → **Създаване / Хостване / Библиотека** („Моята библиотека“)
- Your game (nav section) → **Твоята игра**
- Scouting (career tab) / scouting report → **Разузнаване** / **доклад от разузнаването**
- Recruit (career page) → **Набиране**
- forfeit / no-show → **служебна загуба / неявяване** (football words)
- wild card (regional cup) → **уайлд кард**
- trade (avenge a teammate's death) → **трейд**, трейдни (BG CS word)
- Soundboard / shoutbox → **саундборд / шаутбокс**
- off-night (co-op practice that counts) → **вечер без мач** (аим тренировка, микс)
- went live (match after warmup / lo3) → **мачът е на живо** („лайв“ in chat lines)
- crest (clan) → **емблема**
- transfer file (Hardcore career move) → **файл за пренос** (not „трансфер“, which is a player transfer)
- execute (Practice drill, Tactics) → **влизане** (на сайт), tab „Влизания“; Tactics Execute / Default / Fake → Влизане / Дефолт / Фейк
- Tactics: stop / site → **точка** (on the route) / **сайт** („сайт A“, glossary bombsite)
- IRC system lines (Locker room, career irc; keep the `* `): nick change „* {{name}} сменя ника на {{name}}|x“; topic „* Топикът е сменен: „…““; set topic „* {{name}} сменя топика: „…““; away „* {{name}} е away: …“; leave/quit „* {{name}} напуска #clan“ / „* {{name}} излиза (Ping timeout)“; „* netsplit: …“; mode „* {{name}} слага mode +m“
- [{{league}}] admin lines → normal sentence text, „вие“ for the clan („вашият мач“), stiff and formal
- smurf / smurfing → **смърф / смърфене**
- frag movie → **фраг муви**
- ace (all five) → **ейс** („направи ейс“, „ни направиха ейс“)
- Locker room mem.* (what a bot remembers of your answer) → 2nd person aorist + „ме/ми“ for the bot, gender-free: „Застана зад мен в темата за флаш бъга“, „Накара ме да зарежа сватба заради мач“
- sign (a player, tryouts/transfers) → **привлечи** (in chat lines also „вземи“); the five (tonight's) → **петорката** („в петорката“), your five → „петимата“
- off-season → **междусезоние** („до междусезонието“); Get ready (night steps) → **Подготви се**
- Locker room inside sentences → capitalized and inflected: „в Съблекалнята“, „Отвори Съблекалнята“
- co-op ready check answers: Ready → „Да, играя“ (status „Ще играе“, count „Потвърдили: N от M“), Can't tonight → „Не мога довечера“ (gender-free)
- Bot chat page: line → **реплика**, section → **секция**, turn off/on → изключи / включи; section names „Питат го…“ / „Казват му…“ / „Искат му…“ only with a noun („Искат му бомбата“), with a да-clause „Молят го да…“ (impersonal, gender-free aorist for the bot: „Уби някого“, „Умря“)
- Downloads & features → **Изтегляния и функции**; speech model / order model → **модел за реч / модел за заповеди**; live lines voice model → **гласов модел за живи реплики**; phrase matcher → „вграденото разпознаване на фрази“
- Steam Deck (Valve's bg Steam strings): View button „Бутон „Преглед““, D-pad „Д-пад“, trackpad „пад“ („левият пад“), L4/R4/L5/R5 „Бутон L4“…; unconfirmed Steam UI names in bg + English: „режим за игри (Gaming Mode)“, „Редактиране на подредбата“ (Edit Layout), „радиално меню (Radial Menu)“, шаблон „Клавиатура (WASD) и мишка“
- practice drill → **упражнение** (Build a drill „Създай упражнение“); creature drops → **плячка**; flier/flock/roost → летец / ято / виси по таваните
- coach review → **анализ**; buys full / save / force / pistol → фул бай / еко / форс / пистолетен; traded / not traded → с трейд / без трейд
- Consequence levels inside sentences → in quotes „Леки“ / „Стандартни“ / „Хардкор“ („Смени на „{{level}}““); Go on as Standard → **Продължи със стандартни последици**; Hardcore badge → „значката Хардкор“
- Graveyard / memorial (dead Hardcore clans) → **Гробище / паметник**
- caller's call (noun) / overrule → **кол** (колове) / **отмени решението му** (button „Отмени: играйте го“)
- Gear shop / Cheating claim / HLTV viewers (More menu) → **Магазин за хардуер / Обвинение в читване / Зрители в HLTV**; Living world and events → **Жив свят и събития**
- earned looks: engraved gun / clutch decal / MVP gold trim / jersey patch → **оръжие с гравюра / стикер за клъч / златен кант за MVP / нашивка**
- Game feel in matches / highlights / milestones → **Атмосфера в мачовете / акценти / постижения**; game-feel preset Custom → **Ръчно**
- Custom world badge CUSTOM → **СОБСТВЕН** („отбелязана „Собствен““)
- A league of your own / practice partner → **Своя лига / спаринг партньор**; world code / world seed → **код на света / сийд на света**
- poaching (transfers) → **примамване** („Примамване и трансфери“); PUG → **PUG** (PUG-ове; „pug“ lowercase in chat)
- away message (IRC) → **away съобщение**; Locker room memory (menu) → **Памет на Съблекалнята**
- Grudge / Derby (rival tag, word, HLTV reason) → **ВЕНДЕТА / ДЕРБИ** (tag caps), word „Вендета“ / „Дерби“, HLTV „Вендета: лоша кръв с {{clan}}“
- Career place ordinal `header.ord` → **„№ {{n}}“**; sentences that get it write „място {{place}}“ („място № 3“); bare-number {{place}} (ladder.line) also „място {{place}}“
- player stats (Career, Bot friends) → **Аим / Рефлекси / Нерви / Отборна игра / Гранати / Агресия** (Utility = „Гранати“)
- Bot friends: bring / Always bring → **покани / „Винаги кани“**; Talk vs type slider ends → **Чат / Глас**; clan radio → **Радиото на клана**
- Jump to (nav search) → **Отиди до** (button „Отиди до…“), as the editor's „Отиди до“
- custom weapons (Weapon Studio's, /weapons menu) → **собствени оръжия**; stock weapons → **стандартни оръжия**; power-up → **пауър-ъп**; projectile → **снаряд**; clip / spare ammo / pellets → **пълнител / резервни патрони / сачми**; recoil / spread → **откат / разсейване**; fire modes → Полуавтомат / Автомат / Откос / Помпа / Болтов
- custom-weapon node titles quoted in studio:inspector.weaponLogicNote → On Weapon Fire **„При изстрел с оръжието“**, On Weapon Hit **„При попадение с оръжието“**, On Projectile Land **„При приземяване на снаряд“** (shipped Weapon Fired stays „Изстрел“); Set Class → **„Задай клас“**
- Skin Studio: recolor modes Tint / Hue / Color → **Оттенък / Нюанс / Цвят**, recolor → **пребоядисване**; slots → От първо лице / В ръцете / На земята / Модел на играча; Mirror (sticker) → „Огледално“
- Export for any server → **Експорт за всеки сървър**; Base spot (Base Builder hint) → **Място за база**; Chat commands (server tab) → **Команди в чата**; More modes (category) → **Още режими**
- game option names quoted in app-06: Shop prices (GMS_LST_SHOP_SCALE) → **„Цени в магазина“**; Bots use tactics (GMS_BOT_LS_PLANS) → **„Ботовете ползват тактики“**
- Tactics template/plan names → Ръш, Влизане, Сплит, Дефолт, Фейк, Контакт, Пик и влизане, Еко ръш, Анти-еко, Плант и задържане, Стак, Пуш и отстъпване, Задържане и ретейк, Еко стак; buy options → Както обикновено / Еко / Форс
- symlink (server folders) → **символна връзка**; the game's sandbox → **изолирана среда** (shipped)
- invalid solid / Triangulate (map editor) → **невалиден бръш** („2 невалидни бръша“) / **Триангулирай** (busy „Триангулиране…“; menu „Триангулирай невалидните бръшове“)
- Terrain tool (editor + rust) → **Терен**; modes Create / Sculpt / Paint → Създай / Скулптирай / Боядисай; tools Raise / Lower / Flatten / Smooth / Noise / Walkable → Повдигни / Снижи / Изравни / Заглади / Неравности / Проходимо; Radius / Strength / Falloff → Радиус / Сила / Затихване; sculpt brush „четка“ (not бръш); Resample „Преизчисли“; heightmap „карта на височините“
- Ramp tool / surf ramp → **Рампа** / **сърф рампа**; End caps „Завършеци“, Flat top „Плосък връх“, Bank „Наклон°“
- decal / sky box / texture lights → **декал** / **небе (sky box)** / **светещи текстури**; path corners „точки на пътя“; compile profile / switches „профил за компилиране“ / „параметри“
- Background pictures (editor) → **Фонови картинки**; Strength (opacity) „Плътност“
- Weapon test (Map simulator) → **Тест на оръжие**; Time to kill „Време за убийство“, Win share „Дял победи“
- Quick bot test panel Timings → **Времена**; mode balance tester „Баланс на режим“ (shipped)
- Locker room fx.someone (stand-in for a name) → **Играчът**; fx lines put {{who}} first („{{who}}: моралът се вдига“)
- ladder (online ladder site) → **ладър**; starter (lineup) → **титуляр**
- Named bots (People tab, Looks) → **Ботове с имена** (бот с име); hobbies → **хобита** (хоби); BotProfile.db import → „Внеси“
- radar (overview tool, 2.0 English says radar) → **радар** („Създай радар“, „Има радар“; „(обзорна карта)“ where English adds „(overview)“)
- overlay pin / unpin → **Закачи / Откачи** („Закачен“); Get maps (button) → shipped **„Вземи карти“**
- ZP ammo packs → **ammo packs** (Latin, as shipped loner_bg.txt)
- bot chat (teamkill / drop a gun) → **тимкил, тимкилвам** / **дропвам, дропни** (pub slang in chat lines; Jailbreak lines use the game's „за отстрел“, „фридей“, „началник“)
- 2.0 Studio event nodes named "On X" → **„При …“** (noun phrase): „При избран клас“, „При използвана способност“, „При нов началник“, „При дадена заповед“, „При фрикил“, „При отворени килии“, „При старт на състезанието“, „При финиш“, „При заразяване“, „При край на рунд в Zombie Escape“; custom-weapon getters „Собствено оръжие в ръцете“, „Държи ли собствено оръжие?“, „Отнеми собствено оръжие“, „Отвори менюто с оръжия“ / „…с класове“; Bot Say → **„Бот: кажи“**
- Class Studio powers (node choices, HUD) → Забавяне, Замразяване, Горене, Отрова, Маркиране (червено светене), Отблъскване, Лечение, Скорост, Щит, Пауър-ъп за щети, Невидимост, Гравитация, Двоен скок, Катерене по стени, Джетпак; Apply Power → **„Приложи сила“**; Strength (power pin) → **Интензитет** („сила“ is the power itself); ability → способност („Способност 3“), cooldown → кулдаун
- map hint nodes → „Най-близка подсказка“ / „Случайна подсказка“ / „Всички подсказки“; hint kinds as toolsCommon (Място за кемпене, Снайперска позиция, Точка за удържане, Бутон, Място за база, Скок, Клякане, Зона за избягване)
- in-game Practice words: retake → **ретейк** (ретейкове), prefire → **префайър**, lineup → **лайнъп**, Flash check → **Проверка на флашката** (as the app's practice:live.flashcheck), aim range → **стрелбище**; the side in PRAC_*_EXEC → „%s, страна %s“; Game Mode Menu mode groups → Класика, Deathmatch, Едно оръжие, Зомбита, Оцеляване, Движение, Купон, RPG, Още режими; Career timeout (in-game menu) → **Тайм-аут**
- rust (server.json) settled: league tier (league editor) → **ниво** („Ниво {{n}}“), default first tier „Дивизия 1“; the World LAN in sentences → **LAN турнир**; Cheating claim in sentences → **обвинение** („Едно обвинение на сезон“); the game's fence (gamelimits, remote) → **изолираната среда на играта** (as the servers app's blockedLinks; not „оградата“)
- model sequence (weapons/classes) → **поредица** („таблица с поредици“); portal file → **файл с портали (.prt)** (as the editor's „Зареди файл с портали (.prt)…“); compile switch → **параметър**; engine limit names stay Latin with a gloss: Clipnodes (колизия), Leaves (видимост), Planes (равнини), Marksurfaces; info_compile_parameters fields stay English (Map (BSP), Brushes (CSG), Normal)
- Steam's Verify integrity of game files → **„Проверка на целостта на файловете на играта“**; the Play voice setting quoted as its label **„Говори с ботовете“**
- Add existing / adopt servers (Servers) → **„Добави сървър, който вече имаш“** (as shipped in servers.json); Remove from this computer only → **„Махни само от този компютър“** (top-up translator)
- Career league forum (everyday threads): ringer in a forum accusation → **подставен (играч)** („играха с подставен“; UI/IRC keep „гост-играч“); pub star → **паблик звезда**; bump → **ъп**; trash talk → **трашток**; map pool → **пулът карти**; sens (chat) → **сенс**; PM → **лс**; LAN café → **интернет клуб** (forum translator)
