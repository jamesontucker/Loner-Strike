# Croatian (hr) glossary

AMX Mod X code: `hr` (file `loner_hr.txt`). Readers: Croatian CS 1.6 / CZ players (old pubs, clan
servers, LAN parties, igraonice, forums and Discords, YouTube). Write what they say in game and on
forums, not textbook Croatian: English loanwords where players use them, Croatian grammar on top
(botovi, mape, runda, fragovi, respawn, kampati, rushati, banati, kickati). Standard **ijekavian
Croatian**, never Serbian: tisuća (not hiljada), postavke (not podešavanja), datoteka (not fajl),
preuzmi (not skini/preuzmi sa), sigurnost (not bezbednost), glazba (not muzika), izbornik (not
meni), računalo (not računar), zrakoplov, točka, tjedan, sekunda, pogreška/greška, lozinka,
korisnik, mreža, uključi/isključi, ažuriraj, spremi (not sačuvaj), odaberi. A Serbian translation
comes separately; don't use Serbian forms (ekavian, "da li", "treba da", infinitive-avoiding "da +
present" where Croatian uses the infinitive: „moraš spremiti“, not „moraš da sačuvaš“).

## Tone and typography

- Address the user as **ti** (informal 2nd person singular: ti, tvoj, tebi), lowercase, never „Vi“.
- **No gendered past tense for the user** („spremio si / spremila si“). Use impersonal or passive
  forms: „Spremljeno“, „Spremanje nije uspjelo“, „Gotovo“, „Izbrisano“, or present/future („Spremit
  ćeš to u…“, „Možeš…“). No gendered adjectives for the user either („spreman/spremna“ → „Sve je
  spremno“, „Jesi li siguran?“ → „Sigurno?“ / „Želiš li stvarno…?“). Same for other people: player
  events in game in present tense („%s ulazi na server“, „%s glasa“), no „(a)“ hacks; use a noun or
  colon form („Odluka: X“, „autor: X“, „Utišano: X“).
- Buttons and menu items: **imperative singular**, as Croatian Windows/macOS/Steam do: „Spremi“,
  „Odustani“, „Zatvori“, „Igraj“, „Izbriši“, „Instaliraj“. Instructions in sentences the same
  („Odaberi mapu“, „Pritisni F3“, „Klikni…“).
- Busy labels: verbal noun + „…“: „Spremanje…“, „Učitavanje…“, „Instaliranje…“, „Preuzimanje…“,
  „Kopiranje…“, „Povezivanje…“, „Provjera…“, „Obrada…“ (Working…). With a name, colon form:
  „Brisanje: {{name}}…“. Where the code adds „…“ itself (match `busy.*`), don't.
- Quotes: „…“ (low-9 + high-6, inner ‚…‘). Decimal comma (1,5 GB). Space before units (5 min,
  12 MB, 30 %). Thousands with a dot or space in prose (16.000); keep „$16,000“ where the game shows
  money. `common:listSep` ", ", `listLastSep` " i ", `sentenceSep` ". ".
- Sentence case for labels and headings (only the first word capitalized), as Croatian UIs do.
- UI names inside sentences: a page, tab, button or option name never stands bare where Croatian would
  decline it. Quote it („Spremi“ sprema…, odaberi „Svatko s adresom“) or put a noun before it that
  takes the case (na stranici Igraj, na kartici Tvoje, u odjeljku „Tko se može pridružiti“, gumbom
  „Novi plugin“, opcija „Izbriši“). Menu paths always quoted: u „Postavke > Kopije i zadano“. A UI tab
  is „kartica“ (Croatian Windows term).
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}): never decline them and
  don't make adjectives or past-tense verbs agree with them. Add a noun that takes the case (način
  {{modeName}}, na mapi {{map}}, na server {{server}}, igra {{game}}) or use a colon / parentheses
  form („Brisanje: {{name}}…“, „Prijava (%s)“).
- Loner-Strike as a subject: present tense verbs („Loner-Strike radi“), or „aplikacija Loner-Strike“
  when a participle is needed („aplikacija Loner-Strike je zatvorena“). {{game}} with a participle:
  „igra {{game}} je pokrenuta“.
- "Lost track of X": „Ne zna se više što je s X.“ / „Ne zna se kako je završio ovaj zadatak.“ "Lost
  touch with the compiler": „Kompajler ne odgovara.“ "and N more": „i još N“.
