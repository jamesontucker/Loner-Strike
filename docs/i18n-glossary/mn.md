# Mongolian (mn) glossary

AMX Mod X code `mn` (file `loner_mn.txt`). Khalkha Mongolian in Cyrillic script. Readers are
Mongolian CS 1.6 / CZ players: the PC-room (интернэт кафе) generation, today's public servers,
mixes and clans, Facebook groups and Discord. They talk Mongolian with a lot of English/Russian CS
slang written in Cyrillic: бот, мап, раунд, фраг, респаун, кемп, раш, клатч, эко, хэдшот, спаун,
сервер, пинг, админ, кик, бан. We write the UI in Mongolian (grammar, verbs, everyday words), and
use those slang nouns where players really say them, never a Russian sentence.

## Spelling

- Mongolian letters always: **ө ү** (U+04E9, U+04AF), never о/у in their place and never Latin
  lookalikes: «өөрчлөх» not «оорчлох», «үүсгэх» not «уусгэх», «хүн», «бүх», «төхөөрөмж».
- Loanwords keep their usual Mongolian spelling (сервер, раунд, файл, плагин, лог, скриншот,
  конфиг, програм, компьютер), Mongolian suffixes after them by vowel harmony (серверт,
  раундад, файлыг, плагинууд, мапыг, ботууд). After Latin-script names a hyphen is the usual
  way (Steam-д, Discord-оор), but only on fixed names we know, never on placeholders.

## Tone

- **«чи», lowercase, everywhere** (app, phone panel, in game). Why: Loner-Strike talks like a
  teammate; Mongolian CS chat, Facebook groups, Discord and streamers talk «чи» among players,
  and the other community translations made the same call (ru «ты», kk «сен», tr «sen»).
  «Та» and the polite «-на уу / -нэ үү» (Нэвтэрнэ үү) are what banks, Khan Bank, e-Mongolia use:
  it reads like a form, not a game. In practice the «чи» shows as the bare imperative
  («Мапаа сонго», «F3 дар», «Дахин оролд»); write the pronoun only where a sentence needs it
  («чиний сервер», «чамд»). Never «Та», «таны», «-на уу».
- **Buttons and menu items: verbal noun in -х** (Хадгалах, Цуцлах, Хаах, Устгах, Нээх,
  Суулгах, Эхлүүлэх, Зогсоох), as Windows, Android and Facebook in Mongolian. A short noun also
  works (Тохиргоо, Түүх). **Instructions inside sentences: bare imperative** («Мапаа сонго.»).
- **Busy labels: converb + «байна…»**: Хадгалж байна…, Ачаалж байна…, Уншиж байна…,
  Илгээж байна…, Суулгаж байна…, Шалгаж байна…, Боловсруулж байна… (Working…). With a name:
  «Үйлдэл: {{name}}…» («Кик: {{name}}…», «Эхлүүлж байна: {{name}}…»).
- **Errors**: «…-ж чадсангүй» or «…боломжгүй байна», no first person: «Апптай холбогдож
  чадсангүй.», «Файл нэмж чадсангүй.»; the reason in parentheses stays as the system gave it:
  «Холбоосыг нээж чадсангүй ({{reason}}).»
- **Done. / OK**: Done. = «Болсон.»; OK = «OK».
- **Lost track of X**: «X-ийн явцыг хянах боломжгүй болсон.» («Татлагын явцыг хянах боломжгүй
  болсон.»), never a literal «мөрөө алдлаа».
- **Things, not people**: "another one" = «өөр нэг X», never «өөр хүн»; "X's own" = «X-ийн
  өөрийн» («тоглоомын өөрийн дуу»).
- Game and OS menus keep the names the user sees: CS 1.6 has no Mongolian UI (New Game, Find
  Servers, Options stay English); Windows menus too: there is no common Mongolian Windows
  install, so «Settings → Network & Internet» stays English; macOS menus English.

## Placeholders and suffixes (vowel harmony)

