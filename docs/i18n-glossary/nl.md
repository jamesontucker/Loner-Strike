# Dutch (nl) glossary

AMX Mod X code `nl`. Written for CS 1.6 / CZ players from the Netherlands and Flanders: the
words they use on servers, in clan chats, on Discord and on forums (Tweakers, Gathering of
Developers-era clan sites). Dutch CS players keep a lot of English (map, round, bot, frag,
respawn, campen, rushen, headshot, kicken, bannen, warmup); use those the way they say them,
with Dutch articles, plurals and verb endings, and don't force dictionary Dutch where nobody
says it. Write neutral standard Dutch that reads naturally in both countries (no
Hollandisms like „effe“, no Flemish-only words like „gsm“ in UI text).

(In this file Dutch examples are cited in „…“ for readability; in the app the quotes are “…”, inner ‘…’.)

## Tone

- **„je/jij/jouw“, informal**, lowercase. Loner-Strike talks like a teammate; Dutch and
  Flemish game UIs, Steam, Discord and server plugins all say je. „U“ reads like the tax
  office. „Je“ unstressed, „jij/jouw“ only where stressed („Jouw server“ as a page title is
  fine). Same on the phone panel and in game.
- **Buttons and menu items: infinitive** („Opslaan“, „Annuleren“, „Map wisselen“, „Bot
  kicken“), as Windows, macOS and Steam do in Dutch. **Instructions in sentences:
  imperative** („Kies een map“, „Druk op F3“, „Klik op “Opnieuw controleren”“).
- **Busy labels** (text with a spinner, ending in „…“): never the bare infinitive, which reads
  like a menu item („Opslaan…“ = Save as…); never a bare „Herstart…“/„Start…“ (reads as an order):
  „Bezig met herstarten…“, „Bezig met starten…“; „X laden…“ → „X wordt geladen…“. Use „Bezig met opslaan…“, „Bezig met installeren…“,
  or with a subject the passive/present: „{{map}} wordt gekopieerd…“, „{{name}} start…“,
  „Server start opnieuw…“. One exception everybody reads as busy: „Laden…“. Joining:
  „Verbinden met {{name}}…“ is a menu shape; write „Verbinding maken met {{name}}…“.
- **Descriptions are not orders**: a tooltip that says what a thing does uses the third
  person („Kickt de bot“, „Slaat de map op“), not the imperative.
- **No gendered forms for the user or other players.** Dutch adjectives and past
  participles don't mark gender, but nouns do (speler/speelster, welkom is neutral): use
  „speler“ generically, never „speelster“, and avoid „hij/zij“ for the user (rephrase with
  „je“, or „de speler“).
- Dutch runs ~15–25% longer than English. On tabs, sidebar items and buttons take the shortest
  common word („Meer“, „Klaar“, „Vernieuwen“).
- **Compound words are written together**, also with English loanwords: „mapnaam“,
  „maplijst“, „mapwissel“, „botstijl“, „serverconsole“, „spawnbescherming“, „knife round“
  stays two English words but „mesronde“ is one. Hyphen only where Dutch spelling needs it:
  with an abbreviation or a capital („HE-granaat“, „CT-spawn“, „AWP-ronde“, „Steam-ID“,
  „Loner-Strike-server“, „F3-menu“), with a vowel clash („bot-AI“, „radio-opdracht“,
  „zone-effect“) and in long triple compounds to keep them readable („navmesh-bestand“).
  Never English-style spaced („map naam“, „server console“ are wrong).
- **Typography**: quotes “…” (double curly), inner ‘…’. We chose double quotes because
  Microsoft's and Apple's Dutch UI texts use them and single ones get lost next to the
  apostrophes Dutch plurals need („demo's“, „entity's“, „extra's“). Ellipsis „…“ (one character). En dash „–“ with spaces. Decimal comma („4,2 MB“,
  „0,5 s“), thousands with a dot („16.000“) in prose; keep „$16,000“ where the text shows the
  game's own money. Times „1:45“ (match clock) and „14:30“ (clock time).
- **Sentence case** everywhere (Dutch never uses English Title Case): „Spelers zoeken“, not
  „Spelers Zoeken“. Page and feature names keep a capital only on the first word.
- **UI names inside a sentence go in “…”** (option, button, tab, page names): „Klik op
  “Opnieuw controleren””, „staat in “Instellingen > App”“ (written `&gt;` in markup texts).
  Menu paths as “A > B”.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s): never make words agree with
  them and never add an article that guesses their gender; put a noun in front („de map
  {{map}}“, „het spel {{game}}“, „de modus {{mode}}“) or use a colon („Verwijderd:
  {{name}}“).
- **Numbers without a plural key**: no noun that would need a plural after them; use a unit
  („{{n}} s“, „{{n}} MB“) or a colon form („Bots: {{n}}“).
- `common:listSep` „, “, `listLastSep` „ en “ (no Oxford comma), `sentenceSep` „. “.
- Units: KB, MB, GB, ms, s (sec. in prose: „seconden“), min, u (hours, compact; „uur“ in
  prose and in „{{n}} uur geleden“, where „u“ reads as the pronoun), d (days, compact; „dagen“ in prose), kHz, Hz, fps.
- Plurals: `_one` and `_other` („1 bot“, „2 bots“; „1 map“, „3 maps“; „1 ronde“, „3
  rondes“; „1 demo“, „2 demo's“; „1 entity“, „4 entity's“). Ordinals: `_ordinal_other` only,
  with „e“: „elke {{count}}e golf“, „3e plaats“. In game RC_PLACE is „%de“.
- „Lost track of X“: „X is uit het oog verloren.“ / „Kan X niet meer volgen.“
- „Couldn't X ({{reason}})“: „Kon X niet …“ / „X is mislukt ({{reason}}).“; the reason in
  parentheses stays as the program wrote it.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, CS 1.6, CZ, Steam, CrossOver,
