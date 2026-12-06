# Lithuanian (lt) glossary

Locale `lt`, AMX Mod X code `lt` (`loner_lt.txt`). Read this before translating anything into
Lithuanian, and add to it when you settle a new term.

## Readers and how they talk

Lithuanian CS 1.6 / CZ players: old LAN clubs and pub servers, clan servers on AMXX, Discord,
YouTube. In game and in chat they mix Lithuanian with English loanwords that take Lithuanian
endings: botai, mapas, raundas, fragas, killai, respawnas, kempinti, rushinti, headshotas,
lagas, pingas, adminas, banas, pluginai, configas. Use those where a player would; write real
Lithuanian grammar on top and always the diacritics (ą č ę ė į š ų ū ž), never "translit"
("zaidejas" is wrong, "žaidėjas" right). Settings and help sentences use normal software
Lithuanian (žemėlapis, nustatymai, įdiegti, atsisiųsti), not purist inventions nobody says.

## Tone and typography

- **tu, not jūs.** The app talks like a teammate: "Pasirink žemėlapį", "Bandyk dar kartą",
  "Patikrink, ar kompiuteris įjungtas". Never "Jūs", never "Prašome".
- **Buttons, menu items, tabs: infinitive or noun**, as Lithuanian software does: "Išsaugoti",
  "Atšaukti", "Taikyti", "Paleisti iš naujo", "Uždaryti", "Žaisti". Sentences that ask the
  player to do something use the tu imperative: "Atidaryk nustatymus", "Bandyk dar kartą".
- **Busy labels**: impersonal present passive + "…": "Saugoma…", "Įkeliama…", "Diegiama…",
  "Siunčiama…", "Tikrinama…", "Kuriama…". Where the code adds "…" itself, don't.
- **Results**: impersonal / passive neuter: "Išsaugota.", "Pašalinta: {{name}}", "Nepavyko
  pasiekti žaidimo." "Couldn't X" = "Nepavyko X" (never "Aš negalėjau").
- **No gendered forms for the user or other players.** Lithuanian past-tense verbs are not
  gendered (išsaugojai, prisijungei: fine), but participles, adjectives and pronouns are:
  avoid "pasiruošęs/pasiruošusi", "tikras/tikra", "vienas/viena", "prisijungęs", "Sveikas",
  "pats/pati" for the player. Use "Ar tikrai?", "Pasiruošimas pažymėtas", "Labas, %s",
  "Prisijungta kaip {{name}}", "rankiniu būdu" (not "pats"), noun or colon forms
  ("Autorius: {{name}}", "Užtildyta: {{who}}").
- Quotes: „…“ (U+201E … U+201C); inner ‚…‘. Ellipsis "…". Dash " – ". Decimal comma
  (44,1 kHz, 1,5 GB). Space before units (5 min, 12 MB). Thousands: space (16 000) where the app
  formats numbers itself; `$16000` money stays as the game shows it.
- Sentence case for labels and headings ("Žaidimo režimas", not "Žaidimo Režimas").
- `common:listSep` ", ", `listLastSep` " ir ", `sentenceSep` ". ".
- **UI names and menu paths in sentences are quoted**: skiltyje „Modai“, skirtuke
  „<TabLink>Būsena</TabLink>“ (quotes outside the tag), mygtuku „Išsaugoti“, „Nustatymai >
  Programa“ (written `&gt;` in markup texts). The noun in front takes the case, the quoted name
  stays in the nominative. Game and OS menu labels stay English in quotes („Options“, „Find
  Servers“, „Allow“): CS 1.6, macOS and iOS have no Lithuanian UI, so their labels stay as those
  systems show them („System Settings“ > „Network“ > „Firewall“, <b>Share</b>, <b>Add to Home Screen</b>);
  Windows and Android labels are written in Lithuanian.
