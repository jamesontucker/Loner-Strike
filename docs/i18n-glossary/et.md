# Estonian (et) glossary

Locale `et`, AMX Mod X code `et` (`loner_et.txt`). Written for Estonian CS 1.6 / CZ players: people
who grew up on LAN parties, school computer classes and Estonian pub servers, and who talk on
Discord in Estonian mixed with English loanwords that take Estonian endings (bot, botid, raund,
fräg, respawnima, kämpima, rushima, headshot, kickima, bännima). Read this before translating
anything into Estonian, and add to it when you settle a new term.

## Tone

- **sina, implied.** Loner-Strike talks like a teammate. Estonian drops the pronoun: the 2nd-person
  verb or the imperative carries it ("Kontrolli, et arvuti oleks sees", "Vali kaart", "Proovi
  uuesti"). Never "teie"/"Teie" (reads like a letter from the tax office). Write "sinu" only where
  it's needed ("sinu server" when it contrasts with someone else's).
- **Buttons, menu items: imperative singular**, as Estonian Windows, macOS and Steam do: "Salvesta",
  "Loobu", "Sulge", "Rakenda", "Taaskäivita", "Vaheta kaart". Tabs and headings are nouns
  ("Seaded", "Serverid", "Ülevaade").
- **Busy labels** (ending in "…"): the -mine noun: "Salvestamine…", "Laadimine…",
  "Installimine…", "Saatmine…", "Ühendamine…", "Käivitamine: {{name}}…". Never the imperative
  ("Salvesta…" reads like a menu item).
- **Results**: passive participle: "Salvestatud.", "Eemaldatud: {{name}}", "Kopeeritud.".
  "Couldn't X" = "X ebaõnnestus" / "Ei õnnestunud X-da" / "X-ga ei saanud ühendust"
  ("Salvestamine ebaõnnestus ({{reason}})", "Rakendusega ei saanud ühendust."). Never first person.
- **No gender anywhere** (Estonian has none), but still avoid adjectives aimed at the player where a
  state reads better ("Valmisolek märgitud" rather than "Oled valmis?").
- **Descriptions are statements, not orders**: a node, option or setting help says what it does
  ("Annab mängijale relva."), not "Anna mängijale relv.".
- Gamers mix Estonian with English loanwords inflected the Estonian way. Use them where players
  really do (bot, raund, fräg, respawn, spawn, headshot, clutch, eco, rush, AWP, kämpima); don't
  invent purist words nobody says, but keep the app readable: **"kaart"** (not "mapp") and
  **"server"** in the app; "mapp", "kill", "rushime", "defuusima" only in chat-like and banter
  lines (bot chat, in-game banter, jokes).
- Always the real letters õ ä ö ü š ž. Never "translit" (no "mangija", "sõnum" stays "sõnum").
  Loanwords with š: "matš", "šaht". ž only in real words (žanr).
- **Quotes**: „…“ (low 9 + left double quote, U+201E … U+201C). Inner ‚…‘. Ellipsis "…". Dash
  " – " (en dash with spaces). Decimal comma ("44,1 kHz", "1,5 s"), thousands with a space
  ("16 000"). In-game money as the game prints it ("$16000"); in prose "16 000 $".
  Times: "1:45" for timers.
- **Sentence case** for labels and headings ("Mängurežiim", "Bottide raskusaste").
- `common:listSep` ", ", `listLastSep` " ja ", `sentenceSep` ". ".
- **UI names in sentences are quoted**: „Seaded“, vahekaardil „Seisund“, paths as
  „Seaded > Rakendus > Keel“ (written `&gt;` inside markup texts). Quotes go outside a link tag:
  „<TabLink>Seisund</TabLink>“. Game and OS menu labels stay English in quotes („Find Servers“,
  „Options“, „Allow“): CS 1.6 has no Estonian UI. macOS has no Estonian UI either: Mac dialog
  buttons and paths as macOS shows them („Allow“, „System Settings > Network > Firewall“).
- **Inserted names are never inflected**: no "{{map}}-il", "{{name}}'i", "{{game}}is". Put a noun in
  front that takes the case ("kaardil {{map}}", "serverisse {{name}}", "mängus {{game}}",
  "režiimis {{mode}}", "mängijale {{player}}", "masinas {{host}}") or use a colon form
  ("Eemaldatud: {{name}}", "Bännitud nädalaks: {{player}}", "{{name}}: käivitamine…"). Values
  passed in from English code (`{{who}}`, `{{kind}}`, `{{where}}`) go after a colon or in parentheses.
- **Numbers**: plural keys `_one` / `_other`. After a number Estonian uses the **partitive
  singular**: "1 bot", "5 botti", "2 kaarti", "3 raundi", "10 sekundit", "4 mängijat". The
  sentence's verb stays singular after a number > 1 ("5 botti liitus"). A number in a string without
  a plural key goes after a colon ("Botid: {{count}}", "Alasid: {{count}}") or uses a unit
  abbreviation ("{{n}} s", "{{n}} min").
- **Ordinals**: `_ordinal_other` only, "{{count}}." ("iga {{count}}. laine", "1. koht"). In game
  RC_PLACE = "%d.".
- "Lost track of X" = "X olek pole enam teada" → with a name: "Serveri {{name}} olek pole enam
  teada." Never "Ühendus katkes" (reads as a dropped connection).
- "live" (status that updates) = "reaalajas"; the match state LIVE stays; "otseülekanne" only for
  HLTV broadcasts.

## Names (never translated)

Loner-Strike, Counter-Strike, CS 1.6, Condition Zero, CZ, Tour of Duty, Steam, CrossOver, Wine,
AMX Mod X, AMXX, Metamod, ReGameDLL, ReHLDS, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB,
E-Bot, HLTV, RCON, UPnP, SteamID, playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names
(de_dust2), chat commands (/rtv, /menu), console commands, cvars, file names, F-keys (F3), game
menu labels, CS radio / announcer lines (Fire in the hole, Headshot, Godlike), Half-Life
soundtrack names, bot command examples (go b, rush a: the bot chat parser reads English).

## CS gameplay