- Plurals (CLDR, the tool asks for `_one`, `_few`, `_other`): `_one` 1, 21, 31… (not 11): „1 bot“,
  „21 bot“; `_few` 2-4, 22-24… (not 12-14): „2 bota“, „3 mape“, „4 runde“; `_other` 0, 5-20, 25…:
  „5 botova“, „0 mapa“, „10 rundi“, „12 igrača“. The `_few` form is the genitive singular (2 igrača,
  3 datoteke). Because `_one` also covers 21, never write the number as a word („jedan“) in `_one`:
  keep {{count}}.
- A number with no plural key never gets a declined noun after it („{{n}} jedinica“): use the colon
  form („šteta: {{damage}}“, „ugrađeno: {{n}}“) or an abbreviation that fits any number: jed. (jedinice
  igre), jed./s, s, min, h, d (dani), FPS, °, kom.
- Ordinals: `_ordinal_other` only, number + dot („svaki {{count}}. val“).
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, map names, console commands, cvars, file names.
- Key names: Croatian keyboards print the English labels (Ctrl, Shift, Alt, Alt Gr, Delete/Del,
  Enter, Esc, Tab, Insert, Home, End, Page Up, Page Down, Caps Lock, Backspace); write „Razmaknica“
  for Space, „Strelica gore/dolje/lijevo/desno“ for arrows, mouse: „Lijevi gumb miša“, „Desni gumb
  miša“, „Srednji gumb miša“, „Kotačić miša“, „Kotačić gore/dolje“, „Miš 4/5“, numeric keypad „Num“.
- In game: č ć đ š ž (and Č Ć Đ Š Ž) are 2 bytes in UTF-8; chat lines stop at ~190 bytes (~170
  letters), toasts 128 bytes. Be concise.

## CS gameplay