- Never glue a case ending to `{{name}}`, `{{map}}`, `{{game}}` etc.: Mongolian endings follow
  the word's vowels and last sound (мапыг / серверийг / ботыг; мапад / серверт), which we can't
  know. Use a helper noun that takes the ending: «{{map}} мапыг», «{{name}} тоглогчийг»,
  «{{game}} тоглоомд», «{{mode}} горимыг», «{{file}} файлыг», «{{name}} ботыг»; or a
  «Нэр: {{x}}» form: «Мап: {{map}}», «Тоглогч: {{name}}». Most postpositions need a genitive
  before them (тухай, дээр, хувьд, дараа), so put the helper noun there too: «{{map}} мапын
  тухай», «{{game}} тоглоомын хувьд». Words that take the bare nominative are fine after a
  placeholder: «{{name}} гэх мэт», «{{name}} гэдэг», «{{name}} нэртэй».
- Numbers: in front of a noun, which takes the ending: «{{count}} ботыг», «{{n}} секундын
  дараа», «{{n}} минутын өмнө».
- In game (`%s`, `%n`), same rule: «%s тоглогч», «Мап: %s». The past tense has no person or
  gender, so «%s тоглолтыг эхлүүллээ» works for anyone.

## Plurals and numbers

- CLDR mn: `_one` and `_other`. A noun after a number stays **singular**: «1 бот», «5 бот»,
  «10 раунд», «3 мап» (never «5 ботууд»). So `_one` and `_other` are usually the same text.
- Ordinals: `_ordinal_other` only, written number + «-р»: «{{count}}-р долгион», «3-р мөр»,
  «%d-р байр». «-р» after digits is the standard written form and works for any number.
- Decimals with a point («4.2 МБ», «0.5 сек»), as the CLDR Mongolian format and Mongolian
  software; thousands with a space («16 000»), but keep «$16,000» where the text shows the
  game's own money.
- Units: КБ, МБ, ГБ, мс, сек, мин, цаг, өдөр; кГц, Гц. Studio labels: «(сек)».

## Typography

- Quotes **«…»** (inner „…“): the usual form in Mongolian print and news sites. Em dash « — »
  with spaces. No space before : ? !
- Sentence case for buttons, titles and tabs (only the first word capitalized).
- `common:listSep` «, », `listLastSep` « болон », `sentenceSep` «. ».
- **UI names inside sentences** (pages, tabs, buttons, settings, nodes, pins, choices) in «»,
  the ending on a helper noun after the closing quote: «Тохиргоо» хуудсанд, «Суулгах» товчийг
  дар, «Демо бичих» тохиргоог асаа, «Хэн нэгдэж болох» табд, «Үгүй» сонголт. Paths:
  «Тохиргоо» → «Тусламж». Button = «товч», tab = «таб», page = «хуудас», setting =
  «тохиргоо», option/choice = «сонголт», field = «талбар», panel = «самбар».
- Mongolian keyboards print the English key labels (Ctrl, Shift, Alt, Enter, Esc, Tab,
  Backspace, Delete, Space, Page Up): keyNames keep those labels; arrows «Дээш / Доош / Зүүн /
  Баруун»; mouse buttons «Хулганы зүүн / баруун / дунд товч», «Хулганы 4», wheel «Дугуй дээш /
  доош».