| English | Estonian | Notes |
|---|---|---|
| round | raund | gen. raundi, part. "3 raundi", pl. raundid |
| match | matš | gen. matši; running game = mäng |
| game (running) | mäng | "sinu mäng" |
| map | kaart | gen. kaardi, part. kaarti, pl. kaardid; "mapp" only in banter; with a name: "kaart {{map}}", "kaardil {{map}}" |
| map rotation / cycle | kaardiringlus | |
| next map | järgmine kaart | |
| mode, game mode | režiim, mängurežiim | worldwide mode names stay (Deathmatch, Gun Game, Surf…) |
| bot / bots | bot / botid | gen. boti, part. "5 botti", gen. pl. bottide, part. pl. botte; all plural cases with tt: bottidele, bottidega, bottidel (never „botide/botidele“) |
| bot difficulty | bottide raskusaste | Easy/Normal/Hard/Expert = Lihtne / Tavaline / Raske / Ekspert |
| bot style | bottide stiil | names below |
| player / human | mängija / inimene (inimmängija) | |
| team / teammate | tiim / tiimikaaslane | Estonian players say tiim |
| Terrorists / Counter-Terrorists | terroristid / antiterroristid | short T / CT (pl. "T-d", "CT-d") |
| spectator / spectate | pealtvaataja / vaatama | |
| bomb (C4) | pomm (C4) | |
| plant / defuse | pommi maha panema / pommi demineerima | "Pomm pandud", "Pomm demineeritud"; plantima / defuusima only in banter; planter = pommi panija |
| bomb site | pommiplats (A/B) | "A-plats" |
| defuse kit | demineerimiskomplekt | |
| hostage / rescue | pantvang / päästma | |
| frag / kill | fräg / tapp | "kills" stat = tapud; K/D stays; "kill" in banter |
| death | surm | pl. surmad |
| headshot | headshot | pl. headshotid; "HS" in tables |
| assist | abi (assist) | |
| knife / knife round | nuga / noaraund | |
| grenade / HE / flash / smoke | granaat / HE / flash / smoke | long forms in help: pimestusgranaat, suitsugranaat |
| spawn / respawn | spawn / respawn; spawnima / respawnima | spawn protection = spawnikaitse; respawn point = respawnipunkt. Revive (Last Stand) = elustama, never respawn |
| buy / buy menu / buy time | ostma / ostumenüü / ostuaeg | |
| money / start money | raha / algraha | |
| friendly fire | friendly fire (omade tulistamine) | |
| time limit / round time | ajalimiit / raundi aeg | |
| freeze time | külmumisaeg | buying time at round start |
| win / lose / draw | võit / kaotus / viik | |
| score | skoor / punktid | |
| clutch, eco, rush, camp | clutch, eco, rush (rushima), kämpima (kämper, kämpimine) | |
| warmup / overtime / half-time | soojendus / lisaaeg / poolaeg | |
| scrim / captain / tactical pause | scrim / kapten / taktikaline paus | |
| zombie / human | zombi / inimene | |
| gravity | gravitatsioon | |
| ping / lag | ping / lag (lagama) | |
| slots | kohad | "player slot" = mängijakoht |
| AWP, AK-47, M4A1, Deagle, Scout | unchanged | |
| bunnyhop | bunnyhop, bhop | |
| wallhack, aimbot, spinbot, triggerbot | unchanged | |
| crosshair | sihik | |
| HUD / radar / scoreboard | HUD / radar / tulemustabel | |
| vote / rock the vote / nominate | hääletus / rock the vote (rtv) / nomineerima | |
| kick / ban / mute | kickima (välja viskama) / bännima, bänn / vaigistama | menu items: "Kicki", "Bänni 1 tunniks"; unban = eemalda bänn |
| slay / slap / freeze | tapma / laksama / külmutama | |
| admin / moderator | admin (pl. adminid) / moderaator | |
| regular (player) | püsimängija | |
| lobby | lobby | |
| health / armor | elud (HP) / soomus | node pins: Elud / Soomus |
| damage | kahju | |
| weapon / primary / pistol | relv / põhirelv / püstol | |
| aim | sihtimine | |

## Game modes

Kept: Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3, Paintball, Kreedz,
Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez, Gun Game
Lite. Translated: Classic „Klassikaline“, Free for all „Kõik kõigi vastu“, Gun Game (Teams) /
(Solo) „Gun Game (tiimid) / (solo)“, Match (5v5) „Matš (5v5)“, Knife Arena „Noaareen“, Pistols /
Deagle / AWP Only „Ainult püstolid / Deagle / AWP“, Grenade War „Granaadisõda“, Hide and Seek
„Peitus“, Fun „Lõbu“, Racing „Võidusõit“, Last Stand „Viimane kaitse“, Battle Royale: Duos /
Squads „Battle Royale: paarid / salgad“, King of the Hill „Mäekuningas“, One in the Chamber „Üks
kuul salves“. In a sentence: "režiim „Peitus“" or "režiimis Deathrun".

## App

| English | Estonian | Notes |
|---|---|---|
| app | rakendus | |
| computer | arvuti | |
| phone / phone panel | telefon / telefonipaneel | |
| Play (page) | Mängi | |
| Servers / server | Serverid / server | dedicated server = dedikeeritud server |
| host / hosting | hostima / hostimine; "a game you host" = sinu hostitud mäng | hosting provider = teenusepakkuja |
| Settings | Seaded | |
| Setup / set up | seadistus / seadistama | "Run full setup" = Täielik seadistus |
| Rules (page) | Reeglid | |
| Bots | Botid | |
| Fun / Fun & effects | Lõbu / Lõbu ja efektid | |
| Get more | Hangi juurde | |
| Moderation | Modereerimine | |
| Stats | Statistika | |
| Tools | Tööriistad | |
| editor / map editor | redaktor / kaardiredaktor | |
| plugin | plugin (pl. pluginad) | |
| add-on | lisa (pl. lisad) | extras on top of any mode |
| mod / mods | mod / modid | installed content |
| preset | eelseade (pl. eelseaded) | |
| backup / back up / restore | varukoopia / varundama / taastama | never "salvestama" for back up |
| install / uninstall / remove | installima / desinstallima / eemaldama | |
| update | uuendus / uuendama | |
| download / upload | alla laadima (allalaadimine) / üles laadima | |
| folder / file | kaust / fail | |
| log / console | logi / konsool | |
| nav (bot navigation file) | nav-fail | "bottide nav-fail"; nav area = ala; never bare "nav" in a sentence |
| waypoint | waypoint (pl. waypointid) | other bot programs' path files |
| hint (bot) | vihje | |
| sprite / spray | sprite / spray | |
| skin / player model | skin (pl. skinid) / mängijamudel | |
| friends / invite | sõbrad / kutsuma, kutse | |
| agent / AI | agent / tehisaru (TI) | AI Conversation = TI-vestlus |
| report (player) | kaebus | report (Health) = aruanne |
| sound pack / texture pack | helipakk / tekstuuripakk | |
| favorite / hidden | lemmikud / peidetud | |
| token / bridge / port | token / sild / port | |
| bottle (CrossOver) | CrossOveri „pudel“ | |
| machine (VPS) | masin ("masinas {{host}}") | |
| crash | krahh (pl. krahhid) | |
| webhook | webhook | |
| firewall | tulemüür | |
| tick rate | tickrate | |
| bot brain | bottide aju | |
| learn / teach a map | kaarti õppima / bottidele kaarti õpetama | buttons teach the bots: „Õpeta bottidele see kaart“, „Õpeta uuesti“ (never „Õpi …“) |
| map knowledge | kaarditeadmised | |
| shared control | jagatud juhtimine | |
| console password (RCON) | konsooli parool | |
| invite / helper / owner | kutse / abiline / omanik | |
| start options | käivitusvalikud | |
| mirror (FastDL) / fast downloads | peegel / kiired allalaadimised | |
| demo / demos | demo / demod | |
| preview | eelvaade | |

## UI verbs

| English | Estonian |
|---|---|
| Save / Saving… / Saved | Salvesta / Salvestamine… / Salvestatud |
| Cancel / Close / Back / OK | Loobu / Sulge / Tagasi / OK |
| Apply / Restart | Rakenda / Taaskäivita |
| Remove / Delete / Add | Eemalda / Kustuta / Lisa |
| Edit / Rename / Open | Muuda / Nimeta ümber / Ava |
| Start / Stop | Käivita / Peata |
| Undo / Redo | Võta tagasi / Tee uuesti |
| Try again / Look again | Proovi uuesti / Otsi uuesti |
| Copy / Import / Export | Kopeeri / Impordi / Ekspordi |
| Enable / Disable; On / Off | Lülita sisse / Lülita välja; Sees / Väljas |
| Loading… / Working… | Laadimine… / Töötlemine… |
| Search / Show all / More | Otsi / Näita kõiki / Veel |
| Default / Restore defaults | Vaikimisi / Taasta vaikeseaded |
| Reset / Refresh | Lähtesta / Värskenda |
| Unsaved changes / Discard | Salvestamata muudatused / Hülga |
| Details / Check again | Üksikasjad / Kontrolli uuesti |
| Lock / Unlock | Lukusta / Ava lukk |
| Leave (page) | Lahku |