| English | Hrvatski | Notes |
|---|---|---|
| round | runda | runde, „5 rundi“ |
| match | meč | Match mode = Meč (5v5) |
| map | mapa | mape, „5 mapa“; map names untranslated. Never „mapa“ for a folder (see folder) |
| mode / game mode | način / način igre | „mod“ only for installed mods (Mods page) |
| mod | mod (modovi) | |
| bot | bot | botovi, botova; never „računalo“ |
| bot style | stil botova | |
| difficulty | težina | Easy Lagano, Normal Normalno, Hard Teško, Expert Stručnjak |
| Terrorists / T | Teroristi / T | |
| Counter-Terrorists / CT | Protuteroristi / CT | players say CT |
| team | tim | side T/CT = strana |
| bomb | bomba / C4 | |
| plant | postaviti bombu / plantati | plant in chat |
| defuse | deaktivirati / defuzati | defuse kit = defuse kit (komplet za deaktivaciju in plain text) |
| bomb site | bombsite / site A | „site B“, „bombsite A“ |
| hostage | talac | taoci, talaca |
| frag / kill | frag / ubojstvo | frag in scores (fragovi), ubojstvo/kill in sentences; verb ubiti |
| death | smrt | deaths column = Smrti |
| headshot | headshot / HS | „pogodak u glavu“ only in explanations |
| spawn / respawn | spawn / respawn | spawn protection = zaštita na spawnu; respawnati (verb) |
| buy / buy time | kupnja / vrijeme kupnje | buy menu = izbornik kupnje; never „kupovina“ (Buying = Kupnja) |
| money | novac / lova | novac in UI, lova in casual lines; $16,000 kept |
| freeze time | freeze time | „vrijeme zamrzavanja“ in explanations |
| round time / time limit | vrijeme runde / vremensko ograničenje | |
| friendly fire | friendly fire (FF) | |
| knife | nož | knife round = runda noževa; Knife arena = Arena noževa |
| AWP | AWP | „avp“ only in chat |
| Scout, Deagle, AK, M4 | kept | |
| HE grenade / flashbang / smoke | HE / flash / smoke | HE granata, flash bomba, smoke granata in lists |
| Kevlar | pancir (Kevlar) | Kevlar + helmet = pancir + kaciga |
| primary weapons | primarno oružje | |
| bunnyhop | bhop / bunny hop | |
| camp | kampati / kamper / kampiranje | camping spot = mjesto za kampiranje (never „kampanja“, that's a campaign) |
| rush | rush / rushati | |
| eco | eco | eco round = eco runda |
| clutch | clutch | |
| spray (logo) | spray | spraying bullets = sprej / sprejati |
| warmup | zagrijavanje | |
| half-time / overtime | poluvrijeme / produžeci | |
| ready | spreman → „spremno“ / `/ready` | avoid gender: „Svi su spremni“, „Status: spremno“ |
| pause / tactical pause | pauza / taktička pauza | |
| scrim | scrim | |
| draw | neriješeno | |
| scoreboard | tablica rezultata | |
| spectate / spectators | gledaj / gledatelji (spec) | |
| ping, AFK, lobby | ping, AFK, lobby | |
| regular (player) | stalni igrač | |
| hacker / cheater | čiter / haker | aimbot, wallhack (WH), spinbot, triggerbot kept |
| God mode, noclip | God mode, noclip | |
| callouts | callouti | |
| rock the vote / rtv | glasanje za mapu (rtv) | rtm = glasanje za način |
| nominate | nominiraj | |
| next map / map restart | sljedeća mapa / restart mape | |
| zombie modes | zombie načini | Zombie Plague kept |
| demo | demo (demo snimka) | |
| kick / ban / mute | izbaci (kick) / banaj / utišaj | unban = ukloni ban; unmute = ukloni utišavanje |
| slay / slap / freeze | ubij / ošamari / zamrzni | |
| admin | admin | admini |
| server | server | serveri; „poslužitelj“ never (players don't say it) |
| ping / FPS / HUD | kept | |
| crosshair | nišan | |
| radar | radar | |
| nav / navigation mesh | nav / navigacijska mreža | nav file = nav datoteka |
| waypoint | waypoint | waypointi |

## The app

| English | Hrvatski | Notes |
|---|---|---|
| Play (page / button) | Igraj | |
| Servers | Serveri | |
| Settings | Postavke | |
| Rules (page) | Pravila | |
| Fun / Fun & effects | Zabava / Zabava i efekti | |
| Add-ons | Dodaci | |
| Mods | Modovi | |
| plugin (AMXX) | plugin | plugini, plugina |
| Get more | Nabavi još | |
| Community | Zajednica | |
| Moderation | Moderacija | |
| Players / Admins | Igrači / Admini | |
| host / hosting | hostati / hosting | „igra koju hostaš“ |
| dedicated server | dedicirani server | |
| machine (rented Linux) | stroj | |
| setup / set it up | postavljanje / postavi | Run full setup = Pokreni potpuno postavljanje |
| Repair | Popravi | |
| preset | preset | preseti |
| rotation | rotacija | |
| Tools | Alati | |
| editor / map editor | uređivač / uređivač mapa | |
| Studio | Studio | u Studiju, iz Studija |
| node (Studio) | čvor | čvorovi, čvora |
| pin / wire | pin / žica | |
| entity | entitet | entiteti |
| brush | brush | brushevi |
| folder | folder | never „mapa“ (that is a CS map) |
| file | datoteka | |
| log | zapisnik / log | „log“ for game/server logs players know |
| backup / restore | sigurnosna kopija / vrati | „kopija“ alone when clear |
| defaults | zadano | Restore defaults = Vrati zadano |
| install / reinstall | instaliraj / ponovno instaliraj | |
| update | ažuriranje / ažuriraj | |
| download | preuzmi / preuzimanje | |
| upload | učitaj / prijenos | |
| Steam | Steam | |
| skin / player model | skin / model igrača | |
| texture pack / sound pack | paket tekstura / paket zvukova | |
| track (music) | pjesma | round-end music = glazba na kraju runde |
| phone panel | panel na mobitelu | |
| sign out | odjavi | |
| personality | osobnost | |
| AI Conversation | AI razgovor | name, capitalized: „Koristi AI razgovor“ |
| port / router / firewall | port / ruter / vatrozid | |
| relay | relej (relay) | |
| invite | pozivnica / pozovi | |
| player slots | slotovi | |
| favorite | omiljena | |
| Save / Cancel / Close / Back | Spremi / Odustani / Zatvori / Natrag | |
| Undo / Redo | Poništi / Ponovi | |
| Try again | Pokušaj ponovno | |
| Remove / Delete | Ukloni / Izbriši | |
| Show / Sort / Search / Copy | Prikaži / Poredaj / Traži / Kopiraj | |
| Loading… / Saving… / Working… | Učitavanje… / Spremanje… / Obrada… | |
| error | greška | |
| warning | upozorenje | |
| computer | računalo | |
| browser | preglednik | |
| account / password | račun / lozinka | |

## Feature names (feature-names.md)

Game Mode Studio Studio načina igre (u Studiju načina igre) · Studio (short) Studio · Creature
Studio Studio stvorenja · Plugin Studio Studio plugina · Game Mode Menu Izbornik načina · Tools Alati ·
Map viewer Preglednik mapa · Radar maker Izrada radara · Spray maker Izrada sprayeva · Nav fixer
Popravak nava · Callouts **Callouti** (kept: Croatian players say callouti) · Crosshair & config Nišan i
config (config kept: players say config/cfg) · Replay **Replay** (kept: players say replay) · Demo /
Demos demo / demo snimke (tool: Demo snimke) · Timeline Vremenska crta · Custom Event Vlastiti događaj ·
Community Zajednica · Add-ons Dodaci · Presets **Preseti** (kept: „preset“ is what players and Croatian
audio/graphics tools say) · Kit komplet · Badges Značke · Beta **Beta** (kept).

## Mode names

Classic Klasični · Deathmatch · Free for all Svi protiv svih · Jailbreak · Surf · Racing Utrke · Fun
Zabava · Last Stand Posljednji otpor · Battle Royale (Duos Duo, Squads Ekipe) · Match (5v5) Meč (5v5) ·
Knife arena Arena noževa · Grenade War Rat granatama · Pistols Only Samo pištolji · Deagle Only Samo
Deagle · AWP Only Samo AWP · Hide and Seek Skrivača · Kreedz (climb) Kreedz (penjanje) · Gun Game kept ·
Quake sounds Quake zvukovi · Roll the Dice Bacanje kocke · kept in English: Gun Game, Scoutz & Knivez,
Zombie Plague, Zombie Escape, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero, Warcraft 3,
Kreedz, Nemesis, Survivor.

## Bot styles

Original Originalni · Newbie lobby Lobby za početnike · Pub server Javni server · Mixed lobby
Miješani lobby · LAN party LAN party · Matchmaking Matchmaking · Old-timers Stari mačci · Veterans
Veterani · Locked in Puna koncentracija · Gods Bogovi · Hackers Čiteri.

## Settled while translating (keep consistent)

Use on your phone Koristi na mobitelu · Run full setup Pokreni potpuno postavljanje · Who can join Tko
se može pridružiti (Anyone with the address Svatko s adresom · Listed on Steam Na popisu Steama) ·
Backups & defaults Kopije i zadano · Learn this map Nauči botove ovoj mapi (naučiti koga čemu: dative) · Teach bots maps Nauči botove mape · bot brain mozak botova ·
Valve's server files Valveove datoteke servera · crash rušenje (crash) · listed / unlisted na popisu /
izvan popisa · report prijava · chat log zapisnik chata · creation kreacija · creature stvorenje ·
wave val · Shared control Zajedničko upravljanje · Health (tab) Stanje · Overview Pregled.

## Settled while translating, batch 2 (keep consistent)

- **Loner-Strike** declines like a masculine noun where natural (Loner-Strikea, Loner-Strikeu, s
  Loner-Strikeom); prefer „aplikacija Loner-Strike“ or a genitive („datoteke Loner-Strikea“). Treated as
  masculine (program): „Loner-Strike je otvoren“.
- **Gender-neutral checklist** (re-check every namespace): no „si spremio/dodao/napravio/instalirao“,
  „siguran“, „sam“ (alone), „prijavljen“ for the user; use „ručno dodane“, „tvoje djelo“, „nakon tvoje
  instalacije“, „Sigurno?“, „ručno“, passive („Spremljeno“, „Izbrisano: X“). For other people too:
  activity log lines are nominal/passive („Server pokrenut“, „Ban na 5 minuta: X“, „Igrač izbačen“);
  invite text in 1st person avoids past tense („mreža koju dijelim s tobom“).
- Toasts with a name: colon form „Brisanje: {{name}}…“, „Uklonjeno: {{name}}“, „Spremljeno: {{name}}“.
- Busy: Obrada… (Working), Pokretanje…, Zaustavljanje…, Restartanje…, Pridruživanje…, Upit ruteru…
- Couldn't X ({{reason}}) = „X nije uspjelo ({{reason}}).“ with a verbal noun subject: „Spremanje
  postavke nije uspjelo (…)“, „Čitanje {{path}} nije uspjelo (…)“; Couldn't reach X = „X nije dostupan“.
- `{{what}}` nouns (caps.what.*, tools.editor.what.*) in colon form: „{{what}}: čitanje nije uspjelo.“,
  „{{what}}: vrijednost je izvan raspona.“
- restart = restart / restartati (Restartaj, Restartanje…); reinstall = ponovno instaliraj; repair =
  Popravi; rebuild = ponovno izgradi; wipe and rebuild = Obriši i izgradi ponovno.
- server terms: machine stroj · provider pružatelj usluge · join password lozinka za ulaz · console
  password lozinka konzole · start options opcije pokretanja · listen address adresa slušanja · tick rate
  tickrate · Valve's server files Valveove datoteke servera · daily restart dnevni restart · uptime radi
  {{m}} min · crash rušenje · Health (tab) Stanje · Who can join Tko se može pridružiti · Direct Izravno ·
  This network Ova mreža · Anyone with the address Svatko s adresom · Listed on Steam Na popisu Steama ·
  Website, downloads & Discord Web stranica, preuzimanja i Discord · Fast downloads Brza preuzimanja ·
  mirror mirror · relay relej · webhook webhook · Rotation & extras Rotacija i dodaci · fill-ins umetci.
- sharing: Shared control Zajedničko upravljanje · helper pomoćnik · invite pozivnica · take away access
  oduzmi pristup · What people changed Što su ljudi promijenili · activity log zapisnik aktivnosti ·
  claim preuzimanje (server) · supporters podržavatelji · Loner-Strike roles Uloge Loner-Strikea.
- roles in sentences: „ima ulogu admina“, „Dati {{name}} ulogu admina?“ (no declined placeholders).
- moderation: report prijava · chat log zapisnik chata · mute utišaj / utišavanje · gag (chat+voice)
  utišavanje chata i glasa · unban ukloni ban · vote kick / vote ban Votekick / Voteban · Away & ping AFK i
  ping · Join messages Poruke o ulasku.
- community: creation kreacija · publish objavi / Objava (tab) · package paket · remix remiks (remiksaj) ·
  credits zasluge · permission dopuštenje · badges značke: Works with bots Radi s botovima, Checked with
  bots Provjereno s botovima, Featured Istaknuto, Made with Loner-Strike Napravljeno u Loner-Strikeu,
  Must fix Obavezno popraviti, Worth a look Vrijedi pogledati · unlist / list again Makni s popisa / Vrati
  na popis · Try it Isprobaj · Get Nabavi · Installed Instalirano · Yours Tvoje · "by X" „ · autor: X“ ·
  likes lajkovi · GameBanana UI words (Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) kept.
- maps: favorite omiljena · hidden skrivena · pack paket · Re-learn Nauči ponovno · cover card naslovna
  kartica · overview overview (radar) · nav for bots nav za botove · map knowledge znanje o mapi.
- editor: face ploha · corner/vertex vrh · brush brush (brushevi) · entity entitet (point entity točkasti
  entitet, brush entity brush entitet) · world brushes world brushevi · prefab prefab (prefabovi) ·
  visgroup visgroupa · cordon cordon, cordon box cordon kutija, seal brtva · leak leak, leak line linija
  leaka · shear iskošenje / Iskosi · extrude izvući · hollow Izdubi · grid mreža · snap poravnanje (na
  mrežu) · carve Izreži · merge Spoji · tie to entity Veži uz entitet · frame (camera) Prikaži · pane
  okno · dock usidriti, float plutati · pick odabrati, what's picked odabrano · key/value (entity)
  ključ/vrijednost · set off pokrenuti · texture lock zaključavanje teksture · Content browser Preglednik
  sadržaja, Content drawer Ladica sadržaja, Mine Moje · Budget Budžet, precache precache (Precacheani
  modeli) · Inspect Inspektor, Outline Pregled · component komponenta, mode kit kit načina, map kit kit
  mape · Line {{line}}: Redak {{line}}: · compile kompajlirati / kompajler · Playtest playtest
  (playtestati) · Publish Objavi · Remix Remixaj · tour obilazak · flat views ravni prikazi · Top/Front/
  Side Odozgo/Sprijeda/Sa strane.
- Studio: node čvor · pin pin · wire žica · flow tok · Function funkcija (Pure Function pure funkcija) ·
  Macro makro · Event Graph Graf događaja · Custom Event vlastiti događaj · struct struktura · enum enum ·
  array niz · map (collection) mapa · data table tablica podataka · variable varijabla (local lokalna) ·
  Promote to Variable Promoviraj u varijablu · Collapse to Function Sažmi u funkciju · snippet isječak ·
  library zbirka (My library Moja zbirka, Starter library Početna zbirka) · My mode Moj način · Details
  Detalji · Timeline Timeline (Timelineovi) · track traka · key (Timeline) ključ · map marker oznaka mape
  · map advice savjeti za mape · reroute point točka preusmjeravanja · bookmark oznaka · breakpoint
  breakpoint · Quick check Brza provjera · Full check Potpuna provjera · Test run Probno pokretanje ·
  Install Instaliraj · Make it mine Učini mojim · cast/casting casting · handle referenca · canvas platno
  · Tick Tick · Update (pin) Ažuriranje · Context Sensitive Ovisno o kontekstu.
- Studio node titles (studio/nodes.json, used everywhere a node is named): Get X Dohvati X · Set X
  Postavi X · Make X Napravi X · Break X Rastavi X · Is X Je li X · Has X Ima X · X Of → X igrača / X
  entiteta (Health Of Zdravlje igrača) · events in past participle (Round Started Runda počela, Player
  Killed Igrač ubijen) · Branch Grananje · Sequence Slijed · Delay Odgoda · Repeat Ponavljaj · Gate
  Prolaz · Do Once Učini jednom · Do N Učini N puta · For Each Player Za svakog igrača · For Loop Petlja
  For · While Loop Petlja While · Flip Flop kept · Switch on X Switch po X · Print String Ispiši tekst ·
  Spawn X Spawnaj X · Bots: … Botovi: … · pins Then Zatim, Out N Izlaz N, In Ulaz.
- Node help formulas: "Runs when…" Pokreće se kad… · "Goes on when it's done." Nastavlja kad je gotovo.
  · "Needs a wire." Treba žicu. · "Optional." Neobavezno. · "Leave it empty to use the setting." Ostavi
  prazno za korištenje postavke. · "A wire into the pin of the same name is used instead." Umjesto toga
  koristi se žica spojena u istoimeni pin. · "Pick one:" Odaberi: · "On or off." Uključeno ili
  isključeno. · "X prints what it gives to the server console." X ispisuje ono što daje u konzolu
  servera. · Unreal's own option names in parentheses (Adjust If Possible But Always Spawn) stay English.
- Radio lines and announcer words (msg~radio, play_sound) stay in English: they name the audio the game
  plays. Prefix "Announcer:" Spiker:. Half-Life soundtrack track names stay English.
- tools: Map doctor Doktor mapa · Map simulator Simulator mapa · Sprite maker Izrada spriteova · hidden
  server skriveni server · simulation simulacija · bot-minute bot-minuta · stuck zapeli · fall pad.
- Plugin Studio: My plugins Moji plugini · include file include datoteka · native/forward/stock kept ·
  template predložak · game log log igre · Try it in my game Isprobaj u mojoj igri.
- people: kind of people vrsta ljudi · trait osobina · weight težina · regular stalni (igrač) · Never
  together Nikad zajedno · archetype names masculine generic nouns (Kamper, Nožar, Stari mačak, AWP kurva).
- Option labels (match GMS_* in the game file): bot_quota_mode Fiksno / Popuni server / Po čovjeku ·
  bot_chatter Minimalno / Radio / Bez · Remove Ukloni · gm_moderotate Igrači glasaju / Sljedeći s popisa /
  Nasumično s popisa · gm_mood Prijateljski / Normalni / Toksični · personality Obična (Blaga, Normalna, Jaka,
  Pretjerana) · „Botovi smiju biti bezobrazni“ · „Zaštita na spawnu“ · gm_botchat_obey Na svoj način /
  Uglavnom / Uvijek · gm_hack_level Prikriveno / Miješano / Rage · How blatant Koliko očito · Random
  (spawns) Nasumično.
- getMore: section `.lower` forms are nominative plural, used in colon forms („Traži: {{what}}“).
- Windows/macOS UI in Croatian: Postavke, Mreža i internet, Privatna mreža · Sigurnost sustava Windows ›
  Dopusti aplikaciji prolaz kroz vatrozid · Postavke sustava, Mreža, Vatrozid · Dopusti · Smeće (Trash) ·
  Postavke sustava Windows, Aplikacije · iOS: Dijeli, Dodaj na početni zaslon.
- The game's own English menus stay English: New Game, Find Servers, LAN.

## Settled while translating, batch 3 (tools, editor, Studio)

- Tool names: Map editor Uređivač mapa · Game Mode Studio Studio načina igre · Creature Studio Studio
  stvorenja · Plugin Studio Studio plugina · Map doctor Doktor mapa · Map simulator Simulator mapa · Nav
  fixer Popravak nava · Callouts Callouti · Radar maker Izrada radara · Crosshair & config Nišan i config
  · Bot people Ljudi botova · Spray maker Izrada sprayeva · Map viewer Preglednik mapa · Replay Replay ·
  Demos Demo snimke · Textures & models Teksture i modeli · Community Zajednica.
- toolsCommon: History & restore Povijest i vraćanje · focus mode način fokusa, Leave focus Izađi iz
  fokusa · Go to Idi na · bookmark (camera) oznaka · sprite sprite (spriteovi) · frame (sprite) sličica ·
  hint hint (hintovi) · waypoint waypoint · Space Razmaknica · click klik ("B + klik") · drag povlačenje,
  right-drag povlačenje desnim · Got it Jasno · Loner-Strike's default zadano Loner-Strikea.
- Map hint kinds: camp spot mjesto za kampiranje · sniper spot snajperska pozicija · hold point točka
  obrane · button gumb · jump skok · duck čučanj · avoid zone zona za izbjegavanje · preferred route
  preferirana ruta.
- Nav fixer: area područje · link veza · one way (drop) jednosmjerno (spust), drop spust (never „skok“, that is Jump) · both ways u oba smjera ·
  reach check provjera dosega · hiding spot skrovište · precise precizno · bot knowledge znanje botova.
- Game-unit sizes: "units" jedinice / jed. · hp HP.
- Gender: the user is addressed without past-tense or adjective agreement (passives: "Ono što je ovdje
  upisano", "po tvom izboru", "Dobrodošlica u…"); third-person players stay masculine generic (igrač).

## Settled by the validation review (keep consistent)

- **No „za + infinitive“.** „nema ničega za postaviti“ → „nema se što postaviti“; „Za popraviti: 3“ →
  „Treba popraviti: 3“; „Riječ za dodati“ → „Nova riječ“; „stvar za popraviti“ → „stvar treba
  popraviti“. „za + verbal noun“ is fine („nema ničega za kopiranje“). Never „Ostavi prazno za bez
  X“: „Ostavi prazno ako ne želiš X“; „drži Alt da isključiš poravnanje“.
- **Genitive after prepositions in plural forms:** „prije {{count}} sata/dana/minute“ and „oko
  {{count}} minute“ also in `_one` (prije 1 sata, prije 21 dana).
- **Carrier nouns, more cases:** „na stroju {{host}}“ / „Spajanje na stroj {{host}}“, „na serveru
  {{name}}“, „u datoteku {{file}}“ / „iz datoteke {{file}}“, „igru {{game}}“, „način {{mode}}“,
  „mapa {{map}}“, „vrsta {{type}}“ (creature types), „Visgroupa „{{name}}““, „s korisnikom {{name}}“,
  „Banaj igrača {{player}}“. Map change busy label: „Promjena mape: {{map}}…“.
- **Possessive „od X“ is a calque:** „Lokalna varijabla funkcije {{name}}“, „Polja strukture
  {{name}}“, „Vrijednost {{value}} enuma {{name}}“, „remiks kreacije „X““, „kopija stvorenja X“.
  Node titles never end in „od“ (Vrsta entiteta, Relativni položaj, Naziv datoteke).
- **„X's own“** is never „vlastito X“: Po vrsti (creature's own), Od servera, zadano za način X.
- **Studio labels shared across nodes, settled per sense:** Normal (choice) Normalno, but the
  surface normal pin Normala · Dot (radar) Točka, Dot product output Skalarni produkt · Cross (HUD
  icon) Križ, Cross product Vektorski produkt · Pitch (sound) Visina tona, Pitch (angle) Pitch ·
  Volume (sound) Glasnoća, Trigger Volume volumen · Item (array element) Stavka, Items Stavke; game
  item Predmet · Solid (collision) Čvrsto · Loop (repeat checkbox) Ponavljaj, NPC path U krug, flow
  loop Petlja · Round (math) Zaokruži · Key (keyboard) Tipka, map/table key Ključ · Name: Naziv for
  things, entities, files, keys and servers; Ime only for players and NPCs · Times (multiplier)
  Množitelj · Pay / Kill Pay Nagrada / Nagrada za kill · Health of barricades and props HP (players
  and creatures Zdravlje) · Alive count Živih, player group Živi, yes/no Živ · By (search) Prema,
  To (radio) Kome, From (language source) Izvor, Lit by Palitelj, With (replace) Zamjena · Clear
  (weather) Vedro · Box (volume shape) Kvadar · None (tier) Bez razine, (armor) Bez · Planter / Defuser
  pins Tko je plantao / Tko je defuzao, the HUD icon Defuse kit · Break (struct, toolsCommon) Rastavi,
  loop Break pin Prekid.
- **Node title patterns:** actor + colon + imperative: „Stvorenje: idi na“, „Bot: drži poziciju“,
  „NPC: idi do“ · Is X = Je li X („Je li A“, „Je li igrač srušen“) · Restart Round Restartaj rundu ·
  Set Weather Postavi vremenske prilike · Voice Rules Pravila voice chata (never „glas“: also = vote).
- **Terms:** kill/frag in scores, columns, HUD and stats = fragovi (Fragovi, Timska ubojstva, „Postavi
  fragove“); kill in running sentences may stay · alien izvanzemaljac (never vanzemaljac) · unclaim
  (server) Poništi preuzimanje · Announcer Spiker everywhere · Working… Obrada… · Asking… Slanje
  pitanja… · Back up Napravi kopiju / Spremi kopiju u datoteku (never „Kopiraj sve“) · Save my spot
  Spremi poziciju / Natrag na spremljenu poziciju · fly camera Slobodna kamera · favorites in the
  editor and Studio Omiljeno / Omiljeni („Dodaj u omiljene“), never Favorit · tap (key) kratki
  pritisak · prefab genitive plural prefabova · Kevlar in node choices Pancir · Flashbang / Smoke
  grenade in lists Flash bomba / Smoke granata · Tough (perk) Žilav · melee / ranged Izbliza / Na
  daljinu · creature dies Umire · Hound kept as the creature name („čopor houndova“) · Split (nav
  fixer view) Podijeljeno · rtv agree „ako se slažeš“ · LIVE kept („Kreće LIVE“) · greeting
  „Pozdrav, X!“, title „Dobro došli“ (never „Dobrodošlica, X“) · Teach bots the map Nauči botove
  mapi (dative) · „solo“ instead of gendered „sam“ for the user.
- **Game toasts with %s:** colon or carrier noun as in the app („Mapa %s dodana je u omiljene.“,
  „Već nominirano: %s.“, „%s: isključeno u ovom načinu“, „Kraj igre „%s“: …“).

## Settled in the tools graduation batch (checks, compiler, drafts)

- bad or repeated id neispravan ili ponovljen ID · orphaned (pin / setting) napušten / napuštena (as
  `ops.orphaned*`) · interactable interaktivni objekt · deprecated (Pawn) zastarjelo · tag / include kept ·
  run-time error pogreška pri izvođenju · stock maps standardne mape · gibs komadi (gibs).
- Drafts: recovery copy kopija za oporavak · draft nacrt · Recover Vrati · Discard Odbaci · Untitled Bez
  naziva. Kept line in colon form: „Kad se Loner-Strike zatvorio, sačuvane su nespremljene promjene:
  {{name}}.“ (`draftName` nominative „tvoje vrste stvorenja“, `draftFiles` „{{count}} datoteka plugina“).
- Quit dialog: Unsaved changes Nespremljene promjene · Don't save Ne spremaj · Quit without saving Izađi
  bez spremanja; `where.*` in the locative („uređivaču mapa“, „Studiju načina igre“, „Studiju plugina“,
  „Studiju stvorenja“, „drugoj stranici“) for „Imaš nespremljene promjene u {{what}}.“
- `studio.check.what.the*` nominative, capitalized (start the sentence): Funkcija, Makro, Struktura,
  Vlastiti događaj. `studio.gen.what.*` nominative, used in parentheses („Previše različitih datoteka
  ({{what}}): {{count}}.“) or after „mora biti“ / „Ovdje ide“.
