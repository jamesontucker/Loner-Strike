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
kit = kit za defuz) · Badges Bedževi · Beta **Beta** (kept).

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