## Units and keys

s / min / h / p (days); KB/MB/GB, kHz, ms, FPS unchanged. Estonian keyboards print the English
labels on the modifiers; the names used in Estonian software: Ctrl, Cmd, Shift, Alt, Delete,
Backspace, Enter, Esc, Tühik (Space), Tab, Insert, Home, End, Page Up, Page Down, Caps Lock,
Pause; arrows = Nool üles / Nool alla / Nool vasakule / Nool paremale; mouse = Hiire vasak nupp /
Hiire parem nupp / Hiire keskmine nupp, Hiire nupp 4/5; wheel = Ratas üles / alla; keypad =
Numbriklahvistik ("Numbriklahvistik {{key}}"); alternatives "{{first}} või {{second}}". In a
sentence write keys the same way ("Ctrl+Z võtab tagasi", "vajuta Tühikut").

## In game (loner_et.txt)

õ ä ö ü š ž are 2 bytes in UTF-8; Estonian words are long, so keep chat lines short (target well
under 190 bytes, toasts 128). On / Off = Sees / Väljas. Game Mode Menu = Režiimimenüü (titles
`\yRežiimimenüü \d> …`). Players are addressed in the singular; announcements to a team in the
plural ("Pange pomm maha!"). `_1` / `_N` count pairs: one wording for both after a colon
("hääli: %d").

## Bot style names (`games:botStyle.*`)

Originaal, Algajate lobby, Pubiserver, Segalobby, LAN-pidu, Matchmaking, Vanad kalad, Veteranid,
Täielik fookus, Jumalad, Häkkerid.

## Studio (Game Mode Studio, studio/nodes)

- Node titles are short. **Events** (something happened): subject + past participle / past
  tense: „Raund algas“, „Mängija tapeti“, „Pomm pandud“, „Laine puhastatud“. **Actions**:
  imperative, like buttons: „Anna relv“, „Lõpeta raund“, „Spawni olend“, „Vaheta kaart“. Set X =
  „Määra X“, Get X = „Loe X“ („Loe muutuja“, „Loe seade“). **Getters** „X Of“ = „Mängija X“
  („Mängija elud / tiim / nimi / raha / skoor / surmad“). **Checks** Is/Has = „Kas …“ („Kas bot“,
  „Kas elus“, „Kas kehtiv“, „Kas on perk“).
- In help text, node titles and pin names go in „…“; put "sõlm"/"viik" in front when the sentence
  needs a case („kasuta sõlme „Tapa““, „viigus „Kogus“ antud väärtus“).
- graph / node / pin / wire / canvas / flow = graaf / sõlm / viik (pl. viigud) / juhe / lõuend / voog
- pin types Flow / Yes/No / Number / Text / Vector / Anything / Timer = Voog / Jah/Ei / Arv / Tekst /
  Vektor / Mis tahes / Taimer; Model / Sprite / Sound / Decal / Color / Creature / Projectile =
  Mudel / Sprite / Heli / Decal / Värv / Olend / Mürsk; Trigger Volume / Objective Marker /
  Component / Sound Loop = Päästikuala / Eesmärgimarker / Komponent / Helikordus.
- Then / Each / True / False / Break / Index / Done / Result / In = Siis / Iga kord / Tõene / Väär /
  Katkesta / Indeks / Valmis / Tulemus / Sisend; Condition / Value / Amount / Who = Tingimus /
  Väärtus / Kogus / Kes.
- Flow: Branch „Hargnemine“, Compare „Võrdle“, And / Or / Not „Ja / Või / Mitte“, Math
  „Matemaatika“, Delay „Viivitus“, Repeat „Korda“, Countdown „Loendus“, For Each Player „Iga
  mängija kohta“, Sequence „Jada“, Do Once „Tee üks kord“, Do N „Tee N korda“, Gate „Värav“, Flip
  Flop „Vaheldumisi“, For Loop „For-tsükkel“, While Loop „While-tsükkel“, Print String „Prindi
  tekst“, Function / Call Function „Funktsioon / Kutsu funktsioon“, Macro „Makro“, Custom Event
  „Oma sündmus“, Timeline „Ajajoon“. Lerp, Sin, Cos, Tan, Atan2, Delta stay.
- variable / local / scope = muutuja / kohalik muutuja / skoop; struct / enum / array / map
  (collection) = struktuur / loend (enum) / massiiv / sõnastik; data table = andmetabel; item
  (array) = element; game item = ese.
- Timeline track / keyframe / tangent / lane = rada / võtmekaader / puutuja / rida; reroute /
  comment / bookmark / minimap = ümbersuunamispunkt / kommentaar / järjehoidja / minikaart.
- compile = kompileerima; breakpoint / debugger / debugging = katkestuspunkt / silur / silumine;
  errors / warnings = vead / hoiatused.
- Short-label senses: Round (math) „Ümarda“ vs CS round „Raund“; Volume (sound) „Helitugevus“ vs
  trigger volume „Ala“; Pitch (sound) „Helikõrgus“ vs rotation pitch „Kallak“; Dot (product)
  „Skalaarkorrutis“; Cross (product) „Vektorkorrutis“; Item (array) „Element“ vs game item „Ese“;
  Clear „Tühjenda“; Key (keyframe) „Võtmekaader“ vs keyboard key „Klahv“ vs map key „Võti“; Times
  (multiplier) „Kordaja“; Normal (surface) „Normaal“ vs difficulty „Tavaline“.
- rotation pitch / yaw / roll = kallak / pööre / kreen.

## Editor and tools

| English | Estonian |
|---|---|
| entity / brush entity / point entity / world brush | olem / brush-olem / punktolem / maailma brush |
| brush / face / vertex | brush (pl. brushid) / tahk / tipp |
| texture / prefab / visgroup | tekstuur / prefab / visgrupp |
| key / value (entity property) | võti / väärtus (keyboard key = klahv) |
| grid / snap | ruudustik / haaku (haakimine ruudustikule) |
| pick / select; selection | vali; valik |
| playtest / publish | testi (testimine) / avalda |
| leak / pointfile / cordon | leke / pointfile / kordon |
| carve / hollow / merge / clip | välja lõigata / õõnesta / ühenda / lõika |
| wireframe | sõrestik |
| tour (first map) | ringkäik |
| menus File, Edit, View, Map, Help | Fail, Muuda, Vaade, Kaart, Abi |
| creature (NPC) / wave / boss | olend / laine / boss |
| screenshot | kuvatõmmis |
| overview (radar) | ülevaatekaart |
| hiding spot / link (nav) | peidukoht / ühendus |
| sensitivity / raw mouse input | tundlikkus / toores hiiresisend (raw input) |
| net graph, rate, quick switch | stay English |

## Feature names (docs/i18n-glossary/feature-names.md)

