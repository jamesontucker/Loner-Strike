# Serbian (sr, Latin script) glossary

AMX Mod X code: `sr` (file `loner_sr.txt`). App locale `sr`, `_meta.json` intl `sr-Latn`.
Readers: CS 1.6 / CZ players from Serbia and the wider Balkan scene (old internet cafés,
pub servers, clan servers, AMXX hosters, forums and Discord). Write the way they write in chat
and on forums: a lot of English CS words with Serbian grammar on top (botovi, mape, runda,
frag, respawn, kampovati, rušovati, banovati), but correct Serbian, never Croatian.

## Script and language

- **Latin script only** (abeceda) with č ć š ž đ dž; never Cyrillic, never "dj" for đ,
  never "c" for č/ć. Ekavian (vreme, mesto, pesma, uslov, video), not ijekavian.
- Serbian, not Croatian: hiljada (not tisuća), podešavanja (not postavke), fajl / folder
  (not datoteka / mapa for a folder), preuzmi ("skini" only in casual chat), ažuriraj
  (not nadogradi), tačka (not točka), uslov (not uvjet), račun, muzika (not glazba), voz,
  bezbednost (not sigurnost where it means security), istorija (not povijest), sedmica /
  nedelja, sekund / sekunda, "da + present" constructions (mogu da sačuvam) are fine.
  Infinitive after modal verbs is also fine where shorter (možeš sačuvati).
- "mapa" is always a CS map; a directory is "folder".

## Tone and typography

- Address the user as **ti** (informal 2nd person singular, lowercase), never Vi.
- Buttons and menu items: imperative singular (Sačuvaj, Otkaži, Igraj, Obriši, Instaliraj,
  Pokreni). Instructions in sentences: imperative too ("Izaberi mapu", "Pritisni F3").
- Busy labels: verbal noun + "…" (Čuvanje…, Učitavanje…, Instaliranje…, Pokretanje…,
  Čitanje…, Slanje…, Uvoz…). With a name: colon form "Brisanje: {{name}}…". Where code adds
  "…" itself, don't.
- **Gender-neutral for the user**: no past participle with gender ("sačuvao si / sačuvala si").
  Use impersonal/passive forms (Sačuvano, Gotovo, Nije sačuvano), present/future ("Sačuvaćeš
  to u…", "Možeš…"), or nouns ("Tvoj izbor: …"). Same for other people: "Igrač {{name}} je
  ušao" is avoided as a past participle; use present ("%s ulazi na server") or colon form
  ("Ušao/la" never; "Novi igrač: %s"). No "(a)" hacks.
- "Couldn't X" = "Nije uspelo: X" / "<Verbal noun> nije uspelo" ("Čuvanje nije uspelo.",
  "Dodavanje fajla nije uspelo."), "Couldn't reach X" = "Nema veze sa X" / "X nije dostupan".
- "Lost track of X" = "Ne zna se šta je sa X." / "Nema više podataka o tom zadatku.";
  "Lost touch with the compiler" = "Kompajler se više ne javlja." "and N more" = "i još N".
- Quotes: „…“ (U+201E … U+201C), inner ‚…‘. Decimal comma (1,5 GB), thousands with a dot in
  prose (16.000 $; keep "$16,000" where the game prints its own money). Space before units
  (5 min, 12 MB, 30 s). `common:listSep` ", ", `listLastSep` " i ", `sentenceSep` ". ".
- Sentence case for labels and headings (only the first word and names capitalized).
- UI names inside sentences: quote them („Sačuvaj“ čuva…, izaberi „Svako sa adresom“) or put a
  noun in front that takes the case (na stranici „Igraj“, u kartici „Tvoje“, u odeljku „Ko može
  da uđe“, dugmetom „Novi plugin“, opcija „Obriši“). Menu paths always quoted:
  u „Podešavanja > Kopije i podrazumevano“. A UI tab is „kartica“.
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}): never decline them
  and never make adjectives/verbs agree with them. Add a noun (mod {{modeName}}, na mapi {{map}},
  na serveru {{server}}, igra {{game}}) or use the colon / parentheses form ("Brisanje: {{name}}…",
  "Prijava (%s)").
- Loner-Strike as a subject: "aplikacija Loner-Strike" or neutral constructions; never decline
  "Loner-Strike" (u Loner-Strike-u is avoided: "u aplikaciji Loner-Strike"). {{game}} is
  "igra {{game}}" when it needs agreement.
- Plurals (CLDR sr): `_one` 1, 21, 31… (not 11): "1 bot", "21 bot"; `_few` 2-4, 22-24… (not
  12-14): "2 bota", "3 mape", "4 fajla"; `_other` 0, 5-20, 25-30…: "5 botova", "11 mapa",
  "0 fajlova". Write the three forms. Since `_one` also covers 21, 31, don't follow it with
  "Taj/Ta" (singular pronoun) starting a new sentence.
- A number with no plural key never gets a declined noun after it: colon form ("botova: {{n}}"
  is avoided too; use "Botovi: {{n}}", "Šteta: {{damage}}") or unit abbreviations that fit any
  number: s, min, h, d (dana), jed. (jedinice), jed./s, FPS, °, KB/MB/GB.