- **Inserted names are never declined** ({{name}} {{map}} {{game}} {{mode}} {{server}}, %s):
  put a noun in front that takes the case ("žemėlapyje {{map}}", "serveriui {{name}}", "režimo
  {{mode}}", "žaidimui {{game}}") or use the colon form ("Pašalinta: {{name}}", "Užbaninti
  savaitei: {{player}}?"). Adjectives and verbs never agree with an inserted name.
- **"Lost track of X"** = "Nebežinoma, kaip sekasi X" / "X būsena nežinoma" (never "Prarastas
  ryšys", which reads as a dropped connection).
- Loner-Strike as a subject: "Loner-Strike" with a noun when a case is needed ("programa
  Loner-Strike", "programos Loner-Strike nustatymai").

## Plurals (CLDR lt)

`_one`: 1, 21, 31… (not 11): nominative singular, "1 botas", "21 raundas".
`_few`: 2-9, 22-29… (not 12-19): nominative plural, "2 botai", "5 raundai".
`_other`: 0, 10-20, 30, 40…: genitive plural, "10 botų", "11 raundų", "0 failų".
`_many` (fractions) is optional; the app falls back to `_other` (genitive plural, which is
also right for "1,5 GB" style: "1,5 minutės" would be gen. sg., but the app only passes whole
numbers). Write one, few, other every time. A verb after the count agrees: "1 failas
nukopijuotas", "2 failai nukopijuoti", "10 failų nukopijuota".
A number in a string with no plural key never gets a declined noun after it: use the colon
form ("Botai: {{count}}", "Žala: {{damage}}"), a parenthesis
("Ištrinti zonas ({{count}})") or a unit abbreviation that fits any number (s, min, val., d.,
KB, MB, FPS, vnt.). In game `_ONE/_FEW/_OTHER` the same way; `_1/_N` pairs without plural
rules use the colon form ("(balsų: %d)").
Ordinals: `_ordinal_other` only. Lithuanian writes digit ordinals with a hyphenated ending
that agrees with the noun ("3-ias raundas", "kas 3-ią bangą"); since the noun in a key is fixed,
write that ending for it: "kas {{count}}-ą bangą" (banga, fem. acc.), "{{count}}-as lygis".
RC_PLACE: "%d vieta".

## Key names (Lithuanian keyboards print the English labels)

Ctrl, Shift, Alt, Delete, Enter, Esc, Tab, Backspace, Page Up, Page Down, Home, End, Insert,
F1-F12 stay. Space = Tarpas; arrows = Rodyklė aukštyn / žemyn / kairėn / dešinėn; mouse =
Kairysis pelės mygtukas / Dešinysis / Vidurinis, Pelės mygtukas 4 / 5; wheel = Ratukas aukštyn /
žemyn; keypad = Skaičių klaviatūra. In sentences: "Ctrl+Z atšaukia".

## In game (loner_lt.txt)

ą č ę ė į š ų ū ž are 2 bytes in UTF-8; Lithuanian text is ~10% non-ASCII, so a chat line of
~190 bytes holds ~170 letters. Toasts 128 bytes, menu page 512 bytes: keep menus terse.
`%s %d` order as English, `^1..^4`, `^n`, `\y \r \w \d` kept. On / Off = Įj. / Išj. in `_V`
toggles; "Įjungta / Išjungta" in chat when there's room.

## Names (never translated)

Loner-Strike, Counter-Strike, CS 1.6, Condition Zero, CZ, Tour of Duty, Steam, CrossOver,
Wine, AMX Mod X, AMXX, Metamod, ReGameDLL, ReHLDS, ReAPI, GameBanana, Discord, YaPB, PODBot,
SyPB, E-Bot, HLTV, playit.gg, map names (de_dust2), chat commands (/rtv, /menu), console
commands, cvars, file names, F-keys (F3), CS radio/announcer lines, Half-Life soundtrack
names, bot command examples (go b, rush a: the bots' parser reads English).

## CS gameplay

| English | Lithuanian | Notes |
|---|---|---|
| round | raundas | raundai, raundų; "round start" raundo pradžia |
| match | mačas | pl. mačai; "rungtynės" never (sounds like football TV) |
| game (running) | žaidimas | "your game" = tavo žaidimas |
| map | žemėlapis | pl. žemėlapiai, gen. pl. žemėlapių; "mapas" only in chat-like slang lines (bot chat, casual in-game lines) |
| map rotation / cycle | žemėlapių rotacija | next map = kitas žemėlapis |
| mode, game mode | režimas, žaidimo režimas | |
| bot / bots | botas / botai | gen. pl. botų; never "kompiuteris" |
| bot difficulty | botų sunkumas | Easy/Normal/Hard/Expert = Lengvas / Normalus / Sunkus / Ekspertas |
| player | žaidėjas | pl. žaidėjai |
| team | komanda | side (T/CT) = pusė |
| Terrorists / Counter-Terrorists | teroristai / antiteroristai | short T / CT stay Latin |
| spectator / spectate | stebėtojas / stebėti | spec kept in slang |
| bomb (C4) | bomba | |
| plant / defuse | padėti bombą / išminuoti | "plantinti / defusinti" only in slang lines |
| bomb site | bombos vieta (A/B) | "taškas A" in bot lines |
| defuse kit | išminavimo rinkinys | |
| hostage / rescue | įkaitas / išgelbėti | |
| frag / kill | fragas / nužudymas | kills stat = nužudymai (killai in slang lines); "kill feed" = nužudymų juosta |
| death / deaths | mirtis / mirtys | |
| headshot | headshotas (HS) | "šūvis į galvą" in explanations |
| knife / knife round | peilis / peilių raundas | |
| grenade, HE / flash / smoke | granata, HE / flešas / smokas | in lists: HE granata, apakinamoji granata, dūminė granata |
| AWP, AK-47, M4A1, Deagle, Scout | unchanged | |
| Kevlar / helmet | šarvai (kevlaras) / šalmas | armor = šarvai |
| spawn / respawn | spawnas / respawnas | gen. spawno / respawno; verbs (at)spawninti, respawnintis; spawn protection = apsauga po spawno; spawn point = spawno taškas. Revive (knockdown) = atgaivinti, never for respawn |
| buy / buy menu / buy time | pirkti / pirkimo meniu / pirkimo laikas | |
| money / start money | pinigai / pradiniai pinigai | |
| friendly fire | šaudymas į savus | (FF) in tight labels |
| freeze time | užšalimo laikas | |
| warmup / overtime / half-time | apšilimas / pratęsimas / kėlinio pertrauka (pusė) | |
| time limit / round time | laiko limitas / raundo laikas | |
| win / lose / draw | pergalė / pralaimėjimas / lygiosios | |
| score / scoreboard | rezultatas / rezultatų lentelė | score (frags) column = Taškai |
| clutch / eco / rush / camp | clutchas / eko / rushas, rushinti / kempinti, kemperis | |
| ping / lag / FPS | pingas / lagas / FPS | |
| HUD / crosshair / radar | HUD / taikiklis / radaras | |
| slots | vietos | player slot = žaidėjo vieta |
| zombie / human | zombis / žmogus | pl. zombiai, žmonės |
| gravity | gravitacija | |
| bunnyhop | bhop | |
| AFK / lobby | AFK / lobis (the players on a server) | |
| tilt / salty | tiltas, tiltina / pyksta | |
| hacker / cheater | čiteris / hakeris | aimbot, wallhack (WH) kept |
| God mode / noclip | Dievo režimas / noclip | |
| rock the vote / nominate | rock the vote (rtv) / nominuoti | map vote = žemėlapio balsavimas |
| scrim / captain / tactical pause | scrimas / kapitonas / taktinė pauzė | |
| ready / LIVE | pasiruošimas (avoid gendered "pasiruošęs"); LIVE kept | |
| nav / navigation mesh | nav failas / navigacijos tinklas | bare "nav" only in the nav tools (navfix, toolsCommon), where players say it; elsewhere "nav failas"; nav area = zona |
| waypoints | waypointai | other bot programs' path files |
| hint (bot / map) | užuomina | camp spot = kempinimo vieta, sniper spot = snaiperio vieta |

## Game modes

Kept (names players know): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape,
Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero,
Battle Royale, Scoutz & Knivez, Gun Game Lite, Nemesis, Survivor.
Translated: Classic „Klasikinis“, Free for all „Visi prieš visus“, Gun Game (Teams) / (Solo)
„Gun Game (komandos) / (solo)“, Match (5v5) „Mačas (5v5)“, Knife Arena „Peilių arena“,
Pistols / Deagle / AWP Only „Tik pistoletai / Tik Deagle / Tik AWP“, Grenade War „Granatų
karas“, Hide and Seek „Slėpynės“, Kreedz (climb) „Kreedz (laipiojimas)“, Fun „Pramogos“,
Racing „Lenktynės“, Last Stand „Paskutinė gynyba“ (in a sentence: režime „Paskutinė
gynyba“), Battle Royale: Duos / Squads „Battle Royale: poros / būriai“, King of the Hill
„Kalno karalius“, One in the Chamber „Viena kulka apkaboje“. Mode names in a sentence get
"režimas" in front: "režime Deathrun", "režimo {{modeName}}".

## App

| English | Lithuanian | Notes |
|---|---|---|
| app | programa | "the app" = programa (Loner-Strike) |
| computer / phone / phone panel | kompiuteris / telefonas / telefono skydelis | |
| Play (page / button) | Žaisti | |
| Servers / server / dedicated server | Serveriai / serveris / dedikuotas serveris | |
| host / hosting | hostinti / hostingas | "a game you host" = tavo hostinamas žaidimas |
| machine (rented VPS) | mašina | "Linux mašinoje {{host}}" |
| Settings | Nustatymai | |
| Rules (page) | Taisyklės | match settings |
| Bots | Botai | |
| Players / People | Žaidėjai / Žmonės | |
| Fun / Fun & effects | Pramogos / Pramogos ir efektai | |
| Add-ons / add-on | Priedai / priedas | extras on top of any mode |
| Mods / mod | Modai / modas | |
| plugin (AMXX) | pluginas | pl. pluginai, gen. pluginų; what LT AMXX scripters and admins say |
| Get more | Gauti daugiau | |
| Community | Bendruomenė | |
| Moderation | Moderavimas | |
| Admins / admin / moderator | Adminai / adminas / moderatorius | |
| Stats | Statistika | |
| setup / set up | sąranka / nustatyti, paruošti | Run full setup = Pilna sąranka; Repair = Pataisyti |
| install / uninstall / reinstall | įdiegti / pašalinti / įdiegti iš naujo | remove = pašalinti, delete = ištrinti |
| update | atnaujinimas / atnaujinti | |
| download / upload | atsisiųsti / įkelti | |
| folder / file | aplankas / failas | |
| log / console | žurnalas / konsolė | |
| backup / restore | atsarginė kopija / atkurti | back up = daryti atsarginę kopiją |
| defaults / restore defaults | numatytieji / atkurti numatytuosius | |
| preset | šablonas | Presets = Šablonai |
| template | ruošinys | (spray, creatures, Studio templates) |
| kit (defuse kit, mode kit, turret kit) | rinkinys | |
| badge | ženklelis | |
| beta / preview | beta / peržiūra | |
| demo | demo (indeclinable) | the tool: Demo įrašai |
| Tools | Įrankiai | |
| editor / map editor | redaktorius / žemėlapių redaktorius | |
| Studio / Game Mode Studio | Studija / Žaidimo režimų studija | sidebar, Tools card: Režimų studija |
| Creature Studio / Plugin Studio | Būtybių studija / Pluginų studija | |
| Game Mode Menu (in game) | Režimų meniu | |
| node / pin / wire / canvas | mazgas / jungtis / laidas / drobė | |
| entity / brush / face | esybė / brushas / plokštuma | world brush = pasaulio brushas; point entity = taškinė esybė |
| texture / sprite / spray / skin / model | tekstūra / spraitas / sprayus / skinas / modelis | spray: sprayus, pl. sprayai |
| sound pack / texture pack | garsų paketas / tekstūrų paketas | |
| kick / ban / unban / mute / gag | išmesti (kick) / užbaninti, banas / atbaninti / nutildyti / nutildyti čate ir balsu | |
| slay / slap / freeze | nužudyti / pliaukštelėti / užšaldyti | |
| report (player) / handled | skundas / išnagrinėtas | |
| report (Health) | ataskaita | |
| invite / friends | pakviesti, pakvietimas / draugai | |
| token / port / router / firewall / relay | žetonas / prievadas / maršrutizatorius / užkarda / retransliatorius (relay) | |
| password / console password (RCON) | slaptažodis / konsolės slaptažodis | |
| favorite / hidden | mėgstamas / paslėptas | favorites = mėgstamiausi |
| crash | lūžis (crash) | "nulūžo" for the game crashing |
| AI / AI agent | DI (dirbtinis intelektas) / DI agentas | |
| AI Conversation | DI pokalbiai | |
| personality | charakteris | |
| shared control / owner / helper | bendras valdymas / savininkas / pagalbininkas | |
| sharing (playit.gg) | bendrinimas | |
| webhook / tick rate | webhookas / tickrate | |
| callouts | callout'ai | the tool: Callout'ai |

## UI verbs and words

| English | Lithuanian |
|---|---|
| Save / Saving… / Saved | Išsaugoti / Saugoma… / Išsaugota |
| Cancel / Close / Back / OK | Atšaukti / Uždaryti / Atgal / Gerai |
| Apply / Restart | Taikyti / Paleisti iš naujo |
| Add / Remove / Delete | Pridėti / Pašalinti / Ištrinti |
| Edit / Rename / Open | Redaguoti / Pervadinti / Atidaryti |
| Start / Stop | Paleisti / Sustabdyti |
| Undo / Redo | Anuliuoti / Grąžinti |
| Try again / Retry | Bandyti dar kartą |
| Copy / Paste / Import / Export | Kopijuoti / Įklijuoti / Importuoti / Eksportuoti |
| Enable / Disable; On / Off | Įjungti / Išjungti; Įjungta / Išjungta (tight: Įj. / Išj.) |
| Loading… / Working… / Reading… | Įkeliama… / Vykdoma… / Skaitoma… |
| Search / Show all / More | Ieškoti / Rodyti viską / Daugiau |
| Unsaved changes / Discard | Neišsaugoti pakeitimai / Atmesti |
| Leave (page) | Išeiti |
| Details / Check again | Išsamiau / Tikrinti dar kartą |
| Refresh / Reset | Atnaujinti / Atstatyti |

## Feature names (docs/i18n-glossary/feature-names.md)

| English | Lithuanian |
|---|---|
| Game Mode Studio / Studio | Žaidimo režimų studija / Studija (sidebar, Tools card: Režimų studija) |
| Creature Studio / Plugin Studio | Būtybių studija / Pluginų studija |
| Game Mode Menu (in game) | Režimų meniu |
| Tools | Įrankiai |
| Map viewer / Radar maker / Spray maker / Nav fixer | Žemėlapių peržiūra / Radarų kūrėjas / Sprayų kūrėjas / Nav failų taisymas |
| Callouts / Crosshair & config / Replay | Callout'ai / Taikiklis ir configas / Pakartojimas |
| Demos (tool) | Demo įrašai |
| Timeline / Custom Event | Laiko juosta / Savas įvykis |
| Community / Add-ons / Presets / Kit / Badges / Beta | Bendruomenė / Priedai / Šablonai / rinkinys / Ženkleliai / Beta |
| Effects / Rotation / Overview / Mods / Skins | Efektai / Rotacija / Apžvalga / Modai / Skinai |

Kept English, and why:

- **demo**: Lithuanian players say "demo" (indeclinable); the tool says what it holds,
  "Demo įrašai".
- **callout'ai**: Lithuanian CS players use the English word with a Lithuanian ending after an
  apostrophe, the normal Lithuanian way to write a foreign stem; "pozicijų pavadinimai" is how
  a manual would say it, used in explanations only.
- **Beta**: what Lithuanian software and players say.
- **pluginas, configas, skinas, sprayus, brushas, headshotas, respawnas, spawnas**: English
  stems with Lithuanian endings are what players and AMXX admins actually write; the purist
  words (įskiepis, konfigūracija, apvalkalas, purškalas) read like a manual.

## Studio (graph editor) terms

| English | Lithuanian |
|---|---|
| node / pin / wire / flow | mazgas / jungtis / laidas / srautas |
| event / action / getter / check | įvykis / veiksmas / reikšmė / patikra |
| Function / Pure Function / Macro | Funkcija / Gryna funkcija / Makrokomanda (capitalized as Blueprint names) |
| Event Graph | Event Graph (graph name); "an event graph" = įvykių grafas |
| variable / local variable | kintamasis / vietinis kintamasis |
| struct / enum / array / map (collection) | struktūra / išvardijimas / masyvas / žodynas |
| item (array) / item (game) | elementas / daiktas |
| Branch / Compare / And / Or / Not | Šakojimas / Palyginti / Ir / Arba / Ne |
| Delay / Repeat / Sequence / For Each | Delsa / Kartoti / Seka / Kiekvienam |
| True / False | Tiesa / Netiesa |
| Then / Done / Result / Value / Amount | Tada / Atlikta / Rezultatas / Reikšmė / Kiekis |
| Round (math) / round (CS) | Apvalinti / raundas |
| Volume (sound) / volume (zone) | Garsumas / zona (Trigger Volume = Trigerio zona) |
| Pitch (sound) / pitch (rotation) | Tonas / Posvyris (yaw Posūkis, roll Pokrypis) |
| Dot / Cross (product) | Skaliarinė sandauga / Vektorinė sandauga (also as output labels) |
| Clear | Išvalyti (Clear Timer = Atšaukti laikmatį) |
| Normal (vector) | Normalė |
| Times (multiplier) | Daugiklis |
| projectile / trigger / sound loop / decal | sviedinys / trigeris / garso ciklas / decal |
| Timeline / track / keyframe | Laiko juosta / takelis / raktinis kadras |
| breakpoint / debugger | stabdos taškas / derintuvas |
| reroute / comment / bookmark / minimap | nukreipimo taškas / komentaras / žymė / minižemėlapis |

Node titles: Events are subject + past participle ("Raundas prasidėjo", "Žaidėjas nužudytas",
"Bomba padėta"); Actions start with the infinitive ("Duoti ginklą", "Baigti raundą",
"Keisti žemėlapį"); Set X = "Nustatyti X" (acc.), Get X = "Gauti X"; checks "Ar …" ("Ar
botas", "Ar gyvas" → "Ar gyvas žaidėjas"); "X Of" getters = "Žaidėjo X". In help text a node
title goes in „…“ with "mazgas" in front taking the case: „naudok mazgą „Nužudyti““.

## Settled while translating

(add rows as terms get settled)

| English | Lithuanian |
|---|---|
| built-in / embedded (in a map) | integruotas (never „įtaisytas“) / įterptas |
| custom files / content (beyond the stock game) | papildomi failai / papildomas turinys; custom creatures = savos būtybės (never „pasirinktinis“) |
| read only | tik skaitymui (never „tik skaityti“) |
| cache | laikinieji failai (cache); Cloudflare cache stays „cache“ |
| snap (to grid / floor) | prilipdyti prie tinklelio / grindų, busy „Prilipdoma…“ (never „prilyginti“); snap to whole units = suapvalinti iki sveikų vienetų |
| Play (playback, animation, replay) / play a sound or music | Leisti / Groti |
| Resume / Maximize | Tęsti (never „pratęsti“) / Išdidinti |
| Show in Finder / Explorer | Rodyti per Finder / Rodyti per Explorer |
| Tops / Bottoms (align) | Viršai / Apačios („viršūnės“ are vertices) |
| prop (model entity) | propas, pl. propai (never „rekvizitas“) |
| Mystery box | Paslaptinga dėžė |
| alltalk | alltalk (Set All Talk = Nustatyti alltalk) |
| Max (label) | Maks. (with the period), Max distance = Maks. atstumas |
| Solid (prop setting) | Blokuoja |
| Tracer / Play Radio / Loop Sound / Play Sound on Entity | Trasuojanti kulka / Paleisti radijo frazę / Groti garsą ciklu / Groti garsą iš esybės |
| "(wins over / overrides X)" in pin labels | „(vietoj X)“; "separate pins win" = „atskiros jungtys turi pirmenybę“ |
| Stream (sound channel) | Srautinis („Srautas“ is the flow pin type) |
| loot (bot phase / goal) | Grobio rinkimas / Surinkti grobį |
| "is down" (Last Stand, BR) | parkrito (HUD: PARKRITAI / PARKRITO) |
| during freeze time | užšalimo metu / per kitą užšalimo laiką (never „laike“) |
| template (plugins too) | ruošinys (šablonas is only preset) |
| Test run passed / failed | Bandomasis paleidimas sėkmingas / nepavyko; results Pavyko / Nepavyko |
| orphaned (wires, settings) | laidas be jungties / nebenaudojamas nustatymas |
| "feeds" (data into a pin) | perduoda reikšmes / gauna reikšmes (never „maitina“) |
| numbers before a noun with no plural key | number after the noun: „Raundas {{round}}“, „Eilutė {{line}}“, „per bangą %d“ |
| percent | space before %: „25 %“, „{{pct}} %“ |
| "Something went wrong" | Kažkas nutiko ne taip |
| quoted page / tool / folder name after a verb or preposition | noun in front: „Atidaryti skiltį „Modai““, „įrankį „Callout'ai““, „aplanke „Mano pluginai““, „Loner-Strike Discord serveryje“, „Cloudflare skydelyje“ |
| Loner-Strike as a subject | feminine (programa): „Loner-Strike atidaryta“, „Loner-Strike šalinama“; prefer „programa Loner-Strike“ when a case is needed |
| filter / list labels (Hidden, Downloaded, Recently played) | definite forms „Paslėptieji“, „Atsisiųstieji“, „Neseniai žaistieji“: the plain plural participle (paslėpti, žaisti) reads as an infinitive |
| half-participles for the user (norėdamas, naudodamasis, pradėdamas, laikydamas, pasirinkęs) | never: „kad …“, „pradedant“, „kol laikai“, impersonal „įrašius status“ |
| "pats / paties" (yourself) | „rankiniu būdu“, „savarankiškai“, „tu“ |
| players' state tags (dead, banned, frozen) | verb or neuter: „žuvo“, „Užbaninta“, „užšaldyta“ |
| "They're kicked if they're playing" | „Jei žaidžia, bus išmesta iš serverio.“ |
| Bot style names | Originalus, Naujokų lobis, Viešas serveris, Mišrus lobis, LAN vakarėlis, Matchmakingas, Senbuviai, Veteranai, Visiškai susikaupę, Dievai, Čiteriai |
| Personality levels | Paprastas, Švelnus, Normalus, Stiprus, Perdėtas; personality = charakteris |
| Option labels (Rules page and GMS_*_V) | Fiksuotas / Užpildyti serverį / Kiekvienam žmogui; Minimalus / Radijas; Nėra; Pašalinti; Balsuoja žaidėjai / Kitas sąraše / Atsitiktinis iš sąrašo; Draugiškas / Normalus / Toksiškas; Slaptas / Mišrus / Rage; Retai / Savaip / Dažniausiai / Visada |
| Setting names | Botai gali būti grubūs, Apsauga po spawno, Pasveikinimo ekranas, Botai tau atsako, Čiteriai, Kaip akivaizdžiai |
| Who can join options | Visi, turintys adresą / Steam sąraše / Loner-Strike serverių sąraše |
| server tabs | Apžvalga, Kas gali prisijungti, Būsena, Stebėtojai ir demo, Svetainė, atsisiuntimai ir Discord, Bendras valdymas, Rotacija ir kita (Priedai is only Add-ons); Security and health = Sauga ir būsena |
| Wipe and rebuild / Start fresh / My game (set up like) | Išvalyti ir sukurti iš naujo / Pradėti nuo nulio / Mano žaidimas |
| Jailbreak: prisoners / guards / warden | kaliniai / sargybiniai / prižiūrėtojas |
| claim / unclaim (Loner-Strike roles) | užregistruoti / išregistruoti; application = paraiška; supporter = rėmėjas |
| report (player) / handled / reopen | skundas / išnagrinėtas / atverti iš naujo |
| swear filter / star it out | keiksmažodžių filtras / pakeisti žvaigždutėmis |
| mute / unmute | nutildyti / atšaukti nutildymą |
| VIP perks / reserved slot / spawn gear / chat tag | VIP privalumai / rezervuota vieta / ekipuotė po spawno / čato žyma |
| abilities | gebėjimai: kabliukas, dvigubas šuolis, respawnas, noclip, Dievo režimas, išsaugoti ir teleportuotis |
| machine (VPS) / provider / fingerprint (SSH) / service | mašina / tiekėjas / kontrolinis kodas / servisas (never "paslauga") |
| fast downloads | greiti atsisiuntimai |
| HLTV delay / broadcast / spectator password | delsa / transliacija / stebėtojų slaptažodis |
| overview (radar picture) | apžvalga („Apžvalga (radaras)“) |
| map simulator / map doctor | Žemėlapių simuliatorius / Žemėlapių gydytojas |
| bot-minute | boto minutė |
| hurt areas / crushers | žalojančios zonos / traiškytuvai |
| Teach bots this map | Išmokyti botus šio žemėlapio (mokyti ką ko: genitive) |
| push to talk / always on | Spausk ir kalbėk / Visada įjungta |
| Peaceful bots / Quick actions | Taikūs botai / Greiti veiksmai |
| AI & voice (server tab) | DI ir balsas |
| sign out (phones) | atjungti |
| welcome greeting to a player | „Labas, {player}“ (never „Sveikas“) |
| knocked down (Last Stand) / downed (components) / revive | parmuštas / partrenktas / atgaivinti |
| perk / turret / cooldown / ability / pickup | perkas / bokštelis / atvėsimas / gebėjimas / radinys |
| squad / pack (creatures) / tier / rarity | būrys / gauja / lygis / retumas |
| entity key / value; set off / set off by; leads to | raktas / reikšmė; aktyvuoti / aktyvuoja; veda į |
| playtest / test run | Išbandyti (noun išbandymas) / Bandomasis paleidimas |
| pick / select (editor) | pažymėti; pažymėjimas |
| leak / cordon / prefab / visgroup | nuotėkis / kordonas / prefabas / visgroup |
| editor menus File, Edit, Brush, View, Select, Map, Tools, Help | Failas, Taisa, Brushas, Rodinys, Žymėjimas, Žemėlapis, Įrankiai, Žinynas |
| Studio panels Details / My mode / Problems / Limits | Išsamiau / Mano režimas / Problemos / Ribos |
| Make it mine / Your modes | Pasidaryti savu / Tavo režimai |
| node title lists | every Studio node title, English and Lithuanian, was generated into the helper notes (scratchpad work/lt/notes-A.md); text naming a node uses that title in „…“ with "mazgas" in front |
| recovery copy / draft / Recover / Discard (unsaved work) | atkūrimo kopija / juodraštis / Atkurti / Atmesti |
| quit guard: Quit / Restart without saving, Don't save | Išeiti / Paleisti iš naujo neišsaugojus, Neišsaugoti |
| compiler diagnostics (Plugin Studio) | kompiliatorius, include failas, žyma (tag), išraiška, sakinys (statement), įtrauka, deklaracija; forward / native / const stay |
| Studio checks: {{node}}, {{label}}, {{pin}} | always quoted „…“ with "mazgas"/"jungtis" in front when a case is needed; counts with no plural key in colon form („mazgų: {{count}}“) or „{{times}} k. per sekundę“ |
| hidden server / stock maps / run-time error | paslėptas serveris / standartiniai žemėlapiai / vykdymo klaida |
| creature wave line / weight | bangos eilutė / svoris |
