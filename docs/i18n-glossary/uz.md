# Uzbek (uz) glossary

AMX Mod X code `uz` (file `loner_uz.txt`). Uzbek in the modern **Latin** script. Readers are
Uzbek CS 1.6 / CZ players: the computer-club (kompyuter klub) generation, today's public servers
(many of them Russian-speaking CIS servers), mixes and clans, Telegram groups and YouTube. They
talk Uzbek with a lot of Russian/English CS slang written in Latin letters: bot, karta, raund,
frag, respawn, kemper, rash, klatch, eko, server, ping, admin, ban, kik, pritsel, razminka. We
write the UI in Uzbek (grammar, verbs, everyday words in Uzbek) and use those slang nouns where
players really say them, never a Russian sentence and never dictionary Uzbek that no gamer uses
(no "xarita" for a CS map, no "jang maydoni").

## Spelling (Latin alphabet)

- **o‘ and g‘ with ‘ (U+2018, left single quotation mark)** everywhere: o‘yin, o‘yinchi,
  o‘rnatish, o‘chirish, to‘lqin, g‘alaba, sog‘liq, O‘ynash. Never ʻ (U+02BB), never a plain
  apostrophe ', never a backtick. The app's heading font has U+2018.
- **Tutuq belgisi (glottal stop) with ’ (U+2019)**: ma’lumot, sun’iy, e’lon, ta’sir, san’at,
  qat’iy, mo‘’jiza, a’zo, jur’at.
- sh, ch, ng are plain digraphs (shart, chiqish, yangilash). Capital O‘ / G‘ keep the ‘ (O‘yin).
- Russian/international loanwords follow official Uzbek Latin spelling: server, fayl, plagin,
  versiya, rotatsiya, moderatsiya, kompilyatsiya, simulyatsiya, konfiguratsiya (konfig),
  sertifikat, menyu, rejim, pritsel, granata, razminka, skrinshot, brandmauer.
- Uzbek suffixes are not vowel-harmonic, but -ga becomes -ka/-qa after k/g/q (bankka, ko‘kka,
  qishloqqa), and -ni/-ning/-da/-dan attach to any word. After an English or Latin name we still
  don't attach (see Placeholders).

## Tone

