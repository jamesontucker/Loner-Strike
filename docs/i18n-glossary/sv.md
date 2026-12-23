# Swedish (sv) glossary

AMX Mod X code `sv`. Written for CS 1.6 / CZ players in Sweden (and Swedish-speaking
Finland): the words they use on servers, in clan chats, on Discord and on forums (Fragbite,
SweClockers, the old clan sites). Sweden has one of the biggest CS scenes there is, and its
players keep a lot of English: bot, frag, respawn, headshot, clutch, eco, warmup, and the verbs
campa, rusha, kicka, banna, planta, defusa, spawna. Use those the way they say them, with
Swedish endings (boten, bottar, rusha, rushade), and don't force dictionary Swedish where
nobody says it. Where Swedish software has a settled word (inställningar, mapp, fil,
säkerhetskopia, tillägg) use it.

## Tone

- **„du“, lowercase** (du, din, dig). Loner-Strike talks like a teammate; Swedish software,
  Steam, Discord and every Swedish server say du. „Ni“ reads like a letter from the
  authorities. Same du on the phone panel and in game.
- **Buttons and menu items: infinitive** („Spara“, „Avbryt“, „Byt bana“, „Kicka bot“), as
  Windows, macOS and Steam do in Swedish. **Instructions in sentences: imperative** („Välj en
  bana“, „Tryck på F3“, „Klicka på ”Kontrollera igen””).
- **Descriptions are not orders**: a tooltip that says what a thing does uses the present
  tense („Kickar boten“, „Sparar banan“), not the imperative.
- **Busy labels** (text with a spinner, ending in „…“): present tense, which Swedish UIs read
  as busy: „Sparar…“, „Laddar…“, „Läser…“, „Installerar…“, „Kopierar {{map}}…“, „{{name}}
  startar…“, „Ansluter till {{name}}…“. Never the infinitive („Spara…“ is a menu item).
- **No gendered forms for the user or other players.** Swedish adjectives and participles
  don't mark the person's gender (ensam, säker, välkommen), but pronouns do: never „han/hon“
  for a player or the user; write „spelaren“, „du“, or „hen“ only where unavoidable (prefer a
  rephrase). Welcome: „Välkommen“ (one person), „Välkomna“ (several).
- **Compounds are written together** (särskrivning is the classic error): „botinställningar“,
  „botstil“, „bannamn“, „banbyte“, „serverkonsol“, „spawnskydd“, „rondstart“, „knivrond“.
  Never „bot inställningar“, „server konsol“. Hyphen only with an abbreviation, a digit or a
  name: „HE-granat“, „CT-spawn“, „AWP-rond“, „Steam-ID“, „F3-menyn“, „Loner-Strike-servern“,
  „.nav-fil“, „5v5-match“, and where a compound would misread („nav-fil“ not „navfil“).
- Swedish runs ~10–20% longer than English. On tabs, sidebar items and buttons take the
  shortest common word („Mer“, „Klar“, „Uppdatera“).
- **Typography**: quotes ”…” (the same closing-style curly quote on both sides, as Swedish
  print and Microsoft's Swedish UI do), inner ’…’. Ellipsis „…“ (one character). En dash „–“
  with spaces. Decimal comma („4,2 MB“, „0,5 s“), thousands with a space („16 000“) in prose;
  keep „$16,000“ where the text shows the game's own money. Times „1:45“ (match clock) and
  „14:30“ (clock time). (In this file Swedish examples are cited in „…“ for readability; in the
  app the quotes are ”…”.)
- **Sentence case** everywhere (Swedish never uses English Title Case): „Hitta servrar“, not
  „Hitta Servrar“. Days, months and languages are lowercase („måndag“, „svenska“).
- **UI names inside a sentence go in ”…”** (option, button, tab, page names): „Klicka på
  ”Kontrollera igen””, „finns under ”Inställningar > App”“ (written `&gt;` in markup texts).
  Menu paths as ”A > B”.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s): never add a definite ending or a
  genitive that guesses at them, and never make words agree with them; put a noun in front
  („banan {{map}}“, „spelet {{game}}“, „läget {{mode}}“, „servern {{name}}“) or use a colon
  („Borttaget: {{name}}“). Genitive of a name: avoid („{{name}}s bana“ breaks on names ending
  in s); write „banan för {{name}}“ / „{{name}}: …“.
- **Numbers without a plural key**: no noun that would need a plural after them; use a unit
  („{{n}} s“, „{{n}} MB“) or a colon form („Bottar: {{n}}“).
- `common:listSep` „, “, `listLastSep` „ och “ (no comma before och), `sentenceSep` „. “.
- Units: KB, MB, GB, ms, s („sekunder“ in prose), min, h (hours, compact; „timmar“ in prose),
  d (days, compact; „dagar“ in prose), kHz, Hz, fps.
- Plurals: `_one` and `_other` („1 bot“, „2 bottar“; „1 bana“, „3 banor“; „1 rond“, „3
  ronder“; „1 demo“, „2 demos“; „1 entitet“, „4 entiteter“; „1 fil“, „2 filer“). A `_one` that
  would read „den 1 filen“ drops the number („den enda filen“, „filen“).
- Ordinals: `_ordinal_one` „{{count}}:a“ (1:a, 2:a, 21:a, 22:a) and `_ordinal_other`
  „{{count}}:e“ (3:e, 11:e, 12:e) (CLDR sv). In game RC_PLACE can't pick :a/:e, so it is written „Plats %d“.
- „Lost track of X“: „Tappade bort X.“ / „Kan inte längre följa X.“
- „Couldn't X ({{reason}})“: „Kunde inte X ({{reason}}).“; the reason in parentheses stays as
  the program wrote it.