- In game: a Cyrillic letter is 2 bytes; chat ~190 bytes ≈ 85 letters, toasts 128 bytes ≈ 55
  letters. Prefer the short word.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, playit.gg, Tailscale, ZeroTier,
Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`), cvars, file names,
key names, MR12/MR15, HLTV, RCON, UPnP, SteamID, FastDL, HUD, FPS, NPC, AFK, VIP.
CS radio lines, soundtrack names and bot command examples (bots parse English only) stay English.

## CS gameplay

| English | Mongolian | Note |
|---|---|---|
| round | раунд | раундад, раундаас, раундын |
| match | тоглолт | «Тоглолт эхэллээ»; «матч» only in the mode name «Матч (5v5)» |
| map | мап | мапыг, мапад, мапын, мапууд; what players say («мап солих»); «газрын зураг» only for the radar/overview picture |
| bot / bots | бот / ботууд | «ботыг», «ботуудад» |
| frag / kill | фраг / алалт | scoreboard «Фраг», stats «Алалт»; "killed" «алсан» |
| death | үхэл | |
| headshot | хэдшот | (HS) in tight labels |
| spawn / spawn point | спаун / спаун цэг | |
| respawn | респаун (noun); verb «респаун болох» (intransitive), «респаун хийх» (transitive) | «Респаун хугацаа», «Үхсэн тоглогчдыг респаун хийх» |
| spawn protection | спаун хамгаалалт | |
| bomb / plant / defuse | бөмбөг / бөмбөг тавих / бөмбөг задлах (дефьюз) | «Бөмбөг тавигдлаа», «Бөмбөг задлагдлаа»; «бөмбөг» is the C4 only |
| defuse kit | дефьюз кит | |
| bombsite | бөмбөгийн цэг / A цэг, B цэг | players say «А руу», «Б руу» |
| hostage | барьцаат (барьцаалагдсан хүн) | rescue = аврах |
| Terrorist / Counter-Terrorist | террорист / контр-террорист; teams «Террористууд» / «Контр-террористууд» | short T / CT kept |
| team | баг | |
| clutch / eco / rush / camp | клатч / эко / раш / кемп | camper «кемпер», verb «кемп хийх», rush verb «раш хийх» |
| lurker / rusher | люркер / рашер | |
| knife / knife round | хутга / хутганы раунд | |
| AWP, Scout, Deagle, AK, M4, Kevlar | AWP, Scout, Deagle, AK, M4, кевлар | weapon names as the game shows |
| grenade / HE / flash / smoke | гранат / HE гранат / флаш / смок | grenades = гранатууд |
| bullet / ammo | сум / сум (нөөц сум) | tracers «сумны мөр» |
| buy / buy menu / buy time | худалдан авах / худалдан авах цэс / худалдан авах хугацаа | |
| money | мөнгө | |
| freeze time | хөлдөх хугацаа (freeze time) | `mp_freezetime` |
| warmup | халаалт | |
| half-time / overtime | тайм солигдох / овертайм | «Эхний тайм» |
| friendly fire | өөрийнхнөө буудах (FF) | short «FF» |
| bunnyhop | банихоп / бхоп | |
| spray (logo) | спрэй | spraying bullets «шүршиж буудах» |
| scoreboard | онооны самбар | |
| ping / FPS / HUD | пинг / FPS / HUD | |
| crosshair | прицел | what players say; feature name «Прицел ба конфиг» |
| radar / overview | радар / тойм зураг | |
| nav / navigation mesh | nav (навигацийн файл, .nav) | «nav файл» |
| waypoint | вэйпойнт | other bot programs' files |
| hint (bot) | ботын тэмдэг (тэмдэг) | camp spot «кемпийн цэг», sniper spot «снайперын цэг» |
| kick / ban / mute / slay / slap | кик / бан / мут / slay (алах) / slap (алгадах) | verbs «кик хийх», «бан хийх», «мут хийх» |
| admin / moderator / owner / VIP | админ / модератор / эзэн / VIP | |
| server | сервер | |
| spectator | үзэгч (спектатор) | |
| vote / rtv | санал өгөх / мап солих санал (rtv) | |
| pub server | паблик | |
| lobby | лобби | |
| tilt / teabag | тилт / тибэг | |
| wallhack / aimbot | вх (wallhack) / аймбот | |
| hacker (bot style) | читерүүд | |
| teach a map | ботод мап заах | builds the .nav |
| difficulty | хүндрэл: Хялбар / Энгийн / Хэцүү / Мэргэжилтэн | |
| personality | зан чанар | |
| regular (returning bot) | байнгын тоглогч | |
| human / real player | жинхэнэ тоглогч (бот биш) | «амьд» means alive in CS |

## Game modes

Kept as known worldwide: Deathmatch (DM), Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz &
Knivez. Mongolian players say «зомби», «жейл», «сөрф» in chat, but the mode names stay as the mode
lists show them. Translated: Classic «Сонгодог», Free for all «Бүгд бүгдийн эсрэг», (Teams)
«(баг)», (Solo) «(ганцаар)», Match (5v5) «Матч (5v5)», Knife Arena «Хутганы талбай», Pistols Only
«Зөвхөн гар буу», Deagle Only «Зөвхөн Deagle», AWP Only «Зөвхөн AWP», Grenade War «Гранатын
дайн», Fun «Фан», Racing «Уралдаан», Last Stand «Сүүлчийн хамгаалалт», Hide and Seek «Нуугдаж
тоглох», Duos «Хосууд», Squads «Багууд».

## App terms

| English | Mongolian | Note |
|---|---|---|
| app | апп | «апп» is what Mongolian users say; «аппликейшн» too long |
| game | тоглоом | |
| Play (page/button) | Тоглох | only for playing |
| play/playback (sound, demo, replay) | тоглуулах | «Тоглуулах» button |
| Servers / server | Серверүүд / сервер | |
| dedicated server | тусдаа сервер (dedicated) | |
| host / hosting | хост хийх / сервер нээх | «Тоглоомыг хост хийх» |
| Settings | Тохиргоо | |
| Tools | Хэрэгслүүд | |
| editor / map editor | засварлагч / мап засварлагч | |
| Game Mode Studio / Studio | Горимын студи / Студи | «Горимын студид», «Студид» |
| Creature Studio / Plugin Studio | Амьтдын студи / Плагины студи | |
| Game Mode Menu (in game) | горимын цэс (F3) | |
| mode / game mode | горим / тоглоомын горим | |
| mod (installed) | мод | |
| add-on / Add-ons | нэмэлт / Нэмэлтүүд | |
| preset / Presets | пресет / Пресетүүд | |
| plugin | плагин | |
| node / pin / wire | зангилаа / пин / утас | «зангилаанууд», «пинд» |
| entity / brush | энтити / браш | mapper words |
| backup / restore | нөөц хуулбар (бэкап) / сэргээх | |
| defaults | анхны тохиргоо / анхных | |
| install / reinstall / remove | суулгах / дахин суулгах / устгах | uninstall = устгах |
| update | шинэчлэх; an update «шинэчлэл» | |
| download | татах (татаж авах); downloads «татлагууд» | |
| upload | байршуулах | |
| folder / file | хавтас / файл | |
| log | лог | activity log «бүртгэл» |
| setup / Run full setup | тохируулга / «Бүрэн тохируулга» | |
| Repair | Засах | |
| build / compile | бүтээх / хөрвүүлэх (compile) | |
| Rules (page) | Дүрэм | |
| Players / Moderation / Admins | Тоглогчид / Модераци / Админууд | |
| Get more | Нэмж авах | page name |
| Community | Нийгэмлэг | |
| Maps / Mods / Sounds / Skins | Мапууд / Модууд / Дуу / Скинүүд | |
| favorite | дуртай | «Дуртай» list |
| phone panel | утасны самбар | |
| sign out (phone) | салгах | |
| report | гомдол | |
| rotation (maps) | мапын ээлж | |
| next map / map restart | дараагийн мап / мапыг дахин эхлүүлэх | |
| skin / player model | скин / тоглогчийн модель | |
| track (music) | трек | |
| AI agent / model | AI агент / модель | Mongolian tech writing keeps «AI» (хиймэл оюун ухаан) |
| AI Conversation | AI яриа | feature name; declined as a normal noun without quotes (AI яриаг асаах, AI ярианд) |
| version | хувилбар | |
| token / port / router / firewall / relay | токен / порт / роутер / галт хана / релей | |
| beta | бета | |
| badge | тэмдэг | |
| kit | иж бүрдэл | mode kit «горимын иж бүрдэл»; defuse kit «дефьюз кит» |
| History & restore | Түүх ба сэргээх | |
| focus mode | фокус горим («Фокус», «Фокусаас гарах») | |
| Shared control | Хамтын удирдлага | |
| invite | урих | |
| join (a server) | нэгдэх / орох | |
| crash | гацах/унах: «Зогссон (унасан)» | |
| simulation | симуляц | |
| password | нууц үг | |
| address | хаяг | |
| network | сүлжээ | |
| link | холбоос | |
| notification | мэдэгдэл | |
| account | бүртгэл | |

## UI verbs (buttons)

Save — Хадгалах; Cancel — Цуцлах; Close — Хаах; Back — Буцах; OK — OK; Try again — Дахин
оролдох; Undo — Буцаах; Redo — Дахин хийх; Delete — Устгах; Rename — Нэр солих; Add — Нэмэх;
Remove — Хасах; Copy — Хуулах; Paste — Буулгах; Cut — Таслах; Open — Нээх; Start — Эхлүүлэх;
Stop — Зогсоох; Restart — Дахин эхлүүлэх; Change — Өөрчлөх; Pick/Choose — Сонгох; Show —
Харуулах; Hide — Нуух; Search — Хайх; Apply — Хэрэглэх; Reset — Дахин тохируулах (to defaults
«Анхны тохиргоонд буцаах»); Install — Суулгах; Send — Илгээх; Import — Импортлох;
Export — Экспортлох; Edit — Засах; Learn — Сурах; Leave — Гарах; Dismiss — Хаах; Download —
Татах; Update — Шинэчлэх; Enable/Disable — Асаах/Унтраах; state On/Off — Асаалттай/Унтраалттай.
Undo = «Буцаах» everywhere; Cancel = «Цуцлах» (never «Болих» to keep them apart).

## Feature names

| English | Mongolian |
|---|---|
| Game Mode Studio / Studio | Горимын студи / Студи |
| Creature Studio / Plugin Studio | Амьтдын студи / Плагины студи |
| Game Mode Menu | горимын цэс |
| Tools | Хэрэгслүүд |
| Map viewer / Radar maker / Spray maker / Nav fixer | Мап үзэгч / Радар бүтээгч / Спрэй бүтээгч / Nav засагч |
| Callouts | Коллаутууд (байршлын нэрс) |
| Crosshair & config | Прицел ба конфиг |
| Replay | Реплей |
| Demo / Demos | демо / демонууд (tool «Демонууд») |
| Timeline | Цагийн шугам |
| Custom Event | Өөрийн үйл явдал (list «Өөрийн үйл явдлууд») |
| Event Graph | Үйл явдлын граф |
| Community | Нийгэмлэг |
| Add-ons / Presets / Kit / Badges / Beta | Нэмэлтүүд / Пресетүүд / иж бүрдэл / Тэмдгүүд / бета |
| Effects / Rotation / Overview / Mods / Skins | Эффектүүд / Ээлж / Тойм / Модууд / Скинүүд |

Nothing kept in Latin letters except brand names, cvars, commands, file and map names, key names,
GameBanana UI labels, programming keywords in node titles (For, While, Switch, Lerp, sin/cos).

## Studio (studio, studio/nodes)

| English | Mongolian |
|---|---|
| event / function / macro | үйл явдал / функц / макро |
| variable / local variable | хувьсагч / локал хувьсагч |
| struct / enum / array / map (collection) | бүтэц / жагсаалт (enum) / массив / толь |
| Then / True / False | «Дараа нь» / «Тийм» / «Үгүй» |
| Each / Done / Found / None | «Тус бүр» / «Дууссан» / «Олдсон» / «Хэн ч үгүй» (players), «Юу ч үгүй» |
| Result / Value / Condition | «Үр дүн» / «Утга» / «Нөхцөл» |
| Branch / Sequence / Delay / Repeat | «Салаалах» / «Дараалал» / «Саатал» / «Давтах» |
| Events (titles) | past statement: «Раунд эхэллээ», «Тоглогч алагдлаа», «Тоглогч респаун боллоо», «Бөмбөг тавигдлаа» |
| Actions (titles) | verbal noun -х: Set X «X тохируулах» («Амь тохируулах», «Хувьсагч тохируулах»), Give X «X өгөх», Spawn X «X гаргах», Remove X «X устгах», Find X «X олох» |
| Getters | noun phrase: «Тоглогчийн амь», «Тоглогчийн баг» |
| Questions | end with «?»: «Тоглогч амьд уу?», «Бот уу?» |
| health / armor | амь (HP) / хуяг | |
| reroute / comment / bookmark | чиглүүлэх цэг / тайлбар / хавчуурга |
| breakpoint / debugger | зогсох цэг / дебаггер |
| canvas | зотон |
| Test run / Playtest | туршилт («Турших») / плейтест |
| trigger volume | триггер бүс |
| cooldown | кулдаун |
| perk | перк |
| loot | лут |
| knocked down | унасан («газарт») |
| capture point | эзлэх цэг |
| Stock help: "Runs this node." | «Энэ зангилааг ажиллуулна.» |
| "Goes on when it's done." | «Дуусахаар цааш үргэлжилнэ.» |
| "Optional." / "Needs a wire." | «Заавал биш.» / «Утас хэрэгтэй.» |

## Map editor (editor)

| English | Mongolian |
|---|---|
| select / selection | сонгох / сонголт |
| brush / face / edge / vertex | браш / гадаргуу / ирмэг / орой |
| entity / point entity / brush entity | энтити / цэгэн энтити / браш энтити |
| texture | текстур |
| grid / snap | тор / торонд наах |
| leak | цоорхой (leak) |
| compile | хөрвүүлэх (compile) |
| playtest | плейтест |
| publish | нийтлэх |
| prefab / visgroup / WAD | префаб / visgroup / WAD |
| Top / Front / Side | Дээрээс / Урдаас / Хажуунаас |
| unit(s) | юнит |

## In game (loner_mn.txt)

| English | Mongolian |
|---|---|
| player actions in chat | «%s тоглолтыг эхлүүллээ» (no ending on %s) |
| warden / prisoner / guard | дарга (warden) / хоригдол / харуул |
| last request (LR) | сүүлчийн хүсэлт (LR) |
| freeday / freekill | фридэй / фрикилл |
| rarity: Common…Legendary | Энгийн / Ховорхон / Ховор / Эпик / Домогт |
| compass N NE E SE S SW W NW | Х ЗХ З ЗӨ Ө БӨ Б БХ (Хойд, Зүүн, Өмнөд, Баруун) |
| GO! | ЯВ! |

## Settled while translating (2026-12)

| English | Mongolian | Note |
|---|---|---|
| Loner-Strike + case ending | Loner-Strike-ийг / -д / -ийн / -аас / -тай | a fixed name, so the ending is safe; never on placeholders |
| game's own menus (Find Servers, LAN, New Game, Options) | kept in English | CS 1.6 has no Mongolian UI |
| bot orders (misc botCommands.lines.*) | kept in English | the bots' chat parser understands English only |
| bot people slang | authentic pub slang, not sanitized | |
| hidden server (bot learning, test runs) | нууц сервер | |
| snippet / library item | хэсэгчилсэн код / сангийн элемент | Studio, Plugin Studio |
| shotgun | шотган | what players say |
| wave (Last Stand, Studio) | долгион | «%d-р долгион» |
| squad (Studio nodes) / Squads (BR mode) | сквад / «Battle Royale: Багууд» | |
| bot styles | Анхны, Нюбуудын лобби, Паблик сервер, Холимог лобби, LAN үдэшлэг, Матчмейкинг, Хуучны тоглогчид, Ветеранууд, Төвлөрсөн, Бурхад, Читерүүд | games.json; in sentences in «» |
| Rules setting names | «Ботууд бүдүүлэг байж болно», «Спаун хамгаалалт», «Угтах дэлгэц», «Санал хураалтын горимууд»; Fixed / Fill server / Per human = Тогтмол / Серверийг дүүргэх / Хүн бүрт; lobby mood Найрсаг / Энгийн / Токсик; How blatant «Хэр ил тод»: Нууцаар / Холимог / Рейж | same in loner_mn.txt |
| Map doctor / Map simulator / Bot people / Textures & models | Мап эмч / Мап симулятор / Бот хүмүүс / Текстур ба модель | tool names |
| Studio panels | «Миний горим», «Дэлгэрэнгүй», «Асуудлууд», «Үр дүн», «Хязгаар» (Limits) | |
| Studio limit names | «Секундэд тоглогчийн команд», «Шилдэг тоглогчдын байр», «Нэг зэрэг триггер бүс», «Нэг зэрэг давтагдах дуу» | studio.limits.* and node help |
| Studio examples | Халдвар, Gun Game: лайт, Толгодын хаан, Цэнэгт нэг сум, Жаггернаут, Даалгавар өгөгч | graph identifiers inside them (Infection Started, Infect) stay as the graph names them |
| Test run / Quick check / Full check | Туршилт / Хурдан шалгалт / Бүрэн шалгалт | |
| Make it mine | Өөрийнх болгох | |
| Fire Custom Event / On Custom Event (plugins) | «Плагинуудад үйл явдал илгээх» / «Плагины үйл явдал ирлээ» | kept apart from «Өөрийн үйл явдал» |
| claim (server) / revoke | бүртгүүлэх / эрх хураах | Cancel stays «Цуцлах» |
| swear filter | хараалын шүүлтүүр | |
| fast downloads | хурдан татлага (FastDL) | |
| Push to talk | Товч дарж ярих | |
| creatures (Half-Life) | хэдкраб, гарг, гонарх, хаунд, снарк, вортигонт | |
| UI name + ending | never «Name»-ийг: put the ending on a helper noun («Засах» товчийг, «Тоглох» хуудсанд) or inside the tag (<terms>Үйлчилгээний нөхцөлийг</terms>) | |
| cheat names in bot people (asAHacker list) | wallhack, aimbot, triggerbot… kept English | people context note |
| Tour of Duty | Tour of Duty | no Mongolian CZ localization, kept |
| Simon Says (JB game) | Симон хэлэв | JB_SIMON_* start with these words |
| Red light, green light | Улаан гэрэл, ногоон гэрэл | |
| warday / hide and seek day | дайны өдөр / нуугдах өдөр | |
| kill on sight (KOS) | харсан даруй ал(на) / KOS | |
| the ring (JB) | цагираг | |
| armory / control room | зэвсгийн агуулах / удирдлагын өрөө | |
| cells (JB) | камер | |
| shotgun | шотган | |
| wave (Last Stand) | долгион | «%d-р долгион» |
| power-up | бонус | |
| extraction | гарц | |
| meeting (vote out) | хурал | |
| rarity tags C U R E L | Э Хх Х Эп Д | |
| sprite frame | кадр | |
| frame (camera fit verb) | харагдацад багтаах | |
| hint (map hints) | тэмдэг | «Тэмдэг хадгалах» |
| nav area | бүс | «Nav бүс {{id}}» |
| link (nav) / one way / both ways | холбоос / нэг чиглэлтэй / хоёр чиглэлд | |
| drop (nav) | уналт | «нэг чиглэлтэй (уналт)»; «үсрэлт» is the Jump hint |
| reach check | хүрэх шалгалт | |
| bot knowledge | ботын мэдлэг | |
| Map doctor / Map simulator / Bot people / Textures & models | Мап эмч / Мап симулятор / Бот хүмүүс / Текстур ба модель | as in existing files |
| click (shortcut sheet) | товших | «B + товших» |
| focus mode | фокус горим | |
| Content browser / Content drawer | Контент хөтөч / Контент шургуулга | «Контент хөтөч» самбарт |
| key (entity key) | түлхүүр | as in server.json |
| set off / sets off / set off by | идэвхжүүлэх / Идэвхжүүлдэг / Идэвхжүүлэгч | |
| world brush | world браш | |
| hollow / carve / merge / clip | хөндийлөх / сийлэх / нэгтгэх / огтлох | |
| extrude | сугалах | as in server.json |
| shear | хазайлгах | |
| seal (cordon) | битүүмж | |
| pane (layout) | хэсэг | |
| dock / float | бэхлэх / хөвүүлэх | |
| Inspect / Outline (panels) | Инспектор / Тойм | |
| remix | ремикс | |
| tour | аялал | «Анхны мапын аялал» |
| torus | торус | not «тор» (grid) |
| Mine (content tree) | Миний | |
| Budget (editor panel) | «Ачаалал» | kept apart from the Studio's Limits «Хязгаар» |
| Hacker cheat (no flash / smoke) | Флаш, смок нөлөөлөхгүй | GMS_GM_HACK_NOFLASH |

## Settled by the validation (2026-12)

| English | Mongolian | Note |
|---|---|---|
| Something went wrong | Алдаа гарлаа | never «Ямар нэг юм буруу боллоо» |
| another (port, key, project…) | «өөр X» / «өөр нэгийг» | never bare «өөрийг» (reads "yourself") |
| your own (add your own) | «Өөрийн файл нэмэх», «өөрийнхийгөө» as object | never «өөрийнхөө нэмэх» |
| built-in | суурилуулсан | «Суулгагдсан» is Installed |
| god mode | Годмод | app, game and Studio; «годмодыг» |
| role / claim | үүрэг / бүртгүүлэх; tab «Loner-Strike үүргүүд» | «эрх» is permission |
| application (moderator) | өргөдөл / өргөдөл гаргагч | |
| Refresh | Шинэчлэх (Шинэчилж байна…) | «Сэргээх» is Restore only |
| revive (downed teammate) | босгох | Last Stand, BR |
| unmute / muted | мут цуцлах / мут хийгдсэн | «мут авах» was ambiguous |
| recommended (badge) | тохиромжтой / санал болгосон / (зөвлөмж) | never the verbal noun «санал болгох» |
| how often | хэр байнга | «хэр олон» is how many |
| ping column | Пинг | |
| player slot | слот | «суудал» is a chair |
| double-click | давхар товших | |
| A to Z sort, ranges | A–Z, Z–A; 27015-27019, 20-32 | or «-аас … хүртэл» in full sentences |
| in N seconds | «%d секундын дараа» | never «%d сек дараа» |
| duration | хугацаа / үргэлжлэх хугацаа | «урт» is physical length |
| median | медиан | «дундаж» is the average |
| WC3 race | арьс угсаа | «уралдаан» is Racing |
| Hide and Seek in sentences | Нуугдаж тоглох | |
| vote (start a vote) | санал хураалт | «санал асуулга» is a survey |
| magazine (clip) | магазин | «сумны хайрцаг» is an ammo box |
| third / first person view | араас харах (3rd person) / нүднээс харах (1st person) | not «гуравдагч этгээд» |
| Attacker (hurt, damage, barricade) | Довтлогч | «Алагч» only on kill events |
| Viewer (icon, radar blip) | Харах тоглогч | «Үзэгч» is spectator |
| From (radio sender) | Хэнээс | «Хаанаас» stays for positions |
| keyframe | түлхүүр кадр | |
| trail | ул мөр | «мөр» is a text line |
| loot container | лутны хайрцаг | |
| rarity tier (pin) | ховорын зэрэг | «Ховор» is the tier Rare |
| Break (loop pin) | Зогсоох | keyword kept in node titles |
| enum (pin type) | жагсаалт (enum) | |
| decal | декал | |
| fog density | өтгөрөл | |
| makes X do (causative) | causee in instrumental/dative: «Ботоор … дагуулна», «Тоглогчид … гаргуулна» | never «…-хад хүргэнэ» or two accusatives |
| allow someone | dative: «Багийнханд … зөвшөөрнө» | |
| loanword endings | компьютерийн/-ээр/-ээс, баныг/баны, CT-үүд, VIP-үүд, Loner-Strike-аас/-аар, хөтчийн, сумны, тэмдгүүд, моделиуд/моделийг, импортлох/экспортлох | |
| old-timer | хуучны тоглогч | «хөгшин» is elderly |
| draw (match) | тэнцээ (noun), тэнцлээ (verb) | |


## Settled in the graduation batch (2026-12)

| English | Mongolian | Note |
|---|---|---|
| Unsaved changes / Don't save / Quit without saving | Хадгалаагүй өөрчлөлт / Хадгалахгүй / Хадгалахгүй гарах | quitGuard: «Хадгалаагүй өөрчлөлт байна: {{what}}.» (list after a colon) |
| recovery copy / Recover / Discard / Untitled | сэргээх хуулбар / Сэргээх / Устгах / Нэргүй | drafts banner: «…үлдсэн: {{name}} ({{when}}).» |
| compiler (Plugin Studio diagnostics) | хөрвүүлэгч | include / declaration / tag / deprecated = include файл / зарлалт / таг / хуучирсан |
| pure Function / orphaned (pin) | цэвэр функц / өнчирсөн | |
| plain punctuation | энгийн цэг таслал | «30 хүртэл үсэг, цифр, зай эсвэл энгийн цэг таслал» |
| {{what}} in studio.check (The Function…) | bare noun «Функц», «Макро», «Бүтэц», «Өөрийн үйл явдал»; sentence «{{what}} «{{name}}»: …» | |
| {{label}} needs X | «{{label}}: тоо хэрэгтэй.» | colon instead of a dative ending on the placeholder |
| Name «quoted» + ending | ending on a helper noun: «Саатал» зангилаа, «Хэмжээ» тохиргоог, «Мап симулятор» хэрэгслээр | |