AMX Mod X, Metamod-P, ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, playit.gg,
Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`,
`nominate`), cvars, file names, key names in `{{...}}`, MR12/MR15, HLTV, RCON, UPnP, SteamID,
Quake announcer lines (First blood, Headshot, Godlike), CS radio lines, Half-Life soundtrack
names, bot command examples (go b, rush a: the bots' chat parser reads English).

## Game terms

| English | Dutch | Note |
|---|---|---|
| game mode / mode | spelmodus / modus, mv. modi | „mod“ only for installed content |
| mod | mod, mv. mods | |
| add-on | add-on, mv. add-ons | kept |
| map | map (de), mv. maps | never „kaart“ (= card); map names never translated |
| round | ronde (de), mv. rondes | „round“ is said too, but ronde reads native |
| match | match (de), mv. matches | „potje“ only in chatty text |
| Match mode | matchmodus | 5v5 |
| scrim / pick-up game | scrim / mix | |
| warmup | warmup | |
| knife round | mesronde | |
| half-time | rust | „bij rust wisselen de teams“ |
| overtime | overtime | |
| freeze time | freezetime | buying time at round start |
| tactical pause | tactische pauze | |
| captain | captain | |
| side | kant | |
| draw | gelijkspel | |
| bot | bot, mv. bots | |
| bot style | botstijl | |
| bot difficulty | botniveau | Makkelijk / Normaal / Moeilijk / Expert |
| personality | persoonlijkheid | |
| tilt | tilten, tilt | |
| learn a map / teach bots a map | map leren / bots een map leren | builds the .nav |
| nav / navigation mesh | nav (nav-bestand, .nav) / navmesh | |
| waypoint | waypoint | other bot programs' paths |
| hint (map tool) | hint | camp/sniper marks for bots |
| team / teammate | team / teamgenoot, mv. teamgenoten | |
| Terrorists / Counter-Terrorists | Terroristen / Counter-Terroristen | short: T / CT (de T's, de CT's) |
| frag / kill | frag / kill, mv. kills; killen | „kills“ on scoreboards |
| headshot | headshot | |
| spawn / respawn | spawn / respawn, spawnen / respawnen (gespawnd, gerespawnd) | |
| revive | reviven, revive | Dutch players say reviven („Revive“ perk name stays); Revive ≠ Respawn |
| spawn protection | spawnbescherming | |
| knocked down / down (revivable) | neergeschoten / down | never „gevallen“ (= dead in battle) or „ligt neer“: „%s is down!“ |
| hold / press USE | „Houd USE ingedrukt“ / „Druk op USE“ | |
| fall (falling, fall height) | val, vallen; valhoogte | |
| walk (key) | sluipen | |
| buy / buy time / buy menu | kopen / kooptijd / koopmenu | |
| money | geld | „$16,000“ stays |
| bomb / bomb site | bom / bombsite | short: A / B |
| plant / defuse | planten / defusen (de bom planten, gedefused) | Dutch players say both; „Bomb defusal“ category: „Bom defusen“ |
| planter | planter | |
| hostage | gijzelaar, mv. gijzelaars | rescue: redden |
| knife | mes | |
| AWP, Scout, Deagle, HE grenade | AWP, Scout, Deagle, HE-granaat | weapon names as the game shows |
| nade / flash / smoke | nade / flash / smoke | flashbang, smoke grenade |
| friendly fire | friendly fire | |
| bunnyhop | bunnyhop, bhop | |
| camp / camper | campen / camper | |
| rush | rushen, rush | |
| eco / clutch | eco / clutch | |
| spray | spray (logo); sprayen (bullets) | |
| wallhack, aimbot, spinbot, triggerbot | stay | |
| crosshair | crosshair (de) | never „vizier“ |
| unlimited (ammo, money) | onbeperkte munitie, onbeperkt geld | |
| races (Warcraft 3) | rassen / volken | use „volken“ |
| say (chat command) | „typ /rtv“, „zeg /rtv“ in game | |
| hacker (bot style) | hacker | |
| lobby | lobby | |
| regular | vaste speler | |
| player slot | slot | |
| scoreboard | scoreboard | |
| spectator | toeschouwer; spectate: meekijken / spectaten | |
| vote / rock the vote | stemming, vote / Rock the Vote (rtv) | |
| nominate | nomineren | |
| map rotation / map change / next map | maprotatie / mapwissel / volgende map | |
| map restart | maprestart | |
| time limit | tijdslimiet | |
| God mode / noclip | godmode / noclip | |
| kick / ban | kicken / bannen; kick / ban | participle „gebannen“ (Dutch verb bannen, bande, gebannen): „{{name}} is gebannen“, „Gebannen spelers“; never gebannd/gebanned |
| mute | muten (dempen) | 3rd person „mutet“, participle „gemutet“, attributive „gemutete speler“ (like „geüpdatet“); never „gemute“ |
| slay / slap | slayen / slappen | |
| skin / player model | skin / spelermodel (model) | |
| HUD / radar / ping / FPS | HUD / radar / ping / FPS | |
| heal (player) | healen, „geheald“ („{{name}} wordt geheald…“) | |
| salty / tilty | salty / tiltgevoelig | never „zout“ |
| objective (bomb, hostages) | objective („speelt de objective“, „Objectivespeler“) | never „doel“ (football) |
| pub / public server | pub, pubserver | never „publieke server“ |
| first to 16 (MR15) | „wie het eerst 16 rondes wint“ | never „eerst bij 16“ |
| texture pack / sound pack | texturepack / soundpack | |
| round-end music | muziek aan het eind van de ronde (label: „Rondemuziek“) | |
| Quake sounds | Quake-sounds | |
| Quick bar / quick menu | snelbalk / snelmenu | F4 |
| AI Conversation | AI-gesprekken | feature name, plural |
| AI & voice (server tab) | AI & spraak | |

## App terms

| English | Dutch | Note |
|---|---|---|
| app | app | |
| game | spel / game | „het spel“ for CS running; „je game“ fine in casual lines |
| phone / phone panel | telefoon | |
| computer | computer | |
| server / dedicated server | server / dedicated server | |
| host / hosting | hosten / hosting | |
| machine | machine | rented Linux box |
| setup / set it up | installatie, setup / instellen, inrichten | wizard: „Setup“ |
| Repair | Repareren | |
| build / compile | compileren | |
| plugin | plugin, mv. plugins | |
| settings | instellingen | |
| admin / moderator / owner / VIP | admin / moderator / eigenaar / VIP | |
| role | rol | |
| backup / restore | back-up (mv. back-ups) / terugzetten | Dutch spelling „back-up“ |
| defaults / original | standaard / origineel | |
| editor | editor | |
| node / pin / wire | node (de), nodes / pin, pins / verbinding | |
| entity | entity (de), mv. entity's | mappers keep English |
| brush | brush, mv. brushes | |
| preset | preset, mv. presets | kept |
| update | update, bijwerken | button: „Bijwerken“ |
| install / uninstall | installeren / verwijderen | |
| download | downloaden, download | |
| folder / file / log | folder / bestand / log | „map“ is taken by CS maps: directories are „folder“ (common in Dutch software) |
| token | token | |
| AI agent | AI-agent | |
| port / router / firewall | poort / router / firewall | |
| relay | relay | |
| console | console | |
| favorite | favoriet | |
| hidden | verborgen | |
| built in / comes with Loner-Strike | ingebouwd / zit bij Loner-Strike | |
| card (tile) | kaart / tegel | „tegel“ for grid tiles |
| Show (button) | Tonen; reveal file: „In folder tonen“ | |
| pack | pakket; map pack: mappakket | |
| remix | remix | |
| Steam | Steam | |

## Page names (keep identical everywhere)

| English | Dutch |
|---|---|
| Play | Spelen |
| Bots | Bots |
| Rules | Regels |
| Fun / Fun & effects | Fun / Fun & effecten |
| Add-ons | Add-ons |
| Rotation & extras | Rotatie & extra's |
| Players | Spelers |
| Moderation | Moderatie |
| Stats | Statistieken |
| Admins | Admins |
| Welcome page | Welkomstpagina |
| Play with friends | Met vrienden |
| Find servers | Servers zoeken |
| Maps | Maps |
| Mods | Mods |
| Skins & models | Skins & models |
| Sounds | Geluiden |
| Get more | Meer halen |
| Servers | Servers |
| Tools | Tools |
| Settings | Instellingen |
| Health (server tab) | Status |
| Overview (server tab) | Overzicht |
| Community | Community (page name: no article, capital: „uit Community“, „Aan Community toevoegen“; „de community“ only for the people) |

## UI verbs

| English | Dutch |
|---|---|
| Save / Cancel / Close / Back / OK | Opslaan / Annuleren / Sluiten / Terug / OK |
| Try again / Retry | Opnieuw proberen |
| Undo / Redo | Ongedaan maken / Opnieuw |
| Add / Remove / Delete | Toevoegen / Verwijderen / Wissen |
| Install / Reinstall / Update | Installeren / Opnieuw installeren / Bijwerken |
| Start / Restart / Stop | Starten / Herstarten / Stoppen |
| Switch / Change | Wisselen / Wijzigen |
| Copy / Rename / Edit | Kopiëren / Hernoemen / Bewerken |
| Search / Show / Hide | Zoeken / Tonen / Verbergen |
| Pick / Choose | Kiezen |
| Reset / Refresh | Resetten (back to default) / Vernieuwen (reload) |
| Look again / Check again | Opnieuw zoeken / Opnieuw controleren |
| Got it / Done | Begrepen / Klaar |
| Dismiss | Sluiten |
| Forget | Vergeten |
| Open | Openen |

## Keys

Ctrl, Shift, Alt, Delete, Backspace, Enter, Esc, Spatiebalk, Tab, Insert, Home, End, Page Up,
Page Down, Caps Lock, Pause; Linkermuisknop, Rechtermuisknop, Middelste muisknop, Muis 4/5,
Scrollwiel omhoog/omlaag, Numpad. (Dutch and Belgian keyboards print the English names; only
the space bar is called „spatiebalk“.) In sentences: „Ctrl+Z maakt ongedaan“, „druk op Enter“.

## Server hosting terms

| English | Dutch | Note |
|---|---|---|
| join (a server) | joinen; button „Joinen“ | roles: „Als moderator meedoen“ |
| join password / console password | joinwachtwoord / consolewachtwoord | RCON stays |
| Who can join / Your server | Wie mag joinen / Jouw server | |
| Anyone with the address / Listed on Steam | Iedereen met het adres / Vermeld op Steam | |
| Player slots | Spelerslots | |
| Shared control | Gedeeld beheer | |
| this computer | deze computer | |
| Wipe and rebuild | Opnieuw opbouwen | busy: „{{name}} wordt opnieuw opgebouwd…“ |
| Valve's server files | de serverbestanden van Valve | |
| bot brain | botbrein | |
| tick rate | tickrate | |
| start options | startopties | |
| Public address | Openbaar adres | |
| crash | crash, crashen | |
| fast downloads | snelle downloads (tab: FastDL) | |
| mirror | mirror | |
| service | service | |
| SSH key / fingerprint | SSH-sleutel / vingerafdruk | |
| provider / plan | provider / abonnement | |
| away (AFK) players | AFK-spelers | |
| chat messages | chatberichten | |
| Daily restart | Dagelijkse herstart | |
| invite / cancel an invite | uitnodiging / uitnodiging intrekken | |
| take away access | toegang intrekken | |
| report (/report) | melding, melden | simulation report: rapport |
| chat log | chatlog | |
| swear filter | scheldwoordenfilter | |
| ban for good / timed ban | permanent bannen / tijdelijke ban | |
| player history | spelersgeschiedenis | |
| stats & ranks | statistieken & ranks | K/D, HS stay |
| claim / unclaim | claimen / claim opgeven | |
| application (moderator) | sollicitatie / aanmelding | „aanmelding“ |
| VIP perks / spawn gear | VIP-voordelen / spawnuitrusting | |
| abilities | vaardigheden | |
| Spectators & demos | Toeschouwers & demo's | |
| delay / broadcast | vertraging / uitzending | |
| Find servers tabs | Internet / Favorieten / Geschiedenis / LAN | |

## Map editor (editor)

| English | Dutch | Note |
|---|---|---|
| pick / selection | selecteren / selectie | |
| world brush / brush entity / point entity | worldbrush / brush-entity / point-entity | |
| face | face, mv. faces | |
| texture / WAD | texture / WAD | mappers say texture |
| compile | compileren | |
| Playtest / Publish | Playtest / Publiceren | |
| leak / pointfile | leak / pointfile | |
| Outline / Inspect / Checks / History | Overzicht / Inspector / Controles / Geschiedenis | |
| pane / view | weergave | Top / Front / Side: Boven / Voor / Zij |
| snap (to grid) | uitlijnen op grid / snappen | |
| grid | grid | never „raster“ |
| unit (map) | unit, mv. units | |
| hollow / carve / merge / clip | Uithollen / Carven / Samenvoegen / Clip | |
| button (func_button) | knop | |
| key / value (entity) | key / waarde | keyboard key: toets |
| Transform | transform | |
| wireframe | draadmodel | |
| orbit / pan | orbiten / pannen | |

## Tools and Game Mode Studio

| English | Dutch | Note |
|---|---|---|
| Map editor / Map doctor / Map simulator / Map viewer | Mapeditor / Mapdokter / Mapsimulator / Mapviewer | |
| Nav fixer / Radar maker / Spray maker | Navreparatie / Radarmaker / Spraymaker | |
| Bot people / Crosshair & config / Textures & models | Botmensen / Crosshair & config / Textures & models | |
| recording / bot thoughts | opname / botgedachten | |
| History & restore / version | Geschiedenis & terugzetten / versie | |
| node / pin / wire | node / pin / verbinding | |
| graph | graph (de) | Blueprint users say graph, never „graaf“ |
| event / Custom Event / Event Graph | event / Eigen event / Event Graph | |
| Function / Pure Function / Macro | Functie / Pure functie / Macro | |
| variable / struct / enum / array / map (collection) | variabele / struct / enum / array / map | |
| data table / Timeline / track / key (keyframe) | datatabel / Tijdlijn / spoor / key | |
| choices | opties | |
| flow (pins) | flow (flowpins) | |
| reroute / comment / canvas / minimap | omleidpunt / opmerking / canvas / minimap | |
| snippet / library | snippet / bibliotheek | |
| Quick check / Full check | Snelle controle / Volledige controle | |
| Test run / breakpoint | Testrun / breakpoint | |
| map marker / map kit | mapmarker / mapkit | |
| map maker | mapper | |
| array item vs game item | element vs item | |
| True / False | Waar / Onwaar | |
| Round (math) vs round (CS) | Afronden vs ronde | |
| Volume (sound) vs trigger volume | Volume vs triggervolume | |
| Pitch (sound) vs pitch (angle) | Toonhoogte vs pitch | |
| Dot (product) / Cross (product) | Inproduct / Uitproduct | |
| Key (keyboard, Tell Player To Bind) | Toets | „Sleutel“ only for data keys |
| Item (array) | Element | game items: item |
| In / Out (default pins), Enter (Gate) | Ingang / Uitgang | never „In“/„Uit“ |
| In Min..Out Max (Map Range) | Van min..Naar max | |
| Screen Fade / env_fade | Scherm inkleuren / Schermfades (layer) | never „vervagen“ (= blur) |
| Reloaded (event, fires at start) | Herladen gestart | |
| Player About To Be Hurt | Vóór schade aan speler | |
| Idle For | Tijd inactief | |
| info_target / path_corner | Richtpunt / Padpunt | never „Doelpunt“ (football goal) |
| fire (map I/O) | triggeren | never „afvuren“ |
| shear (editor) | scheeftrekken, scheeftrekking | never „schuinen“ |
| upgrade bench | upgradetafel | |
| Every (s) / Retry every / Play again every | Interval (s) / Interval tussen pogingen / Herhalen na | |

Node titles: events as noun + participle („Ronde gestart“, „Speler gedood“, „Bom geplant“);
actions as object + infinitive like buttons („Wapen geven“, „Ronde beëindigen“, „Map
wisselen“); Set X „X instellen“, Get X „X ophalen“; checks „Is …“ / „Heeft …“ („Is bot“,
„Heeft perk“); orders with a prefix („Bot: Ga naar“, „Wezen: Aanvallen“).

## Community, creatures, spray, people

| English | Dutch |
|---|---|
| creation | creatie, mv. creaties |
| publish / unlist | Publiceren / Niet meer vermelden |
| badge | badge, mv. badges |
| credits | credits |
| Browse / Installed / Publish / Yours | Bladeren / Geïnstalleerd / Publiceren / Van jou |
| Try it / Get | Uitproberen / Ophalen |
| creature / NPC | wezen (het), mv. wezens / NPC; compounds without s: wezentype, wezenlijst, wezennaam |
| creature tier | tier („Tier 1“, „Wezentier instellen“); loot tier stays „niveau“ | never „niveau“ for creatures (clashes with botniveau) |
| crate / supply crate | kist / bevoorradingskist | never „krat“ |
| healing items / drink | heelitems / Energydrank | as the HUD shows |
| health (HP) | HP in values („100 HP“), „health“ in labels („Health“), never „levens“ |
| wave | golf, mv. golven |
| turret | geschutstoren / turret: use „turret“ |
| melee / ranged | melee / op afstand |
| Half-Life creature names | stay |
| spray layer / canvas / template | laag / canvas / sjabloon |

## Feature names

| English | Dutch |
|---|---|
| Game Mode Studio / Studio | Spelmodusstudio / Studio |
| Creature Studio / Plugin Studio | Wezenstudio / Pluginstudio |
| Game Mode Menu (in game) | spelmodusmenu |
| Tools | **Tools** (kept) |
| Map viewer / Radar maker / Spray maker / Nav fixer | **Mapviewer** (kept) / Radarmaker / Spraymaker / Navreparatie |
| Callouts | **Callouts** (kept) |
| Crosshair & config | **Crosshair & config** (kept) |
| Replay | **Replay** (kept) |
| Demo / Demos | **demo / demo's** (kept) |
| Timeline / Custom Event | Tijdlijn / Eigen event |
| Community | **Community** (kept) |
| Add-ons / Presets / Kit / Badges | **Add-ons / presets / kit / badges** (kept) |

Kept, and why: Dutch players and Dutch software use tools, viewer, callouts, crosshair,
config, replay, demo, community, add-on, preset, kit and badge as Dutch nouns (Van Dale has
most of them); „Hulpmiddelen“, „Vizier“, „Gemeenschap“ read like a manual. „Radarmaker“ and
„Spraymaker“ are Dutch compounds anyway (maker is Dutch).

## In game (loner_nl.txt)

Lines are short; ë, é, ï are 2 bytes each. Chat says „typ /rtv“ (not „zeg“). Ellipsis in game
lines stays ASCII „...“ like the English.

Mode names (GM_MODE_NAME_*, also app `mods`, `setup`): Klassiek, Mesarena, Alleen pistolen,
Alleen Deagle, Alleen AWP, Granatenoorlog, Kreedz (klimmen), Racen. Kept: Deathmatch, Free for
all, Gun Game (teams/solo), Zombie Plague (Advanced), Match (5v5), Scoutz & Knivez, Surf,
Warcraft 3, Hide and Seek (Dutch servers say HNS / Hide and Seek; the mode is never „Verstoppertje“, which is only the Jailbreak game), Paintball, Deathrun,
Jailbreak, Fun, Base Builder, SoccerJam, Zombie Escape, SuperHero, Last Stand, Battle Royale
(Duo's, Squads). Presets: Competitief 5v5, Arcadechaos, Sniperduel, Mesgevecht op de maan,
Zombienacht, Surfsessie, Relaxed oefenen.

| English | Dutch | Note |
|---|---|---|
| Game Mode (chat tag) / quick actions | Spelmodus / snelle acties | F3 / F4 |
| spot (saved position) | plek | „Mijn plek opslaan“ |
| warden / guard / prisoner / rebel | warden / bewaker / gevangene / rebel | Jailbreak |
| freeday / freekill / last request (LR) / kill on sight (KOS) | kept English | „gefreekilld“, „is kill on sight“ |
| Simon Says | **Jantje zegt** | the Dutch children's game; JB_SIMON_* start with „Jantje zegt“ |
| red light, green light / hide and seek | Rood licht, groen licht / Verstoppertje | JB games; HNS day: Verstopdag |
| last to react is out | Wie het laatst reageert, ligt eruit | „ligt eruit“ = out |
| duels | Schot om schot / Wapen gooien / No-scope / Trefbal (HE) / Russische roulette / Race | |
| JB_WHY_* reasons | finite past verbs: „raakte een bewaker“, „sprong als laatste“ | |
| armory / control room / vent / restricted area | wapenkamer / controlekamer / vent / verboden gebied | |
| wave / held / cleared | golf / doorstaan / verslagen | |
| down / out (tags) | DOWN / eruit | |
| power-ups | Volledige bevoorrading, Dubbel loon, One-hit kills, Luchtaanval | |
| loot up / crate / supply drop | looten / kist / supply drop | |
| zone / safe zone / extraction | zone / veilige zone / evacuatie | |
| squad | squad, mv. squads; „Squads van 4“ | |
| rarity | Gewoon, Ongewoon, Zeldzaam, Episch, Legendarisch (G O Z E L) | |
| compass | N, NO, O, ZO, Z, ZW, W, NW; zone marker „ZN“ (Z is south) | |
| healing items | Verband, Medkit, Energydrank; „heelitems“ | |
| perks | Taai (TAA), Snelle handen (SH), Double tap, Quick revive, Lichtvoetig (LV) | |
| shopkeeper | winkelier; Barney / G-Man lines keep G-Man's pauses | |
| race place | RC_PLACE „%de“ → „3e“ | |
| seconds in values | „5 s“, „0,5 s“, „1,5x“ | |
| setting options (GMS_*) | Vast / Server vullen / Per mens; Normaal / Minimaal / Alleen radio / Uit; Vriendelijk / Normaal / Toxisch; Closet / Gemengd / Rage; Neutraal / Mild / Normaal / Sterk / Overdreven; Zelden / Op hun eigen manier / Meestal / Altijd; Spelers stemmen / Volgende op de lijst / Willekeurig uit de lijst; Geen / Verwijderen / Willekeurig | same words in rules notes |
| setting names quoted in the app | „Bots mogen grof zijn“, „Bots antwoorden je“, „Spawnbescherming“, „Welkomstscherm“, „Hoe opvallend“, „Hackers“ | |
| bot styles | Origineel, Beginnerslobby, Pubserver, Gemengde lobby, LAN-party, Matchmaking, Veteranen, Oudgedienden, Locked in, Gods, Hackers | |

## Settled while translating (app)

| English | Dutch | Note |
|---|---|---|
| Run full setup | „Volledige installatie“ | settings, mods, match |
| Backups & defaults | „Back-ups & standaard“ | |
| the game's menus (New Game, Find Servers, LAN) | kept English in quotes: „New Game“, „Find Servers“ | CS 1.6 has no Dutch UI |
| macOS Applications folder | Programma's („CrossOver staat niet in Programma's“) | never „Apps“ |
| Windows / macOS paths | „Instellingen > Netwerk en internet“, „Privénetwerk“, „Systeeminstellingen > Privacy en beveiliging > Microfoon“, „Sta toe“, prullenmand, Verkenner | |
| Kill all / Kick all (bots) | Alle bots doden / Alle bots kicken | „Alle doden“ reads as „all the dead“ |
| AI Conversation | AI-gesprekken (verb plural: „AI-gesprekken staan aan“) | |
| bot voice commands | spraakopdrachten voor bots; voice chat stays „voice“ | |
| written lines (bot chat) | vaste zinnen | |
| creature | wezen (het), mv. wezens; tier = tier, enraged = woedend | |
| Must fix / Worth a look | Moet opgelost / Even bekijken | community checks |
| badges | Werkt met bots / Gecontroleerd met bots / Uitgelicht / Gemaakt met Loner-Strike | |
| permissions | Ja / Eerst vragen / Alleen als je dezelfde rechten biedt / Nee | |
| Make it mine (Studio) | Eigen kopie maken | |
| Out N (Sequence/Multi Gate pins) | Uitgang N | never „Uit“ (= Off) |
| Then N | Dan N | |
| Branch / Sequence / Print String | Vertakking / Reeks / Tekst printen | |
| Loop Body / Completed / Break | Lusinhoud / Voltooid / Afbreken | |
| Velocity vs Speed | Snelheidsvector vs Snelheid | |
| True / False | Waar / Onwaar | |
| knocked down | neergeschoten / down; Knock Down „Neerschieten“, Get Up „Opstaan“ | |
| extraction / capture point / objective marker | evacuatie / veroveringspunt / doelmarker | |
| dock / float / frame (camera) | vastzetten / zwevend / in beeld brengen | editor |
| set off (trigger) | triggeren; Triggert / Getriggerd door | editor I/O |
| Content browser / Mine | contentbrowser / Van mij | editor |
| cordon / seal | cordon (kader) / afsluiting | |
| camp spot / sniper spot / hold point / avoid zone / preferred route | campplek / sniperplek / houdpunt / mijdzone / voorkeursroute | hints |
| nav area / drop / reach check | gebied, mv. gebieden (navgebied; „{{count}} gebied“, „Navgebied {{id}}“; het gebied) / drop / bereikcontrole | everywhere: navfix, callouts, doctor, health, panels, viewer, server |
| paint / erase (callouts) | penseel / gum | |
| spray design / template / font | ontwerp / sjabloon / lettertype | |
| focus mode / bookmark | focusmodus / bladwijzer | |
| activity log / gag | activiteitenlog / gaggen | |
| bot-minute / choke point | botminuut / chokepoint | |
| claim token / thumbnail | claimtoken / miniatuur | |
| Maintenance (Overview section) | Onderhoud | |
| Security and health | Beveiliging en status | |
| inserted {{what}} words that would need de/het | colon form: „{{what}}: te groot“ | |
| Bot command examples (misc botCommands.lines.*) | stay English | bots read English |
| „before“ where „voor“ could read as „for“ | vóór („Waarschuwing vóór KOS“, „er vóór deze kwamen“) | |
| other English loan participles | gespawnd, gerespawnd, gedefused, geüpdatet | |

## Studio checks, compiler help, recovery (2026-12-06)

| English | Dutch | Note |
|---|---|---|
| bad or repeated id | ongeldige of dubbele id | Studio checks |
| plain punctuation | gewone leestekens | |
| orphaned (pin) | verweesd | |
| recovery copy / draft | herstelkopie / concept | Recover „Herstellen“, Discard „Weggooien“, Untitled „Naamloos“ |
| Unsaved changes (quit dialog) | Niet-opgeslagen wijzigingen; Don't save „Niet opslaan“ | `quitGuard.where.*` with article („de mapeditor“, „een andere pagina“) |
| `studio.check.what.*` | „De functie“, „Het eigen event“, „De macro“, „De struct“ | `nameEachMember` reworded to start with {{what}} |
| deprecated / declaration / body (Pawn) | verouderd / declaratie / body | public, forward, native, const, tag stay |
| run-time error / hidden server / stock maps | runtimefout / verborgen server / standaardmaps | |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar,
tabs, sentences, server.json, Studio nodes, loner_nl.txt. Inflect like any noun; compounds
follow the rules above.

- Career → **Career** (de; name, never „carrière“): „je Career“, „een nieuwe Career“, „de Career-modus“ only where a noun is needed
- Careers (list) → **Careers**
- New career → **Nieuwe Career**
- Home (career tab) → **Start**
- The week / Week → **De week / Week**
- Locker room → **Kleedkamer** (de; the clan's IRC chat; the team's own room, football word)
- Team (tab) → **Team**
- League → **Competitie** (Dutch league word, football and clan scene); table → **stand**
- Web (in-app browser) → **Web**
- Career settings → **Career-instellingen**
- Living world → **Levende wereld**; Focused / Lively / Full → Gefocust / Levendig / Vol
- Custom world → **Eigen wereld** (badge: EIGEN)
- clan → **clan** (de, mv. clans; never club/gilde)
- clan tag → **clantag** (de)
- clan fund → **clankas** (de); chip in → bijleggen / inleggen
- night → **avond** (one evening's game; never „nacht“): matchavond, scrimavond, cupavond, tryoutavond
- match night → **matchavond**
- scrim → **scrim** (de, mv. scrims; glossary)
- rest night / free day → **vrije avond / vrije dag**
- Play it / Watch / Let bots play → **Zelf spelen / Meekijken / Bots laten spelen**
- hidden server → **verborgen server** (glossary)
- Match simulation → **Matchsimulatie**; Quick / Light / Balanced / Full → Snel / Licht / Gebalanceerd / Volledig
- Tryouts → **Tryouts** (de, mv.; what Dutch clans said)
- Transfers → **Transfers** (de transfer)
- roster → **roster** (de, mv. rosters; .lsroster: rosterbestand); sign a player → **vastleggen** („Vastleggen“, football Dutch)
- roster lock → **transferstop** (football word: nobody new can join)
- ringer → **invaller** (de; one-night stand-in); IRC chat lines may say „merc“
- bench → **bank** („op de bank“); the player: wisselspeler
- Captain / Coach (role) → **Captain / Coach**
- caller / in-game leader (IGL) → **caller / in-game leader (IGL)**
- Entry, AWPer, Lurker, Support, Anchor → **kept English** (de entry, de AWPer…)
- morale / form / nerve → **moraal / vorm / zenuwen**; on fire / steady / a bit cold → on fire / stabiel / beetje koud
- Played together (chemistry) → **Samen gespeeld** (concept: op elkaar ingespeeld)
- Scrim reputation → **Scrimreputatie**
- rival / Rival skill → **rivaal (mv. rivalen) / Niveau tegenstanders**; Gentle / Normal / Steep → Mild / Normaal / Pittig
- Consequences → **Gevolgen**; Relaxed / Standard / Hardcore → Relaxed / Standaard / Hardcore
- Pace → **Tempo**; Your own pace / Real time → Eigen tempo / Realtime
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **play-offs / halve finale / finale / stand**
- Weekend cup / Regional cups → **Weekendcup / Regionale cups**
- World Cyber Gathering → **kept**
- Hall of Fame / Legacy / finale → **Hall of Fame / Nalatenschap / slotseizoen** („finale“ is the final match)
- Trophy cabinet / Scoreboards → **Prijzenkast / Scoreboards**
- Gear (era hardware from the fund) → **Hardware** („uitrusting“ is in-game gear)
- Away → **Afwezig**
- Make a player → **Speler maken**
- Co-op / officer → **Co-op / co-leader** (a friend with admin rights in the clan)
- season → **seizoen**
- Practice → **Oefenen** (section name, like „Spelen“)
- Drills → **Oefeningen**
- Dry run → **Droogoefening**
- Practice match / sparring clan → **Oefenmatch / sparringclan**
- Lineup library / Jump throw key → **Lineupbibliotheek / jumpthrowtoets**
- Tactics (tool) → **Tactieken**
- plan / Playbook / Saved throws → **plan / Playbook / Opgeslagen worpen**
- Plan trail → **Planspoor**
- Quick play → **Snel spelen**
- Match reviews / the coach → **Matchanalyses / de coach**; a review → analyse
- Quick bot test → **Snelle bottest**
- test range → **schietbaan**
- Weapon Studio / Class Studio / Skin Studio → **Wapenstudio / Klassenstudio / Skinstudio** (pattern of Wezenstudio)
- Weapons & items → **Wapens & items**
- base weapon → **basiswapen**
- class → **klasse** (mv. klassen)
- power / ability → **kracht / vaardigheid** (an ability fires up to 4 krachten)
- sticker / recolor → **sticker / herkleuren**
- Mode balance / Bot people / Bot chat → **Modusbalans / Botmensen / Botchat**
- AI Conversation → **AI-gesprekken** (glossary; never Chatty bots / Smarter chat)
- Bot voices → **Botstemmen**
- voice pack / pack lines / live lines → **stempakket / pakketzinnen / livezinnen**
- Talk vs type → **Praten of typen**
- Mic spammers → **Micspammers**
- Men and women → **Mannen en vrouwen**
- Memory / Bots remember you → **Geheugen / Bots onthouden je**
- Bot friends → **Botvrienden**
- looks (Photo, Model, Voice) → **Uiterlijk (Foto, Model, Stem)**
- AI & voice (server tab) → **AI & spraak** (glossary)
- Overlay / overlay key → **Overlay / overlaytoets**
- In-game menu → **Menu in het spel** (the numbered menu drawn in the game)
- Phone page / Use on your phone → **Telefoonpagina / Op je telefoon gebruiken**
- borderless window → **randloos venster**
- Share / share card → **Delen / deelkaart**
- Steam Deck controls → **Steam Deck-besturing**
- Locker room memory / Storage / Living world and events (Career settings) → **Kleedkamergeheugen / Opslag / Levende wereld en events**
- Crest & tag (Clan tab) → **Embleem & tag**; crest colors → embleemkleuren
- Watch (night button) → **Meekijken**; Match night / Cup match / Tryout night → **Matchavond / Cupmatch / Tryoutavond**
- forfeit / no-show → **opgegeven / niet komen opdagen**
- transfer file / career file / roster file → **overdrachtsbestand / careerbestand / rosterbestand**
- derby / grudge / bad blood / heated → **derby / vete (tag VETE) / kwaad bloed / verhit**
- cheating claim; Cleared / Not proven / Guilty → **cheatbeschuldiging; Vrijgesproken / Niet bewezen / Schuldig**
- reputation: Shady / Unknown / Respected / Famous → **Louche / Onbekend / Gerespecteerd / Beroemd**
- form Hot / Steady / Cold → **On fire / Stabiel / Koud**; moods -5..5 → Klaar met je, Woedend, Verbitterd, Geïrriteerd, Koeltjes, Neutraal, Prima, Blij, Loyaal, Gaat voor je door het vuur, Familie
- quarterfinal / third-place game / weekend cup → **kwartfinale / wedstrijd om de derde plaats / weekendcup**
- map veto / strike a map → **mapveto / een map wegstrepen**
- off-night (co-op practice that counts) → **trainingsavond**; ready check → **ready check** („Ready“ / „Kan niet vanavond“, as coop final)
- Host / Create / Library (hub) → **Hosten / Maken / Bibliotheek** (confirmed by nav final)
- officer (co-op) → **co-leader**; scrapbook card → **scoreboardkaart** (as the co-op UI shows it); cheating claim → **beschuldiging**
- weapon logic → **wapenlogica** („de logica van {{weapon}}“, pronoun „ze“)
- invalid solid → **ongeldige solid** (mv. solids); triangulate → **trianguleren**
- terrain / sculpt / Walkable brush / Fill holes → **terrein / boetseren / penseel „Beloopbaar“ / „Gaten vullen“**; Make it all walkable → „Alles beloopbaar maken“
- surf ramp / bank / lip / clip layer → **surframp / kantelen, kanteling / platte bovenkant (lip, "Flat top"; as app-04 final) / cliplaag**
- Background pictures (editor View menu) → **Achtergrondafbeeldingen**; portal file → portalbestand
- fence (gamelimits sandbox) → **afscherming**
- mode list groups → Klassiek, Deathmatch, Eén wapen, Zombies, Survival, Beweging, Party, RPG (confirmed: `common:modeGroups.*`)
- Mic spam options (looks/people) → „Volgens persoonlijkheid“ / „Nooit“ / „Muziek“ / „Geluidsfragmenten“
- Skin Studio recolor modes Tint / Hue / Color → **Tint / Kleurtoon / Kleur**; recolor → herkleuren; model slots First person / In hands / On the ground → Eerste persoon / In handen / Op de grond
- Weapon Studio stats: clip / spare ammo / spread / pellets / recoil / reach → **magazijn / reservemunitie / spreiding / pellets / recoil / reikwijdte**; power (bh) → kracht; Fire / Alt fire (triggers) → Vuren / Alternatief vuren; split children → onderdelen; Part only → „Alleen onderdeel“
- Tactics: template and group names stay English where Dutch players say them (Rush, Execute, Split, Default, Fake, Stack, Entry, Mid); site → bombsite in sentences, „site“ in short names; buys Save / Buy anyway → Sparen / Toch kopen
- Jump to / Downloads & features → **Ga naar / Downloads & functies** (confirmed: nav:jump, downloads:page.title)
- game-01 labels quoted in app-06 (confirmed): GMS Shop prices → „Winkelprijzen“, Bots use tactics → „Bots gebruiken tactieken“
- Accessibility / Color vision → **Toegankelijkheid / Kleurenzien**; Export for any server → „Exporteren voor elke server“; chat commands → chatcommando's
- memorial / Graveyard (Hardcore) → **in memoriam / Kerkhof**; Fell (badge) → Gevallen
- off-season → **tussen twee seizoenen** (or „na het seizoen“); never „buitenseizoen“
- tier (A league of your own editor) → **divisie** (de); Tier {{n}} → „Divisie {{n}}“
- Gear shop / PSU → **Hardwarewinkel / voeding**
- Host / Library (hub tabs, in paths „Hosten › Nieuwe server“) → **Hosten / Bibliotheek**; Get maps & more → **Maps & meer halen**
- Map editor 2.0: invalid solid → **ongeldige solid**; Triangulate → **Trianguleren**; Terrain tool → **Terrein** (Maken / Boetseren / Verven, Boetseerpenseel, gum, „Verven op helling“, Afzwakking); Surf ramp → **Surframp**; Texture lights → **Texturelichten**; compile profile → **compileerprofiel**; Sky box → **Skybox**
- Quick bot test / Timings (map editor) → **Snelle bottest / Looptijden**; Weapon test (simulator) → **Wapentest**
- IRC client lines in chat: „* topic gewijzigd: …“, „* {{name}} is vertrokken (…)“ (has quit), „* {{name}} is afwezig (…)“ (sets away), „* {{name}} heet nu …“
- Create (hub, nav section) → **Maken** (confirmed by app-05: „Openen in Maken“, „Bibliotheek › Maps & meer halen“); Effects (nav) → **Effecten**
- named bot / Named bots (People) → **bot met naam / Bots met naam** (never „vaste bot“: „vaste spelers“ are the regulars)
- Practice › Review tab → **Terugblik** (Match reviews stays „Matchanalyses“)
- radar (was overview, Overview tool) → **radar** („Heeft een radar“, „Radar maken“; the key stays „overviewtoets“)
- nav group Content / Yours → **Inhoud / Van jou**
- misc:botCommands.lines.*: phrases orders/nl.ini maps are Dutch („volg mij“, „hou b twee minuten lang“, „alleen pistolen volgende ronde“); the rest stays English
- custom weapon / item (Weapon Studio, game + nodes) → **eigen wapen / eigen item**; custom-weapon event nodes use the prefix „Eigen wapen: …“ („Eigen wapen: Schot gelost“, „Eigen wapen: Treffer“) so they never look like the shipped „Wapen afgevuurd“
- powers (Apply Power, Class/Weapon Studio) → Vertragen, Bevriezen, In brand zetten, Vergiftigen, Markeren (rode gloed), Knockback, Healen, Snelheid, Schild, Schadeboost, Onzichtbaar, Zwaartekracht, Dubbele sprong, Muurklimmen, Jetpack; Strength → Sterkte
- hint spot (Studio hint nodes) → **hintplek**; base spot → basisplek
- Practice in game: Targets / Target drills → **doelwitten / Doelwitoefeningen**; flash check → flashcheck; jump throw → jumpthrow; prefire, retake, execute, lineup stay; Practice mode name → „Oefenen“
- Career in-game Loner-Strike menu (game-01) matches the overlay's menuLines: „Orders“, „Time-out“, „Bots (vast)“, „Houd hier“, „Saven“
- Get ready (night step button) → **Klaarmaken** ("Maak je klaar" only in running sentences); RIVAL tag → **RIVAAL**; won/lost/drawn columns → W / V / G, played → GS
- speech model / order model / live lines voice model (Downloads & features) → **spraakmodel / opdrachtmodel / stemmodel voor livezinnen**; model size labels Base / Small / Big stay English (shared by speech and order pickers); Light / Full → Licht / Volledig
- sample regulars (chat line editor) → **vaste spelers uit de steekproef**
- creature damage classes → Mes, Pistolen, SMG's, Shotguns, Geweren, Sniperrifles, Machinegeweren, Explosies, Vuur, Schok, Kou; flying: roost / flock / volley → hangen (Hangplek) / zwerm / salvo
- Steam Deck Game Mode → **Gamemodus**; back buttons → knoppen op de achterkant
- (top-up) Add existing / adopt servers: Add one you already run = “Bestaande server toevoegen” (shipped label, also nav); Remove from this computer only = “Alleen van deze computer verwijderen”; Look for servers = “Servers zoeken”; Where it runs = “Waar hij draait”