| English | Estonian |
|---|---|
| Game Mode Studio / Studio | Mängurežiimide stuudio / Stuudio (sidebar and Tools card: Režiimistuudio) |
| Creature Studio / Plugin Studio | Olendistuudio / Pluginastuudio |
| Game Mode Menu (in game) | Režiimimenüü |
| Tools | Tööriistad |
| Map viewer / Radar maker / Spray maker / Nav fixer | Kaardivaatur / Radari looja / Spray looja / Nav-parandaja |
| Callouts / Crosshair & config / Replay | Calloutid / Sihik ja konfig / Kordus |
| Demos (tool) | Demod |
| Timeline / Custom Event | Ajajoon / Oma sündmus |
| Community / Add-ons / Presets / Kit / Badges | Kogukond / Lisad / Eelseaded / komplekt / Märgid |
| Effects, Rotation, Overview, Mods, Skins | Efektid, Kaardiringlus, Ülevaade, Modid, Skinid |

Kept English (with Estonian endings), and why: **demo / demod** (what Estonian players say),
**Calloutid** (Estonian players say "callid"/"calloutid"; no native word in use), **Matchmaking**
(bot style name players know), **spray / sprite / skin** (players' words). "Konfig" is what
Estonian players call a config.

## Settled while translating

(add terms here as they're settled: English | Estonian)

| English | Estonian |
|---|---|
| AI & voice (server tab) | TI ja hääl |
| chat (in game) | chat (gen. chati, ill. chatti: "kirjutab chatti"); chat verb = chattima |
| personality (bots) | iseloom (levels Lihtne / Mahe / Tavaline / Tugev / Liialdatud) |
| written lines (bot chat) | kirjutatud laused |
| voice callouts | hääl-callid |
| Kill all / Kick all | Tapa kõik / Kicki kõik |
| tilt | tilt (tiltima) |
| Jailbreak prisoners / guards / warden | vangid / valvurid / vanglaülem |
| Kevlar and helmet / auto shotgun | Kevlar ja kiiver / automaatne haavlipüss |
| god mode | jumalarežiim |
| slay / slap / freeze / unfreeze (menu) | Tapa / Laksa / Külmuta / Sulata |
| ban lengths | Bänni 1 tunniks / 1 päevaks / 1 nädalaks / igaveseks |
| owner / VIP | omanik / VIP (VIP-iks) |
| kind of people / trait / weight / regular | inimese tüüp / omadus / kaal / püsimängija (bot: püsibot) |
| salty / tilty / chill / show-off | soolane / tiltiv / rahulik / eputaja |
| rusher / roamer / lurker / camper / knifer | rusher / rändur / lurker / kämper / noamees |
| Match mode | Matši režiim |
| Who can join / Anyone with the address / Listed on Steam / Only my network | Kes saab liituda / Igaüks, kellel on aadress / Steamis nähtav / Ainult minu võrk |
| join password / player slots | liitumisparool / mängijakohad |
| Direct (friends method) / relay / sharing | Otse / relee / jagamine |
| router | ruuter |
| knife round / captain / ready | noaraund / kapten / valmis |
| creation (community) / remix / package / credits | looming / remiks (remiksima) / pakett / tegijad ("nimetab tegijaid") |
| Must fix / Worth a look / Optional | Tuleb parandada / Tasub vaadata / Valikuline |
| Works with bots / Checked with bots / Featured | Töötab bottidega / Bottidega kontrollitud / Esile tõstetud |
| Browse / Installed / Publish / Yours (tabs) | Sirvi / Installitud / Avalda / Sinu omad |
| unlist / list again | Eemalda loendist / Lisa uuesti loendisse |
| cover card / editable source | kaanekaart / muudetav lähtekood |
| Map doctor / Map simulator | Kaardiarst / Kaardisimulaator |
| playtest | testmäng (verb: testi) |
| GameBanana UI words (Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) | stay English |

### Studio nodes (settled by the nodes pass)

| English | Estonian |
|---|---|
| Rotation (pin, pitch/yaw/roll) | Pööramine (Rotation offset = Pööramise nihe); Direction = Suund (kept distinct) |
| Velocity | Kiirusvektor (Speed = Kiirus) |
| Scale | Skaala |
| Transform | Transformatsioon (Get/Set Transform = Loe/Määra transformatsioon) |
| At entity / At position / Local offset | Olemi juures / Asukohas / Kohalik nihe |
| Spawned / Failed / Success / Moved / Failure reason | Spawnitud / Ebaõnnestus / Õnnestus / Liigutatud / Ebaõnnestumise põhjus |
| handle (entity handle) | viide (olemiviide, NPC viide) |
| Casting (cast) | Teisendus (cast); As Player = Mängijana |
| Switch on Number/Text/Enum | Hargnemine arvu/teksti/enumi järgi |
| Loop Body / Completed / First / Last | Tsükli keha / Lõpetatud / Esimene / Viimane |
| For Each (array) / For Each Player / Entity / Creature / Row / Marker | Iga elemendi / mängija / olemi / olendi / rea / markeri kohta |
| Holds (array type) | Sisaldab |
| map (key->value collection) | sõnastik |
| Is Valid / If Valid / Is Not Valid | Kas kehtiv / Kui kehtiv / Ei kehti |
| Personality influence | Isiksuse mõju |
| cooldown | ooteaeg (matches studio palette "Ooteajad") |
| knocked down / downed | maha löödud / maas; Get Up = Aita püsti; bleed out = veritseb surnuks |
| Begin/End Overlap | Kattumise algus / lõpp; Trigger Volume = Päästikuala, Volume pin = Ala |
| Objective Marker | Eesmärgimarker |
| turret | kahurtorn |
| perk | perk (pl. perkid) |
| pickup | korjatav |
| interactable | interaktiivne objekt |
| squad | salk |
| radio announcer | Teadustaja (radio lines themselves stay English) |
| Nobody (value) | mitte keegi |
| Pitch (sound) / Volume (sound) | Helikõrgus / Helitugevus |
| Times (multiplier) | Kordaja |
| Make X / Break X (struct, vector, color) | Loo X / Lahuta X (palette „Loo {{name}}“) |

### Editor and tools (settled)

| English | Estonian |
|---|---|
| Bot people (tool) | Bottide isiksused |
| Call Custom Event / Set Timer by Event (nodes) | Kutsu … / Määra taimer sündmusele … |
| Get Row / Get Cell / For Each Row | Loe rida / Loe lahter / Iga rea kohta |
| Frame (camera verb) | Näita vaates |
| Content browser / drawer | Sisubrauser / sisusahtel |
| Outline (panel) | Ülevaade |
| Inspect (panel) | Inspektor |
| Budget (editor) | Eelarve |
| precache / precached | Precache / eellaaditud |
| creature guard (reserve) | olendikaitse (reserv) |
| Test run / Quick check / Full check | Proovikäivitus / Kiirkontroll / Täielik kontroll |
| Playtest (button) | Testi |
| Make it mine | Tee minu omaks |
| snippet / library | katkend / teek |
| tier / enraged | tase / raevus |
| stand-in (model) | asendusmudel |
| reach check (nav) | kättesaadavuse kontroll |
| drop (nav link) | alla hüpe |
| seal (cordon) | sulgemine |
| Outline (editor panel) | Struktuur (Overview elsewhere is Ülevaade) |

### In game (loner_et.txt, settled)

| English | Estonian |
|---|---|
| Game Mode Menu chat tag "Game Mode" | Režiim |
| rebel (Jailbreak) | mässaja |
| kill on sight (KOS) | tapa nähes |
| freeday / freekill | freeday / freekill (kept) |
| last request (LR) | viimane soov |
| Simon Says | Simon ütleb |
| Red light, green light | Punane tuli, roheline tuli |
| warday / hide and seek day | sõjapäev / peitusepäev |
| armory / control room (JB) | relvaruum / juhtimisruum |
| armory (Last Stand) | relvaruum |
| wave / boss / hound pack / swarm | laine / boss / koerakari / parv |
| power-up: full resupply / double pay / one-hit kills / airstrike | täielik varude täiendus / topeltpalk / ühe löögi tapud / õhurünnak |
| sentry turret | valvetorn |
| barricade repair kit | barrikaadi parandusvahend |
| down / out (revive states) | maas / väljas |
| zone / safe zone / supply drop | tsoon / ohutu tsoon / varustuspakk |
| squad | salk (pl. salgad) |
| extraction | evakuatsioon |
| meeting (vote out) | koosolek |
| rarity Common..Legendary | Tavaline / Ebatavaline / Haruldane / Eepiline / Legendaarne (tags T E H Ep L) |
| compass N NE E SE S SW W NW | P KI I KA L ED LÄ LO |
| perk | perk (pl. perkid) |
| mystery box | müsteeriumikast |
| link code (/link) | sidumiskood |
| grappling hook | hook (players' word; the command is +hook) |
| Roll the Dice (add-on) | Viska täringut |
| sentry turret / turret | valvetorn / kahurtorn |
| helper / owner / Admin / Moderator | abiline / omanik / admin / moderaator |
| Wipe and rebuild / Rebuild from scratch / Reinstall | Tühjenda ja ehita uuesti / Ehita nullist uuesti / Installi uuesti |
| Security and health / Troubleshooting | Turvalisus ja seisund / Tõrkeotsing |
| mirror (FastDL) / download list (.res) | peegel / allalaadimisloend (.res) |
| Light / Everything included (backup) | Kerge / Kõik kaasas |
| Bot people (tool, defaults area) | Bottide isiksused |
| snippet (Studio) / library | katkend / teek |
| reserved slot / Unban | reserveeritud koht / Eemalda bänn |
| claim / unclaim (server, roles) | registreeri / tühista registreerimine |
| supporter / official server / applicant | toetaja / ametlik server / taotleja |
| swear filter / star it out / don't send it | ropendamisfilter / Tärnidega / Ära saada |
| AI agents | TI-agendid |

## Settled by the validation review (2026-12)

- **Studio action titles with a subject use the colon form**: „Bot: mine kohale“, „Botid: väldi ala“,
  „Olend: ründa“, „NPC: peatu“, „Pantvang: …“ (never „Bot mine“, „Olend ründa“). Help and example
  texts quote the title exactly.
- **Shared short labels are fixed per key**, by sense: array Item = Element (game item = Ese);
  key->value Map = Sõnastik (game map = Kaart); sound Volume = Helitugevus (area = Ala); keyboard
  Key = Klahv (table key = Võti); rotation Pitch = Kallak (sound pitch = Helikõrgus).
- **Transitive verbs never stand without an object**: „Uuendust ei õnnestunud installida“,
  „Lehte ei õnnestunud laadida“, „et see laaditaks“ (not „Uuendus ei installinud“, „leht ei laadinud“).
- **Step names and option values are nouns or states**, not orders: „Installimine“, „Seismine“,
  „Ostmine kõikjal“, „Alles|Eemaldatud“, „Lisaraadiokäsud“.
- **Abbreviation + noun is hyphenated**: HLTV-konsool, HLTV-seaded, C4-taimer, X-telg.

| English | Estonian |
|---|---|
| nav in running text | nav-fail (labels/menu titles may say „Bottide nav“) |
| the basics (base content) | põhikomplekt (never „põhitõed“) |
| just now | äsja (never „just praegu“) |
| Used by (list label) / Used (count) | Kasutavad / Kasutusel: {{count}} olemis; Studio: „Seda kasutab 1 sõlm / kasutavad N sõlme“ |
| No X match (search/filter) | X ei leitud / Otsingule „…“ ei vasta ükski … |
| X first (app sort) | Esmalt X (Studio node options: „X esimesena“) |
| Match mode | matširežiim (capital only at sentence start) |
| Gameplay (editor group/panel) | Mängumehaanika |
| Plain (personality) | Neutraalne |
| Mixed (inspector: differing values) / Mixed (hacker level) | Erinevad / Segatud |
| Full (AI model tier) | Täielik |
| right-drag / left-drag | lohista parema nupuga / parema (vasaku) nupuga lohistamine (never „paremlohista“) |
| Paste special | Kleebi teisiti |
| Undo (in sentences) | „Võta tagasi“ |
| Leave them (discard unsaved) | Hülga need |
| Cards (view toggle) | Ruudustik |
| Make one (password / overview) | Loo parool / Loo ülevaatekaart |
| Let me pick | Vali ise |
| play (playback of sound/animation) | esita / esitatakse (not mängi) |
| chat node titles | Chatikäsk, Chatisõnum, Värviline chat, Chat tiimile, Keela chat |
| tick (Studio) | tiks („Igal tiksul“) |
| Screen Fade | Ekraani värvitäide |
| Make Downed / Downed category | Jäta pikali / Maha löödud |
| Last Stand (creatures text) | Viimane kaitse |
| level up | taset tõstma („Tõsta taset“; never „tõuse tasemel“) |
| Going live (match) | Kohe LIVE |
| Nightmare (difficulty) | Luupainaja |
| dodgeball (JB) | rahvastepall |
| GO! (race start) | LÄKS! |
| contested (capture point) | Punkti … pärast käib võitlus |
| claim (server) | registreering (claim token = registreerimistoken) |
| file path | tee / failitee |
| shear (editor) | kallutama, kalle |
| library (servers tab group) | Kogu (as Steam) |
| players get disconnected | ühendus katkeb |
| cover (bot knowledge layer) | varje |
| triggers (viewer) | päästikud |
| radio Live | Eetris |
| unnamed | nimetu(d) |
| Duplicate | Tee koopia |
| percent | no space: „40%“ |

## Checks, plugin diagnostics, drafts (settled 2026-12, tools graduation)

| English | Estonian |
|---|---|
| unsaved changes / Don't save / Quit without saving | salvestamata muudatused / Ära salvesta / Välju salvestamata (quit guard: `{{what}}` after a colon) |
| recovery copy / draft / Recover / Discard | taastekoopia / mustand / Taasta / Hülga (not „Loobu“, that's Cancel) |
| hidden server / stock map | peidetud server / tavakaart (test run steps are -mine nouns: „Režiimi laadimine“) |
| run-time error | käitusaegne viga |
| tag (Pawn) / deprecated / forward / native / public | tag / aegunud / forward / native / public |
| orphaned (pin) | orb |
| `{{node}}`, `{{label}}` in checks | in „…“, never inflected: „{{node}}“ vajab…, viiku „{{label}}“, Sõlmel „{{node}}“ |
| `check.what.*` | bare nominative (Funktsioon, Makro, Struktuur, Oma sündmus) before „{{name}}“: |

## 2.0 terms

Settled 2026-12-22 for the 2.0 pass (from terms-2.0.md). Use these words everywhere (sidebar, tabs,
sentences, server.json, Studio nodes, loner_et.txt); inflect the Estonian words like any noun.

- Career → **Career** (name, never "karjäär"); never inflect it: the mode in a sentence = **Career-režiim** ("Career-režiimis"); one career (a save) = **Career-mäng** ("sinu Career-mäng", "Career-mängu seaded"); bare "Career" in nominative headings/buttons
- Careers (list) → **Career-mängud**; New career → **Uus Career** (in sentences "uus Career-mäng"); Career settings → **Career-seaded**
- tabs Home / Week / The week / Locker room / Team / League / Tryouts / Practice / Scouting / Clan / Web → **Avaleht / Nädal / Nädal / Riietusruum / Tiim / Liiga / Proovimängud / Treening / Luure / Klann / Veeb**
- Living world → **Elav maailm**; presets Focused / Lively / Full → **Keskendunud / Elav / Täielik**; Custom world → **Oma maailm**
- clan → **klann** (gen. klanni); clan tag → **klanni tag** (tag, pl. tagid); clan fund → **klannikassa** (members "panevad kassasse raha")
- roster → **koosseis**; the five / Tonight's five → **viisik / Tänane viisik**; bench → **pink** ("pingil"), bench player = varumängija
- night → **õhtu** (one evening's game, never "öö"): matšiõhtu, scrimiõhtu, karikaõhtu, proovimänguõhtu; rest night → **vaba õhtu**; off-night (practice that counts) → **treeningõhtu** (never vaba õhtu)
- scrim → **scrim** (gen. scrimi, pl. scrimid)
- Play it / Watch / Let bots play → **Mängi ise / Vaata / Lase bottidel mängida** (quote exactly)
- hidden server → **peidetud server**
- Match simulation → **Matšide simulatsioon**; Quick / Light / Balanced / Full → Kiire / Kerge / Tasakaalus / Täielik
- Tryouts → **Proovimängud** (proovimäng); sign (a player) → **võta klanni** („Võta ta klanni“)
- Transfers → **Üleminekud**; roster lock → **koosseisu lukustus**; poaching → üle löömine
- ringer → **asendaja** (one night's stand-in)
- Captain / Coach → **Kapten / Treener**; caller / IGL → **caller / mängujuht (IGL)**
- Entry, AWPer, Lurker, Support, Anchor → **Entry / AWPer / Lurker / Support / Ankur**
- morale / form / nerve → **moraal / vorm / närv**; on fire / steady / a bit cold → tulises hoos / stabiilne / veidi külm
- Played together (chemistry) → **Koos mänginud** (keemia)
- Scrim reputation → **Scrimimaine**; reputation → maine
- rival / Rival skill → **rivaal / Rivaalide tase**; Gentle / Normal / Steep → **Leebe / Tavaline / Järsk**
- Consequences → **Tagajärjed**; Relaxed / Standard / Hardcore → **Pingevaba / Tavaline / Hardcore** (in a sentence: "tasemel Hardcore")
- Pace → **Tempo**; Your own pace / Real time → **Oma tempo / Reaalaeg**
- Open, Main, Premier, Invite → kept (division = **divisjon**: "divisjonis Open")
- season / promotion / relegation / fixtures → **hooaeg / tõus / langemine / mängukava**; table → **tabel**
- playoffs / semifinal / final → **play-off / poolfinaal / finaal** (play-off'is, play-off'i)
- cup / Weekend cup / Regional cups → **karikas / Nädalavahetuse karikas / Regionaalsed karikad**; a named cup in a sentence → "turniiril {{cup}}"
- World Cyber Gathering → kept; in a sentence "LAN-turniir {{worldLan}}" / "LAN-il {{worldLan}}"
- Hall of Fame / Legacy / finale → **Kuulsuste hall / Pärand / Lõppvaatus** ("finaal" is the final match)
- Trophy cabinet / Scoreboards → **Trofeekapp / Tulemustabelid**
- Gear (era hardware) → **Varustus**; Gear shop → Varustusepood
- Away → **Eemal**; Make a player → **Loo mängija**
- Co-op / officer → **Co-op / klanniadmin**
- Practice → **Treening**; Drills → **Harjutused**; Dry run → **Kuivharjutus**; Practice match / sparring clan → **Treeningmatš / sparringuklann**
- Tactics → **Taktika**; plan / Playbook / Saved throws → **plaan / Mänguraamat / Salvestatud visked**; Plan trail → **Plaani rada**
- Quick play → **Kiirmäng**; Match reviews / the coach → **Matšide ülevaated / treener**
- Weapon Studio / Class Studio / Skin Studio → **Relvastuudio / Klassistuudio / Skinistuudio**
- AI Conversation → **TI-vestlus** (shipped); Bot voices → **Bottide hääled**; Memory / Bots remember you → **Mälu / Botid mäletavad sind**; Bot friends → **Botisõbrad**; Men and women → **Mehed ja naised**
- Overlay / overlay key → **Overlay / overlay-klahv**; In-game menu → **Mängusisene menüü**; borderless window → **raamita aken**
- Share / share card → **Jaga / jagamiskaart**
- Talk vs type (Bots setting) → **Räägib või kirjutab** (Talk / Type = Räägib / Kirjutab); mic (UI) → **mikrofon**, voice chat → **häälchat**
- voice pack / pack lines / live lines / voice model → **häälepakk / paki laused / reaalajas laused / häälemudel**
- Mic spammers / Soundboard → **Mikrispämmijad / Soundboard**; Spray pool (bots) → **Sprayde kogu**
- player stats Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → **Sihtimine / Refleksid / Närv / Tiimitöö / Granaadid / Agressiivsus**
- bot friend: bring / Always bring → **võta kaasa / Võta alati kaasa**; Met in a game / Made / After a real player → Kohatud mängus / Loodud / Päris mängija eeskujul
- bot memory: forget / Forget me / Clear all → **Unusta / Unusta mind / Tühjenda kõik**; teamkill / trade (CS) → **teamkill / trade** (pl. teamkillid, trade'id)
- Locker room memory → **Riietusruumi mälu**; Bots › Memory → „Botid › Mälu“
- IRC system lines (one fixed format each, full letters): topic change **`* teema muudetud: „…“`**; nick change **`* {{name}} on nüüd tuntud kui {{name}}|x`**; away **`* {{name}} on eemal: põhjus`**; quit **`* {{name}} lahkus (põhjus)`** (server reasons like Ping timeout stay English); part **`* {{name}} lahkus kanalilt #kanal (põhjus)`**; join **`* {{name}} liitus kanaliga #kanal`**; mode **`* {{name}} määrab režiimi +m`**
- [league] admin lines: formal, sentence case, full letters, plural "teie/esitage" to the clan („[{{league}}] Kätte saadud. Tulemus on kinnitatud.“); dispute → **protest**; league admins → **liiga adminid**
- Locker room names in a case: never glue endings; possessive/case via a noun („Mängija {{name}} moraal“, „Mängijal {{name}} on …“, „klanni {{vs}} vastu“); fx chips use a nominative subject („{{who}} hindab sind rohkem“, „{{who}} saab moraali juurde / kaotab moraali“)
- Quick bot test → **Kiire bottitest**; Timings (editor panel) → **Ajad**; Map simulator → **Kaardisimulaator**; heat map → soojuskaart; stuck spots → kinnijäämise kohad
- Map editor 2.0: Terrain → **Maastik** (modes Loo / Vormi / Värvi; tools Tõsta / Langeta / Tasanda / Silu / Müra / Käidavaks; Radius / Strength / Falloff = Raadius / Tugevus / Hajumine; Cell size = Lahtri suurus; Resample = Muuda lahtrisuurust; heightmap = kõrguskaart); Ramp tool → **Ramp**, surf ramp → **surfiramp**; invalid solid → **vigane keha**; Triangulate → **Trianguleeri**; Sky box → **Taevakast**; Texture lights → **Tekstuurivalgustid**; Decals → **Decalid**; Path corners → **Raja nurgad**; compile profile → **kompileerimisprofiil**; compiler switches → **lülitid**; Engine limits → **Mootori piirangud**
- Weapon test (Map simulator) → **Relvatest**; Time to kill → Tapmisaeg; Win share → Võiduosa; stock weapon → algne relv; era playbooks → ajastu mänguraamatud
- Get maps & more → **Hangi kaarte ja muud**; Library (hub/page) → **Kogu**; Host (hub) → **Hosti**
- class / power / ability (Class Studio) → **klass / jõud / võime** (an ability fires up to 4 jõudu; ability menu = võimete menüü; effective health = efektiivsed elud; custom weapon = omatehtud relv)
- Bot chat (tool) → **Bottide chat**; line / section / condition / flag / thread → lause / jaotis / tingimus / lipp / lõim; Loner-Strike's lines / your lines → Loner-Strike'i laused / sinu laused
- ready check (co-op) → **valmisoleku kontroll**; Clans you play in / Join a friend's clan → **Klannid, kus mängid / Liitu sõbra klanniga**; league table P / W / L → M / V / K
- lineup (the word "lineup" itself: step/title) → **algkoosseis**; but "Tonight's five" is always **„Tänane viisik“** (line on the five above), never „Tänane algkoosseis“; a grenade lineup in game/practice text is a throw, not algkoosseis; sign = „võta klanni“
- Downloads & features → **Allalaadimised ja funktsioonid**; speech model / order model / phrase matcher → kõnemudel / käsumudel / fraasituvastaja; size tiers Base / Small / Big stay English
- Build a drill (Practice) → **Ehita harjutus**; a practice drill (Community kind) → treeningharjutus
- app-02 (Career): tier (league editor) → **liigatase** („Liigatase {{n}}“); practice partner → **treeningpartner**; world code / world seed → **maailma kood / maailma seeme**; carry-overs → **pärand** („Uus Career pärandiga“); story clan (Ascension) → **põhiloo klann**
- app-02 (Career): recordings → **salvestised**; highlights → **tipphetked**; milestone → **verstapost**; match report (MOTD) → **matši raport**; Game feel → **mängutunne**; coach goals (contracts) → **treeneri eesmärgid**; Storage (Career settings menu) → **Salvestusruum**
- app-02 (Career): earned looks → **teenitud välimused**; Looks (a person's photo/model/voice) → **Välimus**; engraved gun / clutch decal / MVP gold trim / jersey patch → **graveeritud relv / clutchi kleebis / MVP kuldne ääris / särgimärk**; jerseys → särgid; spare parts box → **varuosade kast**; crest / Crest & tag → **vapp / Vapp ja tag**
- app-02 (Career): forfeit / no-show → **loobumiskaotus / mitteilmumine**; off-season → **hooaegadevaheline paus**; memorial / Graveyard / In memory of → **mälestusleht / Surnuaed / Mälestame**; transfer file (.lscareer) → **ülekandefail**; Custom world badge → **OMA** (märgitud kui OMA)
- app-02 (Career): overrule (a call) → **üle kirjutama** („Kirjuta üle“, „kirjutasid tema otsuse üle“); trade (verb) → **tradema** (tradeb, tradeti, ei tradenud); loyalty / pull (transfers) → **lojaalsus / tõmme**; poaching → **ülelöömine**; Reads the game → **Mängu lugemine**; Starting position → **Algpositsioon**; Veto a map (button) → **Kriipsuta kaart maha** (verb maha kriipsutama; kaardiveto in prose; never „Bänni kaart“)
- app-02 (Career): division / level / preset in a sentence → "divisjonis Open", "Vaheta tasemele {{level}}", "tasemel „Keskendunud“" (never inflect Open, Hardcore, Keskendunud themselves); pickup game → **pickup-mäng** (PUG, pl. PUG-id); Gear shop → **Varustusepood**; league report (Quick sim) → **liiga aruanne**
- app-06 game options the app quotes: Shop prices (GMS_LST_SHOP_SCALE) → **Poe hinnad** (Half|Normal|1.5x|Double = Pool|Tavaline|1,5x|Topelt); Bots use tactics (GMS_BOT_LS_PLANS) → **Botid kasutavad taktikat** (Never|Sometimes|Always = Mitte kunagi|Mõnikord|Alati); Gun menu → Relvamenüü; armory (Last Stand shop) → relvaruum
- app-06 custom-weapon event nodes (wpn~*, quoted in studio:inspector.weaponLogicNote): On Weapon Fire → **Relva lask**; On Alt Fire → **Relva alt-lask**; On Weapon Hit → **Relva tabamus**; On Projectile Land → **Mürsk maandus** (kept distinct from shipped „Relvast tulistati“); weapon logic → **relvaloogika**, logic graph → **loogikagraaf**; weapons logic.open → „Muuda Mängurežiimide stuudios“
- app-06 Weapon Studio triggers (trg.*): Fire → **Lask**; Alt fire → **Alt-lask** (alt fire in prose: alt-lask); Reload key → Laadimisklahv; Held → Päästik all; Impact → Lõhkemine; Expire → Aegumine; Bounce → Põrge; Use → Kasutamine; Pickup → Ülesvõtmine
- app-06 Weapon Studio power names (bh.*; power = jõud, Add a power = Lisa jõud, Special powers = Erijõud): Teleport, Lifesteal, Jetpack, Aura stay; Knockback → **Tõuge** (lead ruling; its Force setting → Tõukejõud); Self boost → Enesetõuge; Pull → Tõmme; Grapple → Hook; Let go → Lase lahti; Freeze → Külmutus; Slow → Aeglustus; Burn → Põletus; Poison → Mürk; Heal → Ravi; Become a mine → Muutu miiniks; Detonate → Lõhka; Homing → Isesihtimine; Gravity → Gravitatsioon; Shield → Kilp; Spawn a creature → Spawni olend; Zoom → Suum; Charge up → Laengu kogumine; Switch mode → Režiimi vahetus; Steal ammo → Moona vargus; Mark → Märgistus; Damage → Kahju; Explode → Plahvatus; Launch projectiles → Mürskude lennutamine; Dash → Sööst; Speed → Kiirus; Invisible → Nähtamatus; Damage power-up → Kahju power-up; Armor → Soomus; Ammo → Moon; Double jump → Topelthüpe; Wall climb → Seinal ronimine; Scream → Karje
- app-06 weapon words: projectile → mürsk (split children = tütarmürsud); clip / spare ammo → salv / varumoon; spread / recoil / pellets → hajuvus / tagasilöök / haavlid; fuse → süütenöör; power-up → power-up (pl. power-up'id); test range → 3D-lasketiir
- app-06 Tactics: group / stop / spot → **grupp / peatus / koht**; Saved throws → Salvestatud visked; template names (plan names typed in chat) mostly stay English (Rush, Execute, Split, Default, Fake, Stack, Eco rush, Anti-eco); Blank plan → Tühi plaan; Map simulator → kaardisimulaator, map doctor → kaardiarst
- app-06 Base Builder hint: Base spot → **Baasi koht** (count: „{{count}} baasi koht / kohta“); Export for any server → **Ekspordi mis tahes serverile**; Skin Studio stickers → kleebised; Overlay key → **Overlay-klahv**; Chat commands (server) → **Chatikäsud**; Color vision → Värvinägemine
- app-01 (Career league): rivalry scale Friendly / Rivals / Heated / Bad blood → **Sõbralik / Rivaalid / Tuline / Paha veri (never „Äge“: players read it as "cool")**; Grudge / Derby → **Vimm / Derbi** (tags VIMM / DERBI); head to head → Omavahelised
- app-01 (Career league): cheating claim → **süüdistus cheatimises**; verdicts Cleared / Not proven / Guilty → **Õigeks mõistetud / Tõendamata / Süüdi**; reputation words Shady / Unknown / Respected / Famous → **Kahtlane / Tundmatu / Lugupeetud / Kuulus**
- app-01 (Career): scouting report → **luureraport**; tryout night → **proovimänguõhtu**; buy types full buy / save / force buy → **täisost / säästmine / force buy**; entry fee → osalustasu; world LAN in a sentence → „LAN-turniir(il/ile) {{worldLan}}“; map strike (veto) → **maha kriipsutama**
- app-05 IRC extras (same style as the line above): someone sets the topic → **`* {{name}} muutis teemat: „…“`**; netsplit → **`* netsplit: …`**; away with no name → `* on eemal: …`; [league] admin lines sentence case with full stops
- app-05 nav: hubs Career / Play / Host / Create / Library / Community → **Career / Mängi / Hosti / Loo / Kogu / Kogukond** (sidebar section Create = Loo); Jump to (palette, button, title) → **Mine** (= editor Go to); Effects (was Fun & effects) → **Efektid**; Bot memory → Bottide mälu; overlay Pin / Unpin / Pinned → **Kinnita / Vabasta / Kinnitatud**; Full app / Panel → Terve rakendus / Paneel
- app-05 overview tool: radar (overview) → **radar (ülevaatekaart)**; Make / Remake / Install radar → Tee radar / Tee radar uuesti / Installi radar
- app-05 Practice: drill → **harjutus**; session → **sessioon**; grenade lineup → **lineup** (pl. lineupid; Lineup library = Lineupide kogu); prefire / retake / execute kept (retake'id, execute'id); Rethrow → Viska uuesti; path preview → trajektoori eelvaade; flash check → flashi kontroll; jump throw → hüppevise; sparring side → sparringupool; Era demos → Ajastu demod; Count as an off-night → **Arvesta treeningõhtuna**; Build a drill → Ehita harjutus
- app-05 People / Looks: Named bots → **Nimega botid**; Hobbies → **Hobid**; Man / Woman → Mees / Naine; Looks button → **Välimus**; CT side / T side → CT pool / T pool; Automatic → Automaatne; Game models / Custom models → Mängu mudelid / Oma mudelid; Mic spam → **Mikrispämm** (By personality / Never / Music / Sound clips = Iseloomu järgi / Mitte kunagi / Muusika / Heliklipid); Pack (own plugins) → Pakett
- app-05 game option values (GMS_*_V, for loner_et.txt): Mic spammers how many Rare|Some|Lots → **Vähesed|Mõned|Paljud**; how often Now and then|Often|Constantly → **Aeg-ajalt|Tihti|Kogu aeg**; Talk vs type Always type|Mostly type|Some talk|Like a pub|Mostly talk|Always talk → **Alati kirjutab|Enamasti kirjutab|Vahel räägib|Nagu pubis|Enamasti räägib|Alati räägib**; BB unlocks Classic|Faster|Everything open → **Klassikaline|Kiirem|Kõik avatud**; Extra lives Off|Earned by kills|Kills and T wins → **Väljas|Tappudega teenitud|Tapud ja T võidud**; Map doors Removed|Kept → **Eemaldatud|Alles**; Ammo Scarce|Normal → **Napp|Tavaline**; Enemies at once Auto → **Automaatne**; Save XP Saved|This map only → **Salvestatud|Ainult see kaart**; Bots per base No limit → **Piiranguta**; BR Start Drop in from the sky|On the ground → **Langemine taevast|Maapinnal**; Hostage AI Classic 1.6 → **Klassikaline 1.6**
- game-01/nodes-01 (in game): grenade lineup in game text → **lineup** (pl. lineupid, as app-05 Practice); one throw → **vise** (pl. visked; saved throws = salvestatud visked); the team's five stays **algkoosseis**; jump throw → hüppevise; Practice mode name → **Treening**; plant spot → plandikoht; ammo pack (ZP) → **moonapakk**; custom weapon in game → **omatehtud relv**; kill on sight in node help → märgitud „tapa nähes“; LS in-game orders menu matches the overlay (Tule mulle järgi / Hoia siin / Mine B-sse / Säästa raha / Viska mulle AWP); Play page paths in game text → „Mängi > Botisõbrad“ / „Mängi > Halda sõpru“; Scrapbook path → Career > Klann > Tulemustabelid
- nodes-01 titles: Bot Say → **Bot: ütle**; custom-weapon events Relva lask / Relva alt-lask / Relva tabamus / Mürsk maandus / Mürsk puudutas / Mürsk põrkas / Omatehtud relva laadimine (kept apart from shipped „Relva laadimine algas“) / Relva kättevõtmine / Relva tapp / Ese kasutatud / Omatehtud relv ostetud; Set Class / Get Class / Class Is → Määra klass / Loe klass / Kas klass; On Class Chosen / On Ability Used → Klass valitud / Võime kasutatud; Apply / Clear / Has Power → Rakenda jõud / Eemalda jõud / Kas on jõud (Damage boost = Kahju power-up); hint kinds as toolsCommon (Kämpimiskoht, Snaiprikoht, Kaitsepunkt, Nupp, Baasi koht, Hüpe, Kükitamine, Vältimisala); race checkpoint event → „Sõitja läbis kontrollpunkti“ (distinct from shipped „Kontrollpunkt saavutatud“)
- rust-01 (server.json): fence (gamelimits sandbox) → **piirang** („mängu piirang“, as servers:serverDetails); hitbox → **hitbox** (pl. hitboxid); model sequence → **jada** (jadade tabel); stock pose → tavapoos; plugin pack → **pakett** (pluginapakett); Timeouts (scrim) → taktikalised pausid; portal file (.prt) → portaalifail; texture light → tekstuurivalgusti; clipnodes / marksurfaces / leaves / planes → Clipnode'id / Marksurface'id / Lehed / Tasandid
- rust-01 ramp words (as editor:rampTool): ramp top → hari; lip / Flat top → **lame hari**; Bank → **kallutus**; pieces → tükid; joint → **liitekoht**; End caps → **Otsakalded** (editor:rampTool.cap; one = otsakalle; the plain ends = otsad); Clip layer → clip-kiht; surf faces → surfitahud
- rust-01 Windows labels quoted (unverified against a real Estonian Windows): firewall prompt Allow access → „Luba juurdepääs“; hl.exe Properties / Compatibility / Run this program as an administrator → atribuudid / „Ühilduvus“ / „Käivita see programm administraatorina“; Steam labels stay English („Verify integrity of game files“)
- botchat (chat words): Jailbreak in chat → rebel = **mässaja**, KOS / freekill / freeday / lr stay (lr = viimane soov), warden's orders match loner_et.txt (minge ringi, jääge kongidesse, poks, rivistuge, viimane soov), "simon says" stays English; gun drop → **drop / dropima** ("dropi mulle"); grandpa/grandson for an unknown bot → **lapselaps / 5 lapselapsega** (no gendered word); locker {spot}/{item} only as nominative subject or after a colon („{spot} on sinu“, „ootan ikka: {item}“), memory map as „kaardil {moment_map}“, {said}/{ask} after „mäletan:“ / „teen nii:“

- (top-up) Add existing servers: nav Add one you already run → **Lisa olemasolev server** (quoted as „Lisa olemasolev server“); Remove from this computer only → **Eemalda ainult sellest arvutist**; Look for servers → **Otsi servereid**
