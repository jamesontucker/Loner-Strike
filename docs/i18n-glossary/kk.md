# Kazakh (kk) glossary

AMX Mod X code `kz` (file `loner_kz.txt`). Kazakh in Cyrillic script. Readers are Kazakh CS
1.6 / CZ players: computer-club generation, today's public servers (many of them Russian-speaking
servers), mixes and clans. They talk Kazakh with a lot of Russian/English CS slang written in
Cyrillic: бот, карта, раунд, фраг, респаун, кемпер, раш, клатч, эко, хедшот, спавн, сервер, пинг.
We write the UI in Kazakh (grammar, verbs, everyday words in Kazakh), and use those slang nouns
where players really say them, never a Russian sentence.

## Spelling

- Kazakh letters always: ә ғ қ ң ө ұ ү һ і. Not the Russian lookalikes: «қою» not «кою», «үшін»
  not «ушин», «іске қосу» not «иске косу», «ұпай» not «упай». Kazakh «і» is the Ukrainian-style
  dotted i (U+0456), never Latin i.
- Russian loanwords keep their Russian spelling (сервер, раунд, файл, плагин, редактор,
  конфиг, скриншот), with Kazakh suffixes after them by vowel harmony (серверге, раундта,
  файлды, плагиндер, картаны, ботқа, боттар).

## Tone

- **«сен», lowercase, everywhere** (app, phone panel, in game). Why: Loner-Strike talks like a
  teammate, and Kazakh CS chat, Discord and YouTube talk «сен» among players; the other
  community translations made the same call (ru «ты», tr «sen», uk «ти»). «Сіз» is what
  banks, Kaspi and government services use: it reads like a form, not a game. The bare
  imperative is the сен form: «Картаны таңда», «F3 бас», «Қайта көр».
- **Buttons and menu items: verbal noun in -у/-ю** (Сақтау, Болдырмау, Жабу, Жою, Ашу,
  Орнату, Іске қосу, Тоқтату), as Windows, Android and Telegram in Kazakh. A short noun also
  works (Баптаулар, Тарих). **Instructions inside sentences: imperative сен** («Картаны таңда»).
  Never «Сақтаңыз», «өтінеміз», «-ңыз».
- **Busy labels: passive present continuous + «…»**: Сақталуда…, Жүктелуде…, Оқылуда…,
  Жіберілуде…, Орнатылуда…, Тексерілуде…, Өңделуде… (Working…). Never first person
  («сақтап жатырмын»). With a name: «Әрекет: {{name}}…» («Кик: {{name}}…», «Іске қосылуда:
  {{name}}…»).
- **Errors**: passive «…-ылмады» or «X-у мүмкін болмады», never first person «-а алмадық»: «Қолданбаға қосылу мүмкін болмады.», «Файл қосылмады.»; reason in
  parentheses stays as the system gave it: «Сілтеме ашылмады ({{reason}}).»
- **Done. / OK**: Done. = «Дайын.»; OK = «OK».
- **Lost track of X**: «X бақылауы үзілді» («Жүктеудің бақылауы үзілді.»), never a literal
  «ізін жоғалттық».

## Placeholders and suffixes (vowel harmony)

- Never glue a suffix to `{{name}}`, `{{map}}`, `{{game}}` etc.: Kazakh suffixes depend on the
  last vowel and consonant (картаға / серверге / ботқа / файлға), which we can't know. Use a
  helper noun that takes the suffix: «{{map}} картасын», «{{name}} ойыншысына», «{{game}}
  ойынында», «{{mode}} режимін», «{{file}} файлын»; or a «Noun: {{x}}» form: «Карта: {{map}}»,
  «Ойыншы: {{name}}». Postpositions that are separate words are fine: «{{game}} үшін»,
  «{{name}} арқылы», «{{map}} туралы». «мен/пен/бен» (with) changes by the last sound:
  never after a placeholder; use «және» or «{{name}} ойыншысымен».
- Numbers: put them before a noun, which takes the suffix: «{{count}} ботты», «{{n}} секундтан
  кейін», «{{n}} мин бұрын».
- In game (`%s`, `%n`), same rule: «%s ойыншысы», «Карта: %s».

## Plurals and numbers

- CLDR kk: `_one` and `_other`. A noun after a number stays **singular**: «1 бот», «5 бот»,
  «10 раунд», «3 карта» (never «5 боттар»). So `_one` and `_other` are usually the same text.
- Ordinals: `_ordinal_other` only. The ordinal suffix (-ші/-шы/-інші) depends on the number,
  so write «{{count}}-ші» never; use «№{{count}}» or rephrase («әр {{count}} толқын сайын»).
- Decimal comma («4,2 МБ», «0,5 с»); thousands with a non-breaking space («16 000»), but keep
  «$16,000» where the text shows the game's own money.
- Units: КБ, МБ, ГБ, мс, с (секунд), мин, сағ, күн; кГц, Гц. Studio labels: «(с)».

## Typography

- Quotes «…» (inner „…“). Em dash « — » with spaces. No space before : ? !
- Sentence case for buttons, titles and tabs (only the first word capitalized), as in Kazakh.
- `common:listSep` «, », `listLastSep` « және », `sentenceSep` «. ».
- **UI names inside sentences** (pages, tabs, buttons, settings, nodes, pins, choices) in «»,
  the suffix on a helper noun after the closing quote: «Баптаулар» бетінде, «Орнату» батырмасын бас, «Демо жазу» баптауын қос, «Кім кіре алады» қойындысында,
  «Жоқ» нұсқасы. Paths: «Баптаулар» → «Көмек». Button = «батырма», tab = «қойынды», page =
  «бет», setting = «баптау», option/choice = «нұсқа», field = «өріс», panel = «панель».
- Kazakh keyboards print the English key labels (Ctrl, Shift, Alt, Enter, Esc, Tab,
  Backspace, Delete, Space; keyNames keep those labels; «бос орын пернесі» only in prose), mouse
  buttons: «Тінтуірдің сол/оң/орта батырмасы», wheel «Тінтуір дөңгелегі».
- In game: a Cyrillic letter is 2 bytes; chat ~190 bytes ≈ 85 letters, toasts 128 bytes ≈ 55
  letters. Prefer the short word.