- **siz, everywhere** (app, phone panel, in game), but casual and short, never bureaucratic.
  Why: every Uzbek-language interface players use daily (Telegram, Windows, Android, Google,
  Steam's store pages in Uzbek-speaking groups, Uzbek game localizations such as mobile shooters)
  addresses the user with the polite imperative -ing (Tanlang, Bosing, Kiriting). A bare sen
  imperative written by an app ("Kartani tanla", "Bos") reads curt or childish in Uzbek, unlike
  Russian «ты» or Turkish "sen"; the friendly tone comes from short sentences and slang nouns,
  not from sen. No "Hurmatli foydalanuvchi", no "iltimos" in every sentence (only where English
  says please or a request is really polite), no "-ingiz shart".
- **Buttons and menu items: verbal noun -sh / -ish** (Saqlash, Bekor qilish, Yopish, O‘chirish,
  Ochish, O‘rnatish, Ishga tushirish, To‘xtatish, Tanlash), as Telegram, Windows and Android in
  Uzbek. A short noun also works (Sozlamalar, Tarix). **Instructions inside sentences: polite
  imperative -ing** ("Kartani tanlang", "F3 tugmasini bosing", "Qayta urinib ko‘ring").
- **Busy labels: passive present continuous -moqda + "…"**: Saqlanmoqda…, Yuklanmoqda…,
  O‘qilmoqda…, Yuborilmoqda…, O‘rnatilmoqda…, Tekshirilmoqda…, Ishlanmoqda… (Working…),
  Ulanmoqda… (Connecting…). Never first person ("saqlayapman"). With a name: "Amal: {{name}}…"
  ("Kik: {{name}}…", "Ishga tushirilmoqda: {{name}}…").
- **Errors**: impersonal "-ib bo‘lmadi" (couldn't) or passive "-madi": "Saqlab bo‘lmadi.",
  "Ilovaga ulanib bo‘lmadi.", "Fayl qo‘shilmadi."; never "qila olmadik". The reason in
  parentheses stays as the system gave it: "Havolani ochib bo‘lmadi ({{reason}})."
- **Done. / OK**: Done. = "Tayyor."; OK = "OK"; Got it = "Tushunarli".
- **Lost track of X**: "X kuzatuvi uzildi" ("Yuklab olish kuzatuvi uzildi."), never a literal
  "izini yo‘qotdik".
- **Things, not people**: "another one" = boshqasi / boshqa bir X (never "boshqa birov" =
  someone else); "X's own" = X ning o‘z Y (o‘yinning o‘z ovozi).

## Placeholders and suffixes

- Never attach a case ending to `{{name}}`, `{{map}}`, `{{game}}`, `{{mode}}`, `{{file}}`... directly
  ("{{map}}ni", "{{name}}ga"): the name can end in k/g/q (-ka/-qa), in a digit, in a quote or a
  bracket, and an English name with an Uzbek ending glued on reads badly. Use a helper noun that
  takes the ending: "{{map}} kartasini", "{{name}} o‘yinchisiga", "{{game}} o‘yinida", "{{mode}}
  rejimini", "{{file}} faylini", "{{name}} nomli server"; or a "Noun: {{x}}" form: "Karta: {{map}}",
  "O‘yinchi: {{name}}". Postpositions that are separate words are fine: "{{game}} uchun",
  "{{name}} bilan", "{{map}} haqida", "{{name}} orqali", "{{path}} ichida".
- A placeholder as the subject needs no ending: "{{name}} serverga kirdi", "%s bombani qo‘ydi".
- Numbers: before a noun, which takes the ending: "{{count}} ta botni", "{{n}} soniyadan keyin",
  "{{n}} daq oldin".
- In game (`%s`, `%n`): same rule: "%s o‘yinchisi", "Karta: %s".

## Plurals and numbers

- CLDR uz: `_one` and `_other`. A noun after a number stays **singular**, and countable things take
  the counter **ta**: "1 ta bot", "5 ta bot", "3 ta karta", "10 ta fayl" (never "5 botlar"). Units
  and measures take no "ta": "5 soniya", "10 raund" is fine without ta in compact labels, "4,2 MB",
  "30 daqiqa", "2 kun". So `_one` and `_other` are usually the same text.
- Ordinals: Uzbek writes ordinal numerals with a hyphen: "{{count}}-to‘lqin", "1-o‘rin",
  "3-raund" (reads "uchinchi"). Write `_ordinal_other` only ("har {{count}}-to‘lqinda").
- Decimal comma ("4,2 MB", "0,5 s"); thousands with a space ("16 000"), but keep "$16,000" where
  the text shows the game's own money.
- Units: KB, MB, GB, ms, s (soniya), daq (daqiqa), soat, kun; kHz, Hz. Studio labels: "(s)".
  "{{n}} daq oldin", "{{n}} soat oldin", "kecha".

## Typography

- Quotes **«…»** (inner “…”), as Uzbek print, news sites and textbooks. Em dash " — " with
  spaces. No space before : ? !
- Sentence case for buttons, titles and tabs (only the first word capitalized), as in Uzbek.
- `common:listSep` ", ", `listLastSep` " va ", `sentenceSep` ". ".
- **UI names inside sentences** (pages, tabs, buttons, settings, nodes, pins, choices) in «», the
  ending on a helper noun after the closing quote: «Sozlamalar» bo‘limida, «O‘rnatish» tugmasini
  bosing, «Demo yozish» sozlamasini yoqing, «Kim kira oladi» varag‘ida, «Yo‘q» varianti. Paths:
  «Sozlamalar» → «Yordam». Button = "tugma", tab = "varaq", page = "sahifa", section = "bo‘lim",
  setting = "sozlama", option/choice = "variant", field = "maydon", panel = "panel", link =
  "havola".
- Uzbek keyboards print the English key labels (Ctrl, Shift, Alt, Enter, Esc, Tab, Backspace,
  Delete, Space, Page Up...): keyNames keep those labels; "Probel" only in prose. Arrow keys
  "Yuqoriga / Pastga / Chapga / O‘ngga". Mouse: "Sichqonchaning chap / o‘ng / o‘rta tugmasi",
  wheel "Sichqoncha g‘ildiragi"; click in combos "bosish" ("Shift + bosish").
- In game: o‘ and g‘ are 4 bytes (letter + 3-byte ‘), ’ is 3 bytes; everything else is ASCII.
  Chat ~190 bytes, toasts 128 bytes: prefer the short word, drop filler.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, Telegram, YaPB, PODBot, playit.gg, Tailscale,
ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`), cvars, file
names, key names, MR12/MR15, HLTV, RCON, UPnP, SteamID, FastDL, HUD, FPS, NPC.

## CS gameplay

| English | Uzbek | Note |
|---|---|---|
| round | raund | raundda, raunddan; "raund" is what players say |
| match | match | matchni, matchda (Uzbek sports press writes "match") |
| map | karta | kartani, kartada; never "xarita" for a game map |
| game mode / mode | o‘yin rejimi / rejim | "mod" only for installed content |
| bot / bots | bot / botlar | botni, botlarga |
| player / human player | o‘yinchi / haqiqiy o‘yinchi (bot emas) | "tirik" means alive |
| team | jamoa | |
| frag / kill | frag / o‘ldirish | scoreboard "Frag", stats "O‘ldirishlar" |
| death | o‘lim | |
| headshot | headshot (HS) | players type the English; "boshga" only in prose ("boshga tegdi") |
| spawn / spawn point | spawn / spawn nuqtasi | |
| respawn | respawn (noun); "respawn bo‘lish" (intr.), "respawn qilish" (tr.) | "Respawn vaqti", "O‘lganlarni respawn qilish"; never "qayta tug‘ilish" |
| spawn protection | spawn himoyasi | |
| bomb / plant / defuse | bomba (C4 only) / bombani qo‘yish / bombani zararsizlantirish (defuse) | "Bomba qo‘yildi", "Bomba zararsizlantirildi" |
| defuse kit | defuse kit | |
| bombsite | bomba nuqtasi / A nuqtasi, B nuqtasi | players say "A ga", "B plent" |
| hostage | garovdagi | rescue = qutqarish |
| Terrorist / Counter-Terrorist | terrorist / kontr-terrorist; teams "Terroristlar" / "Kontr-terroristlar" | short T / CT everywhere tight |
| clutch / eco / rush / camp | klatch / eko / rash / kemp | camper "kemper", "kemp qilish", "rash qilish" |
| lurker / rusher | lurker / rasher | |
| knife / knife round | pichoq / pichoq raundi | |
| AWP, Scout, Deagle, AK, M4, Kevlar | same | weapon names as the game shows |
| grenade / HE / flash / smoke | granata / HE granata / fleshka / smok (tutun granatasi) | "bomba" alone is the C4 |
| bullet / ammo | o‘q / o‘q-dori (patron) | ammo counts = "o‘q" ("zaxira o‘qlar") |
| buy / buy menu / buy time | sotib olish / xarid menyusi / xarid vaqti | "zakup" only in bot chat lines |
| money | pul | |
| health / armor | jon (HP) / zirh | |
| freeze time | muzlash vaqti (freeze time) | `mp_freezetime` |
| warmup | razminka | Uzbek players say "razminka" |
| half-time / overtime | taym almashuvi / overtaym | "Birinchi taym" |
| friendly fire | o‘zinikilarga zarar (FF) | short "FF" |
| bunnyhop | banni-hop / bhop | |
| spray (logo) / spraying bullets | sprey / ketma-ket otish (sprey) | |
| scoreboard | hisob jadvali | |
| ping / lag / FPS / HUD / AFK | ping / lag / FPS / HUD / AFK | |
| crosshair | pritsel | feature name "Pritsel va konfig" |
| radar / overview | radar; the top-down map picture = radar (overview) | «Umumiy ko‘rinish» only for the Overview tab |
| nav / navigation mesh | nav (.nav fayl, navigatsiya fayli) | |
| waypoint | waypoint | other bot programs' files |
| hint (bot) | ishora (bot uchun) | camp spot "kemp nuqtasi", sniper spot "snayper nuqtasi" |
| kick / ban / mute / gag | kik / ban / mut / gag | verbs "kik qilish", "ban berish", "mut qilish"; slay, slap kept |
| admin / moderator / owner / VIP | admin / moderator / egasi (role "Ega") / VIP | |
| server | server | serverga, serverda |
| spectator | tomoshabin | |
| vote / rtv | ovoz berish / karta uchun ovoz (rtv) | `/rtv`, `nominate` kept |
| pub server | pablik | |
| scrim / mix | klanvar / miks | |
| lobby | lobbi | |
| tilt / teabag | tilt / teabag | |
| wallhack / aimbot | WH (wallhack) / aimbot | cheat names stay English |
| cheater / hacker (bot style) | chiter / chiterlar | cheat = chit |
| teach a map | botlarga kartani o‘rgatish | builds the .nav |
| difficulty | qiyinlik: Oson / Oddiy / Qiyin / Ekspert | |
| personality | xarakter | |
| regular (returning bot) | doimiy o‘yinchi | |
| radio commands | radio buyruqlari | |
| side | tomon | |
| draw | durang | |
| captain | kapitan | |
| ready / not ready | tayyor / tayyor emas | |
| God mode / noclip | god mode (o‘lmaslik) / noclip | |
| kill feed | kill feed | |
| callouts | kollautlar | |

## Game modes

Kept as known worldwide: Deathmatch (DM), Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz &
Knivez, Gun Game Lite. Uzbek players say "zombi", "jeyl", "surf" in chat, but mode names stay as the
mode lists show them. Translated: Classic «Klassika», Free for all «Hamma hammaga qarshi», (Teams)
«(jamoaviy)», (Solo) «(yakka)», Match (5v5) «Match (5v5)», Knife Arena «Pichoq arenasi», Pistols
Only «Faqat to‘pponcha», Deagle Only «Faqat Deagle», AWP Only «Faqat AWP», Grenade War «Granata
urushi», Fun «Fan», Racing «Poyga», Last Stand «So‘nggi marra», Hide and Seek «Berkinmachoq», Duos
«Juftliklar», Squads «Otryadlar», King of the Hill «Tepalik qiroli».

## App terms

| English | Uzbek | Note |
|---|---|---|
| app | ilova | |
| game | o‘yin | "o‘yiningiz" |
| Play (page/button) | O‘ynash | only for playing |
| play / playback (sound, demo, replay) | ijro etish; button "Ijro" | |
| Servers / server | Serverlar / server | |
| dedicated server | alohida server (dedicated) | |
| host / hosting | server ochish / xosting | "o‘zingiz ochgan o‘yin" |
| Settings | Sozlamalar | |
| Tools | Vositalar | |
| editor / map editor | muharrir / karta muharriri | |
| mode / game mode | rejim / o‘yin rejimi | |
| mod (installed) | mod | |
| add-on / Add-ons | qo‘shimcha / Qo‘shimchalar | |
| preset / Presets | preset / Presetlar | |
| plugin | plagin | AMXX plugin |
| node / pin / wire | tugun / pin / sim | "tugunlar", "pinga" |
| entity / brush | entity / brush | mapper words kept: entityni, brushlar |
| texture | tekstura | |
| backup / restore | zaxira nusxa (bekap) / tiklash | |
| defaults | standart sozlamalar / standart | "Standartga qaytarish" |
| install / reinstall / remove / delete | o‘rnatish / qayta o‘rnatish / olib tashlash / o‘chirish | |
| update | yangilash; noun yangilanish | |
| download / downloads | yuklab olish / yuklanmalar | |
| upload | yuklash (serverga yuklash) | |
| folder / file | jild / fayl | as Windows and Android in Uzbek |
| log | log (jurnal) | "log" in tech, "jurnal" for activity history |
| setup / Run full setup | sozlash, o‘rnatish / «To‘liq o‘rnatish» | |
| Repair | Tuzatish | |
| build / compile | yig‘ish / kompilyatsiya qilish | "yig‘ilmadi" (didn't build) |
| Rules (page) | Qoidalar | |
| Players / Moderation / Admins | O‘yinchilar / Moderatsiya / Adminlar | |
| Get more | Ko‘proq kontent | page name |
| Community | Hamjamiyat | |
| Maps / Mods / Sounds / Skins | Kartalar / Modlar / Ovozlar / Skinlar | |
| Fun & effects | Ko‘ngilochar effektlar; sidebar "Effektlar" | never "Qiziqarli va effektlar" |
| favorite | sevimli | |
| hidden | yashirin | |
| phone / phone panel | telefon / telefon paneli | |
| QR code | QR kod | |
| sign out (phone) | uzish | |
| report (player) | shikoyat / shikoyat qilish | `/report` kept |
| rotation (maps) | kartalar rotatsiyasi / Rotatsiya | |
| next map / map restart | keyingi karta / kartani restart qilish | |
| skin / player model | skin / o‘yinchi modeli | |
| sound pack | ovozlar to‘plami | |
| track (music) | trek | |
| AI / AI agent / model | AI / AI agenti (plural AI agentlari) / model | gamers read "AI"; not "SI" |
| AI Conversation | «AI bilan suhbat» | feature name, in «» in sentences; ending on a helper noun: «AI bilan suhbat» funksiyasini |
| version | versiya | |
| token / port / router / firewall / relay | token / port / router / brandmauer / relay | |
| beta | beta | |
| badge | nishon | |
| kit | to‘plam | mode kit "rejim to‘plami" |
| History & restore | Tarix va tiklash | |
| focus mode | fokus rejimi ("Fokus", "Fokusdan chiqish") | |
| Shared control | Umumiy boshqaruv | |
| invite | taklif / taklif qilish | |
| join (a server) | kirish; button "Kirish", busy "Ulanmoqda…" | |
| password | parol | join password "kirish paroli", console password "konsol paroli (RCON)" |
| crash | qulash ("Ishdan chiqdi (quladi)") | |
| simulation | simulyatsiya | |
| console / cvar | konsol / cvar | |
| built in | o‘rnatilgan (ilovaning o‘zida bor) | |
| docs | hujjatlar | |
| screenshot | skrinshot | |
| machine (VPS) / provider | mashina (VPS) / provayder | |
| bot brain | bot miyasi | |
| player slots | slotlar | reserved slot "band qilingan slot" |
| webhook / tunnel | webhook / tunnel | |
| supporter / donation | qo‘llab-quvvatlovchi / xayriya | |
| swear filter | so‘kinish filtri | star it out "yulduzcha bilan yopish" |
| creation (Community) | ish / ishlar | "Sizning ishlaringiz"; never "ijod namunasi" |
| publish / unlist | e’lon qilish / ro‘yxatdan olish | |
| credits | mualliflar | |
| creature / creature type | maxluq / maxluq turi | |
| wave | to‘lqin | |
| design / layer / canvas / sticker (spray) | dizayn / qatlam / kanvas / stiker | |
| kind of people / trait | odamlar turi / xususiyat | |

## UI verbs (buttons)

Save — Saqlash; Cancel — Bekor qilish; Close — Yopish; Back — Orqaga; OK — OK; Try again — Qayta
urinish; Undo — Qaytarish; Redo — Qayta bajarish; Delete — O‘chirish; Rename — Nomini o‘zgartirish;
Add — Qo‘shish; Remove — Olib tashlash; Copy / Copied — Nusxalash / Nusxalandi; Paste — Qo‘yish;
Cut — Kesib olish; Open — Ochish; Start — Ishga tushirish (short "Boshlash"); Stop — To‘xtatish;
Restart — Qayta ishga tushirish; Change — O‘zgartirish; Pick/Choose — Tanlash; Show — Ko‘rsatish;
Hide — Yashirish; Search — Qidirish; Apply — Qo‘llash; Reset — Tiklash ("Standartga qaytarish");
Install — O‘rnatish; Send — Yuborish; Import — Import qilish; Export — Eksport qilish; Edit —
Tahrirlash; Learn — O‘rganish; Leave — Chiqish; Dismiss — Yopish; Enable / Disable — Yoqish /
O‘chirish (a switch: Yoqilgan / O‘chirilgan); Switch (game) — Almashtirish. Note: Undo = "Qaytarish"
everywhere (Cancel is "Bekor qilish").

## Feature names

| English | Uzbek |
|---|---|
| Game Mode Studio / Studio | Rejimlar studiyasi / Studiya |
| Creature Studio / Plugin Studio | Maxluqlar studiyasi / Plaginlar studiyasi |
| Game Mode Menu | rejimlar menyusi (F3) |
| Tools | Vositalar |
| Map viewer / Radar maker / Spray maker / Nav fixer | Karta ko‘rgich / Radar yasash / Sprey yasash / Nav tuzatish |
| Callouts | Kollautlar |
| Crosshair & config | Pritsel va konfig |
| Replay | Repley |
| Demo / Demos | demo / demolar (tool "Demolar") |
| Timeline | Taymlayn |
| Custom Event | Maxsus hodisa (list "Maxsus hodisalar") |
| Event Graph | Hodisalar grafi |
| Community | Hamjamiyat |
| Add-ons / Presets / Kit / Badges / Beta | Qo‘shimchalar / Presetlar / to‘plam / Nishonlar / beta |
| Effects / Rotation / Overview / Mods / Skins | Effektlar / Rotatsiya / Umumiy ko‘rinish / Modlar / Skinlar |
| Map doctor / Map simulator / Bot People | Karta doktori / Karta simulyatori / Bot odamlari |

Kept in Latin letters as English: brand names, cvars, commands, file and map names, key names,
GameBanana UI labels, programming keywords in node titles (For, While, Switch, Lerp, sin/cos).
Kept as players say them: Repley, demo, preset, beta, respawn, spawn, headshot (Uzbek players use
these words; the native alternatives read like a textbook).

## Studio (studio, studio/nodes)

| English | Uzbek |
|---|---|
| event / function / macro | hodisa / funksiya / makros |
| variable / local variable | o‘zgaruvchi / lokal o‘zgaruvchi |
| struct / enum / array / map (collection) | struktura / enum / massiv / lug‘at (map) |
| graph / canvas | graf / kanvas |
| Then / True / False | «Keyin» / «Ha» / «Yo‘q» |
| Each / Done / Found / None | «Har safar» / «Tayyor» / «Topildi» / «Hech kim» (players), «Hech narsa» |
| Result / Value / Condition | «Natija» / «Qiymat» / «Shart» |
| Branch / Sequence / Delay / Repeat | «Tarmoqlanish» / «Ketma-ketlik» / «Kechikish» / «Takrorlash» |
| Events (titles) | past statement: «Raund boshlandi», «O‘yinchi o‘ldirildi», «O‘yinchi respawn bo‘ldi», «Bomba qo‘yildi» |
| Actions (titles) | verbal noun -sh like buttons: Set X «X ni o‘rnatish» → «Jonni o‘rnatish», «O‘zgaruvchini o‘rnatish»; Give X «X berish»; Spawn X «X yaratish»; Remove X «X ni olib tashlash»; Find X «X ni topish» |
| Getters | noun phrase: «O‘yinchining joni», «O‘yinchining jamoasi» |
| Questions | end with «?» and -mi: «Tirikmi?», «Botmi?» |
| reroute / comment / bookmark | yo‘naltirish nuqtasi / izoh / xatcho‘p |
| breakpoint / debugger | to‘xtash nuqtasi / debugger |
| Test run / Playtest | sinov o‘yini (toolbar «Sinov») / pleytest |
| trigger volume | trigger hududi |
| cooldown | kuldaun (qayta tayyorlanish vaqti) |
| perk / loot | perk / lut |
| knocked down | yiqilgan («yerda») |
| capture point | egallash nuqtasi |
| Stock help: "Runs this node." | «Bu tugunni ishga tushiradi.» |
| "Goes on when it's done." | «Tugagach davom etadi.» |
| "Optional." / "Needs a wire." | «Ixtiyoriy.» / «Sim ulanishi kerak.» |
| "Leave it empty to use the setting." | «Bo‘sh qoldirilsa, sozlamadagi qiymat ishlatiladi.» |

## Map editor (editor)

| English | Uzbek |
|---|---|
| select / selection | tanlash / tanlangan |
| brush / face / edge / vertex | brush / yuz / qirra / cho‘qqi (vertex) |
| entity / point entity / brush entity | entity / nuqtali entity / brush-entity |
| texture | tekstura |
| grid / snap | to‘r / to‘rga yopishtirish |
| leak | teshik (leak) |
| compile | kompilyatsiya qilish |
| playtest | pleytest |
| publish | e’lon qilish |
| prefab / visgroup / WAD | prefab / visgroup / WAD |
| Top / Front / Side | Yuqoridan / Old tomondan / Yon tomondan |
| unit(s) | birlik |

## In game (loner_uz.txt)

| English | Uzbek |
|---|---|
| player actions in chat | «%s matchni boshladi» (no ending on %s) |
| warden / prisoner / guard | boshliq / mahbus / soqchi |
| last request (LR) | so‘nggi istak (LR) |
| freeday / freekill | fridey / frikill |
| rarity: Common…Legendary | Oddiy / Noodatiy / Nodir / Epik / Afsonaviy |
| compass N NE E SE S SW W NW | Shm, ShmSh, Sh, JSh, J, JG‘, G‘, ShmG‘ (Shimol, Sharq, Janub, G‘arb) |
| GO! | OLG‘A! |

## Settled while translating

- **Endings on brand and foreign names** (not placeholders): after ’ (U+2019), as Uzbek news
  sites write them: Steam’da, Discord’ga, Mac’da, Finder’da, GitHub’dagi, Wi-Fi’dagi,
  Loner-Strike’dan. Prefer a helper noun when it reads as well (Loner-Strike ilovasini).
- Windows / macOS menu names stay English in «» (most Uzbek players run them in Russian or
  English): «Settings» → «Network & internet», «System Settings» → «Network» → «Firewall».
  Phone menus: English name with the Uzbek in parentheses on iOS («Share» (Ulashish)).
- Health (server tab) = Holat; Overview (tab) = Umumiy ko‘rinish; AI & voice (tab) = AI va ovoz.
- sprite = sprayt (keep apart from sprey = spray logo).
- Kill all / Kick all = Hammasini o‘ldirish / Hammasini kik qilish.
- Switch labels Off / On = O‘chiq / Yoqiq; busy turning on/off = yoqilmoqda… / o‘chirilmoqda….
- Storage (settings) = Xotira; Downloads (cache) = Yuklanmalar; Clear = Tozalash.
- sign out (phones) = uzish; signed in = ulangan.
- **Setting option labels** (GMS_*_V in game, quoted in rules notes, must match): Fixed = Doimiy,
  Fill server = Serverni to‘ldirish, Per human = Har bir odamga, Minimal = Minimal, Radio only =
  Faqat radio, None = Yo‘q, Some = Ba’zilari, Keep / Remove = Qoldirish / Olib tashlash, Players
  vote = O‘yinchilar ovoz beradi, Next on the list = Ro‘yxatdagi keyingisi, Random from the list =
  Ro‘yxatdan tasodifiy, Friendly / Normal / Toxic = Do‘stona / Oddiy / Toksik, Plain = Sodda,
  Closet / Mixed / Rage = Yashirin / Aralash / Ochiqchasiga, Rarely / Their own way / Mostly /
  Always = Kamdan-kam / O‘z bilganicha / Ko‘pincha / Doim, Random (spawns) = Tasodifiy, Off / On =
  O‘chiq / Yoqiq. Setting names: "Bots can be rude" = «Botlar qo‘pol bo‘lishi mumkin», "Spawn
  protection" = «Spawn himoyasi», "Welcome screen" = «Xush kelibsiz ekrani» (page: «Xush kelibsiz sahifasi»), Lobby mood = Lobbi
  kayfiyati, How blatant = Qanchalik ochiq, Hackers = Chiterlar.
- **Bot styles**: Asl, Yangi o‘yinchilar lobbisi, Pablik server, Aralash lobbi, LAN pati,
  Matchmaking, Veteranlar (Veterans), Faxriylar (Old-timers), To‘liq fokusda (Locked in), Xudolar (Gods),
  Chiterlar (Hackers).
- Trait/people words: personality = xarakter; show-off = maqtanchoq; salty = asabiy; tilty = tiltga
  moyil; regular = doimiy (o‘yinchi); old-timer = faxriy; newbie = yangi o‘yinchi; caller =
  kollerchi; weight = vazn.
- warden = boshliq (game and app); Roll the Dice (add-on) = Zar tashlash.
- overview (top-down map picture) = radar ("Radar (overview)" in Map doctor); the Overview tab stays Umumiy ko‘rinish.
- Invite messages the user sends friends: plural informal -inglar (kiringlar, yozinglar), since it's the user talking, not the app.
- Bot order lines and examples bots understand stay English (bots read English chat).

## Map editor, Studio and tools (merged from the editor/tools pass)

- Content browser / Content drawer = Kontent brauzeri / Kontent tortmasi; Mine = Meniki
- Budget (panel) = Byudjet; Precache kept; headroom = bo‘sh joy; creature guard = maxluqlar qo‘riqchisi
- Checks (panel) = Tekshiruvlar (tab Tekshiruv); Problem/Warning/Note = Muammo/Ogohlantirish/Eslatma
- Inspect / Inspector = Inspektor; Outline = Tuzilma; Hints = Ishoralar (hint tool «Ishora»)
- pick = tanlash; frame (camera) = Ko‘rsatish; pane = ko‘rinish; dock = biriktirish; float = suzuvchi qilish
- leak / leak line = teshik / teshik chizig‘i; pointfile kept; cordon = kordon; seal = yopish
- key/value (entity) = kalit/qiymat; set off = ishga tushirish (Sets off / Set off by = Ishga tushiradi / Kim ishga tushiradi)
- world brush / point entity / brush entity = world brush / nuqtali entity / brush-entity; Move to world = World’ga ko‘chirish
- Transform = Transformatsiya; texture lock / scale lock = tekstura qulfi / masshtab qulfi; grid/snap = to‘r / yopishtirish
- tools: Tanlash, Surish, Burish, Masshtab, Cho‘qqi, Quti, Clip, Entity, Tekstura, O‘lchash, Ishora
- shapes: Silindr, Pona, Tikan, Shar, Ark, Konus, Tor; Hollow = Ichini bo‘shatish; Carve = O‘yish; Merge = Birlashtirish; Tie to entity = Entityga bog‘lash; Group/Ungroup = Guruhlash / Guruhni tarqatish
- across/down (texture) = gorizontal/vertikal; render modes: Teksturali, Tekis, Karkas, To‘qnashuv
- teach bots the map = botlarga kartani o‘rgatish; mode kit = rejim to‘plami; component = komponent; remix = remiks; Duplicate = Dublikat qilish
- tour = qo‘llanma («Birinchi karta bo‘yicha qo‘llanma»)
- Custom Event = Maxsus hodisa; Call {{name}} = «Chaqirish: {{name}}»; Set Timer by {{name}} = «Taymer o‘rnatish: {{name}}»; Find Marker = Markerni topish; Make/Break Struct = Struktura yasash / Strukturani ajratish; Set Field = Maydonni o‘rnatish; Timeline: {{name}} = Taymlayn: {{name}} (nodes.json not yet translated for these, check later)
- My mode (panel) = Mening rejimim; Details = Tafsilotlar; bookmark = xatcho‘p; minimap = minikarta; Tidy up = Tartibga solish; Promote to Variable = O‘zgaruvchiga aylantirish; data table = ma’lumotlar jadvali; map marker = karta markeri; map advice = karta bo‘yicha tavsiya
- Test run = sinov o‘yini (toolbar «Sinov»); Quick/Full check = Tez / To‘liq tekshiruv; Make it mine = O‘zimniki qilish; Get Cell / Get Row = Katakni olish / Qatorni olish (assumed); Run pin = Bajarish
- Aim Point = Nishon nuqtasi; On Tick = Har tikda; Player Command = O‘yinchi buyrug‘i; Top Players = Eng yaxshi o‘yinchilar; For Each Row = Har bir qator uchun (assumed, nodes.json pending); nodeName Get/Set/Make/Break {{name}} = Olish/O‘rnatish/Yasash/Ajratish: {{name}}; Sequence pins Then N = Keyin N, Out N = Chiqish N
- creature template names: Half-Life names kept (Headcrab, Gonarch, Baby crab, Baby garg, Assassin, Hound); generic translated (Zombi, Yuguruvchi, Bahaybat, Tupuruvchi, Turel, Bos); aggression = tajovuzkorlik; enraged = g‘azab; wave mix = aralashma; lineup = tarkib; weight = og‘irlik
- Off/On toggles = O‘chiq / Yoqiq (applied); spray tag YOUR TAG = NIKINGIZ; Noob/One tap = Nub / Van tap

## Servers, community, sharing, in game (merged)

- Switch On/Off (game) = Yoqiq / O‘chiq per glossary; GM_ON/OFF too
- Game Mode (chat tag GM_PREFIX) = Rejim
- Host (game) = Xost
- Jailbreak: warden = boshliq, guard = soqchi, prisoner = mahbus, rebel = isyonchi, KOS = ko‘rgan joyda otiladi (KOS)
- Race place RC_PLACE = %d-o‘rin (tool rejects %d; English is '-')
- Last Stand (mode name) = So‘nggi marra; Nightmare (difficulty) = Dahshat; shopkeeper = do‘kondor
- lobby styles: Yangilar lobbisi, Pablik, Aralash lobbi, LAN pati, Matchmeyking, Veteranlar, Eski o‘yinchilar, Jiddiy (tryhard), Xudolar, Chiterlar
- servers: On the Loner-Strike server list = «Loner-Strike serverlar ro‘yxatida»; Who can join = «Kim kira oladi» (Shu tarmoq / Manzili bor har kim / Steam’da ro‘yxatda)
- Copy to my game (demos) = «O‘yinimga nusxalash»; Maintenance (Overview section) = «Texnik xizmat»; Website, downloads & Discord = «Sayt, yuklanmalar va Discord»; Phone access = «Telefon orqali kirish»
- claim (server) = egalik qilish / egalik da’vosi; claim token = egalik tokeni; hidden server = yashirin server; picker = tanlagich; face (brush) = yuz; corner = cho‘qqi; shear = qiyshaytirish; remix = remiks
- sharing: describe.* log lines = past tense 3rd person (Serverni ishga tushirdi); cmdWords = passive label 'Karta almashtirildi:'; People who can run it = «Boshqara oladigan odamlar»; What people changed = «Kim nimani o‘zgartirdi»
- community: by-fragments ' · muallif: {{author}}'; badges Botlar bilan ishlaydi / Botlar bilan tekshirilgan / Tanlangan; Must fix = Tuzatish shart; creation = ish; Publish = E’lon qilish; Add to Community = «Hamjamiyatga qo‘shish»; GameBanana UI names in English «Technical», «Tags», «Custom Tag»

## Settled by the validation review (2026-12)

- **No ending ever stands as a separate word** ("{{name}} ni", "{{host}} dagi", "%s da", "Shift ni",
  "SteamID li", "VIP lar", ".pub siz") **and none is glued to a placeholder or a closing »**
  («Kirish»ni). Use, in this order: a helper noun that takes the ending ({{path}} faylini, {{host}}
  mashinasidagi, {{server}} serveriga, {{game}} o‘yinida, {{map}} kartasida, {{folder}} jildini,
  {{port}} portida, {{value}} qiymatini, {{key}} tugmasini, Shift tugmasini, «Kirish» tugmasini,
  «Tarix» bo‘limida, «X» varag‘ida / sozlamasini / variantini / panelida / tugunini); the colon form
  ("O‘qib bo‘lmadi: {{key}}", "Ulanmoqda: {{host}}…", "Kim ko‘radi: {{name}}"); a separate
  postposition (uchun, bilan, ustidan, ichida); for Latin names and abbreviations the ’ form
  (SteamID’ni, ID’si, VIP’lar, CT’lar, T’ga, HLTV’ni, SDHLT’ni, playit.gg’ga, CS 1.6’da).
- Numbers: "{{n}} soniyadan keyin" (not "{{n}} s dan"); ranges with placeholders as "{{min}}–{{max}}";
  plain digit ranges ("1024 dan 65535 gacha") are fine. Progress: "{{pct}}% (jami {{size}})";
  steps "{{n}}-qadam ({{total}} tadan)"; rounds "{{round}}-raund ({{max}} tadan)".
- In game: "%s o‘yinchisini kik qilish", "%s kartasida davom etish", "«%s» so‘roviga mos karta yo‘q",
  "^3%s^1 nikiga", key prompts "USE tugmasini bosib turing", countdowns "Infeksiyagacha: %d".
- up to date: files/plugins "eng so‘nggi versiyada", status badge "Dolzarb" (never "yangi").
- boss = boss (never "bos"); LAN party = LAN pati; dead (player) = o‘lgan (never "o‘lik");
  map / round restart = "kartani / raundni restart qilish"; Check again = «Yana tekshirish»;
  "Something went wrong" = "Nimadir xato ketdi"; All servers = «Barcha serverlar»; public
  address = «Ommaviy manzil» (ommaviy, not ochiq); Rotation & extras = «Rotatsiya va boshqalar»;
  Fast downloads = «Tezkor yuklab olish»; Hide and Seek = Berkinmachoq everywhere.
- sniper scope = optika (zum), not pritsel; solid (radar, crosshair) = noshaffof (to‘q is a color);
  voice volume = ovozli chat balandligi; roamer = kezuvchi; objective player = maqsad uchun
  o‘ynaydigan; LAN rat = klubdan chiqmaydigan; gun toss (JB) = qurol uloqtirish.
- Activity log lines (sharing describe.*, moderation describeRoles.*): past tense 3rd person.
- Studio: Make = yasash (Spawn/Create = yaratish); Timeline key = kalit kadr; Player Spawned =
  «O‘yinchi spawn bo‘ldi» (respawn only for the Respawn node/setting); At entity = «Entity joyida»;
  glow (player) = glow («Glow berish»), render mode Glow / env_glow = Nur; vest = bronejilet;
  bounces = rikoshetlar; Tolerance = «Ruxsat etilgan farq»; Cost (node help) = Server yuklamasi;
  map cycle = kartalar rotatsiyasi; sound Volume = «Ovoz balandligi»; collection map pins =
  «Lug‘at»; array item = «Element»; Make Downed = «Yiqitilgan holatga o‘tkazish».
- Server identity (SSH host key) = haqiqiyligi; Couldn't make X = "Yaratib bo‘lmadi: {{path}}";
  "kick" stays English in the Moderator console command list (like say, status).
- Welcome page = «Xush kelibsiz sahifasi»; Duplicate = Dublikat qilish.

## Tools graduation batch (1.2: Studio checks, compiler help, drafts, quit dialog)

| English | Uzbek | Notes |
|---|---|---|
| Unsaved changes / Don't save | Saqlanmagan o‘zgarishlar / Saqlamaslik | "Saqlanmagan o‘zgarishlar bor: {{what}}."; Quit/Update/Restart without saving = Saqlamasdan chiqish / yangilash / qayta ishga tushirish |
| recovery copy / draft | tiklash nusxasi / qoralama | Recover «Tiklash» (busy «Tiklanmoqda…»), Discard «O‘chirish», Untitled «Nomsiz» |
| bad or repeated id | id’si noto‘g‘ri yoki takrorlangan | |
| orphaned | yetim qolgan | |
| run-time error | bajarilish xatosi | |
| deprecated | eskirgan (deprecated) | tag = teg (tegli, tegsiz); declaration = e’lon, defined = aniqlangan; indentation = chekinish; assignment = o‘zlashtirish |
| stock maps | o‘yinning o‘z kartalari | |
| *.what.theFunction... | Funksiya / Makros / Maxsus hodisa / Struktura | '{{what}} «{{name}}»: ...' |
| gen.what.* | "model fayli (…)", counts "model va sprayt", "ovoz" | "{{count}} ta {{what}} yuklaydi" |
| wave / row N | {{from}}-to‘lqin, {{from}}–{{to}}-to‘lqinlar, {{row}}-qator | |
| code keyword + suffix | apostrophe ’: continue’dan, switch’dagi; never "«x» dan" | |