- „Got it“ = „Uppfattat“; „Done“ = „Klar“ (button) / „Klart“ (state).
- „you“ in general statements: „du“ („du kan“), never „man“ for the user.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, CS 1.6, CZ, Steam, CrossOver, AMX
Mod X, Metamod-P, ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB, E-Bot,
playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`,
`/ready`, `nominate`), cvars, file names, key names in `{{...}}`, MR12/MR15, HLTV, RCON, UPnP,
SteamID, Quake announcer lines (First blood, Headshot, Godlike), CS radio lines and Half-Life
soundtrack names, bot command examples (go b, rush a…), mode names players type.

## Game terms

| English | Swedish | Note |
|---|---|---|
| map | bana, banan, banor, banorna | what Swedish players say; never „mapp“ (= folder in Swedish UIs) and never „karta“; map names never translated. Compounds: banbyte, banlista, bannamn, banrotation, banval. Where a ban- compound misreads („bankunskap“), rephrase: „kunskap om banan“ |
| map maker / mapper | banbyggare | |
| game mode / mode | spelläge / läge (läget, lägen) | „mod“ only for things you install |
| mod | mod, moddar | installed content |
| add-on | tillägg (ett, tillägget, tillägg) | extras on top of any mode |
| round | rond, ronden, ronder | rondstart, rondslut, rondtid, knivrond |
| match | match, matchen, matcher | Match mode: matchläge (5v5) |
| scrim / pick-up game | scrim / mix | |
| warmup | warmup | |
| knife round | knivrond | |
| half-time / overtime | halvtid / övertid | |
| freeze time | freezetime | buy time at round start |
| tactical pause | taktisk paus | |
| captain | kapten | |
| side | sida | |
| draw | oavgjort | |
| bot | bot, boten, bottar, bottarna | botstil, botsvårighet, botchatt |
| bot difficulty | botsvårighet | Lätt / Normal / Svår / Expert |
| personality | personlighet | |
| tilt | tilta, tiltad | |
| learn a map / teach bots a map | lära sig banan / lära bottarna banan | builds the .nav |
| nav / navigation mesh | nav (nav-fil, .nav) / navigationsnät | neuter: ett nav, navet, inget nav, ett annat nav, bot-navet |
| nav area | area, arean, areor, areorna; Nav-area {{id}} | never „yta“ or „område“ for a nav area (yta = brush face) |
| waypoint | waypoint, waypoints | other bot programs' paths |
| hint (map tool) | markering, markeringar | camp/sniper marks for bots |
| team / teammate | lag / lagkamrat | |
| Terrorists / Counter-Terrorists | terrorister / antiterrorister | short: T / CT |
| frag / kill | frag / kill, kills | „Kills“ on scoreboards; verb „döda“; avoid the definite singular „killen“ (= the guy) |
| headshot | headshot (HS) | |
| spawn / respawn | spawn / respawn; spawna / respawna | |
| spawn protection | spawnskydd | |
| knocked down / down (revivable) | nedslagen / ligger nere | never „död“ |
| revive | återuppliva, återupplivning | Revive ≠ Respawn |
| fall (falling, fall height) | fall, falla | „Där bottar föll“ |
| walk (key) | smyga (gå) | |
| buy / buy time / buy menu | köpa / köptid / köpmeny | |
| money | pengar | „$16,000“ stays |
| bomb / bomb site | bomb / bombplats | short: A / B |
| plant / defuse | planta / defusa | „Bomben är plantad“; defuse kit „defusekit“; planter „den som plantar“ (pin: Plantare) |
| hostage | gisslan (en gisslan, gisslan) | rescue: rädda |
| knife | kniv | |
| AWP, Scout, Deagle, HE grenade, flashbang, smoke | AWP, Scout, Deagle, HE-granat, flash, smoke | weapon names as the game shows; „nade“ in chat = granat |
| friendly fire | friendly fire | |
| bunnyhop | bunnyhop, bhop | |
| camp / camper | campa / campare | |
| rush | rusha, rush | |
| eco / clutch | eco / clutch | |
| spray (logo) / spray (bullets) | spray / spraya | |
| wallhack, aimbot, spinbot, triggerbot | wallhack, aimbot, spinbot, triggerbot | |
| crosshair | crosshair | never „hårkors“ |
| unlimited / infinite (ammo, money) | obegränsad ammo, obegränsat med pengar, obegränsade granater | |
| races (Warcraft 3) | raser | the game's own word |
| say (chat command) | skriv /rtv | |
| lobby | lobby | players on a server |
| regular | stammis, stammisar | |
| player slot | plats (spelarplats) | |
| scoreboard | scoreboard | |
| spectator | åskådare | |
| vote / rock the vote | omröstning, rösta / Rock the Vote (rtv) | |
| nominate | nominera | |
| map rotation / next map / map restart | banrotation / nästa bana / omstart av banan | |
| time limit | tidsgräns | |
| kick / ban | kicka / banna; noun kick / ban (en ban, bannet avoided; pl. bans) | |
| mute / gag | muta (röst) / stänga av chatten | |
| slay / slap | slaya / slappa | |
| skin / player model | skin / spelarmodell | |
| HUD / radar / FPS / ping | HUD / radar / FPS / ping | |
| texture pack / sound pack | texturpaket / ljudpaket | |
| round-end music | musik vid rondslut | |
| Quake sounds | Quake-ljud | |
| God mode / noclip | god mode / noclip | |
| AI Conversation | AI-samtal | feature name |
| AI & voice (server tab) | AI & röst | |

## App terms

| English | Swedish | Note |
|---|---|---|
| app | app, appen | |
| game | spel, spelet | |
| your game / my game | ditt spel / mitt spel | |
| phone / phone panel | mobil / mobilpanelen | |
| server / dedicated server | server, servern, servrar / dedikerad server | |
| host / hosting | hosta / hosting | |
| machine (rented box) | maskin | |
| setup / set it up | installation / konfigurera, ställa in; wizard „installationsguide“; „Fullständig installation“ | |
| repair | reparera | |
| build / compile | kompilera | „gick inte att kompilera“ |
| plugin | plugin (ett plugin, pluginet, plugins, pluginen) | |
| settings | inställningar | |
| admin / moderator / owner / VIP | admin / moderator / ägare / VIP | |
| role | roll | |
| backup / restore | säkerhetskopia, säkerhetskopiera / återställa | |
| defaults / original | standard / original | |
| editor | editor (baneditorn) | |
| node / pin / wire | nod, noder / stift, stiftet, stift / koppling | Studio graphs |
| entity | entitet, entiteten, entiteter | |
| brush | brush, brushen, brushar | mappers keep English |
| update | uppdatering, uppdatera | |
| install / reinstall | installera / installera om | |
| download | ladda ner, nedladdning | |
| folder / file / log | mapp / fil / logg | |
| token | token | |
| AI agent | AI-agent | |
| port / router / firewall | port / router / brandvägg | |
| relay | relä | |
| console | konsol | |
| favorite | favorit | |
| hidden | dold | |
| built in | inbyggd | |
| card (tile in a grid) | kort | community cover card: omslagskort |
| Show in folder | Visa i mappen | |
| pack | paket | map pack: banpaket |
| remix | remix | |
| preset | förinställning | |

## Page names (keep identical everywhere)

| English | Swedish |
|---|---|
| Play | Spela |
| Bots | Bottar |
| Rules | Regler |
| Fun / Fun & effects | Kul / Kul & effekter |
| Add-ons | Tillägg |
| Rotation & extras | Rotation & extra |
| Players | Spelare |
| Moderation | Moderering |
| Stats | Statistik |
| Admins | Admins |
| Welcome page | Välkomstsida |
| Play with friends | Spela med vänner |
| Find servers | Hitta servrar |
| Maps | Banor |
| Mods | Moddar |
| Skins & models | Skins & modeller |
| Sounds | Ljud |
| Get more | Skaffa mer |
| Servers | Servrar |
| Tools | Verktyg |
| Settings | Inställningar |
| Health (server tab) | Hälsa |
| Overview (server tab) | Översikt |

## UI verbs

| English | Swedish |
|---|---|
| Save / Cancel / Close / Back / OK | Spara / Avbryt / Stäng / Tillbaka / OK |
| Try again / Retry | Försök igen |
| Undo / Redo | Ångra / Gör om |
| Add / Remove / Delete | Lägg till / Ta bort / Radera |
| Install / Reinstall / Update | Installera / Installera om / Uppdatera |
| Start / Restart / Stop | Starta / Starta om / Stoppa |
| Switch / Change | Byt / Ändra |
| Copy / Rename / Edit | Kopiera / Byt namn / Redigera |
| Search / Show / Hide | Sök / Visa / Dölj |
| Pick / Choose | Välj |
| Look again / Check again | Sök igen / Kontrollera igen |
| Got it / Done | Uppfattat / Klar |
| Dismiss | Stäng |
| Forget | Glöm |
| Reset / Refresh | Återställ / Uppdatera |

## Keys

Ctrl, Cmd, Skift, Alt, Delete, Backsteg, Enter, Esc, Mellanslag, Tab, Insert, Home, End, Page
Up, Page Down, Caps Lock, Pause; Upp/Ner/Vänster/Höger (piltangenter); Vänster musknapp, Höger
musknapp, Mittenknapp, Mus 4/5, Mushjul upp/ner, Num Enter, Num {{key}} (numeriska
tangentbordet). In sentences: „Ctrl+Z ångrar“, „håll Skift“.

## Setting option labels (game file `loner_sv.txt`, GMS_*; quoted in rules notes)

| English | Swedish |
|---|---|
| Fixed / Fill server / Per human (bot_quota_mode) | Fast / Fyll servern / Per människa |
| Normal / Minimal / Radio / Off (bot_chatter) | Normal / Minimal / Radio / Av |
| Friendly / Normal / Toxic (lobby mood) | Vänlig / Normal / Toxisk |
| Closet / Mixed / Rage (hack level) | Closet / Blandat / Rage |
| Plain / Mild / Normal / Strong / Exaggerated (personality) | Neutral / Mild / Normal / Stark / Överdriven |
| Rarely / Their own way / Mostly / Always (obey) | Sällan / På sitt eget sätt / Oftast / Alltid |
| Players vote / Next on the list / Random from the list | Spelarna röstar / Nästa i listan / Slumpad från listan |
| Bots can be rude | Bottar får vara otrevliga |
| Bots answer you | Bottar svarar dig |
| Welcome screen | Välkomstskärm |
| None / Remove / Random | Ingen / Ta bort / Slumpad |
| On / Off | På / Av |

## Server hosting terms

| English | Swedish | Note |
|---|---|---|
| join (a server) | ansluta; button „Anslut“ | roles: „Gå med som moderator“ |
| join password / console password | anslutningslösenord / konsollösenord | RCON stays |
| Who can join / Your server | Vem som får ansluta / Din server | |
| Anyone with the address / Listed on Steam | Alla med adressen / Listad på Steam | |
| Player slots | Spelarplatser | |
| Shared control | Delad kontroll | |
| this computer | den här datorn; „datorn där Loner-Strike körs“ | |
| Wipe and rebuild | Rensa och bygg om | busy: „Bygger om {{name}}…“ |
| Valve's server files | Valves serverfiler | |
| bot brain | bothjärna | |
| tick rate | tickrate | |
| start options | startalternativ | |
| Public address | Offentlig adress | |
| crash | krasch, krascha | |
| fast downloads (FastDL) | snabba nedladdningar (FastDL) | mirror: spegel |
| service | tjänst | |
| SSH key / fingerprint | SSH-nyckel / fingeravtryck | |
| provider / plan | leverantör / abonnemang | |
| away (AFK) players | AFK-spelare | |
| Daily restart | Daglig omstart | |
| invite | inbjudan, bjuda in | cancel: „Dra tillbaka inbjudan“ |
| take away access | ta bort åtkomst | |
| report (/report) | anmälan, anmäla | simulation report: rapport |
| chat log | chattlogg | |
| swear filter / star it out | svordomsfilter / stjärna ut | |
| ban for good / timed ban | banna permanent / tidsbegränsad ban | |
| player history | spelarhistorik | |
| stats & ranks | statistik & rankningar | K/D, HS stay |
| claim / unclaim | göra anspråk på / släppa anspråket | |
| supporter (VIP) | supporter, supporters (never „supportrar“) | honor supporters = „ge supporters deras VIP“, „låta den gälla“ (never „hylla“) |
| application (moderator) | ansökan | |
| VIP perks / spawn gear | VIP-förmåner / spawnutrustning | |
| abilities | förmågor | dubbelhopp, änterhake, noclip, god mode |
| Spectators & demos | Åskådare & demos | |
| delay / broadcast (HLTV) | fördröjning / sändning | |
| Find servers tabs | Internet / Favoriter / Historik / LAN | |
| Maintenance | Underhåll | |
| CrossOver bottle | CrossOver-flaska (bottle) | |
| Applications (Mac folder) | ”Program” | |
| hidden server | dold server | |
| put back (files) | lägga tillbaka | |

## Map editor (editor)

| English | Swedish | Note |
|---|---|---|
| pick / selection | välja / markering | „Markera något först.“ |
| world brush / brush entity / point entity | world-brush / brush-entitet / punktentitet | |
| face | yta, ytor | |
| texture / WAD | textur / WAD | |
| texture lock / scale lock | texturlås / skallås | |
| compile | kompilera | |
| Playtest / Publish | Speltesta / Publicera | |
| leak / pointfile | läcka / pointfile | |
| cordon | cordon | |
| Outline / Inspect / Checks / History | Översikt / Inspektör / Kontroller / Historik | dock tabs |
| frame (camera) | rama in | |
| pane / view | vy | Top / Front / Side: Ovanifrån / Framifrån / Sidan |
| dock / float | docka / flyta | |
| snap (to grid) | fästa (mot rutnätet) | |
| hollow / carve / merge / clip | Urholka / Karva ut / Slå ihop / Klipp | |
| Transform | transform (en, transformen) | |
| right-drag / left-drag | högerdra / vänsterdra | |
| button (map entity) | knapp | |
| key / value (entity) | nyckel / värde | keyboard key: tangent |
| tools: Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure, Hint | Markera, Flytta, Rotera, Skala, Vertex, Låda, Klipp, Entitet, Textur, Mät, Markering | |
| orbit / pan | kretsa / panorera | |
| wireframe / collision | trådram / kollision | |
| unit (map) | enhet, enheter | „32 enheter“ |
| grid | rutnät | |

## Tools and Game Mode Studio

| English | Swedish | Note |
|---|---|---|
| Map editor / Map doctor / Map simulator / Map viewer | Baneditor / Bandoktor / Bansimulator / Banvisare | |
| Bot people / Textures & models | Botfolk / Texturer & modeller | |
| Studios / Test & fix / Map extras / Watch / Customize / Share | (English for now) / Dela | tool groups, renamed in 1.2, the new ones not translated yet |
| recording / bot thoughts / trace | inspelning / bottankar / spårning | |
| History & restore | Historik & återställning | |
| node / pin / wire | nod / stift / koppling | |
| graph | graf | |
| flow (pins) | flöde | |
| event / Event Graph | händelse / Event Graph | |
| Function / Pure Function / Macro | Funktion / Ren funktion / Makro | |
| variable / struct / enum / array / map (collection) | variabel / struct / enum / array / map | |
| data table / track / key (keyframe) | datatabell / spår / nyckelruta | |
| snippet / library | snutt / bibliotek | |
| Quick check / Full check | Snabbkontroll / Full kontroll | |
| Test run / breakpoint | Testkörning / brytpunkt | |
| map marker / map kit | banmarkör / bankit | |
| reroute point / comment / canvas / minimap | omdirigeringspunkt / kommentar / arbetsyta / minikarta | |
| True / False | Sant / Falskt | |

Node titles: events „Rond startad“, „Spelare dödad“; actions object + infinitive („Ge vapen“,
„Sätt hälsa“, „Avsluta rond“, „Byt bana“); Get X „Hämta X“, Set X „Sätt X“; checks „Är bot“,
„Har perk“. Short labels keep THAT node's sense (Round = avrunda vs rond; Volume = volym
(ljud) vs volym (zon); Pitch = tonhöjd (sound) vs pitch (angle); Dot = skalärprodukt; Item =
element (array) vs föremål/item (game)).

## Feature names (from feature-names.md)

| English | Swedish |
|---|---|
| Game Mode Studio / Studio | Spellägesstudio(n) / Studio(n) |
| Creature Studio / Plugin Studio | Varelsestudio / Pluginstudio |
| Game Mode Menu (in game) | lägesmenyn (never the English name in sentences) |
| Tools | Verktyg |
| Map viewer / Radar maker / Spray maker / Nav fixer | Banvisare / Radarskapare / Sprayskapare / Navfixare |
| Callouts | **Callouts** (kept) |
| Crosshair & config | **Crosshair & config** (kept) |
| Replay (tool) | Repris |
| Demo / Demos | **demo / demos** (kept) |
| Timeline / Custom Event | Tidslinje / Egen händelse |
| Community | **Community** (kept) |
| Add-ons / Presets / Kit / Badges | Tillägg / Förinställningar / **kit** (kept) / Märken |

Kept in English, and why: Swedish CS players say „callouts“, „crosshair“, „config“, „demo“
(SAOL has demo and kit); „community“ is the normal Swedish gaming word
(„gemenskap“ reads like a church). Repris is the Swedish everyday word for a replay (TV,
sports).

Mode names: translated Klassiskt, Alla mot alla, Knivarena, Bara pistoler, Bara Deagle, Bara
AWP, Granatkrig, Kurragömma, Sista striden; kept Deathmatch, Gun Game, Zombie Plague, Zombie
Escape, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam,
SuperHero, Battle Royale, Scoutz & Knivez, Racing, Match (5v5), Duos, Squads.

## In game (loner_sv.txt)

| English | Swedish | Note |
|---|---|---|
| Game Mode (chat tag) / quick actions | Spelläge / snabbval | F3 / F4 |
| warden / guard / prisoner / rebel | warden / vakt / fånge / rebell | Jailbreak |
| freeday / freekill / last request | freeday / freekill / last request (LR) | |
| wave / cleared | våg / klarad | |
| down / out | NERE / ute | |
| power-ups | power-ups | |
| crate / supply drop | låda / förrådsdropp | |
| zone / safe zone | zon / säker zon | |
| squad | squad | |
| rarity: Common … Legendary | Vanlig, Ovanlig, Sällsynt, Episk, Legendarisk | |
| compass | N, NO, O, SO, S, SV, V, NV | |
| healing items: bandage, medkit, energy drink | bandage, medkit, energidryck | |
| report | anmälan | |
| vote kick / vote ban | röstkick / röstban | |
| race place | „Plats %d“ (RC_PLACE) | |
| seconds | „5 s“, „0,5 s“; minutes „10 min“ | |
| Bytes | å ä ö are 2 bytes each; keep chat lines short | |

## Settled while translating (2026-12-05)

App and tools:
- „bana“ compounds that misread (bankunskap = banking): write „kunskap om banan“ (map
  knowledge), never „bankunskap“. Fine: banbyte, banlista, banrotation, bannamn, banfil, banbild.
- „Kul“ (Fun page) is never a compound head: „kul-“ reads as „bullet“ (kulspruta). Write
  „inställningar för kul“, „Fun-banor“ (fun maps).
- selection (editor): avoid the noun „markering“ (that is a bot hint); write „det markerade“;
  Pick (button) = Markera. Map hints = banmarkeringar.
- Content browser / drawer = innehållsbläddrare / innehållslåda; key set = tangentuppsättning;
  leak line = läcklinje; Paste special = Klistra in special; set off / set off by = utlösa /
  Utlöses av; component / mode kit = komponent / lägeskit; Map advice = Banråd.
- face sheet: Shift/Scale/Turn/Fit/Align/Justify = Förskjut/Skala/Vrid/Anpassa/Rikta/Justera.
- Teach bots (button) = „Lär bottarna banan“; Learn this map (bots) = „Lär bottarna banan“.
- Bot style names (games, GMS_GM_BOTSTYLE_V): Original, Nybörjarlobby, Pubserver, Blandad lobby,
  LAN-party, Matchmaking, Veteraner, Gamlingar, Fokuserade (Locked in), Gudar, Hackare.
- Presets: Kompetitiv 5v5, Arkadkaos, Sniperduell, Knivfight på månen, Zombienatt, Surfsession,
  Lugn träning.
- Option „Radio only“ (bot_chatter) = „Bara radio“; „Their own way“ = „På sitt eget sätt“.
- map simulator: bot-minute = botminut; fall height „fall på upp till {{drop}} enheter“; deaths =
  „dödsfall“ (never „döda“ as a noun count); choke point = flaskhals.
- AMX Mod X plugin terms native, forward, stock stay; debug mode = felsökningsläge.
- invite message to friends: „Kom och spela {{game}} med mig.“
- Game's own menu names stay English in quotes: ”New Game”, ”Find Servers”, ”LAN”.
- Windows/macOS paths in Swedish: ”Inställningar > Nätverk och Internet”, ”Privat nätverk”,
  ”Systeminställningar > Integritet och säkerhet > Mikrofon”, Utforskaren, papperskorgen.

Game Mode Studio nodes (studio/nodes.json):
- Stock phrases: „Kör den här noden.“ / „Fortsätter när den är klar.“ / „Lämna tomt för att
  använda inställningen.“ / „En koppling till stiftet med samma namn används i stället.“ /
  „Behöver en koppling.“ / „Valfritt.“ / „Välj en:“ / „På eller av.“ / „X: en entitet (en sak
  på banan).“
- Pins: Then Sedan, True/False Sant/Falskt, Each Varje gång, Done Klar, Result Resultat, Value
  Värde, Condition Villkor, Victim/Attacker Offer/Angripare, Planter/Defuser Plantare/Defusare,
  Velocity Hastighetsvektor (Speed Hastighet).
- Titles: getters „X Of“ = „Spelarens X“; Branch Förgrening, Compare Jämför, Math Räkna, Delay
  Fördröjning, Repeat Upprepa, Sequence Sekvens, For Each Player För varje spelare, For/While
  Loop For-loop/While-loop, Call {{name}} Anropa {{name}}, Custom Event Egen händelse, Out {{n}}
  Utgång {{n}}, On Tick Varje tick.
- capture point = erövringspunkt; extraction = evakuering; supply drop = förrådsdropp; mystery
  box, perk, turret stay („turret, turreten, turrets“); Item = Element (arrays) / Föremål (game).

In game (loner_sv.txt):
- Jailbreak: warden, freeday, freekill (freekilla), last request (LR), warday stay; kill on sight
  = „skjuts på sikt“ (KOS stays in HUD); armory = vapenförrådet, control room = kontrollrummet,
  vent = ventil; Simon Says = „Simon säger“ (JB_SIMON_* start with exactly that), Red light, green
  light = „Rött ljus, grönt ljus“, hide and seek = „Kurragömma“, dodgeball = „Dödsboll (HE)“, gun
  toss = „Vapenkast“, shot for shot = „Skott för skott“, Russian roulette = „Rysk roulette“.
- Last Stand = Sista striden; armory/counter/supplies = vapenförråd / disk / förnödenheter;
  power-ups: Full påfyllning, Dubbel lön, One-hit kills, Flyganfall; down/out = NERE / ute.
- Match: „Värden“ (the host, sentence subject), LIVE stays, gl hf = „Lycka till och ha kul“.
- RC_PLACE = „plats %d“ (works in „%s gick i mål på plats 3“ and „I mål: plats 3“).
- Units in values: „5 s“, „0,5 s“, „1,5x“, „10 min“.

## Settled by the validation (2026-12-05)

- Word order: no English „fronted phrase, imperative“. Write „Öppna X i Counter-Strike“, „Kör du
  Parallels använder du …“, „Vill du titta öppnar du …“, „Använd X för att …“; „annars kan du …“.
- Set it up (install Loner-Strike) = „Installera“ (never bare „Ställ in“, it also means cancel).
- Lost track of X = „Kan inte längre följa X.“ Go in (updates) = „installeras“; new version
  „börjar användas“. Brings back (respawn) = „respawnar“ / „återupplivar“, never „tar tillbaka“.
- Vote for (rtv) = „rösta fram“ (never „rösta om“ = re-vote); vote out = „röstas ut“.
- Solid (not see-through) = „ogenomskinlig“ (radar, crosshair), paint/spray „täckande“; never
  „heltäckande“. Medium (size) = „Medel“. Old-timer = „Gamling“. pub = „pubserver“.
- Take out (lines, plugins) = „Ta bort“, „Borttaget.“ Toasts in neuter: „Tillagt.“, „Återställt.“
- Esc in key hints = „Esc avbryter“; F = „F riktar vyn mot den“. Console key = „§“ („tangenten §
  under Esc“) on Swedish keyboards.
- snipers (weapon class) = „snipers“; deaths in chat = „deaths“ (K/D); salute = „göra honnör“;
  grappling hook = „änterhake“ everywhere; overrun (base) = „basen faller/föll“.
- The game's own menu: „Options“ in quotes („under ”Options” i spelet“).
- Overview / radar picture = „översikt“ (never „overview“, never „karta“).
- Studio: wildcard pin type Anything = „Vad som helst“ (Valfritt = Optional); Holds = „Värdetyp“;
  Set Timer by = „Sätt timer med …“; Looping = „Upprepas“; Arrays = „Arrayer“; Handle = „handtag“
  (kept); Strip Weapons = „Avväpna“; Player About To Be Hurt = „Innan spelare skadas“; Drunk View =
  „Berusad vy“; Launch Up = „Slunga upp“; Log Line = „Skriv till logg“; Vote Count = „Antal
  röster“; Idle For = „Tid stilla“; event titles past tense („Laddade om“, „Bomb exploderade“).
- Selection everywhere (editor, Studio, tools) = „det markerade“; Hold point = „Försvarsplats“;
  Avoid zone = „Zon att undvika“; Duck (hint) = „Duckning“.
- Inserted names never take an article or agreement: „Namnet {{from}} var upptaget“, „En nyare
  version av {{name}}“, „Ändrat: {{name}}“, „Läget ”{{name}}” är ditt nu“.

## Studio checks, compiler help, recovery (2026-12-06)

| English | Swedish | Note |
|---|---|---|
| bad or repeated id | ogiltigt eller upprepat id | Studio checks |
| plain punctuation | vanliga skiljetecken | |
| orphaned (pin) | föräldralös | |
| recovery copy / draft | återställningskopia / utkast | Recover „Återställ“, Discard „Släng“, Untitled „Namnlös“ |
| Unsaved changes (quit dialog) | Osparade ändringar; Don't save „Spara inte“ | `quitGuard.where.*` definite („baneditorn“, „Spellägesstudion“, „en annan sida“) |
| `studio.check.what.*` | „Funktionen“, „Den egna händelsen“, „Makrot“, „Structen“ | `nameEachMember` reworded to start with {{what}} |
| deprecated / declaration / body / tag (Pawn) | föråldrat / deklaration / kropp / tagg | public = publik; forward, native, const stay |
| run-time error / stock maps / debugger | körningsfel / standardbanor / felsökare | |
| map marker kind path | väg | as inspector „En väg“ |

## 2.0 terms

- Career stays „Career“ (name); where grammar needs a noun: „Career-läget“, „din Career“, „en ny Career“; list „Careers“ = „Dina Careers“.
- clan = klan, klanen, klaner; clan tag = klantagg; clan fund = klankassa(n); roster = trupp(en); roster lock = trupplåsning („trupperna låses efter vecka {{week}}“).
- night = kväll: matchkväll, scrimkväll, cupkväll, vilokväll (rest night), träningskväll (off-night, a practice night that counts; never vilokväll), provspelskväll.
- Play it / Watch / Let bots play = „Spela“ / „Titta“ / „Låt bottarna spela“; hidden server = dold server.
- Locker room = Omklädningsrummet (page name, capitalised); Locker room memory = „Omklädningsrummets minne“ (never „Minnen från omklädningsrummet“); From the Locker room = „Från omklädningsrummet“.
- Home / Week / Team / League / Web = Hem / Veckan / Laget / Ligan / Webb.
- Tryouts = Provspel; Transfers = Övergångar; transfer window = transferfönster; ringer = inhoppare; bench = bänken (avbytare).
- Captain / Coach = Kapten / Coach; the coach (reviewer) = coachen; caller = caller (callar); IGL stays; positions Entry, AWPer, Lurker, Support, Anchor stay.
- morale / form / nerve = moral / form / nerver; form hot/steady/cold = het / stabil / kall; tired = trött.
- Played together = Spelat ihop; Scrim reputation = Scrimrykte; rival = rival; derby night = derbykväll.
- Match simulation = Matchsimulering (Snabb / Lätt / Balanserad / Full); league report = ligarapport.
- playoffs / semifinal / final / table = slutspel / semifinal / final / tabellen; Weekend cup = helgcup; regional cup = regional cup.
- Consequences = Konsekvenser (Avslappnat / Standard / Hardcore); Pace = Tempo (Eget tempo / Realtid); Rival skill = Rivalernas nivå (Mild / Normal / Tuff).
- Living world = Levande värld (Fokuserad / Livlig / Full); Custom world = Egen värld.
- Hall of Fame stays; Legacy = Eftermäle; Trophy cabinet = Prisskåp; Scoreboards = Scoreboards; Gear = Utrustning; Away = Borta; Make a player = Skapa en spelare.
- Co-op = co-op; officer = officer; ready check = ready check (kept); Get ready (button) = „Gör dig redo“.
- Practice = Träning; Drills = Övningar; Dry run = Genomgång; Practice match = Träningsmatch; sparring clan = sparringklan.
- Tactics = Taktik; plan = plan; Playbook = Spelbok; Plan trail = Planspår; Quick play = Snabbspel; Match reviews = Matchgenomgångar.
- Weapon / Class / Skin Studio = Vapenstudio / Klasstudio / Skinstudio; class = klass; power / ability = kraft / förmåga; test range = skjutbana.
- Bot voices = Botröster; Mic spammers = Micspammare; Memory = Minne; Bots remember you = Bottar minns dig; Bot friends = Botvänner.
- Overlay = overlay; In-game menu = meny i spelet; Steam Deck controls = Steam Deck-kontroller.
- Talk vs type = „Prata eller skriva“ (Prata / Skriva); Men and women = „Män och kvinnor“; voice pack = röstpaket; pack lines = „repliker från paketet“; live lines = liverepliker; voice model = röstmodell; written lines = skrivna repliker; soundboard = soundboard.
- Grudge (badge, label, HLTV reason) = „agg“ / badge „AGG“ (never revansch = rematch); derby = derby.
- People page (Bot people tool, where bot friends live) = sidan ”Botfolk”; Sounds page = sidan ”Ljud”; Privacy (app settings) = Integritet.
- clan site = klansajt(en) / webbplats; shoutbox, poll = shoutbox, omröstning; hit counter = besöksräknare; clan radio = klanradio.
- sign (a player) = värva; sits out = sitter över; Tonight's five = Kvällens fem; forfeit = walkover; no-show = uteblev.
- Mic-spam stop phrases (”stop the music”, ”turn that off”) are parsed in English: quote them with „(på engelska)“.
- IRC client lines (Locker room, Career IRC; full letters, keep „* “ only where English has it): topic change „* Ämnet ändrades till ”…”“ (same as career:kick.irc.topic); someone sets topic „* {{name}} ändrade ämnet till ”…”“; nick change „* {{name}} heter nu {{name}}|…“; away „* {{name}} är borta: …“; quit „* {{name}} har lämnat IRC (…)“; part „* {{name}} har lämnat #kanal (…)“; mode „* {{name}} sätter mode +m“; netsplit „* netsplit: …“; league admin bot „[{{league}}] …“ (lowercase, stiff).
- More IRC client lines: topic shown on join „Ämnet är ”…”“; join „{{name}} har anslutit“; „Now talking in #x“ = „Pratar nu i #x“; „has joined the clan“ = „{{name}} har gått med i klanen“.
- Chat/IRC voice says „runda“ (as botchat/sv does); UI and help text say „rond“.
- Coach notes: `{{them}}` arrives in English („CTs“/„Ts“): write „motståndarna ({{them}})“.
- cheating claim = fuskanklagelse; verdicts Friad / Inte bevisat / Skyldig; reputation = rykte (Skumt / Okänt / Respekterat / Berömt); rivalry scale Vänskaplig / Rivaler / Het / Ont blod.
- crest = emblem (Clan page „Crest & tag“ = ”Emblem & tagg”); Weekend cup rounds: omgång; quarterfinal = kvartsfinal; prize money = prispengar; entry fee = anmälningsavgift; worn out = slutkörd.
- (app-02) finale (story's last season) = „slutsäsongen“ (never „finalen“, that is the playoff final); Graveyard = Kyrkogården; memorial = minnessida; carry-overs (new career) = „arv“ („Ny Career med arv“); world code / world seed = världskod / världsfrö.
- (app-02) off-season = säsongsuppehåll(et); poaching = värvningsförsök; gear shop = Utrustningsbutik; Living world frequency Few / Normal / Lots = Sällan / Normalt / Ofta.
- (app-02) overlay: borderless window = kantlöst fönster; overlay key = overlaytangent; phone page = mobilsidan; Game feel in matches = Matchkänsla; announcer = speaker.
- (app-02) League editor: tier = nivå (Nivå {{n}}); A league of your own = „En egen liga“; Practice partner = Träningspartner; map pool = banpool; the era's maps = epokens banor.
- (app-02) rivalry (the meter, milestones, plaques) = rivalitet; rival (clan or person) = rival; Rival skill texts say „rivalerna“, not „motståndarna“.
- (app-02) league admin warning in #clan (English „admin: …“): „admin: påminnelse: …“ (lowercase, stiff, full letters); forum verdict posts „Admin: Vi har granskat …“ (formal sentence case).
- (app-04) Terrain tool labels (rust server:editor.terrain.* quotes them): tool/panel „Terräng“ (verktyget ”Terräng”); modes Skapa / Forma / Måla; sculpt brush = pensel („Formpensel“), tools Höj / Sänk / Platta till / Jämna ut / Brus / Gångbar (”the Walkable brush” = penseln ”Gångbar”); paint Pensel / Sudda / Efter lutning; Radie / Styrka / Avtoning; Cellstorlek; piece = bit; ”Skapa terräng”, ”Gör allt gångbart”, ”Måla efter lutning”, ”Visa för brant”, ”Fyll hål” (button ”Fyll {{count}} hål” under ”Inställningar”), ”Sampla om”, heightmap = höjdkarta (”Importera en höjdkarta”); slope = sluttning/lutning; walkable = gångbar.
- (app-04) Ramp tool: tool ”Ramp”, surf ramp = surframp; ”Skapa ramp”, ”Verkställ ändringar”, ”Redigera ramp”, ”Behåll som brushar”, ”Skapa om den”; Path = Väg (Mjuk / Bågar); Pieces (per curve) = Bitar; Flat top (lip) = Platt topp; End caps = Ändlock; Clip layer = Clip-lager; Bank = Dosering; Surf on = Surfa på; joint = fog; Path Z = Väghöjd (Z).
- (app-04) editor: invalid solid = ogiltig brush (”Triangulera ogiltiga brushar”, Triangulate = Triangulera); detail = detail (”Gör till detail”); sky box = skybox (sky = himmel, as shipped); decal = decal(s); texture lights = texturljus; path corners = vägpunkter; compile profile = kompileringsprofil, switch = flagga; Background pictures = Bakgrundsbilder; portal = portal; One undo step = „Ett ångringssteg“.
- (app-04) Quick bot test = Snabbt bottest; Timings = Tider; heat map = värmekarta; hot spot = het punkt; weapon test = vapentest; Time to kill = Tid till kill; Win share = Vinstandel; Test plans = Testa planer; Get maps & more = Skaffa banor & mer; Library (nav) = Bibliotek; Add a folder = Lägg till en mapp; Host (nav) = Hosta.
- (app-06) Game option labels (loner_sv.txt must match): GMS_BOT_LS_PLANS „Bottar använder taktik“; GMS_LST_SHOP_SCALE „Butikspriser“; GMS_GMDM_GUNS „Vapenmeny“. Last Stand armory = vapenförråd(et); Deathmatch gun menu = vapenmenyn.
- (app-06) Custom-weapon event nodes (wpn~*, Weapon Studio logic; must stay clearly apart from shipped „Vapen avfyrat“ / „Projektil träffade“): On Weapon Fire „När vapnet skjuter“; On Weapon Hit „När vapnet träffar“; On Projectile Land „När projektilen landar“ (same „När …“ pattern for the other wpn~on_* events, e.g. On Alt Fire „När sekundärattacken används“, On Weapon Reload „När vapnet laddas om“, On Weapon Kill „När vapnet dödar“). Set Class (cls~set) = „Sätt klass“.
- (app-06) Weapon Studio triggers: Fire = „Skjut“, Alt fire (weapons:trg.secondary, right mouse button) = „Sekundärattack“ (every „alt fire“ in text = sekundärattack); Reload key = „Omladdningstangent“; Use = „Användning“.
- (app-06) Weapon Studio power names (weapons:bh.*, Class Studio shares them): Teleport, Knockback, Självboost, Dragning, Änterhake (grapple), Släpp, Frysning, Nedsaktning, Eld (burn), Gift, Läkning, Lifesteal, Bli en mina, Detonera, Målsökning, Gravitation, Sköld, Spawna en varelse, Zoom, Laddning, Byt läge, Stjäl ammo, Märkning, Skada, Explosion, Avfyra projektiler, Dash, Jetpack, Fart, Osynlighet, Skadeboost, Rustning, Ammo, Dubbelhopp, Väggklättring, Aura, Skrik. power = kraft (Lägg till en kraft).
- (app-06) Weapon Studio words: clip = magasin; spare ammo = reservammo; pellets = hagel; spread = spridning (Laser / Kon / Mönster); fire modes Semi / Auto / Burst / Pump / Bolt (kept); projectile = projektil; split / child = delning, delas / barn; Part only = „Bara del“; fuse = tändrör; goes off = detonerar; logic graph = logikgraf; Weapon logic = Vapenlogik; Custom weapons = Egna vapen; Send to servers = „Skicka till servrar…“; Export for any server = „Exportera för valfri server“.
- (app-06) Skin Studio: sticker = klistermärke (as the Spray maker ships); recolor modes Tona / Nyans / Färg (Tint / Hue / Color); slots Förstaperson / I händerna / På marken / Spelarmodell; Mirror = Spegelvänd; Put in my game = „Lägg in i mitt spel“; Take off (server) = „Ta av“.
- (app-06) Tactics: saved throws = sparade kast; stop = stopp; spot (after the plant) = plats; After the plant = „Efter planten“; gun rounds = köpronder; broke = pank; template plan names typed in chat: Rush, Execute, Split, Default, Fake, Kontakt, Pick sen kör, Ecorush, Anti-eco, Planta och håll, 2-1-2, 3-2, Stack, Pusha och backa, Håll och retake, Ecostack, Tom plan; new plan = „Ny plan“.
- (app-06) Tools groups: Studios = Studior; Test & fix = Testa & fixa; Map extras = Banextra; Watch = Titta; Customize = Anpassa. Create (nav hub) = Skapa; Jump to = „Gå till“ (the editor's shipped Go to label); Notifications = aviseringar (macOS „Notiser“, „Notiscenter“).
- (botchat-01) Jailbreak bot chat: the warden bot uses the game's order names (loner_sv.txt): „stanna i cellerna“, „stå kvar där ni e“, „följ mej“, „gå till ringen“, „spring till ringen“, „boxning“, „simon säger“, „rött ljus grönt ljus“, „den som reagerar sist åker ut“, „kurragömma“, „ställ er på rad“ (sv.ini maps it); sv.ini maps „följ mej“, „ställ er på rad“ and „kurragömma“; the jail-only orders it doesn't map (open the cells, simon says) stay English when a player must type them („du sa inte simon says“); kos, freekill, freeday, last request / lr, warden stay.
- (botchat-01) chat words: trade (kill back) = tradea („ja tradear dej“); drop = droppa / droppen (never „dropp“); bodyguard = livvakt; unfriended = „borttagen“; gather / pug stay; elder bot jobs „pensionerad …“, „har 5 barnbarn“ (gender-neutral).
- (app-05/game-01) Game option values (the game-01 strings are the source; app rules notes quote them exactly): GM_BOTVOICE_TALK „Prata eller skriva“ = Alltid skriva / Mest skriva / Prata ibland / Som på en pub / Mest prata / Alltid prata; GM_MICSPAM „Micspammare“ Av / På; GM_MICSPAM_BOTS „Hur många bottar“ = Sällsynt / Några / Många; GM_MICSPAM_RATE „Hur ofta de spelar“ = Då och då / Ofta / Hela tiden; GM_MICSPAM_MUSIC „Musik i micen“; GM_MICSPAM_SOUNDS „Ljudspam“; BOT_LS_PLANS „Bottar använder taktik“ = Aldrig / Ibland / Alltid; GM_TRAIL „Planspår“; GM_MEMORY „Bottar minns dig“.
- (app-05/game-01) More game option values: BB_UNLOCKS „Upplåsning av vapen & klasser“ = Klassiskt / Snabbare / Allt öppet; GM_BOTBUILD_PER_BASE „Bottar per bas“ = Ingen gräns / 2 / 3 / 4; LS_AMMO_SCARCE „Ammo“ = Knapp / Normal; HNS_REMOVEDOORS „Banans dörrar“ = Borttagna / Kvar; HNS_FOOTSTEPS „Tysta fotsteg“ = Ingen / Gömmarna / Sökarna / Alla (hider = gömmare, seeker = sökare); SH_SAVEXP „Spara XP“ = Sparas / Bara den här banan; LST_ALIVE_MAX „Fiender samtidigt“ = Auto / …; BR_DROPIN „Start“ = Hoppa in från himlen / På marken; ZP_NVISION_ZOMBIE „Mörkerseende för zombier“ = Automatiskt på / I inventariet / Inget; DEATHRUN_LIFESYSTEM „Extraliv“ (shipped); ammo pack = ammopaket; KZ run = run (ett run, pro run).
- (app-05) Practice: Review (drill page) = Uppföljning; session = pass; lineup kept („lineupen“, Lineupbibliotek); grenade path = kastlinje; Rethrow = „Kasta igen“; Flash check = Flashkoll; Era demos = Epokens demos; Book = Spelbok; units = enheter; throws Ståkast / Hukkast / Hoppkast / Springkast; Jump throw key = Hoppkasttangent; in-game PRAC_M_BUILDER „Bygg en övning här“.
- (app-05) nav: Bot memory page = Botminne (Bottar › Minne); Quick play = Snabbspel; Get maps & more = „Skaffa banor & mer“; group In a game = „Under ett spel“; overview = radar (översikt), overview key = översiktstangenten; Pin / Unpin overlay = Fäst / Lossa; game's video options quoted as ”Options > Video” (game menu stays English); people:named.micspam* = Efter personlighet / Aldrig / Musik / Ljudklipp; Locker room memories (mem.*) are written in the bot's first person („Du … mig“).
- (game-01) Grenade lineup in game text = lineup (en lineup, lineupen, lineups; as app-05), never „uppställning“ (team lineup); the HUD throw words Ståkast / Hukkast / Hoppkast / Springkast; landed X units from the lineup = „%d enheter från lineupen“; Game Mode Menu (PRAC_M_GAMEMENU, F3 menu entry) = Lägesmeny; the F3 Practice drill menu is „övningens meny“; bomb spot (Practice builder) = plantplats (≠ bombplats = site); shooting range in Practice = skjutbana.
- (game-01) PRAC_*EXEC*: „%s som %s“ (plan som T/CT); smoke grenade in setting labels = rökgranat (as the rules notes); ammo pack = ammopaket in new labels; mode groups in the F3 menu = common:modeGroups (Klassiskt, Bara ett vapen, Överlevnad, Rörelse, Fler lägen…); Career calls in game = „Career-calls“; tactics trail = planspår.
- (nodes-01) New Studio events all use the „När …“ pattern (wpn~, cls~, jail~, race~, ze~): „När klassen väljs“, „När en förmåga används“, „När någon blir warden“, „När en order ges“, „När en fånge blir rebell“, „När en freekill sker“, „När last request börjar/är över“, „När cellerna öppnas“, „När racet startar/är slut“, „När en checkpoint passeras“ (≠ shipped „Checkpoint nådd“), „När ett varv är klart“, „När en förare går i mål“, „När en första zombie väljs“, „När någon smittas“, „När flyktvägen öppnas“, „När ZE-ronden är slut“. Other new titles: Bot Say „Bot: Säg“, Apply/Clear/Has Power „Ge kraft“ / „Ta bort krafter“ / „Har kraft“, Use Ability „Använd förmåga“, Reset Ability Cooldown „Återställ förmågans cooldown“ (≠ „Återställ cooldown“), hint spots „Närmaste/Slumpad/Alla markering(ar)“, Give Order „Ge order“; racer = förare; Mark (red glow) = „Märkning (rött sken)“.
- (rust-01) Server messages: Career transfer file = överföringsfil (as app-01/02); the game's fence on a Linux machine (gamelimits) = sandlåda (as servers.json „Spelet i sin sandlåda“); trigger in Weapon/Class Studio = utlösare (passiva utlösare); compile budget rows Brushar / Planes / Clipnodes (kollision) / Ytor / Leaves (synlighet) / Marksurfaces; info_compile_parameters fields stay English in quotes (”Map (BSP)”, ”Brushes (CSG)”); Steam's Verify integrity of game files = ”Verifiera spelfilernas integritet”; Windows hl.exe ”Egenskaper” › ”Kompatibilitet” › ”Kör det här programmet som administratör”, firewall prompt button ”Tillåt” (Windows/Steam labels not yet checked on a Swedish install).
- (top-up) Add existing / adopt servers: Add one you already run = ”Lägg till en som du redan kör” (shipped label, also nav); Remove from this computer only = ”Ta bort bara från den här datorn”; Look for servers = ”Leta efter servrar”; Where it runs = ”Var den körs”