- Studio units/labels: short nouns, «(с)».

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, playit.gg, Tailscale, ZeroTier,
Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`), cvars, file names,
key names, MR12/MR15, HLTV, RCON, UPnP, SteamID, FastDL, HUD, FPS, NPC.

## CS gameplay

| English | Kazakh | Note |
|---|---|---|
| round | раунд | раундта, раундтан |
| match | матч | |
| map | карта | картаны, картада; never «ойын алаңы» |
| bot / bots | бот / боттар | «ботқа», «боттарды» |
| frag / kill | фраг / өлтіру | scoreboard «Фраг», stats «Өлтірулер» |
| death | өлім | |
| headshot | хедшот | (HS) in tight labels |
| spawn / spawn point | спавн / спавн нүктесі | |
| respawn | респаун (noun); verb «қайта тірілу», transitive «қайта тірілту» | «Респаун уақыты», «Өлгендерді қайта тірілту» |
| spawn protection | спавндағы қорғаныс | |
| bomb / plant / defuse | бомба / бомбаны қою / бомбаны залалсыздандыру (дефьюз) | «Бомба қойылды», «Бомба залалсыздандырылды» |
| defuse kit | дефьюз-кит (сапёр жинағы) | short «дефьюз-кит» |
| bombsite | бомба нүктесі / A нүктесі, B нүктесі | players say «А-ға», «Б-ға» |
| hostage | кепілдегі адам (кепіл) | rescue = құтқару |
| Terrorist / Counter-Terrorist | террорист / спецназ; teams «Террористер» / «Спецназ» | short T / CT kept |
| team | команда | Kazakh CS says «команда», not «топ» |
| clutch / eco / rush / camp | клатч / эко / раш / кемп | camper «кемпер», verb «кемп жасау», rush verb «раш жасау» |
| lurker / rusher | люркер / рашер | |
| knife / knife round | пышақ / пышақ раунды | |
| AWP, Scout, Deagle, AK, M4, Kevlar | AWP, Scout, Deagle, AK, M4, кевлар | weapon names as the game shows |
| grenade / HE / flash / smoke | граната / HE граната / флешка / смок (түтін гранатасы) | |
| buy / buy menu / buy time | сатып алу / сатып алу мәзірі / сатып алу уақыты | «закуп» in bot chat lines |
| money | ақша | |
| freeze time | қату уақыты (freeze time) | `mp_freezetime` |
| warmup | разминка | Kazakh players say «разминка» |
| half-time / overtime | тайм ауысуы / овертайм | «Бірінші тайм» |
| friendly fire | өз командасына оқ (FF) | short «FF»; never «өз адамына оқ» |
| bunnyhop | банихоп / бхоп | |
| spray (logo) | спрей | |
| scoreboard | ұпай кестесі | |
| ping / FPS / HUD | пинг / FPS / HUD | |
| crosshair | прицел | «прицел» is what players say; feature name «Прицел және конфиг» |
| radar / overview | радар / шолу картасы | |
| nav / navigation mesh | nav (навигация файлы, .nav) | «nav-файл» |
| waypoint | вейпоинт | other bot programs' files |
| hint (bot) | ботқа арналған белгі (белгі) | camp spot «кемп нүктесі», sniper spot «снайпер нүктесі» |
| kick / ban / mute / slay / slap | кик / бан / мут / slay (өлтіру) / slap (шапалақ) | verbs «кик беру», «бан салу», «мут салу» |
| admin / moderator / owner / VIP | админ / модератор / иесі / VIP | |
| server | сервер | |
| spectator | бақылаушы (спектатор) | |
| AFK | AFK | |
| vote / rtv | дауыс беру / карта үшін дауыс беру (rtv) | |
| pub server | паблик | |
| lobby | лобби | |
| tilt | тильт | |
| teabag | тибэг | |
| wallhack / aimbot | вх (wallhack) / аимбот | |
| hacker (bot style) | читерлер | |
| teach a map | ботқа картаны үйрету | builds the .nav |
| difficulty | қиындық: Оңай / Қалыпты / Қиын / Эксперт | «сарапшы» is a TV analyst; players say «Эксперт» |
| personality | мінез | |
| regular (returning bot) | тұрақты ойыншы | |
| human / real player | нақты ойыншы (бот емес) | «тірі» means alive in CS |

## Game modes

Kept as known worldwide: Deathmatch (DM), Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz &
Knivez. Kazakh players say «зомби», «джейл», «сёрф» in chat, but the mode names stay as the mode
lists show them. Translated: Classic «Классика», Free for all «Бәрі бәріне қарсы», (Teams)
«(командалар)», (Solo) «(жеке)», Match (5v5) «Матч (5v5)», Knife Arena «Пышақ аренасы», Pistols
Only «Тек тапаншалар», Deagle Only «Тек Deagle», AWP Only «Тек AWP», Grenade War «Граната соғысы»,
Fun «Фан», Racing «Жарыс», Last Stand «Соңғы шеп», Hide and Seek «Жасырынбақ», Duos «Дуо»,
Squads «Жасақтар».

## App terms

| English | Kazakh | Note |
|---|---|---|
| app | қолданба | |
| game | ойын | «ойыныңды» |
| Play (page/button) | Ойнау | only for playing |
| play/playback (sound, demo, replay) | ойнату | «Ойнату» button |
| Servers / server | Серверлер / сервер | |
| dedicated server | бөлек сервер (dedicated) | |
| host / hosting | хост ету / сервер ашу | «Ойынды хост ету» |
| Settings | Баптаулар | |
| Tools | Құралдар | |
| editor / map editor | редактор / карта редакторы | |
| Game Mode Studio / Studio | Режимдер студиясы / Студия | «Режимдер студиясында», «Студияда» |
| Creature Studio / Plugin Studio | Тіршілік иелері студиясы / Плагиндер студиясы | |
| Game Mode Menu (in game) | режимдер мәзірі (F3) | |
| mode / game mode | режим / ойын режимі | |
| mod (installed) | мод | |
| add-on / Add-ons | қосымша / Қосымшалар | |
| preset / Presets | пресет / Пресеттер | |
| plugin | плагин | |
| node / pin / wire | түйін / пин / сым | «түйіндер», «пинге» |
| entity / brush | энтити / браш | mapper words |
| backup / restore | сақтық көшірме (бэкап) / қалпына келтіру | |
| defaults | әдепкі баптаулар / әдепкі | |
| install / reinstall / remove | орнату / қайта орнату / жою | |
| update | жаңарту | |
| download | жүктеп алу; downloads «жүктеулер» | |
| upload | жүктеп салу | |
| folder / file | бума / файл | «бума» as Windows and macOS in Kazakh |
| log | лог (журнал) | «лог» in tech, «журнал» for activity log |
| Steam | Steam | |
| setup / Run full setup | орнату / «Толық орнату» | |
| Repair | Жөндеу | |
| build / compile | жинау / компиляциялау | |
| Rules (page) | Ережелер | |
| Players / Moderation / Admins | Ойыншылар / Модерация / Админдер | |
| Get more | Тағы контент | page name |
| Community | Қауымдастық | |
| Maps / Mods / Sounds / Skins | Карталар / Модтар / Дыбыстар / Скиндер | |
| favorite | таңдаулы | |
| phone panel | телефон панелі | |
| sign out (phone) | ажырату | |
| report | шағым | |
| rotation (maps) | карталар ротациясы | |
| next map / map restart | келесі карта / картаны рестарт | |
| skin / player model | скин / ойыншы моделі | |
| track (music) | трек | |
| AI agent / model | ЖИ агенті / модель | ЖИ = жасанды интеллект |
| AI Conversation | «ЖИ-мен сөйлесу» | feature name, in quotes in sentences |
| version | нұсқа | |
| token / port / router / firewall / relay | токен / порт / роутер / брандмауэр / ретранслятор (relay) | |
| badge | белгіше | |
| kit | жинақ | mode kit «режим жинағы» |
| History & restore | Тарих және қалпына келтіру | |
| focus mode | фокус режимі («Фокус», «Фокустан шығу») | |
| Shared control | Ортақ басқару | |
| invite | шақыру | |
| join (a server) | кіру | |
| crash | құлау («Тоқтады (құлады)») | |
| simulation | симуляция | |

## UI verbs (buttons)

Save — Сақтау; Cancel — Болдырмау; Close — Жабу; Back — Артқа; OK — OK; Try again — Қайталау;
Undo — Қайтару; Redo — Қайта жасау; Delete — Жою; Rename — Атын
өзгерту; Add — Қосу; Remove — Алып тастау; Copy — Көшіру; Paste — Қою; Cut — Қиып алу; Open —
Ашу; Start — Іске қосу; Stop — Тоқтату; Restart — Қайта іске қосу; Change — Өзгерту; Pick/Choose
— Таңдау; Show — Көрсету; Hide — Жасыру; Search — Іздеу; Apply — Қолдану; Reset — Ысыру (busy «Ысырылуда…», ask «ысырасың ба?»; «әдепкіге қайтару» when
the text says "to default"; never «тастау», which reads "throw away"); Install — Орнату; Send — Жіберу; Import — Импорттау; Export —
Экспорттау; Edit — Өңдеу; Learn — Үйрену; Leave — Шығу; Dismiss — Жабу; Undo (toast) —
Қайтару. Note: Undo = «Қайтару» everywhere (Cancel already is «Болдырмау»), Redo = «Қайта
жасау». Only the Cancel button is «Болдырмау»: its passive forms read as negations, so
canceled / canceling = «тоқтатылды» / «Тоқтатылуда…», and for invites «Шақыруды жою» /
«Шақыру жойылды» / «Жойылуда…». Removing… = «Алып тасталуда…», removed = «алып тасталды».

## Feature names

| English | Kazakh |
|---|---|
| Game Mode Studio / Studio | Режимдер студиясы / Студия |
| Creature Studio / Plugin Studio | Тіршілік иелері студиясы / Плагиндер студиясы |
| Game Mode Menu | режимдер мәзірі |
| Tools | Құралдар |
| Map viewer / Radar maker / Spray maker / Nav fixer | Карта көргіш / Радар жасау / Спрей жасау / Nav түзету |
| Callouts | Коллауттар |
| Crosshair & config | Прицел және конфиг |
| Replay | Реплей |
| Demo / Demos | демо / демолар (tool «Демолар») |
| Timeline | Таймлайн |
| Custom Event | Өз оқиғасы (list «Өз оқиғалары») |
| Event Graph | Оқиғалар графы |
| Community | Қауымдастық |
| Add-ons / Presets / Kit / Badges | Қосымшалар / Пресеттер / жинақ / Белгішелер |
| Effects / Rotation / Overview / Mods / Skins | Эффекттер / Ротация / Шолу / Модтар / Скиндер |

Kept in Latin letters: brand names, cvars, commands, file and map names, key names, GameBanana
UI labels, programming keywords in node titles (For, While, Switch, Lerp, sin/cos).

## Studio (studio, studio/nodes)

| English | Kazakh |
|---|---|
| event / function / macro | оқиға / функция / макрос |
| variable / local variable | айнымалы / жергілікті айнымалы |
| struct / enum / array / map (collection) | құрылым / тізбе (enum) / массив / сөздік |
| Then / True / False | «Содан соң» / «Иә» / «Жоқ» |
| Each / Done / Found / None | «Әр жолы» / «Дайын» / «Табылды» / «Ешкім» (players), «Ештеңе» |
| Result / Value / Condition | «Нәтиже» / «Мән» / «Шарт» |
| Branch / Sequence / Delay / Repeat | «Тармақталу» / «Тізбек» / «Кідіріс» / «Қайталау» |
| Events (titles) | past statement: «Раунд басталды», «Ойыншы өлтірілді», «Ойыншы тірілді», «Бомба қойылды» |
| Actions (titles) | verbal noun -у: Set X «X орнату» («Денсаулықты орнату», «Айнымалыны орнату»), Give X «X беру», Spawn X «X жасау», Remove X «X алып тастау», Find X «X табу» |
| Getters | noun: «Ойыншы денсаулығы», «Ойыншы командасы» |
| Questions | end with «?»: «Ойыншы тірі ме?», «Бот па?» |
| reroute / comment / bookmark | бағыттау нүктесі / түсініктеме / бетбелгі |
| breakpoint / debugger | тоқтау нүктесі / жөндеуші (debugger) |
| canvas | кенеп |
| Test run / Playtest | сынақ жүргізу («Сынақ») / плейтест |
| trigger volume | триггер аймағы |
| cooldown | кулдаун |
| perk | перк |
| loot | лут |
| knocked down | құлатылған («жерде») |
| capture point | басып алу нүктесі |
| Stock help: "Runs this node." | «Осы түйінді іске қосады.» |
| "Goes on when it's done." | «Біткен соң әрі қарай жүреді.» |
| "Optional." / "Needs a wire." | «Міндетті емес.» / «Сым керек.» |

## Map editor (editor)

| English | Kazakh |
|---|---|
| select / selection | белгілеу / белгіленгені |
| brush / face / edge / vertex | браш / жақ / қыр / төбе |
| entity / point entity / brush entity | энтити / нүктелік энтити / браш-энтити |
| texture | текстура |
| grid / snap | тор / торға тарту |
| leak | саңылау (leak) |
| compile | компиляциялау |
| playtest | плейтест |
| publish | жариялау |
| prefab / visgroup / WAD | префаб / visgroup / WAD |
| Top / Front / Side | Үстінен / Алдынан / Бүйірінен |
| unit(s) | юнит |

## In game (loner_kz.txt)

| English | Kazakh |
|---|---|
| player actions in chat | «%s матчты бастады» (no suffix on %s; Kazakh past tense has no gender) |
| warden / prisoner / guard | бастық / тұтқын / күзетші |
| last request (LR) | соңғы тілек (LR) |
| freeday / freekill | фридэй / фрикилл |
| rarity: Common…Legendary | Қарапайым / Әдеттен тыс / Сирек / Эпикалық / Аңыздық |
| compass N NE E SE S SW W NW | С СШ Ш ОШ О ОБ Б СБ (Солтүстік, Шығыс, Оңтүстік, Батыс) |
| GO! | АЛҒА! |

## Settled while translating (2026-12)

| English | Kazakh | Note |
|---|---|---|
| Loner-Strike + case ending | Loner-Strike-ты / -қа / -тың / -тан / -та / -пен | a fixed name («страйк»: back vowel, voiceless к), so the suffix is safe; never on placeholders |
| bot_quota_mode: Fixed / Fill server / Per human | Тұрақты / Серверді толтыру / Әр адамға | same in loner_kz.txt |
| bot_chatter: Normal / Minimal / Radio only / Off | Қалыпты / Минимум / Тек радио / Өшірулі | |
| lobby mood: Friendly / Normal / Toxic | Мейірімді / Қалыпты / Токсик | |
| How blatant: Closet / Mixed / Rage | «Қаншалықты ашық»: Жасырын / Аралас / Рейдж | Hackers = Читерлер |
| obey: Their own way / Mostly / Always | Өзінше / Көбіне / Әрқашан | |
| mode rotation: Players vote / Next on the list / Random from the list | Ойыншылар дауысы / Тізімдегі келесі / Тізімнен кездейсоқ | |
| Bots can be rude / Spawn protection / Welcome screen / Modes in the vote | Боттар дөрекі бола алады / Спавндағы қорғаныс / Сәлемдесу экраны / Дауыс берудегі режимдер | |
| Who can join: This network / Anyone with the address / Listed on Steam | Осы желі / Мекенжайы барлардың бәрі / Steam тізімінде | |
| bot styles | Түпнұсқа, Нубтар лоббиі, Паблик, Аралас лобби, LAN-пати, Матчмейкинг, Олдтар, Ветерандар, Фокуста, Құдайлар, Читерлер | |
| personality levels | Қарапайым / Жұмсақ / Қалыпты / Күшті / Тым күшті | «асыра» is an adverb, «біркелкі» means uniform |
| Kill all / Kick all | Бәрін өлтіру / Бәрін кик | |
| game's own menus (Find Servers, LAN, New Game, Options) | kept in English | CS 1.6 has no Kazakh UI |
| Windows menus | «Параметрлер» → «Желі және интернет», «Жеке желі», «Қолданбалар», «Құпиялылық» → «Микрофон» | macOS menus kept English (System Settings → …): no Kazakh macOS UI |
| draw (match) / feed (kills, chat) / cover (shelter) | тең ойын / лента / пана | |
| Match mode | «Матч» режимі | |
| supporter | қолдаушы | «Loner-Strike қолдаушылары» |
| report (complaint) / reports | шағым / шағымдар | |
| mute / muted / unmute | мут салу / мутта / мутты алу | |
| swear filter / Star it out / Don't send it | балағат сүзгісі / Жұлдызшамен / Жібермеу | example: «бля» catches «блять» |
| claim a server | серверді тіркеу / тіркеуді алу | |
| hidden server | жасырын сервер | |
| simulation / Map simulator / Map doctor | симуляция / Карта симуляторы / Карта дәрігері | |
| fast downloads / mirror | жылдам жүктеулер / айна | |
| crash / crashed | құлау / құлады | «Тоқтады (құлады)» |
| SSH key / fingerprint / passphrase | SSH кілті / fingerprint / passphrase | provider UI words (security list, droplet, instance) kept English |
| creature names | хедкраб, гарг, гонарх, вортигонт, хаундай, снарк, ассасин; Zombie Зомби, Runner Жүгіруші, Brute Алпауыт, Spitter Түкіргіш, Soldier Сарбаз | |
| stand-in (missing model) | замена | |
| tier / enraged | тир / ашулы | |
| snippet / library item | үзінді / кітапхана элементі | same as the Studio |
| box (editor tool, cordon box) | қорап / кордон қорабы | |
| Studio panel names | «Мәліметтер», «Менің режимім», «Мәселелер», «Шектеулер» (Limits), «Лимиттер» (Budget) | |
| tool names | Карта редакторы, Режимдер студиясы, Тіршілік иелері студиясы, Плагиндер студиясы, Карта дәрігері, Карта симуляторы, Nav түзету, Коллауттар, Радар жасау, Прицел және конфиг, Бот тұлғалары, Спрей жасау, Карта көргіш, Реплей, Демолар, Текстуралар және модельдер, Қауымдастық | |
| Studio examples | Жұқпа, Gun Game: лайт, Төбе патшасы, Оқпанда бір оқ, Джаггернаут, Тапсырма беруші | graph identifiers inside them (Infection Started, Infect) stay as the graph names them |
| bot orders (misc botCommands.lines.*) | kept in English | the bots' chat parser understands English only (botchat*.ini are Latin-1); the note says so |
| AWP-шлюха, вх, аимбот, отдачасыз, разброссыз, прострелдер, бэктрек | bot people slang | authentic pub slang, not sanitized |
| Ordinal after a number | «5-толқын», «3-жол», «{{line}}-жол» | number-hyphen-noun is the standard Kazakh ordinal and works for any number |
| number ranges | «A және B аралығындағы сан», «27015–27019» | never мен/пен/бен after a number |

### In game, settled (loner_kz.txt)

| English | Kazakh | Note |
|---|---|---|
| Roll the Dice (add-on) | Кубик тастау | |
| Game Mode Menu / chat tag | Режимдер мәзірі / [Режим] | |
| kill on sight (KOS) | көрген жерде өлтіріледі; HUD/short: KOS | |
| warden / freeday / freekill / LR / warday / hide and seek day | бастық / фридэй / фрикилл / соңғы тілек / соғыс күні / жасырынбақ күні | |
| Simon Says | Саймон айтады | JB_SIMON_* start with these exact words |
| Red light, green light | Қызыл, жасыл (ЖАСЫЛ / ҚЫЗЫЛ) | |
| RC_PLACE | %d-орын | |
| compass N NE E SE S SW W NW, zone | С СШ Ш ОШ О ОБ Б СБ, А | |
| perk tags | ТӨЗ ШҚ ҚО ЖТ ЖА | |
| rarity tags | Қ Ә С Э А | |
| armory (LST) / shopkeeper | қойма / дүкенші | |
| Nightmare (LST difficulty) | Қорқынышты түс | |
| Wallbangs (hack) | Прострелдер | matches panels.json |

## Settled by the validation (2026-12)

| English | Kazakh | Note |
|---|---|---|
| aim (a player's skill) / skill | аим («аимі жақсы») / скилл | section «Скилл және аим»; the verb stays «нысана алу», target «нысана» |
| health | денсаулық | kept: the stat name, like ru «здоровье» in official builds; «HP» only where English says HP |
| medkit / flashlight / bind / shotgun / AWPer / rifle (AK, M4) | аптечка / фонарик / бинд (бинд жасау) / дробовик / авпер / автомат | player words |
| donate / game engine | донат / движок | «қозғалтқыш» is a motor |
| Competitive (5v5, players) | Турнирлік 5v5 / турнир ойыншылары | «Жарыс» is the Racing mode |
| Advanced | Кеңейтілген | «Қосымша» is Add-ons |
| Storage / What's new | Дискідегі орын / Жаңалықтар | «жад» is RAM |
| built-in | кіріктірілген | «кірістіру» is Insert |
| spectator (HLTV too) / HLTV viewers, watchers | бақылаушы / көрермендер | |
| up to date / live (values, preview) | өзекті / ағымдағы, бірден | «тірі» only means alive |
| Boss | босс (боссты, босстар) | «бос» is "empty" |
| Alien / hound pack | келімсек / хаундайлар үйірі | |
| breakable(s) | сынғыш (сынғыштар) | |
| drop (nav, one-way) | түсу, түсу жері («бір жақты түсу») | «секіру» is the Jump attribute |
| thanks | рахмет | one spelling in app and game |
| Up to {{x}} / ranges with placeholders | «ең көбі {{x}}», «Өлшемі {{size}} аспайтын», «0 – {{last}}» | дейін/кейін/кем need a case on the placeholder |
| countdowns in game | «Келесі дауыс беруге дейін: %d:%02d», «Инфекцияға дейін: %d с» | never «%d кейін» |
| server voice in game | neutral or сен, never "we" («Ойын жалғасады», «Карта ауыспайды: %s») | |
| Flip (editor) / Torus | аудару / торус | «айналдыру» is rotate, «тор» is the grid |
| Pick something first to X | «X үшін алдымен бірдеңе белгіле.» | condition first, not a trailing «…үшін» |
| Studio shared labels | Volume (sound) «Дыбыс деңгейі», trigger Volume «Аймақ»; Pitch (rotation) «Pitch», sound pitch «Тон биіктігі»; Round (math) «Дөңгелектеу»; Clear (weather, line of sight) «Ашық», Clear (array) «Тазалау»; Map (collection) «Сөздік»; Dot / Cross «Скаляр көбейтінді» / «Векторлық көбейтінді»; Key (keyboard) «Перне», Key (table) «Кілт»; Item (array) «Элемент», Item (game) «Зат»; Normal (ordinary) «Қалыпты», surface normal «Нормаль»; Solid (collision) «Өтпейтін», render solid «тұтас»; Do «Әрекет»; Box (shape) «Қорап», mystery box «жәшік»; Done (yes/no result) «Орындалды»; From (radio sender) «Кімнен»; Tolerance «Ауытқу шегі»; Every (s) «Аралық (с)» | translate the sense of that node |
| Studio Reset pins / Reset on death / Reset Components | «Ысыру» / «Өлгенде қалпына келтіру» / «Компоненттерді қалпына келтіру» | |
| loop sound / kill feed / walk (Shift) | қайталанатын дыбыс / килл-лента / ақырын жүру | |
| Roll Loot / Roll Mystery Box / Strip Weapons | Лутты кездейсоқ таңдау / Құпия жәшікті айналдыру / Қарусыздандыру | |

## Settled in the graduation batch (2026-12)

| English | Kazakh | Note |
|---|---|---|
| Unsaved changes / Don't save / Quit without saving | Сақталмаған өзгерістер / Сақтамау / Сақтамай шығу | quitGuard: «Сақталмаған өзгерістер бар: {{what}}.» (list after a colon) |
| recovery copy / Recover / Discard / Untitled | қалпына келтіру көшірмесі / Қалпына келтіру / Жою / Атаусыз | drafts banner: «…қалдырылды: {{name}} ({{when}}).» |
| compiler diagnostics: include / declaration / tag / deprecated / forward | include файлы / жариялау / тег / ескірген / forward жариялауы | code tokens stay |
| pure Function / orphaned (pin) / reroute | таза функция / жетім / бағыттау нүктесі | |
| plain punctuation | қарапайым тыныс белгісі | «ең көбі 30 әріп, сан, бос орын не қарапайым тыныс белгісі» |
| test run steps | passive busy form without «…»: «Режим жүктелуде», «Карта ауыстырылуда: {{map}}» | |
| {{what}} in studio.check (The Function…) | bare noun «Функция», «Макрос», «Құрылым», «Өз оқиғасы»; sentence «{{what}} «{{name}}»: …» | |
| wave ranges | «{{from}}-толқын», «{{from}}–{{to}} толқындар» | |

## 2.0 terms

| English | Kazakh | Note |
|---|---|---|
| Career / Careers / New career | Career / Career тізімі / Жаңа Career | name, never inflected; helper noun where grammar needs one («Career режимі», «бұл Career») |
| Home / Week / Team / League / Web | Басты / Апта / Команда / Лига / Веб | career tabs |
| Locker room | Раздевалка | the clan's IRC page (like «разминка», what players say); quoted as a UI name: «Раздевалка» бетінде / арнасында (suffix never inside the quotes) |
| Locker room memory | Раздевалка естеліктері | one fixed label (Career settings) |
| Career settings | Career баптаулары | |
| Living world | Тірі әлем | |
| clan / clan tag / clan fund | клан / клан тегі / клан қоры | chip in «қорға ақша салу» |
| night (match night, scrim, rest night) | кеш (матч кеші, скрим кеші, демалыс кеші) | off-night = «жаттығу кеші» (counts for the clan), never демалыс |
| Play it / Watch / Let bots play | Ойнау / Көру / Боттар ойнасын | one exact label each, quoted the same |
| Match simulation | Матч симуляциясы | |
| Tryouts / Transfers / roster lock | Іріктеу / Трансферлер / құрам жабылуы | |
| ringer / bench | уақытша ойыншы / запас | «запаста» |
| Captain / Coach / caller / IGL | Капитан / Бапкер / коллер / IGL | the coach (reviews) = бапкер |
| positions Entry, AWPer, Lurker, Support, Anchor | Энтри, Авпер, Люркер, Саппорт, Анкор | |
| stats Aim, Reflexes, Nerve, Teamwork, Utility, Aggression | Аим, Реакция, Жүйке, Командалық ойын, Гранаталар, Агрессия | |
| morale / form Hot, Steady, Cold / tired | рух / форма: Ыстық, Тұрақты, Суық / шаршаған | |
| rival / Rival skill Gentle, Normal, Steep / Grudge | бақталас / Қарсыластар деңгейі: Жұмсақ, Қалыпты, Қатал / Кек (tag КЕК) | Grudge one word everywhere |
| Consequences Relaxed, Standard, Hardcore | Салдар: Жеңіл, Стандарт, Хардкор | |
| Pace: Your own pace, Real time | Қарқын: Өз қарқының, Нақты уақыт | |
| playoffs / semifinal / final / table | плей-офф / жартылай финал / финал / кесте | |
| Weekend cup / Regional cups | демалыс кубогы / аймақтық кубоктар | |
| Hall of Fame / Legacy / finale | Даңқ залы / Мұра / соңғы маусым | |
| Trophy cabinet / Scoreboards / Gear | Кубок сөресі / Ұпай кестелері / Жабдық | |
| Make a player / Co-op / officer | Ойыншы жасау / Ко-оп / офицер | |
| Practice / Dry run / Practice match / sparring clan | Жаттығу / Атыссыз өту / Жаттығу матчы / спарринг кланы | |
| Tactics / plan / Playbook / Saved throws / grenade lineup | Тактика / жоспар / Жоспарлар кітабы / Сақталған лақтырыстар / лақтырыс | "Tonight's five" = «Бүгінгі бестік» (the team) |
| Plan trail / Quick play / Match reviews | Жоспар ізі / Жылдам ойын / Матч талдаулары | |
| Weapon Studio / Class Studio / Skin Studio | Қарулар студиясы / Кластар студиясы / Скиндер студиясы | |
| Bot voices / voice pack / pack lines / live lines | Бот дауыстары / дауыс пакеті / пакет жолдары / жанды жолдар | |
| Talk vs type / Mic spammers / Soundboard | Сөйлеу не жазу / Микрофон спамерлері / Саундборд | |
| Men and women / Memory (tab) / Bots remember you | Ерлер мен әйелдер / Естеліктер / Боттар сені есте сақтайды | memory = естелік; «жад» is RAM |
| Bot friends / AI & voice | Бот достар / ЖИ және дауыс | |
| Overlay / share card | Оверлей / бөлісу карточкасы | |
| Living world presets Focused / Lively / Full; Living world and events | Ықшам / Жанды / Толық; Тірі әлем және оқиғалар | |
| Career menu: Crest & tag / Storage / Looks / Away | Елтаңба және тег / Дискідегі орын / Келбет / Жоқтар | |
| Bot people mic spam: Never / Music / Sound clips | Ешқашан / Музыка / Дыбыс клиптері | |
| Bot chat (tool) / Bot people | Бот чаты / Бот тұлғалары | |
| scrim reputation / reputation Shady, Unknown, Respected, Famous | скрим беделі / бедел: Күмәнді, Белгісіз, Құрметті, Атақты | |
| forfeit / no-show / Derby / sparring team | техникалық жеңіліс / келмеді / Дерби (ДЕРБИ) / спарринг команда | |
| header.ord (place ordinal) | «{{n}}-орын» | sentences that get it never add «орын» again; bare {{place}} → «{{place}}-орын» |
| {{cup}} / {{worldLan}} in sentences | «{{cup}} турнирін», «{{worldLan}} турниріне» | never a suffix on the name |
| IRC: you join a channel | «Енді #{{chan}} арнасында сөйлесіп жатырсың» | system lines, full letters |
| IRC: topic shown / topic change | «Тақырып: «…»» / «Тақырып өзгертілді: «…»» (with actor «{{name}} тақырыпты өзгертті: «…»») | |
| IRC: join / part / quit | «{{name}} арнаға кірді» / «{{name}} арнадан шықты» / «{{name}} шықты ({{reason}})» | joined the clan «{{name}} кланға қосылды» |
| IRC: nick change / away | «* {{old}} енді {{new}} деп аталады» / «{{name}} қазір жоқ» | «* » only where English has it |
| parsed mic-spam stop phrases | «stop the music», «turn that off» kept in English, «(ағылшынша …)» | kk.ini doesn't map them |
| ready check / Get ready (night button) | дайындық тексерісі / Дайындалу | «Дайындық тексерісін бастау» |
| sports-table letters P / W / D / L | О / Ж / Т / Ұ | ойын, жеңіс, тең, ұтылыс |
| Lineup / Scout them (night steps) | Құрам / Барлау | |
| Career in a sentence about one save | «Career ойыны» («бұл Career ойынын», «басқа Career ойындарың») | never «Career-ді» |
| class / ability / power / Always on | класс (кластар, класты) / қабілет / күш / Әрқашан қосулы | stock or normal player «кәдімгі ойыншы»; effective health «нақты денсаулық» |
| knockback (push) vs recoil (kick) | «Кері итеру» / отдача | two different words; knockback stat/setting/rules/Class Studio «Кері итеру»; Weapon Studio power «Итеріліс»; "Pushed by hits" «Соққыдан итерілу» |
| class powers Dash, Double jump, Jetpack, Wall climb, Sprint, Invisible, Heal yourself, Heal the team, Shield, Scream, Freeze, Blast | Серпін, Қос секіру, Джетпак, Қабырғаға өрмелеу, Спринт, Көрінбеу, Өзіңді емдеу, Команданы емдеу, Қалқан, Айқай, Қатыру, Жарылыс | same words for Weapon Studio powers |
| bot chat placeholder ({name}, {other}) | толтырғыш | |
| practice drill / Drills / Build a drill | жаттығу сценарийі / Сценарийлер / Сценарий құрастыру | Practice page = «Жаттығу» |
| co-op: Clans you play in / Join a friend's clan | Сен ойнайтын кландар / Досыңның кланына кіру | quoted the same in the invite message |
| coach buys full / save / force / pistol | фулл / эко / форс / пистолет | |
| Locker room memory kinds Promise, Plan, Argument, Praise, Joke, Nickname, Ask | Уәде, Жоспар, Дау, Мақтау, Әзіл, Лақап ат, Өтініш | |
| creature drops / projectile / volley / roost / flock | олжа / снаряд / залп / ілініп отыру / топ | |
| Downloads & features / speech model / order model / live lines voice model | Жүктеулер және мүмкіндіктер / сөйлеу моделі / бұйрық моделі / жанды жолдардың дауыс моделі | tiers Base/Small/Big stay English; AI Conversation Light/Full = Жеңіл/Толық |
| Quick menu (F4) | Жылдам әрекеттер мәзірі | loner_kz.txt says «жылдам әрекеттер» |
| Custom world (badge CUSTOM) / Game feel / Highlights / milestone | Еркін әлем (in a sentence «Еркін әлем» ішінде, suffix never inside the quotes; badge stays CUSTOM, «Custom деп белгіленеді») / Ойын сезімі / Үздік сәттер / белес | |
| In-game leader / call (v.) / Graveyard / PSU / PUG / Practice partner / league tier | Ойын ішіндегі лидер / колл беру / Зират / БП / паг (PUG in labels) / Жаттығу серіктесі / деңгей | |
| IRC: away with a message / topic given as "topic: …" | «{{name}} қазір жоқ: «…»» / «Тақырып: «…»» | same as the fixed formats above |
| Terrain tool: Create / Sculpt / Paint; Raise, Lower, Flatten, Smooth, Noise, Walkable; heightmap | Рельеф: Жасау / Мүсіндеу / Бояу; Көтеру, Түсіру, Деңгейлеу, Тегістеу, Бұдырлау, Жүрімді; биіктік картасы | editor + rust terrain words; cell «ұяшық», falloff «Әлсіреу», Resample «Қайта бөлу» |
| Ramp tool / surf ramp / surfing | «Рампа» құралы / сёрф рампасы / сёрф | mode name stays Surf |
| invalid solid / Triangulate / engine limits | жарамсыз браш / Үшбұрыштау / движок лимиттері | «қозғалтқыш» is a motor |
| decal / sky box / texture lights / compile profile / switch (compiler) | декаль / скайбокс / текстура жарықтары / компиляция профилі / параметр | «қосқыш» is a UI on/off toggle, not a compiler flag |
| Quick bot test / Timings / heat map / hot spot / stuck spot | Жылдам бот сынағы / Уақыттар / жылу картасы / ыстық нүкте / тұрып қалған жер | |
| Get maps & more (page) / Library (hub) | Тағы контент / Кітапхана | lead ruling: the page keeps the shipped «Тағы контент» (never «Карталар мен контент»); Library was «Менің жинағым» |
| Weapon test (Map simulator) / Time to kill / Win share | Қару сынағы / Өлтіру уақыты / Жеңіс үлесі | |
| IRC: mode change / part with channel | «* {{name}} +m режимін қойды» / «* {{name}} #findclan арнасынан шықты (…)» | quit with a reason «* {{name}} шықты (Ping timeout)»; «* » only where English has it, same formats as the IRC rows above |
| game option labels (loner_kz.txt) Shop prices (GMS_LST_SHOP_SCALE) / Bots use tactics (GMS_BOT_LS_PLANS) | Дүкен бағалары / Боттар тактика қолданады | quoted so in app-06 (rules, tactics); Gun menu stays the shipped «Мылтық мәзірі» |
| custom-weapon events (nodes wpn~*): On Weapon Fire, On Alt Fire, On Weapon Hit, On Projectile Land / Touch / Bounce, On Weapon Reload, On Weapon Equip, On Weapon Kill, On Item Used, On Custom Weapon Bought | Қару атқанда, Қосымша атыс болғанда, Қару тигенде, Снаряд түскенде / жанасқанда / серпілгенде, Қару оқталғанда, Қару қолға алынғанда, Қару өлтіргенде, Зат қолданылғанда, Өз қаруы сатып алынғанда | «-ғанда» form, clearly apart from the shipped past-tense «Қарудан атылды», «Снаряд тиді»; app-06 quotes the first three |
| custom weapon(s) / alt fire / fire modes Semi, Auto, Burst, Pump, Bolt | өз қаруы, өз қарулары / қосымша атыс / Бір-бірлеп, Авто, Серия, Помпа, Затвор | as community/health already ship «өз қарулары» |
| Weapon Studio powers (bh.*) | Телепорт, Итеріліс, Өзіңді серпу, Тарту, Ілгек, Босату, Қатыру, Баяулату, Өртеу, Улау, Емдеу, Вампиризм, Минаға айналу, Жарып жіберу, Нысанаға ұмтылу, Гравитация, Қалқан, Тіршілік иесін шығару, Зум, Қуаттау, Режим ауыстыру, Оқ ұрлау, Белгілеу, Зақым, Жарылыс, Снарядтар ұшыру, Серпін, Джетпак, Жылдамдық, Көрінбеу, Зақым күшейткіші, Бронь, Оқ-дәрі, Қос секіру, Қабырғаға өрмелеу, Аура, Айқай | class power words above where they overlap |
| damage (Weapon/Class Studio, share cards) / armor / test range | зақым / бронь / полигон («3D полигон») | one word for damage across the app, as the shipped locale (studio nodes, creatures, server) writes it; never «залал» (validator 2, app-06) |
| Skin Studio: Tint / Hue / Color (recolor modes); Mirror (sticker); slots First person / In hands / On the ground | Түстеу / Реңк / Түс; Шағылыстыру; Бірінші адамнан / Қолда / Жерде | Put in my game «Ойыныма қою», Take out «Ойыннан алу», Send to my server «Серверіме жіберу…» |
| Tactics: stop / group / spot (post-plant) / site | аялдама / топ / орын / нүкте | templates Раш, Экзекьют, Сплит, Дефолт, Фейк, Контакт, Эко раш, Анти-эко, Стак (typed plan names) |
| Jump to / Base spot | Өту / База орны | Jump to = the editor's Go to «Өту»; Host (hub): see the nav hubs row |
| notifications (OS) vs messages / trash talk / Accessibility, Color vision | хабарландыру vs хабарлама / қоқан-лоқы / Арнайы мүмкіндіктер, Түсті көру | |
| Looks dialog: Photo / Model / CT side, T side / Automatic / Game models / Custom models / Mic spam / By personality | Фото / Модель / CT жағы, T жағы / Автоматты / Ойын модельдері / Өз модельдерің / Микрофон спамы / Мінезіне қарай | Looks = «Келбет»; title «{{name}}: келбет»; Skin Studio group «Скиндер студиясы» |
| named bot / Named bots (tab) / Hobbies / Names & friends / Kind of person | есімі бар бот / Есімі бар боттар / Хоббилер / Есімдер және достар / Адам типі | as bots:micspam.howPeople ships «Есімі бар бот»; skill bands Нуб / Орташа / Мықты / Про |
| Practice drills: Grenades, Prefire, Retakes, Aim & DM warmup, Executes, Review; Lineup library; rethrow / path preview / flash check; Era demos; sparring side; game units | Гранаталар, Префайр, Ретейк, Аим және DM разминка, Экзекьют, Талдау; Лақтырыстар кітапханасы; Қайта лақтыру / Траекторияны көру / Флешті тексеру; Дәуір демолары; спарринг жағы; юнит | off-night button «Жаттығу кеші ретінде есептеу»; kind tag Custom «Өзіңдікі» |
| overview (now "radar" in English) / overview key | Радар («Радар жасау», «Радары бар», «Радарды орнату») / шолу пернесі | «шолу картасы» kept in parentheses where English says "(overview)" |
| Overlay pin / unpin / borderless / Start the game borderless | Бекіту / Босату / жиексіз терезе / «Ойынды жиексіз іске қосу» | Settings › Overlay = «Баптаулар» › «Оверлей» |
| nav hubs Career, Play, Host, Create, Library, Community; Quick play; Bot memory; groups Content, Yours, In a game | Career, Ойнау, Хостинг, Жасау, Кітапхана, Қауымдастық; Жылдам ойын; Бот естеліктері; Контент, Сенікі, Ойын ішінде | Create = «Жасау» (nav:section.tools, nav:hub.create, «Жасау» ішінде ашу; lead 12:13); group.tools stays «Құралдар»; Host = «Хостинг» everywhere, also where classes/weapons send.noServers quote it |
| mod pack (whole download) / Add a folder | пакет (tag «Пакет») / Бума қосу | |
| knockback in game settings and Rules tables | «Кері итеру» | as loner_kz GMS_GM_ZE_KNOCKBACK; Weapon Studio power stays «Итеріліс», range tag «Итерілді»; recoil «отдача» |
| game option values quoted in rules notes (for loner_kz.txt) | GMS_BOT_LS_PLANS_V Ешқашан\|Кейде\|Әрқашан; GMS_GM_BOTVOICE_TALK_V Әрқашан жазады\|Көбіне жазады\|Кейде сөйлейді\|Паблик сияқты\|Көбіне сөйлейді\|Әрқашан сөйлейді; GMS_GM_MICSPAM_BOTS_V Сирек\|Біраз\|Көп; GMS_GM_MICSPAM_RATE_V Анда-санда\|Жиі\|Үнемі; GMS_BB_UNLOCKS_V Классика\|Жылдамырақ\|Бәрі ашық; GMS_SH_SAVEXP_V Сақталады\|Тек осы карта; GMS_HNS_REMOVEDOORS_V Алынған\|Қалдырылған; GMS_LST_ALIVE_MAX_V Авто\|24\|48\|96; GMS_LS_AMMO_SCARCE_V Тапшы\|Қалыпты; GMS_BR_DROPIN_V Аспаннан түсу\|Жерде; GMS_DEATHRUN_LIFESYSTEM_V Өшірулі\|Фраг үшін\|Фраг және T жеңістері; GMS_GM_BOTBUILD_PER_BASE_V Шексіз\|2\|3\|4; GMS_ZP_KNOCKBACK «Кері итеру» | app-05 rules notes quote these; On/Off stay Қосулы/Өшірулі; Respawn «Респаун», Footsteps «Қадам дыбыстары», Classic 4 / «Стандарт 8» as shipped |
| Bots page order examples (misc:botCommands.lines.*) | phrases kk.ini maps in Kazakh (артымнан жүр, б-ға бар, а-ға раш, шегін, мидке смок, бомбаны маған бер…); phrases it doesn't map stay English | replaces the older "kept in English" row |
| damage (one word app-wide, validator app-06) / grenade fuse / Create (nav, lead 12:13) | зақым («Зақым», «зақымы», «Секундына зақым», power «Зақым күшейткіші») / запал / «Жасау» | shipped kk has зақым 138x, залал 0x: replaces the «залал» rows above; group Tools stays «Құралдар» |
| grenade/projectile fuse (lead 12:20) | Жарылу таймері | replaces «запал» above; damage stays «зақым» |
| new node titles (nodes-01): Bot Say; Held / Is Holding / Has / Take Custom Weapon; Open Weapons Menu | Бот: чатқа жазу; Өз қаруы: қолдағысы; Өз қаруы: қолында ма?; Өз қаруын алып жүр ме?; Өз қаруын тартып алу; Қарулар мәзірін ашу | kept apart from shipped «Қаруы бар ма?», «Қаруды алып тастау» |
| class nodes (cls~): On Class Chosen, On Ability Used, Set Class, Get Class, Is Class, Use Ability, Reset Ability Cooldown, Open Class Menu; slots | Класс таңдалғанда, Қабілет қолданылғанда, Класс орнату, Ойыншы класы, Класы сәйкес пе?, Қабілетті қолдану, Қабілет кулдаунын ысыру, Класс мәзірін ашу; Қабілет 1–16, Барлығы | |
| power nodes (power~): Apply / Clear / Has Power; Mark (red glow); Damage boost | Күш қолдану / Күштерді алып тастау / Күші бар ма?; Белгілеу (қызыл жарқыл); Зақым күшейткіші | pins Күш, Қуаты, Секунд, Кім, Қолданылды |
| hint nodes (hint~): Nearest / Random / All Hints | Ең жақын бот белгісі / Кездейсоқ бот белгісі / Барлық бот белгілері | «бот белгісі» so they don't clash with map-marker «Белгі…» titles; kinds = toolsCommon hint kinds |
| jail nodes + order choices | Бастық тағайындалғанда, Бұйрық берілгенде, Тұтқын KOS болғанда, Фрикилл болғанда, Соңғы тілек басталғанда/аяқталғанда, Камералар ашылғанда, Қазіргі бастық, Тұтқын KOS па?, Бұйрық беру; Камераларды ашу, Фридэй, Тұрған жерде қалу, Бастықтың соңынан еру, Бару, Жарыс, Бокс, Саймон айтады, Қызыл, жасыл, Соңғы әрекет еткен шығады, Жасырынбақ, Бұйрықты тоқтату | |
| race / ZE nodes | Жарыс басталғанда, Чекпоинттен өткенде, Айналым біткенде, Мәреге жеткенде, Жарыс аяқталғанда, Жарыстағы орны; Алғашқы зомби таңдалғанда, Жұқтырылғанда, Адам батырманы басқанда (ZE), Қашу жолы ашылғанда, Қашып құтылғанда, ZE раунды аяқталғанда, Зомби ме? | |
| bot goal kind Hunt (bots~goal / goal_clear) | Аулау (ойыншыны, қайда барса да) / Аулау | |
| game option values (loner_kz 2.0, for app-05) | GMS_GM_WOMEN_V Бәрі ер\|Көбі ер\|Біраз әйел\|Тең жартысы\|Бәрі әйел; GMS_LST_FLIERS_V Өшірулі\|Толқын кестесі бойынша\|Ертерек; GMS_LST_WAIT_HUMAN/GMS_BR_WAIT_HUMAN_V Адамды күту\|Боттар бәрібір ойнайды; GMS_KZ_CHECKPOINTS_V Рұқсат\|Өшірулі (тек про өту); GMS_LST_HE_CARRY_V 1 (ойындағыдай)\|3\|5; armor V Жоқ\|Кевлар\|Кевлар + дулыға | labels: Тек боттармен қорғаныс / Тек боттармен ойындар, Өлгеннің жәшігі, Дауыстан естілгенді көрсету |
| Practice menu (PRAC_*): Path preview / Real trail / Flash check / Rethrow / bot spot / plant spot / spawn | Траекторияны көру / Нақты траектория / Флешті тексеру / Қайта лақтыру / бот позициясы / плент нүктесі / спавн | lineup in game = «лақтырыс»; drill = «сценарий» in chat, page «Жаттығу» |
| stock weapon / behavior (Weapon Studio checks) / transfer file | стандарт қару / күш (as the UI's Power) / трансфер файлы | rust weapons/classes checks; vacation stays the shipped «демалыс» |
| qualify (LAN) / take over a clan / Division 1 (default tier) | жолдама алу / басқаруға алу / «1-дивизион», «{{n}}-деңгей» | career league rust |
| compile budget Leaves / Planes / Clipnodes / Marksurfaces | Листтер (көріну) / Жазықтықтар / Clipnode-тар (соқтығысу) / Marksurfaces | info_compile_parameters field names (Map (BSP), Brushes (CSG), Normal) stay English like other entity-form fields |
| bot chat: placeholders {spot} / {place} / {moment_map} / {item} | «{spot} жағын», «{place} жақта», «{moment_map} картасында», «{item} қайда» / «...: {item}» | helper noun after the placeholder takes the suffix; {said}/{ask}/{job} (English from code) after «өзің айттың:» or in parentheses |
| bot chat: unfriend / add back / bodyguard (trade buddy) | достан өшіру / мен де қостым / бодигард | friends.ini, memory.ini |
| bot chat: man / dude (to {other} or any player) | досым | neutral; never бро/брат/жігіттер for a single unknown player |
| Career transfer file / take over a clan (validator 1, rust-01) | тасымалдау файлы / кланды қолға алу | replaces «трансфер файлы» and «басқаруға алу» in the rows above: the app finals ship «Тасымалдау файлы» and «Кланды қолға алу»; «Трансферлер» stays player transfers; fence (gamelimits) = «ойын шектеуі» as servers ships «шектеу» |
| Show what voice heard (GMS_GM_VOICE_HEARD, validator 1 game-01) | Дауыс естігенін көрсету | replaces «Дауыстан естілгенді көрсету» in the game option row above; no app label quotes it |
| Add existing / adopt servers; Remove from this computer only (top-up translator) | «Бұрыннан ұстап жүргеніңді қосу» (as shipped in servers.json); «Тек осы компьютерден алып тастау» | Remove = «Алып тастау» as admins ships; {{host}} framed as «{{host}} машинасында» |
- Career league forum (everyday threads): ringer in a forum accusation → **бөтен ойыншы** («бөтен ойыншымен ойнады»; UI keeps «уақытша ойыншы»); smurf → **смурф**; pub star → **паблик жұлдызы**; bump → **ап**; PM → **лс**; sponsor → **демеуші**; map pool → **карта пулы**; trash talk → **трэш-ток**; admin posts keep the «Admin:» prefix as in more.forum.verdict (forum translator)