- Ordinals: `_ordinal_other` only, number + dot ("svaki {{count}}. talas", "3. mesto").
- Key names: Serbian keyboards print the English labels: Ctrl, Shift, Alt, Delete, Enter, Esc,
  Tab, Backspace, Insert, Home, End, Page Up, Page Down, Caps Lock, Pause; Space = „Space“
  (Serbian players say "space"/"spejs"; Windows' "razmaknica" reads like a manual). Arrows:
  Strelica gore / dole / levo / desno. Mouse: Levi taster miša, Desni taster miša, Srednji
  taster miša, Taster miša 4/5, Točkić gore / dole. Keypad: Numerička {{key}}.
- In game: č ć š ž đ are 2 bytes in UTF-8; chat stops at ~190 bytes. Be concise.

## CS gameplay

| English | Srpski | Notes |
|---|---|---|
| round | runda | runde, 5 rundi |
| match | meč | Match mode = Meč (5v5) |
| map | mapa | names untranslated (de_dust2) |
| game mode / mode | mod / mod igre | scene word ("zombie mod", "deathrun mod"); "režim" only where "mod" clashes with an installed mod in the same sentence |
| mod (installed) | mod | Mods page = Modovi |
| bot | bot | bota, botovi, botova; never "kompjuter" |
| difficulty | težina | Easy Lako, Normal Normalno, Hard Teško, Expert Ekspert |
| Terrorists / T | Teroristi / T | |
| Counter-Terrorists / CT | Kontra-teroristi / CT | |
| team / side | tim / strana | |
| bomb / plant / defuse | bomba / postaviti (plant) / defuzovati | "plantovati", "defuz" in casual lines; settings: postavljanje / razminiranje bombe |
| bomb site | bombsajt / sajt | "sajt A", "B sajt" |
| hostage | taoc (taoca, taoci) | rescue = spasiti |
| frag / kill | frag / ubistvo | frag in scores, ubiti/ubistvo in sentences |
| death | smrt | deaths (column) = Smrti |
| headshot | headshot / HS | "pogodak u glavu" only in explanations |
| spawn / respawn | spawn / respawn | respawnovati (se), spawnovati; spawn protection = zaštita na spawnu |
| buy / buy menu / buy time | kupovina / buy meni / vreme za kupovinu | |
| money | pare / novac | pare casual, novac in settings |
| freeze time | freezetime | "vreme zamrzavanja" in tooltips |
| round time / time limit | vreme runde / vremensko ograničenje | |
| friendly fire | friendly fire (FF) | |
| knife | nož | knife round = runda na nož; Knife arena = Arena noževa |
| AWP | AWP | |
| Deagle | Deagle | |
| HE / flash / smoke | HE / flash / smoke | in lists: HE granata, flash (zaslepljujuća), smoke (dimna) |
| Kevlar / helmet | pancir / kaciga | |
| bunnyhop | bhop / bunny hop | |
| camp / camper | kampovati / kamper | |
| rush | rush / rušovati | "rush B" |
| eco / force / full buy | eco / force / full buy | |
| clutch | clutch | |
| spray (logo) | sprej | sprejevi; spraying bullets = sprejovanje |
| warmup | zagrevanje | |
| half-time / overtime | poluvreme / produžeci | |
| ready | spreman | `/ready` kept; in UI "Spremni" (plural) / "Spremno" |
| pause / tactical pause | pauza / taktička pauza | |
| scrim | scrim / trening meč | |
| draw | nerešeno | |
| scoreboard | tabela | |
| spectate / spectators | posmatraj / posmatrači (spec) | |
| ping, AFK, lobby | ping, AFK, lobi | |
| regular (player) | stalni igrač | |
| hacker / cheater | čiter / haker | aimbot, wallhack (WH), spinbot, triggerbot kept; closet = prikriveni; rage = rage |
| God mode / noclip | god mode / noclip | |
| callouts | callouti | (gen. pl. callouta) Serbian suffixes on the English word |
| rock the vote / rtv | glasanje za mapu (rtv) | rtm = glasanje za mod |
| nominate | nominuj | |
| next map / map restart | sledeća mapa / restart mape | |
| demo | demo | pl. demoi; tool: Demo snimci |

## The app

| English | Srpski | Notes |
|---|---|---|
| Play | Igraj | |
| Rules | Pravila | |
| Fun / Fun & effects | Zabava / Zabava i efekti | |
| Add-ons | Dodaci | |
| plugin (AMXX) | plugin | pluginovi |
| Get more | Preuzmi još | |
| Community | Zajednica | |
| Moderation | Moderacija | |
| Players / Admins | Igrači / Admini | |
| Servers / server | Serveri / server | |
| dedicated server | namenski server | (HLDS) |
| host / hosting | hostovati / hosting | |
| machine (rented Linux) | mašina | |
| setup | podešavanje / instalacija | Run full setup = Pokreni kompletnu instalaciju |
| Repair | Popravi | |
| settings | podešavanja | |
| preset | preset | preseti |
| rotation | rotacija | |
| editor / map editor | editor / editor mapa | |
| nav (file) | nav fajl (.nav) | |
| learn a map | naučiti botove mapu | button: Nauči botove ovu mapu |
| waypoint / sprite | waypoint / sprajt | |
| skin / player model | skin / model igrača | |
| texture pack / sound pack | paket tekstura / paket zvukova | |
| backup / restore | rezervna kopija (kopija) / vrati | |
| defaults | podrazumevano | Restore defaults = Vrati podrazumevano |
| kick / ban / mute | izbaci (kick) / banuj / utišaj | unban = skini ban; unmute = ukloni utišavanje |
| slay / slap / freeze | ubij / ošamari / zamrzni | |
| roles Owner, Admin, Moderator, VIP | Vlasnik, Admin, Moderator, VIP | |
| phone panel | panel na telefonu | |
| update | ažuriranje / ažuriraj | |
| download | preuzimanje / preuzmi | |
| file / folder | fajl / folder | |
| log | log | |
| personality | ličnost | |
| AI Conversation | AI razgovori | name, capitalized: "Uključi AI razgovore" |
| AI & voice | AI i glas | |
| port / router / firewall | port / ruter / firewall | |
| relay | relej (relay) | |
| invite | pozivnica / pozovi | |
| player slots | slotovi | |
| favorite | omiljena (mapa) | |
| Save / Cancel / Close / Back | Sačuvaj / Otkaži / Zatvori / Nazad | |
| Undo / Redo | Poništi / Ponovi | |
| Try again | Pokušaj ponovo | |
| Remove / Delete | Ukloni / Obriši | |
| Install / Reinstall | Instaliraj / Instaliraj ponovo | |
| Show / Sort / Search / Copy | Prikaži / Sortiraj / Pretraži / Kopiraj | |
| Loading… / Saving… / Working… | Učitavanje… / Čuvanje… / Obrada… | |
| Dismiss | Zatvori | |

## Feature names

Game Mode Studio Studio modova (u Studiju modova) · Studio Studio · Creature Studio Studio
stvorenja · Plugin Studio Studio pluginova · Game Mode Menu Meni modova · Tools Alati · Map viewer
Pregled mapa · Radar maker Kreator radara · Spray maker Kreator sprejeva · Nav fixer Popravka nava ·
Callouts Callouti (kept with Serbian endings: players use the English word) · Crosshair & config
Nišan i config (config kept: players say "config"/"cfg") · Replay **Replay** (kept: Serbian
players say "replay"; in sentences with a noun: „u alatu Replay“) ·
Demo / Demos demo / demoi (tool: Demo snimci) · Timeline Vremenska linija · Custom Event
Sopstveni događaj · Community Zajednica · Add-ons Dodaci · Presets Preseti · Kit komplet (defuse
kit = kit za defuz) · Badges Bedževi.

## Mode names

Classic Klasični · Deathmatch · Free for all Svako protiv svakog · Jailbreak · Surf · Racing Trke ·
Fun Zabava · Last Stand Poslednji otpor · Battle Royale (Duos Parovi, Squads Timovi) · Match (5v5)
Meč (5v5) · Knife arena Arena noževa · Grenade War Rat granatama · Pistols Only Samo pištolji ·
Deagle Only Samo Deagle · AWP Only Samo AWP · Hide and Seek Žmurke · Kreedz (climb) Kreedz (penjanje) ·
kept: Gun Game, Scoutz & Knivez, Zombie Plague, Zombie Escape, Deathrun, Base Builder, Paintball,
SoccerJam, SuperHero, Warcraft 3, Kreedz, Nemesis, Survivor.

## Bot styles

Original Originalni · Newbie lobby Lobi za početnike · Pub server Javni server · Mixed lobby Mešoviti
lobi · LAN party LAN žurka · Matchmaking Matchmaking · Old-timers Stara garda · Veterans Veterani ·
Locked in Puna koncentracija · Gods Bogovi · Hackers Hakeri

## Tools and Studio (settled terms)

node nod (noda, nodovi, nodova) · pin pin · wire veza · flow tok · event događaj · Event Graph kept ·
graph graf · canvas platno · Function Funkcija · Macro Makro · variable promenljiva · struct struktura ·
enum enum · array niz · map (collection) mapa (kolekcija) · Timeline Vremenska linija · entity entitet ·
brush brush (brushevi) · face strana · texture tekstura · grid mreža · vertex teme · prefab prefab ·
compile kompajliraj (kompajler) · Playtest Probna igra · breakpoint breakpoint · creature stvorenje ·
wave talas · turret kupola (turret) · perk perk · loot loot · crate sanduk · zone zona · revive podići ·
knocked down oboren · overview overview (radar) · hint (bot map hint) oznaka · Quick add Brzo dodavanje.

## Settled while translating (keep consistent)

Loner-Strike as a subject is treated as masculine (program): „Loner-Strike je ažuriran“, genitive
„Loner-Strike-a“ („kopija Loner-Strike-a“, „Loner-Strike-ovi fajlovi“); prefer „aplikacija Loner-Strike“
where a case ending would look odd.

Option labels quoted in notes (keep identical wherever they appear, app and game file):
bot_quota_mode: Fixed „Fiksno“ · Fill server „Popuni server“ · Per human „Po čoveku“ · bot_chatter:
Minimal „Minimalno“ · Radio „Radio“ · None „Bez“ · Remove „Ukloni“ · gm_moderotate: Players vote „Igrači
glasaju“ · Next on the list „Sledeći sa liste“ · Random from the list „Nasumično sa liste“ · gm_mood: Toxic
„Toksično“ · Friendly „Prijateljski“ · personality Plain „Obična“ (Mild Blaga, Normal Normalna, Strong Jaka,
Exaggerated Preterana) · "Bots can be rude" „Botovi mogu biti bezobrazni“ · "Spawn protection" „Zaštita na
spawnu“ · gm_botchat_obey: Their own way „Na svoj način“ · Mostly „Uglavnom“ · Always „Uvek“ · gm_hack_level:
Closet „Prikriveni“ · Mixed „Mešoviti“ · Rage „Rage“ · Random „Nasumično“ · How blatant „Koliko očigledno“.

Pages and labels: Health tab „Stanje“ · Overview „Pregled“ · Shared control „Zajedničko upravljanje“ · Who can
join „Ko može da uđe“ · Backups & defaults „Kopije i podrazumevano“ · Backup & restore „Kopija i vraćanje“ ·
Run full setup „Pokreni kompletnu instalaciju“ · Use on your phone „Koristi na telefonu“ · Phone access
„Pristup sa telefona“ · Copy diagnostics „Kopiraj dijagnostiku“ · Play with friends „Igraj sa drugarima“ · Find
servers „Nađi servere“ · Welcome page „Stranica dobrodošlice“ · Skins & models „Skinovi i modeli“ · Rotation &
extras „Rotacija i dodaci“ · Spectators & demos „Posmatrači i demoi“ · Website, downloads & Discord „Sajt,
preuzimanja i Discord“ · Security and health „Bezbednost i stanje“ · Join password „Lozinka za ulaz“ · Console
password „Lozinka konzole“ · Wipe and rebuild „Obriši i izgradi ponovo“ · Keep running after I close
Loner-Strike „Nastavi da radi kad zatvorim Loner-Strike“ · Valve's server files „Valve-ovi server fajlovi“ · bot
brain „mozak botova“ · hidden server „skriveni server“ · CrossOver bottle „CrossOver flaša“ · New Game menu (the
game's) „New Game“ (CS has no Serbian UI) · Learn this map „Nauči botove ovu mapu“ · Teach bots maps „Nauči
botove mape“ · Re-learn „Nauči ponovo“ · Kill all / Kick all „Ubij sve“ / „Izbaci sve“ · claim (server)
preuzeti / preuzimanje · supporter podržavalac · invite pozivnica · sample server name „Petkom uveče fragovi“.
Windows/macOS menu names stay English (no Serbian macOS; most Serbian Windows installs are English).
Mode map kit „komplet moda za mape“ · creature stvorenje · Creature Studio „Studio stvorenja“ · snippet snippet ·
library item stavka biblioteke · debugger debager · Sprite maker „Kreator sprajtova“ · Bot people „Ljudi-botovi“ ·
kinds of people „vrste ljudi“ · trait osobina · regular stalni igrač · busy labels with a name: „Brisanje: {{name}}…“.


## Community, tools, in game (settled while translating)

Community badges: Works with bots „Radi sa botovima“ · Checked with bots „Provereno sa botovima“ · Featured
„Izdvojeno“ · Made with Loner-Strike „Napravljeno u Loner-Strike-u“ · Must fix „Mora se popraviti“ · Worth a look
„Vredi pogledati“ · creation kreacija · credits zasluge · permission dozvola · remix remiks (remiksovati) · Publish
(tab) „Objavljivanje“ · unlist / list again „Skloni sa liste“ / „Vrati na listu“ · "by X" → „· autor: X“ · GameBanana
UI words (Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) kept in English.
Tools: Map doctor „Doktor mapa“ · Map simulator „Simulator mapa“ · Textures & models „Teksture i modeli“ · Demos tool
„Demo snimci“ · Replay „Replay“ (with a noun: „u alatu Replay“) · hint (bot) oznaka · camp spot mesto za kampovanje ·
sniper spot snajpersko mesto · hold point tačka za odbranu · avoid zone zona za izbegavanje · preferred route željena
ruta · area (nav) oblast · link veza / poveži · one way jednosmerno · drop pad · reach check provera dometa · bot
knowledge znanje botova · place name ime mesta · bookmark obeleživač · focus mode režim fokusa · frame (sprite) frejm.
Studio quick-add titles: Branch „Grananje“ · Delay „Kašnjenje“ · Do N „Uradi N puta“ · Do Once „Uradi jednom“ · For Each
Player „Za svakog igrača“ · For Loop „For petlja“ · Gate „Kapija“ · Print String „Ispiši tekst“ · Repeat „Ponavljaj“ ·
Sequence „Sekvenca“ · While Loop „While petlja“ · Get „Pročitaj“ · Set „Postavi“ · Call „Poziv“ / „Pozovi“.
Activity log lines (who did what) use passive forms („Server pokrenut“, „Skinut ban: X“) so no gendered past tense.
In game (loner_sr.txt): On/Off „Uklj.“/„Isklj.“ · player events in present tense („%s ulazi“, „%s pokreće meč“,
„%s glasa“, „%s leti sa servera“) · counts in colon form („fragova: %d“) · Jailbreak: warden upravnik · prisoner
zatvorenik · guard čuvar · rebel buntovnik · KOS kept („ubij na licu mesta“ in the rules) · freekill / freeday / warday
kept · last request poslednja želja · Simon Says „Simon kaže“ (calls plural: „čučnite!“) · armory oružarnica · control
room kontrolna soba · Last Stand: wave talas · down leži · revive podići · armory oružarnica · shopkeeper prodavac ·
overrun „Baza pada“ · BR squad tim · loot oprema / pljačkati · zone zona · supply drop zaliha · extraction evakuacija ·
rarity Običan/Neobičan/Redak/Epski/Legendaran (O N R E L) · perks Žilav, Brze ruke, Double tap, Quick revive, Lake noge ·
compass letters N/NE/E… kept (Serbian S/Z clash with the zone marker) · RC_PLACE „%d.“ · ready (match) kept
(„%s potvrđuje ready“) · Bots understand English chat/voice commands only, so example commands stay English.

## Studio node titles (studio/nodes.json, settled)

- **Events** (something happened): subject + past participle or short past form, headline style: „Runda počela“,
  „Igrač ubijen“, „Igrač se spawnovao“, „Igrač ušao“ / „Igrač izašao“, „Bomba postavljena“ / „defuzovana“ /
  „eksplodirala“, „Tačka zauzeta“, „Talas očišćen“, „Perk kupljen“, „Granata bačena“, „Igrač oboren“ / „podignut“ /
  „iskrvario“, „Igrač će biti povređen“ (Player About To Be Hurt), „Na svaki tik“ (On Tick), „Na sopstveni događaj“.
- **Actions**: imperative like buttons: „Daj oružje“, „Postavi helti“, „Završi rundu“, „Spawnuj stvorenje“, „Promeni
  mapu“, „Teleportuj“, „Respawnuj“, „Ubij“, „Izbaci sa servera“ (Kick; bare „Baci oružje“ is Drop Weapon). Set X =
  „Postavi X“; Get X = „Pročitaj X“ (Get Variable „Pročitaj promenljivu“, Get Transform „Pročitaj transformaciju“).
  Make/Break = „Napravi“ / „Rastavi“; Call = „Pozovi“; Set Timer by X = „Postavi tajmer za X“.
- **Getters** „X Of“ = „X igrača“ („Helti igrača“, „Tim igrača“, „Novac igrača“, „Skor igrača“, „Smrti igrača“); plain
  values stay nouns („Vreme runde“, „Gravitacija“, „Broj igrača“, „Početni novac“).
- **Checks** Is/Has = „Da li …“ („Da li je živ“, „Da li je bot“, „Da li je u timu“, „Da li ima perk“, „Da li leži“,
  „Da li je važeći“).
- **Flow**: Branch „Grananje“, Sequence „Sekvenca“ (pins „Zatim 0…“), Delay „Kašnjenje“, Retriggerable Delay
  „Ponovljivo kašnjenje“, Repeat „Ponavljaj“, Countdown „Odbrojavanje“, Do Once / Do N „Uradi jednom“ / „Uradi N puta“,
  Gate „Kapija“, Multi Gate „Višestruka kapija“ (pins „Izlaz 0…“), Flip Flop kept, For Each Player „Za svakog igrača“,
  For Each Entity „Za svaki entitet“, Arrays > For Each „Nizovi > Za svaki“, For Loop / While Loop „For petlja“ / „While
  petlja“, Switch on X „Switch po X“, Compare „Uporedi“, Math „Računanje“, And / Or „I / Ili“, Not „Negacija“, Select
  „Izbor“, Pick Random Player „Nasumičan igrač“, Random Number „Nasumičan broj“, Print String „Ispiši tekst“.
- Casting nodes: „Kao igrač“, „Kao stvorenje“, „Kao NPC“… (help text says „Cast:“).
- Pins/labels: Then „Zatim“, Each „Svaki“, Break (loop) „Prekid“, Completed „Završeno“, True/False „Tačno“/„Netačno“,
  Who „Ko“, Only these „Samo ovi“, At entity „Kod entiteta“, At position „Na položaju“, Local offset „Lokalni pomak“,
  Rotation offset „Pomak rotacije“, Holds „Sadrži“, handle „referenca“, Trigger Volume „Trigger zona“, Objective Marker
  „Marker cilja“, Sound Loop „Zvuk u petlji“, Personality influence „Uticaj ličnosti“.
- Repeated help patterns: „Ostavi prazno da se koristi podešavanje.“ · „Treba veza.“ · „Opciono.“ · „Ako je veza
  uključena u istoimeni pin, koristi se ona.“ · „Broj od A do B.“ (decimal comma) · examples „Kad runda počne,
  pokreće se „X“.“ / „„X“ se čita i ispisuje u konzolu servera.“ / „„X“ ispisuje u konzolu servera ono što daje.“
- Squad (BR) = „tim“; where it would clash with Team in Studio it is „tim (squad)“ („Postavi tim (squad)“, „Tim (squad)
  igrača“). Perks keep the game file's names (Žilav, Brze ruke, Double tap, Quick revive, Lake noge).
- Kept in English inside node choices: CS radio lines (the game's voice is English), Half-Life soundtrack track names,
  Unreal's Spawn Collision Handling names in parentheses, curve names Ease In/Out.

## Settled by the validation (2026-12)

- **Gender-neutral user wording, in practice**: "you made / added / installed / had" becomes a noun or
  passive („tvoje objave“, „instalirane stavke“, „ručno dodate mape“, „prethodni sprej“, „po tvom izboru“,
  „Ono što je ovde ukucano“); "yourself" = „ručno“ / „samostalno“ / „po svom“ (never „sam“); "Are you
  sure?" = „Sigurno?“; "You're up to date" = „Sve je ažurno“; "Not signed in" = „Nema prijave“; "so you
  can host" = „da možeš da hostuješ“ (never „da bi hostovao“); "Made by X" = „Autor: X“; "alone" in the
  tagline = „solo“; greetings „Zdravo, %s“ (never „Dobrodošao“). Other players: present tense or nouns
  („ulazi“, „pogiba“, „prvi dolazak“, „Odluka: X“, „donacija 5 $“).
- Names with a noun in front: „mapa {{name}}“, „mod {{mode}}“, „server {{server}}“, „igra {{game}}“,
  „tip {{name}}“, „kreacija {{name}}“, „fajl {{name}}“, „Ime {{full}} je zauzeto“; in the game file
  „Mapa %s je …“, colon forms „Zatvoreno: %s“, „Kraj igre (%s): …“.
- "Leave empty for none" = „Ostavi prazno ako ne želiš lozinku / prefiks“ / „ako ga ne želiš“ (never „za bez“).
- "X's own" = „podrazumevano za mod X“ / „kao na serveru“ / „kao u tipu“; "remix of X" = „remiks mape /
  kreacije X“, label „Remiks: X“ (never „od“ for possession: „Polja strukture X“, „Tip kolone X“,
  „pinovi noda „X““, „svojstvo entiteta X“). "Loner-Strike's defaults" = „podrazumevano iz Loner-Strike-a“.
- Menu paths quoted as one item even in parentheses: („Prikaz > Paneli“), „Pomoć > Vodič za prvu mapu“.
- Numbers without plural keys: „jed.“, „px“, „s“, „×“ („Guranje/vučenje: {{units}} jed.“, „%d s“ in game lines).
- Directions: „ka istoku (+X)“, „nagore (+Z)“, „gleda ka istoku“, „pokazuje ka severu“.
- Alphabet sort: „A do Ž“ / „Ž do A“.

| English | Srpski | Notes |
|---|---|---|
| Opacity | Neprozirnost | „providnost“ is transparency, the opposite |
| Browse… (file picker) | Pregledaj… | „Pretraži“ is Search |
| Latency (server list) | Ping | |
| Feed (players tab) | Dešavanja | |
| Test run (Studio) | Test | Playtest stays „Probna igra“ |
| Key set (editor) | šema tastera | |
| First map tour | Vodič za prvu mapu | |
| Float (panel) | Odvoji / lebdi | |
| game server | server igre | never "game server" in prose |
| official server | zvaničan server | |
| bind (a key) | bindaj / bindovati | |
| dodgeball (JB duel) | Graničar | |
| announcer | spiker | |
| headshot | headshot | never „hedšot“; headshotovi |
| flashbang / smoke grenade (lists) | Flash (zaslepljujuća) / Smoke (dimna) | never „Flešbeng“, „Dimna bomba“ |
| cooldown | cooldown | cooldownovi; never „kuldaun“ |
| pickup (Studio power-up) | bonus | „Ispusti bonus“, „Bonus pokupljen“; „pikap“ is a pickup truck |
| map maker | maper | single p |
| Hype kid | Hajpovani klinac | „napaljen“ reads sexual |
| Half asleep | Polupospan | |
| Unkillable | Besmrtan | |
| Team Limit (mp_limitteams) | Razlika u timovima | |
| Viewer (the one player who sees an icon) | Gledalac | „Posmatrač“ is spectator |
| Rate (sound import) | Frekvencija | |

Studio short labels are per node: sound Volume „Jačina“ (trigger volume stays „Zona“); rotation Pitch
„Pitch“ (sound pitch „Visina tona“); array Item/Items „Stavka/Stavke“ (game item „Predmet“); multiplier
Times „Množilac“ („Množilac heltija“, „Množilac broja“), but timer~repeat's count „Puta“; Forward (distance)
„Napred“, timeline Forward „Unapred“; status icon Cross „Krstić (helti)“, vector cross „Vektorski“; team
Score „Rezultat“, player score „Skor“; timeline Stop „Zaustavi“. Action titles are imperatives with the
object after the verb („Pošalji stvorenje do“, „Zaustavi NPC-a“, „Okreni NPC-a ka“, „Pošalji bota do“,
„Uključi obaranje“); "Bots: X" titles use nouns („Botovi: bez kupovine“, „Botovi: borba sa stvorenjima“);
events keep the subject („Igrač ušao u zonu mape“, „Igrač sleteo“, „Oružje napunjeno“); checks „Da li …“.
Pin names inside help text are quoted when they are everyday words („Zatim“, „Svaki“, „Do“, „Gotovo“).

## Settled in the tools graduation batch (checks, compiler, drafts)

| English | Srpski | Notes |
|---|---|---|
| bad or repeated id | neispravan ili ponovljen ID | Studio checks |
| orphaned (pin / setting) | bez para / bez noda | as in `ops.orphaned*` |
| recovery copy / draft | kopija za oporavak / nacrt | Recover „Vrati“, Discard „Odbaci“ |
| unsaved changes kept (drafts line) | „Kad se Loner-Strike zatvorio, zadržane su nesačuvane izmene: {{name}}.“ | colon form, `{{name}}` stays nominative (`draftName` „tvoji tipovi stvorenja“) |
| quit dialog `where.*` | locative: „editoru mapa“, „Studiju modova“, „Studiju pluginova“, „Studiju stvorenja“, „drugoj stranici“ | used only in „Imaš nesačuvane izmene u {{what}}.“ |
| Don't save / Quit without saving | Ne čuvaj / Izađi bez čuvanja | |
| interactable | objekat za interakciju | as the node title |
| deprecated (Pawn) | zastarelo | |
| tag (Pawn) / include | tag / include | |
| run-time error | greška pri izvršavanju | |
| stock maps | standardne mape | |
| gibs | komadi (gibs) | |
| `studio.gen.what.*` | nominative („modeli i sprajtovi“, „fajl modela (…)“) | sentences use them in parentheses or after „mora biti“ / „Ovde ide“ |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar, tabs,
page titles, sentences, server.json, Studio nodes, loner_sr.txt, bot chat. Inflect like any noun.

- Career → **Career** (product name, Latin letters, never „karijera“; indeclinable, masculine: „Career je…“); when a case is needed put a noun in front: „mod Career“, „u modu Career“
- one career (a playthrough) in sentences → **Career igra** („igra“ takes the case: „obriši ovu Career igru“, „u tvojoj Career igri“)
- Careers (list) → **Career igre**
- New career → **Novi Career** (button/title); in sentences „nova Career igra“
- Home (career tab) → **Početna**
- The week / Week → **Sedmica** („Ova sedmica“; not „nedelja“, which is also Sunday in the week view)
- Locker room → **Svlačionica** (the clan's IRC chat; „u svlačionici“)
- Team (career tab) → **Tim** (petorka, klupa, kartice igrača); "your team" in sentences „tvoj klan“ / „tvoj tim“
- League → **Liga**
- Web (in-app browser) → **Internet** (sajt klana, forum, vesti)
- Career settings → **Podešavanja Career igre**
- Living world → **Živi svet**; presets Focused / Lively / Full → Usredsređen / Živahan / Pun
- Custom world → **Sopstveni svet** (sandbox: bez limita poena, van Kuće slavnih); badge CUSTOM → SOPSTVENI
- clan → **klan** (never „klub“, „ceh“)
- clan tag → **tag klana**
- clan fund → **kasa klana** (header short „Kasa“); chip in → ubaciti pare (uplata)
- night → **veče** (one evening's game, never „noć“; pl. „večeri“): veče meča, veče scrima, veče kupa
- match night → **veče meča** (ligaški meč, računa se za tabelu)
- scrim → **scrim** (glossary; scrimovi, scrima, na scrimu)
- rest night / free day → **slobodno veče / slobodan dan**
- Play it / Watch / Let bots play → **Igraj / Gledaj / Neka botovi odigraju** („Igraj“ = start the match)
- hidden server → **skriveni server** (glossary)
- Match simulation → **Simulacija mečeva**; Quick / Light / Balanced / Full → Brza / Laka / Uravnotežena / Puna
- Tryouts → **Probe** (football word: „igrač na probi“, „veče proba“)
- Recruit (career page) → **Regrutovanje**
- Transfers → **Transferi** (transfer)
- roster lock → **zaključavanje sastava** („sastavi su zaključani“)
- ringer → **zamena** (stand-in for one night: „uzmi zamenu za večeras“, „igrač na zameni“)
- bench → **klupa** („na klupi“); the player: **rezerva**
- Captain / Coach (role) → **Kapiten / Trener**
- caller / in-game leader (IGL) → **caller / IGL** (scene words; verb „callovati“: „Calluje: {{name}}“, „Ti calluješ“)
- Entry, AWPer, Lurker, Support, Anchor → **kept** (Serbian players use the English role words, with endings: entry-ja, AWPer-a, lurkera, supporta, anchora)
- morale / form / nerve → **moral / forma / nervi**; on fire / steady / a bit cold → u naletu / stabilno / bez ritma (no gendered adjectives)
- Played together (chemistry) → **Uigranost**
- Scrim reputation → **Reputacija na scrimovima**
- rival / Rival skill → **rival** / **Jačina rivala**; Gentle / Normal / Steep → Blaga / Normalna / Visoka
- Consequences → **Posledice**; Relaxed / Standard / Hardcore → Opuštene / Standardne / Hardcore
- Pace → **Tempo**; Your own pace / Real time → Tvoj tempo / Realno vreme
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **plej-of / polufinale / finale / tabela**
- Weekend cup / Regional cups → **Vikend kup / Regionalni kupovi**
- World Cyber Gathering → **kept**; all parody names per career-names.md kept
- Hall of Fame / Legacy / finale → **Kuća slavnih / Nasleđe / poslednja sezona** („finale“ is the final match)
- Trophy cabinet / Scoreboards → **Vitrina trofeja / Tabele** (screenshots of the final scoreboard: „tabele sa kraja večeri“)
- Gear (era hardware from the fund) → **Oprema** (CRT, optički miš, slušalice)
- Away → **Odsustva** (tab); a person: „odsustvo: ispiti, posao, selidba“ (no gendered „odsutan/odsutna“)
- Make a player → **Napravi igrača**
- Co-op / officer → **Co-op / zamenik** (a friend with admin rights in the clan)
- ready check (co-op) → **provera spremnosti**
- forfeit / no-show → **predaja / nedolazak** („pobeda predajom“)
- wild card → **wild card**
- Scouting / scouting report → **Skauting / izveštaj o protivniku**
- trade (avenge a teammate's death) → **trade** / tradeovati (bot order „tradeuj me“)
- shoutbox (clan site) → **shoutbox**; Soundboard → **Soundboard**
- off-night (co-op practice that counts) → **veče bez meča** (trening aima, mix)
- Practice → **Trening** (section and Career practice)
- Drills → **Vežbe**
- Dry run → **Proba na suvo**
- Practice match / sparring clan → **Trening meč / sparing klan**
- Lineup library / Jump throw key → **Biblioteka lineupova / taster za jumpthrow** (lineup, jumpthrow: what Serbian players say)
- Tactics (tool) → **Taktike**
- plan / Playbook / Saved throws → **plan / Plan po rundama** (which plan in which round) **/ Sačuvana bacanja**
- Plan trail → **Trag plana**
- Quick play → **Brza igra**
- Match reviews / the coach → **Analize mečeva / trener**; a review → „analiza“
- Quick bot test → **Brzi test sa botovima**
- test range → **strelište**
- Weapon Studio / Class Studio / Skin Studio → **Studio oružja / Studio klasa / Studio skinova** (like Studio stvorenja; u Studiju oružja)
- Weapons & items → **Oružje i predmeti**
- base weapon → **osnovno oružje**
- class → **klasa**
- power / ability → **moć / sposobnost** (sposobnost pokreće do 4 moći)
- sticker / recolor → **stiker / prebojavanje** (prebojiti)
- Mode balance / Bot people / Bot chat → **Balans moda / Ljudi-botovi / Čet botova** (shipped; chat = „čet“)
- AI Conversation → **AI razgovori** (glossary; plural name, declined: „AI razgovora“; never Chatty bots / Smarter chat)
- Bot voices → **Glasovi botova**
- voice pack / pack lines / live lines → **paket glasova / snimljene replike / replike uživo**
- Talk vs type → **Mikrofon ili čet**
- Mic spammers → **Spameri na mikrofonu** (muzika i zvuci na micu)
- Men and women → **Momci i devojke**
- Memory / Bots remember you → **Pamćenje / Botovi te pamte**
- Bot friends → **Drugari-botovi** (like Ljudi-botovi)
- looks (Photo, Model, Voice) → **Izgled (Slika, Model, Glas)**
- AI & voice (server tab) → **AI i glas** (glossary)
- Overlay / overlay key → **overlay / taster za overlay** (kept: Serbian players say Steam overlay; „overlay-a“, „u overlay-u“)
- In-game menu → **Meni u igri**
- Phone page / Use on your phone → **Na telefonu / Koristi na telefonu** (glossary)
- borderless window → **prozor bez okvira**
- Share / share card → **Podeli / slika rezultata** („kartica“ is a UI tab)
- Steam Deck controls → **Kontrole za Steam Deck**
- Create / Host / Library (hub sections) → **Napravi / Hostuj / Biblioteka** („Moja biblioteka“ shipped)
- Get maps & more (sidebar, was Get more) → **Preuzmi mape i još** (quoted in sentences: u „Preuzmi mape i još > Sprejevi“)
- Downloads & features (Settings page) → **Preuzimanja i funkcije**; Downloads (title-bar button) → **Preuzimanja**
- Bot chat inserts that stay English ({said}, {ask} in botchat-locker.ini; {moment_when} in botchat-memory.ini): frame them („{other} na ircu: {said}“); Serbian lines may leave {moment_when} out (it types English)
- Graveyard / memorial (dead Hardcore clan) → **Groblje / spomenik** („In memory of“ = „U spomen“)
- off-season → **pauza između sezona**
- overrule (a call) / suggest → **pregaziti call / predložiti**
- tier (league editor) → **nivo** („Nivo {{n}}“)
- carry-overs (new career) → **preneto** („Novi Career sa prenetim stvarima“)
- timeout (match) → **tajmaut**; PUG / #pickup game → **mix** (mixevi)
- memories and "you said/did" lines: noun or „tvoje reči: …“ forms, never gendered past tense for the user
- Locker room memory (Career settings label, menu.memory, lockermem.settingsTitle, botmemory careerNote) → **Pamćenje svlačionice** (one form everywhere)
- player stats (Career cards, bot friends) Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → **Aim / Refleksi / Nervi / Timska igra / Granate / Agresivnost**
- Bot people page (botfriends "People page") → quoted „Ljudi-botovi“ (shipped backup:people)
- bot memory moments (botmemory:moment.*) → noun phrases with „bot“ before the name („Clutch 1v{{n}} uz bota {{bot}} na mapi {{map}}“), no gendered past tense for user or bot
- Grudge (rivalry tag / label / HLTV reason) → **Osveta** (tag OSVETA; one word everywhere, not „revanš“ which is a rematch); Derby → **Derbi** (tag DERBI)
- Career menu labels quoted in my file (app-01): Clan › Crest & tag → „Klan › Grb i tag“; Career settings › Storage → „Podešavanja Career igre › Prostor“ (menu.storage „Prostor“); Looks → „Izgled“
- Scoreboards (gameFeel.scrap page) quoted → „Tabele“ („slike iz „Tabela““)
- IRC nick-change system line (one fixed format) → „* {{name}} menja nadimak u {{new}}“ (present, no gendered „poznat kao“); join/leave notices present: „{{name}} ulazi“ / „{{name}} izlazi“
- (app-02) transfer file (Hardcore move) → **fajl za prenos**; World code / World seed → **Kod sveta / Seed sveta**
- (app-02) badges Was Hardcore / Was Real time / Fell → **Ranije Hardcore / Ranije Realno vreme / Ugašen**; Consequences level in sentences: colon form („Prebaci na: {{level}}“), „uz Standardne posledice“
- (app-02) Start career / Quick start → **Počni Career / Brzi početak**; Go on: play (stop page button, quoted) → „Nastavi: igraj“
- (app-02) Practice partner → **sparing partner** (default name „Sparing partneri“); league entry fee / cup entry → **kotizacija**
- (app-02) poaching → **otimanje igrača**; Cheating claim → **Optužba za čitovanje**; Gear shop → **Prodavnica opreme**; Away (page) → **Odsustva**
- (app-02) Trophy cabinet items: jersey patch **zakrpa na dresu**, clutch decal **clutch nalepnica**, MVP gold trim **zlatni MVP detalj**, engraved gun **ugravirano oružje**, earned looks **zarađeni izgled** (label „Zarađeno“)
- (app-02) Game feel in matches → **Doživljaj u mečevima**; levels Off / Light / On → **Isključeno / Lagano / Uključeno**; Highlights → **Najbolji trenuci**; Coach's goals / contracts → **Trenerovi ciljevi / Trenerovi zadaci**; Salty bot lines → **Kivne replike botova**
- (app-02) form chips on fire / steady / a bit cold → **u naletu / stabilno / bez ritma**; reputation levels New / No-show / Flaky / Reliable / Everyone wants you → **Nova / Ne dolazite / Nepouzdana / Pouzdana / Svi vas žele**
- (app-02) weeks with no plural key → abbreviation **sed.** („najmanje {{n}} sed.“); ages „{{age}} god.“
- (app-03) Class Studio: class **klasa**, ability **sposobnost**, power **moć**, trigger **okidač**, stock player **običan igrač**, effective health **efektivni helti**, ability menu **meni sposobnosti**, Set Class (node, quoted) **„Postavi klasu“**; presets Dash / Double jump / Jetpack / Wall climb / Sprint / Invisible / Heal yourself / Heal the team / Shield / Scream / Freeze / Blast → **Juriš / Dupli skok / Jetpack / Penjanje po zidu / Sprint / Nevidljivost / Izleči sebe / Izleči tim / Štit / Krik / Zamrzavanje / Eksplozija** (Weapon Studio bh.* should use the same words)
- (app-03) Practice drills: drill **vežba** (Practice drill „vežba za trening“), Build a drill **„Napravi vežbu“**; Career Lineup step **Postava** („Večerašnja postava“), roster stays **Sastav**
- (app-03) Coach / Match reviews: review **analiza**; traded / not traded **uz trade / bez tradea**; opening duel **početni duel**; half-time tags Working / Hurting you / Next half → **Radi / Košta te / Sledeće poluvreme**
- (app-03) Bot chat page: line **linija**, section **odeljak**, thread **nastavak** (group „Nastavci“), condition **uslov**, flag **zastavica**, regulars **stalni igrači**, Loner-Strike's lines vs your lines **linije Loner-Strike-a / tvoje linije**; Jailbreak warden sections „Jailbreak, upravnik: …“
- (app-03) Downloads & features: threads / cores **niti / jezgra**, graphics card **grafička kartica**, speech model **model govora**, order model **model naređenja**, live lines **replike uživo**, written line **napisana rečenica** (shipped bots:smartChat), phrase matcher **prepoznavanje fraza**
- (app-03) Co-op: officer **Zamenik**; Clans you play in **„Klanovi u kojima igraš“**; Join a friend's clan **„Uđi u klan drugara“**; ready answer **„Spremno“** (no gendered „Spreman“); league table heads P / W / L → **Ut / P / I** (+/- kept), Home glance W / L / D → **P / I / N**
- (app-03) Steam Deck: Steam's own UI names stay English (Steam has no Serbian): Game Mode, Edit Layout, Keyboard (WASD) and Mouse, Radial Menu, View; F3 menu **Loner-Strike meni**, F4 **Brzi meni**
- (app-06) Weapon Studio: custom weapon **sopstveno oružje** (title „Sopstveno oružje“); stock weapons **oružje iz igre**; item **predmet**; power-up **power-up** (power-upovi); projectile **projektil**; clip / spare ammo **okvir / rezervna municija**; reload **punjenje**; draw **vađenje**; recoil **trzaj**; spread **rasipanje** (Laser / Kupa / Šablon); pellets **zrna**; fire modes Semi / Auto / Burst / Pump / Bolt → **Pojedinačno / Auto / Rafal / Pumpa / Repetiranje**; fuse **fitilj**; split / child / Part only → **deljenje / deo / „Samo kao deo“**; logic graph **graf logike** (graph name „Logika za {{name}}“); alt fire **alt pucanj**; units **jed.**; bh.* powers use the app-03 preset words, plus Knockback **Odbacivanje**, Grapple **Kuka**, Homing **Navođenje**, Lifesteal / Telefrag kept
- (app-06) Studio nodes for custom weapons, clearly apart from shipped „Igrač pucao“ (Weapon Fired) / „Projektil pogodio“ (Projectile Hit): On Weapon Fire → **„Sopstveno oružje: pucanj“**, On Weapon Hit → **„Sopstveno oružje: pogodak“**, On Projectile Land → **„Sopstveno oružje: projektil pao“** (other wpn~ events same „Sopstveno oružje: …“ pattern); Set Class → **„Postavi klasu“**
- (app-06) game options quoted in the app: GMS_LST_SHOP_SCALE "Shop prices" → **„Cene u prodavnici“** (Half|Normal|1.5x|Double → Pola|Normalno|1,5x|Duplo); GMS_BOT_LS_PLANS "Bots use tactics" → **„Botovi koriste taktike“** (Never|Sometimes|Always → Nikad|Ponekad|Uvek); Gun menu „Meni oružja“ (shipped)
- (app-06) Skin Studio: recolor modes Tint / Hue / Color → **Preliv / Nijansa / Boja** (Quick tint „Brzi preliv“); slots First person / In hands / On the ground / Player model → **Prvo lice / U rukama / Na zemlji / Model igrača**; sticker Mirror **„Preslikaj“**; Hands **Ruke** (part list: Arms „Ruke“, Hands „Šake“); magazine **okvir**, pistol frame **ram**
- (app-06) Tactics: stop **tačka**, post-plant spot **pozicija**, group **grupa**; T/CT playbook „T plan po rundama“; template plan names keep CS slang (Rush, Execute, Split, Default, Fake, Stack, Eco rush, Anti-eco, 2-1-2, 3-2), translated: Prazan plan / Kontakt / Pick pa napad / Plant i hold / Push pa nazad / Hold i retake
- (app-06) labels quoted in my file: Jump to (nav:jump) **„Idi na“**; Back to game (nav:overlay.back) **„Nazad u igru“**; More modes **„Još modova“**; Export for any server **„Izvezi za bilo koji server“**; Base spot **„Mesto za bazu“**; Copy to servers (Maps page; the real button is Copy to a server) **„Kopiraj na server“**; Host › New server **„Hostuj › Novi server“**; share card **slika** („Podeli sliku ovoga“)
- (app-04) Locker room IRC system lines (full diacritics, chat text inside stays chat style): topic „* Topic je promenjen: „…““, away „* {{name}} je away: …“, quit „* {{name}} izlazi (…)“, part „* {{name}} napušta #kanal (…)“, nick change as above; `[{{league}}]` admin lines are formal sentences with capitals and diacritics, plural „vi“ to the clan („vaš meč“, „Odgovorite ovde.“); weeks in chat „{{lock}} sed.“
- (app-04) Locker room voice: bot/player lines avoid l-participles about the speaker or `{{name}}` (present tense, aorist „uzeh“, „nazva“, „pogledah“, nouns); pair of clanmates „oboje“, „jedno drugom“; abroad clan greets from the speaker's country (deck.json npc:Kuchen_DE → „pozdrav iz nemacke“)
- (app-04) Map editor 2.0: invalid solid **neispravan solid** (solidi), Triangulate **Trianguliši** (busy „Triangulacija…“); Terrain tool **Teren** (modes Napravi / Oblikuj / Boji; tools Podigni / Spusti / Poravnaj / Zagladi / Šum / Prohodno; sculpt brush **četka**, Radius **Poluprečnik**, Strength **Jačina**, Falloff **Opadanje**, cell **polje**, Resample **Primeni veličinu** (button beside „Veličina polja“), Fill holes **Popuni rupe**, heightmap kept, Paint by slope **„Oboji po nagibu“**); Ramp tool **Rampa** (surf rampa, Arcs **Lukovi**, Smooth **Glatka**, end caps **Završeci**)
- (app-04) editorParity: decal **decal** (decali; tool „Decal“), sky box kept („Sky box…“; sky **nebo**), texture lights **svetleće teksture**, compile profile **profil kompajliranja**, switch **prekidač**, path corner **corner** („Dodaj sledeći corner“), Make detail **„Pretvori u detalj (func_detail)“**
- (app-04) Quick bot test / map insights: Timings **Tajminzi**, hot spots **žarišta**, heat map **toplotna mapa**, stuck spots **mesta zaglavljivanja**; Weapon test **Test oružja**, Win share **Udeo pobeda**, Time to kill **Vreme do ubistva**; bot style notes' "era playbooks" **šeme iz tog doba** (keeps clear of Taktike / Plan po rundama)
- Jailbreak bot chat (jb_*/jbw_*, r_play_*) → the game's loner_sr.txt names typed without diacritics: upravnik, buntovnik / kos, freeday, freekill, ring, celije, simon kaze, crveno svetlo zeleno svetlo, zmurke, boks, poslednja zelja (older shipped lines still say „warden“)
- (game-01/nodes-01) Practice in game: lineup **lineup** (lineupi), jump throw **jumpthrow**, prefire / retake kept, execute **izvođenje napada**, Flash check **„Provera flasheva“**, range **strelište**, drill **vežba**, tap / burst **tap / rafal**; "You died" lines → **„Smrt.“ / „Smrt vraća na početak.“** (no gendered past); PRAC_*EXEC* side → „%s, strana %s“
- (nodes-01) new event nodes outside Weapon Studio keep the shipped headline style (subject + past participle): „Klasa izabrana“, „Sposobnost upotrebljena“, „Novi upravnik“, „Ćelije otvorene“, „Trka počela“, „Trka: checkpoint pređen“ (apart from shipped „Checkpoint dostignut“), „Prvi zombi“, „Igrač zaražen“; Bot Say **„Bot kaže“**; hint nodes **„Najbliža / Nasumična oznaka“, „Sve oznake“**; Mark (power) **Označavanje (crveni sjaj)** as app bh.mark
- (app-05) Locker room IRC extras: set topic „* {{name}} postavlja topic: „…““, action lines present tense („* {{name}} kucka tri puta o sto“), part „* {{name}} napušta #clan (…)“, netsplit „* netsplit: …“; bot memories (mem.*) use „Tvoje reči: …“ / „tvojom odlukom“ / nouns; nicknames given in memories stay chat words („zid“, „lucky“)
- (app-05) named bot (Bot people) → **imenovani bot** („Imenovani botovi“); levels Newbie / Average / Good / Pro → **Početnik / Prosečan / Dobar / Pro**; hobby **hobi** (hobiji); per-bot Mic spam → **Spam na mikrofonu** (By personality / Never / Music / Sound clips → **Po ličnosti / Nikad / Muzika / Zvučni klipovi**)
- (app-05) Practice: Executes drill/kind → **Izvođenje napada** (as game-01); Flash check **„Provera flasheva“**; Rethrow **„Baci ponovo“**; path preview **pregled putanje**; era / era demos → **iz tog doba / Demoi iz tog doba**; Book tag / your book → **Plan po rundama** / „tvoji planovi“; spot **pozicija**; Review (drill page) **Analiza**; Count as an off-night **„Računaj kao veče bez meča“**; throw kinds **iz stajanja / iz čučnja / jumpthrow / u trku**
- (app-05) Test range (range:*): health **helti**, armor **pancir**, Scream area **Krik**, units **jed.** („jed./s“); note.did.* lowercase fragments without gendered participles („odbacuje te unazad“, „meta je odbačena“); tags as nouns („Zamrzavanje“, „Usporenje na {{pct}}%“)
- (app-05) Rules notes quote the game's option labels exactly (game-01 GMS_*_V / loner_sr.txt): Classic / Faster / Everything open **„Klasično“ / „Brže“ / „Sve otvoreno“**; Saved / This map only **„Čuva se“ / „Samo ova mapa“**; Kept (doors) **„Ostaju“**; Scarce **„Oskudna“**; Rare / Some / Lots **„Malo“ / „Nekoliko“ / „Mnogo“**; Now and then / Often / Constantly **„S vremena na vreme“ / „Često“ / „Stalno“**; Like a pub **„Kao na javnom serveru“**; Kills and T wins **„Fragovi i pobede T-a“**; Auto **„Auto“**; No limit **„Bez limita“**; game's Footsteps **„Koraci“**
- (rust-01) server.json: A league of your own **„Tvoja liga“** (default tier „Nivo {{n}}“, first tier „Divizija 1“, map pool **pul mapa**); creature flier **letač**, volley **rafal**; Weapon Studio behavior = **moć** (as bh.*); collision box **kutija za koliziju** (as app editor:entityForm; entity fields Collision / Custom / Box stay English); live lines program **program za replike uživo**; Linux fence **ograda**; texture light brightness **jačina** (as app editorParity:texlights); compile switch / stage **prekidač / faza**; stock pose **osnovna poza**; poaching approach **ponuda za otimanje igrača**
- (rust-01) Steam/Windows UI quoted in English („Verify integrity of game files“, „Run this program as an administrator“, „Allow“); Play voice switch quoted as „Pričaj sa botovima“ (misc:playVoice.use); counts with no plural key use „Najviše X: {{max}}.“
- Add existing / adopt servers (Servers) → **„Dodaj server koji već pokrećeš“** (as shipped in servers.json); Remove from this computer only → **„Ukloni samo sa ovog računara“** (top-up translator)
- Career league forum (everyday threads): chat-voice posts drop diacritics like the IRC lines, Admin lines and UI keep them; ringer in a forum accusation → **ubačeni igrač** („igrali sa ubačenim igračem“; UI/IRC keep „zamena“); smurf → **smurf**; pub star → **pub zvezda**; bump → **up**; sub (bench) → **rezerva**; PUG thread → **mix** (as glossary); map pool → **map pool**; LAN café → **internet kafe** (forum translator)
