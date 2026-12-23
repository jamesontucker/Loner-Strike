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
| preview | peržiūra | |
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
| Community / Add-ons / Presets / Kit / Badges | Bendruomenė / Priedai / Šablonai / rinkinys / Ženkleliai |
| Effects / Rotation / Overview / Mods / Skins | Efektai / Rotacija / Apžvalga / Modai / Skinai |

Kept English, and why:

- **demo**: Lithuanian players say "demo" (indeclinable); the tool says what it holds,
  "Demo įrašai".
- **callout'ai**: Lithuanian CS players use the English word with a Lithuanian ending after an
  apostrophe, the normal Lithuanian way to write a foreign stem; "pozicijų pavadinimai" is how
  a manual would say it, used in explanations only.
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

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar, tabs,
page titles, sentences, server.json, Studio nodes, loner_lt.txt. Inflect like any noun.

- Career → **Career** (product name, Latin letters, never „karjera“; indeclinable, agrees as feminine like „karjera“: „Nauja Career“, „tavo Career“); where a case is needed put a noun in front: „režimas Career“, „režime Career“, „Career nustatymai“
- Careers (list) → **Career sąrašas** (list title); in sentences „tavo Career“, „visos Career“
- New career → **Nauja Career**
- Home (career tab) → **Pradžia**
- The week / Week → **Savaitė** („Ši savaitė“)
- Locker room → **Rūbinė** (the clan's IRC chat; „rūbinėje“, as LT basketball says „komandos rūbinė“)
- Team (career tab) → **Komanda** (your clan's page: penketas, atsarginiai, kortelės); "your team" in sentences = „tavo klanas“
- League → **Lyga**
- Web (in-app browser) → **Internetas** (klano svetainė, forumas, naujienos)
- Career settings → **Career nustatymai**
- Living world → **Gyvas pasaulis**; presets Focused / Lively / Full → Sutelktas / Gyvybingas / Pilnas
- Custom world → **Savas pasaulis** (like „savos būtybės“; sandbox: be taškų ribos, ne Šlovės galerijoje); badge CUSTOM → SAVAS
- clan → **klanas** (never „klubas“, „gildija“)
- clan tag → **klano tagas** (what LT players say; [aSc])
- clan fund → **klano kasa** (header short „Kasa“); chip in → susimesti (pinigų)
- night → **vakaras** (one evening's game, never „naktis“): mačo vakaras, scrimo vakaras, taurės vakaras
- match night → **mačo vakaras** (lygos mačas, skaičiuojamas lentelėje)
- scrim → **scrimas** (glossary; scrimai, scrimo, per scrimą)
- rest night / free day → **laisvas vakaras / laisva diena**
- Play it / Watch / Let bots play → **Žaisti / Stebėti / Tegul žaidžia botai** („Žaisti“ = start the match)
- hidden server → **paslėptas serveris** (glossary)
- Match simulation → **Mačų simuliacija**; Quick / Light / Balanced / Full → Greita / Lengva / Subalansuota / Pilna
- Tryouts → **Atranka** („žaidėjas atrankoje“, „atrankos vakaras“)
- Recruit (career page) → **Verbavimas** (verb verbuoti)
- Transfers → **Perėjimai** (sports word: „perėjimas į kitą klaną“, „perėjimų langas“)
- roster lock → **sudėčių užrakinimas**
- ringer → **samdinys** (CS „merc“; „pasikviesti samdinį vienam vakarui“)
- bench → **atsarginių suolelis** („ant suolelio“); the player: **atsarginis**; tab label „Atsarginiai“
- Captain / Coach (role) → **Kapitonas / Treneris**
- caller / in-game leader (IGL) → **caller'is / IGL (žaidimo lyderis)**; verb „callinti“ („Callina: {{name}}“, „Tu callini“)
- Entry, AWPer, Lurker, Support, Anchor → **kept** (LT players use the English role words; with endings after apostrophe or plain: entry'is, AWPeris, lurkeris, supportas, anchoras; labels stay English)
- morale / form / nerve → **nuotaika / forma / nervai**; on fire / steady / a bit cold → pagavo ritmą / stabiliai / šiek tiek atšalo (verbs, no gendered adjectives)
- Played together (chemistry) → **Susižaidimas** (sports word)
- Scrim reputation → **Scrimų reputacija**
- rival / Rival skill → **varžovas** / **Varžovų lygis**; Gentle / Normal / Steep → Švelnus / Normalus / Aukštas
- Consequences → **Pasekmės**; Relaxed / Standard / Hardcore → Atlaidžios / Standartinės / Hardcore
- Pace → **Tempas**; Your own pace / Real time → Savas tempas / Realus laikas
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **atkrintamosios / pusfinalis / finalas / lentelė**
- Weekend cup / Regional cups → **Savaitgalio taurė / Regioninės taurės**
- World Cyber Gathering → **kept**; all parody names per career-names.md kept
- Hall of Fame / Legacy / finale → **Šlovės galerija / Palikimas / paskutinis sezonas** („finalas“ is the final match)
- Trophy cabinet / Scoreboards → **Trofėjų lentyna / Rezultatų lentelės**
- Gear (era hardware from the fund) → **Įranga** (CRT monitorius, optinė pelė, ausinės); in-game gear stays „ekipuotė“
- Away → **Nedalyvauja** (tab); a person: „praleidžia vakarus: egzaminai, darbas, kraustymasis“ (no gendered participles)
- Make a player → **Sukurti žaidėją**
- Co-op / officer → **Co-op / pavaduotojas** (a friend with admin rights in the clan)
- Practice → **Treniruotės** (section; Career practice too; one session „treniruotė“)
- Drills → **Pratimai**
- Dry run → **Repeticija** (penketas praeina planus, niekas nešaudo atgal)
- Practice match / sparring clan → **Treniruočių mačas / sparingo klanas**
- Lineup library / Jump throw key → **Lineupų biblioteka / jumpthrow klavišas** (lineup, jumpthrow: what LT players say)
- Tactics (tool) → **Taktikos**
- plan / Playbook / Saved throws → **planas / Planų knyga** (which plan in which round) **/ Išsaugoti metimai**
- Plan trail → **Plano pėdsakas**
- Quick play → **Greitas žaidimas**
- Match reviews / the coach → **Mačų analizės / treneris**; a review → „analizė“ („Apžvalga“ is Overview)
- Quick bot test → **Greitas botų testas**
- test range → **šaudykla**
- Weapon Studio / Class Studio / Skin Studio → **Ginklų studija / Klasių studija / Skinų studija** (like Būtybių studija)
- Weapons & items → **Ginklai ir daiktai**
- base weapon → **bazinis ginklas**
- class → **klasė**
- power / ability → **galia / gebėjimas** (gebėjimas paleidžia iki 4 galių)
- sticker / recolor → **lipdukas / perdažymas** (perdažyti)
- Mode balance / Bot people / Bot chat → **Režimo balansas / Botų asmenybės / Botų čatas** (shipped)
- AI Conversation → **DI pokalbiai** (glossary; plural name: „DI pokalbių“, „su DI pokalbiais“; never Chatty bots / Smarter chat)
- Bot voices → **Botų balsai**
- voice pack / pack lines / live lines → **balsų paketas / frazės iš paketo / gyvos frazės**
- Talk vs type → **Kalba ar rašo**
- Mic spammers → **Mikrofono spameriai** (muzika ir garsai per mikrofoną)
- Men and women → **Vyrai ir moterys**
- Memory / Bots remember you → **Atmintis / Botai tave prisimena**
- Bot friends → **Botai draugai** (one: botas draugas; "X is your friend now" = „Pridėta prie draugų: X“)
- looks (Photo, Model, Voice) → **Išvaizda (Nuotrauka, Modelis, Balsas)**
- AI & voice (server tab) → **DI ir balsas** (glossary)
- Overlay / overlay key → **Perdanga / perdangos klavišas** (as LT Steam says „Steam perdanga“)
- In-game menu → **Meniu žaidime**
- Phone page / Use on your phone → **Naudoti telefone** (shipped)
- borderless window → **langas be rėmelio**
- Share / share card → **Dalintis / rezultato kortelė** („bendrinimas“ stays for playit.gg server sharing)
- Steam Deck controls → **Steam Deck valdymas**
- Career IRC / Locker room / forum chat lines written lowercase in chat voice may drop diacritics like botchat does („sorry uz veluojima“); proper-case UI and narrator lines keep diacritics
- memories and "you said/did" lines: verb or noun forms, never gendered participles for the user or a player
- off-night (Practice session that counts for the Career clan) → **savarankiška treniruotė** („Įskaityti kaip savarankišką treniruotę“; a PRACTICE, never „laisvas vakaras“, which is rest night)
- Locker room IRC system lines (full diacritics, keep the leading "* " only where English has it): `* topic changed: "X"` → `* tema pakeista: „X“`; `* {{name}} sets topic: "X"` → `* {{name}} pakeitė temą: „X“`; `* {{name}} sets away: X` / `has set away (X)` → `* {{name}} dabar away: X`; nick change `* {{name}} is now known as {{name}}|x` → `* {{name}} dabar vadinasi {{name}}|x`; `* {{name}} has left #clan` → `* {{name}} paliko #clan`; `* netsplit: …` keeps „netsplit“; /me actions third person present („* {{name}} tris kartus pabeldžia į stalą“)
- [{{league}}] admin bot lines: stiff formal Lithuanian with full diacritics and capitalised sentences („[{{league}}] Įspėjimas lieka galioti.“), impersonal/passive, no slang
- header.ord (place ordinal) → **„{{n}} vieta“** (nominative, so every `{{place}}` built from it already says „vieta“: frame it with a colon or dash, „Galutinė pozicija – {{place}}“, never add another „vieta“ or a case ending)
- division (Open/Main/Premier/Invite) → **divizionas** („divizione {{division}}“, „DIVIZIONAS {{division}}“); the tier names stay English
- Grudge (tag, label, HLTV reason) → **kerštas** (tag KERŠTAS, „keršto mačas“; rematch is a different word); Derby → **DERBIS**
- crest / Crest & tag (Clan page) → **herbas / Herbas ir tagas** („Klanas › Herbas ir tagas“)
- Scouting (tab) → **Žvalgyba**; Storage (Career settings section) → **Įrašų saugykla** („Career nustatymai › Įrašų saugykla“)
- shoutbox (clan site) → **šaukykla**
- sign a player (tryouts) → **pasirašyti** („Pasirašyti jį / ją“, „pasirašyk dar {{count}} žaidėją“); sits out → **nežaidžia** („Nežaidžia: {{name}}“)
- Replay (tool) quoted in sentences → **įrankis „Pakartojimas“** („Žiūrėti įrankyje „Pakartojimas““)
- player mood tags (lineup.moods) and form: verb/adverb phrases, never gendered adjectives („Verda iš pykčio“, „Džiaugiasi“, „Už tave numirtų“; „Pagavo ritmą / Stabiliai / Atšalo“)
- Cup match → **Taurės mačas**; Rest night → **Laisvas vakaras**; Match night → **Mačo vakaras**
- bot friend tags: „Iš draugų“ (Friend tag), „Pridėta prie draugų: {{name}}“; Bot people page quoted as puslapyje „Botų asmenybės“
- Soundboard (mic spam) → **Garsų lenta**; clip → įrašas; live lines / pack lines → gyvos frazės / paketo frazės
- Build a drill (Community) → **Sukurti pratimą**; Create (sidebar) → **Kurti**; Get maps & more → **Gauti žemėlapių ir daugiau**
- Set Class (mode node) → **Nustatyti klasę** („sprendžia mazgas „Nustatyti klasę““)
- Class Studio power presets → **Spurtas, Dvigubas šuolis, Reaktyvinė kuprinė, Laipiojimas sienomis, Sprintas, Nematomumas, Savigyda, Komandos gydymas, Skydas, Riksmas, Užšaldymas, Sprogimas, Savas derinys**; builds → Įprasta / Greita / Tvirta / Aukštai šokanti; tabs Išvaizda / Rodikliai / Ginklai / Gebėjimai / Kas gali rinktis
- Locker room memory → **Rūbinės atmintis**; Get ready (button) → **Ruoštis** („Ruoškis: {{day}}“ for the prompt)
- ready check → **pasiruošimo patikra**; Ready / Can't tonight → **Galiu / Šįvakar negaliu**; Clans you play in → **Klanai, kuriuose žaidi**; Join a friend's clan → **Prisijungti prie draugo klano**
- league table P/W/L → **M/P/Pr**; form letters W/L/D → **P/Pr/L**
- Bot chat section names ("Asked to …") → **Klausia… / Prašo… / Liepia…**, quoted chat phrase in Lithuanian only if orders/lt.ini maps it, else English („Liepia „šaudykit vienas į kitą““, „Klausia „wtf““)
- Downloads & features → **Atsisiuntimai ir funkcijos**; speech model → **kalbos atpažinimo modelis**; order model → **įsakymų modelis**; Talk to the bots → **Kalbėtis su botais**; phrase matcher → **frazių atpažintuvas**; Base/Small/Big stay English, Light/Full → Lengvas/Pilnas
- invalid solid / Triangulate (map editor) → **netaisyklingas kūnas / Trianguliuoti** („Taisa › Trianguliuoti netaisyklingus kūnus“; valid brushes = taisyklingi brushai)
- Terrain tool → **Reljefas** (įrankis „Reljefas“); modes Create / Sculpt / Paint → **Kurti / Formuoti / Dažyti**; sculpt tools Raise / Lower / Flatten / Smooth / Noise / Walkable → **Pakelti / Nuleisti / Išlyginti / Sušvelninti / Nelygumai / Praeinama**; terrain brush → **teptukas** (never „brushas“); Radius / Strength / Falloff → **Spindulys / Stiprumas / Slopimas**; cell → **langelis**; Paint by slope → **Dažyti pagal nuolydį**; heightmap → **aukščių žemėlapis**; Resample → **Perskirstyti**; Fill holes → **Užpildyti skyles**
- Ramp tool / surf ramp → **Rampa / surf rampa**; Make ramp → Sukurti rampą
- sky box → **dangaus dėžė**; texture lights → **šviečiančios tekstūros**; Decal tool → įrankis **„Decal“**, decals → decalai; path corners → path corner'iai; compile profile / switches → **kompiliavimo profilis / parametrai**; func_detail brush → **detalė** („Paversti detale (func_detail)“)
- Quick bot test / Timings (editor panels) → **Greitas botų testas / Laikai**; Weapon test (Map simulator) → **Ginklo testas**; Test plans → **Testuoti planus**
- IRC quit line: `* {{name}} has quit (X)` → **`* {{name}} atsijungė (X)`**; `* X sets mode +m` → `* X nustato režimą +m`; Locker room chat lines (say/label/reply, chat.*) are written lowercase without diacritics like shipped bot chat („sorry uz tk“); context/hint/fx/mem lines and every `* …` / `[{{league}}]` line (topic text in „…“ included) keep full diacritics
- forfeit / no-show / off-season → **techninis pralaimėjimas / neatvykimas / tarpsezonis**; Graveyard (dead careers) → **Kapinės**
- cheating claim → **kaltinimas čitinimu** (menu „Kaltinimas čitinimu“, admins „Lygos adminai“); Practice partner → **sparingo partneris**
- earned looks → **užsitarnauta išvaizda**; Skin Studio tag Earned is „Užsitarnauta“ (lead ruling; not „Uždirbti“); Scoreboards (scrapbook) quoted „Rezultatų lentelės“; Milestones → **pasiekimai**
- league editor: tier → **divizionas** (Tiers „Divizionai“, „Divizionas {{n}}“; „lygis“ is level/skill), Map pool → **Žemėlapių rinkinys**, Strength → **Stiprumas**, A league of your own → **Sava lyga**; game feel → **Žaidimo pojūtis**, highlights → **Įspūdingiausi momentai**, match report → **mačo ataskaita**
- hub pages Host / Library / Create → **Hostinti / Biblioteka / Kurti** (menu paths „Hostinti › Naujas serveris“, „Biblioteka › Modai“); Jump to / Go to (nav search) → **Eiti į** (same as the editor's shipped „Go to“ = „Eiti į“, VAL rule: Jump to matches the editor); server sections Game / Players / Advanced → **Žaidimas / Žaidėjai / Išplėstiniai**
- Overlay key / in-game menu → **perdangos klavišas / meniu žaidime**; Color vision → **Spalvų matymas**; Quiet hours → **Tylos valandos**; Accessibility → **Prieinamumas**
- Tactics (strat doc): site → **taškas** („Prie taško A“, „Kuris taškas?“); stop / spot (post-plant) / group → **sustojimas / pozicija / grupė**; plan templates keep English names (Rush, Execute, Split, Default, Fake, Stack); roles AWPer/Entry fragger/Support/Lurker/Caller/Anchor/Rotator stay English, Bomb carrier → Bombos nešėjas; force buy → **Pirkti vis tiek**; Bots use tactics (GMS_BOT_LS_PLANS) → **Botai naudoja taktikas**
- Tools groups Studios / Test & fix / Map extras / Watch / Customize → **Studijos / Testuoti ir taisyti / Žemėlapių papildymai / Žiūrėti / Pritaikymas**; Export for any server → **Eksportuoti bet kuriam serveriui**; Base spot → **Bazės vieta**
- Skin Studio: tint / hue / color (recolor modes) → **Tonavimas / Atspalvis / Spalva** (states Tonuota / Atspalvis N° / Perdažyta); sticker → lipdukas; slots First person / In hands / On the ground / Player model → **Pirmuoju asmeniu / Rankose / Ant žemės / Žaidėjo modelis**; gun parts: slide **pistoleto užraktas**, bolt **užraktas** (never „spyna“, a door lock), handguard **laibagalis**, magazine **dėtuvė**, stock **buožė**, trigger **nuleistukas**, hammer **gaidukas**
- Weapon Studio: fire modes Semi / Auto / Burst / Pump / Bolt → **Pavieniai / Automatinis / Serijomis / Pompinis / Slankusis užraktas**; spread Laser / Cone / Pattern → **Lazeris / Kūgis / Raštas**; clip → **apkaba**, spare ammo → atsarginiai šoviniai, recoil → atatranka, spread → sklaida, projectile → sviedinys, split child → vaikinis sviedinys, fuse → degiklis, power-up → power-upas, Alt fire → Alternatyvus šūvis, Part only → Tik dalis, Lifetime → Gyvavimo laikas, Bounces → Atšokimai; units → vnt.; custom weapons → **savi ginklai**; logic graph → **logikos grafas** (button „Redaguoti Žaidimo režimų studijoje“)
- custom-weapon node titles (suggested, nodes file decides): On Weapon Fire / On Weapon Hit / On Projectile Land → **Šis ginklas iššovė / Šis ginklas pataikė / Sviedinys nusileido** (kept apart from shipped „Žaidėjas iššovė“)
- Share cards: Share → **Dalintis**, caption → **aprašymas**, Story → **Istorija**, card → **kortelė**
- rivalry (meter, rival-site heat, news) → **priešprieša** (heat KARŠTA / ŠILTA / ŠALTA / DRAUGIŠKA); „Varžybos“ only as the scale step "Rivals"; Opening column → **Pirmos dvikovos**
- Practice drills: Flash check → **Flešo patikra**; Executes → **Execute'ai**; Retakes → **Retake'ai**; Prefire stays **Prefire**; Dry run → **Repeticija**; Jump throw key → **Jumpthrow klavišas**; Lineup library → **Lineupų biblioteka**; smoke / flash / HE (lineup filters) → **Smokas / Flešas / HE**
- Back to game (overlay) → **Atgal į žaidimą**; Playtest (cross-link) → **Išbandyti**; Named bots → **Konkretūs botai**; bot levels Newbie/Average/Good/Pro → **Naujokas / Vidutinis / Geras / Profas**
- overview (map radar) → **radaras** („Turi radarą“, „Sukurti radarą“); the in-game overview key → **apžvalgos klavišas**
- test range (Weapon/Class Studio) → **šaudykla**; stock player → **įprastas žaidėjas**; range note.did.* fragments impersonal („taikinį nustumia“, „tave pritraukia“), tags neuter („Užšaldyta“, „Sulėtinta iki {{pct}} %“)
- Effects (fun settings title, English now "Effects") → **Efektai**
- custom-weapon node titles (nodes-01, settled): one pattern for every wpn~ event, „Šis ginklas / Šis daiktas / Sviedinys“ + past verb: **Šis ginklas iššovė, … iššovė alternatyviai, … pataikė, … užtaisomas, … ištrauktas, … nužudė, … nupirktas; Šis daiktas panaudotas; Sviedinys nusileido / palietė žaidėją / atšoko**; getters/actions with „savas“: **Laikomas savas ginklas, Ar laiko savą ginklą, Ar turi savą ginklą, Atimti savą ginklą, Atidaryti ginklų meniu**
- Class / power nodes: **Klasė pasirinkta, Gebėjimas panaudotas, Gauti klasę, Ar tokia klasė, Naudoti gebėjimą, Atstatyti gebėjimo atvėsimą, Atidaryti klasių meniu; Suteikti galią, Panaikinti galias, Ar turi galią**; power names = weapons:bh (Damage boost → **Žalos power-upas**, Mark → **Pažymėjimas (raudonas švytėjimas)**); Ability N → **Gebėjimas N**
- Jail / race / ZE / hint nodes: **Paskirtas prižiūrėtojas, Duotas įsakymas, Kalinys tapo maištininku, Įvykdytas freekillas, Paskutinis noras prasidėjo / baigėsi, Kameros atidarytos, Duoti įsakymą; Checkpointas įveiktas, Ratas baigtas, Pasiektas finišas, Vieta lenktynėse; Pirmasis zombis parinktas, Žmogus užkrėstas, Pabėgimas atvertas, Žmogus pabėgo; Artimiausia / Atsitiktinė užuominos vieta, Visos užuominų vietos**; Bot Say → **Rašyti boto vardu**
- in-game menus (game-01): mode groups as app common:modeGroups; Loner-Strike menu lines as career:overlay2.menuLines (Orders → **Įsakymai**); Supply drops → **Oro siuntos**; Mic spammers how many → **Retas kuris / Šiek tiek / Daug**; Jailbreak typed orders follow orders/lt.ini (follow me → „sekit paskui mane“, go → „pirmyn“, line up → „išsirikiuokite“), unmapped stay English (open the cells, freeze, Simon says jump); in PRAC_*EXEC* the side is written „(pusė %s)“
- league editor tier (lead ruling, replaces „lygis“ above) → **divizionas** („Divizionas {{n}}“, default „Divizionas 1“, „divizione“, „Lygoje būna nuo 1 iki 4 divizionų“)
- Career transfer file → **perkėlimo failas**; fence (gamelimits, Linux) → **tvora**; flier (Creature Studio) → **skraidanti būtybė**
- Weapon Studio behavior → **galia** (as the app's „Ypatingos galios“ / „Pridėti galią“); hitbox → hitboxas
- Ramp tool parts: lip **plokščias viršus**, end cap **galo nuolydis**, joint **sandūra**, bank **pokrypis**, clip layer **CLIP sluoksnis**, piece **gabalas**; engine budget rows: Faces **Plokštumos** (as the editor's ramp bar and common:faces), Planes **Planes** (kept), Leaves **Lapai**, Clipnodes **Clipnode'ai**, Marksurfaces kept
- OS labels quoted in rust: Windows firewall prompt „Leisti prieigą“; hl.exe „Ypatybės“ › „Suderinamumas“ › „Vykdyti šią programą kaip administratorių“ (unverified on a real Windows); Steam „Verify integrity of game files“ stays English (no Lithuanian Steam UI)
- Bot chat 2.0 (botchat lines, lowercase, no diacritics): Jailbreak warden = **wardenas** (shipped); the bot warden names orders as loner_lt.txt does („likite kamerose“, „likite vietoje“, „eikite i ringa“, „simonas sako“, „raudona sviesa, zalia sviesa“, „slepynes“, „boksas“, „paskutinis noras“, freeday/kos/lr/rebelas/freekillas kept); the phrase a player must type stays English („neparasei simon says“)
- Bot chat slots: {spot} after a noun („pozicija {spot}“, „pozicijoj {spot}“); {moment_map} after „mape / mapas / mapo“; English {said}/{ask} in parentheses or after a colon („{other} ({said}). irodysiu“, „bus: {ask}“); {job} in parentheses („darbas ({job})“); unfriend → **istryniau is draugu / nebe draugai**; mic spam → **mic spamas**, mute → **mutinti**
- Add existing servers (servers:adoptServers / addExisting / server:adopt.*) → **Pridėti jau veikiantį savo serverį** (shipped label, quoted the same everywhere); Remove from this computer only → **Pašalinti tik iš šio kompiuterio**; Look for servers → **Ieškoti serverių**; Try N (night stops) → **Bandymas N**
- Career league forum (everyday threads): chat-voice posts drop diacritics (as the IRC/forum lines), Admin lines and UI keep them; ringer → **samdinys** also in forum accusations («zaide su samdiniu»); smurf → **smurfas**; pub star → **pub žvaigždė**; bump → **up**; sens → **sensas**; map pool → **map poolas**; sponsor → **rėmėjas**; slot counts written «slotai: {{slots}}» to dodge number agreement (forum translator)
