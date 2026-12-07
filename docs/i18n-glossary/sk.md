# Slovak (sk) glossary

AMX Mod X code: `sk` (file `loner_sk.txt`). Readers: Slovak CS 1.6 / CZ players (old pubs, clan
servers, LAN párty, herne, forums and Discords, YouTube; many also read Czech, but this is Slovak).
Write what they say in game and on forums, not textbook Slovak: lots of English loanwords with
Slovak grammar on top (boti, mapa, kolo, fragy, respawn, kempiť, rushnúť, zabanovať, kicknúť).
Never Czech forms: write ä ô ĺ ŕ ľ ia ie iu, „sa“ not „se“, „ktorý“ not „který“, „ešte“, „teraz“,
„priečinok“ (not složka), „súbor“, „tlačidlo“, „zoznam“, „prázdny“, „zmazať/odstrániť“.

## Tone and typography

- Address the user as **ty** (informal 2nd person singular: ty, tvoj, tebe), lowercase, never „Vy“.
- **No gendered past tense for the user** („uložil si / uložila si“). Use impersonal or passive
  forms: „Uložené“, „Nepodarilo sa uložiť“, „Hotovo“, „Zmazané“, or present/future („Uložíš to v…“).
  Same for other people: player events in game in present tense („%s sa pripája“, „%s hlasuje“), no
  „(a)“ hacks; use a noun or colon form („Rozhodnutie: X“, „autor: X“, „Umlčaný hráč: X“ → better
  „Umlčanie: X“). No „sám/sama“, „istý“, „rád“, „vítaný“ aimed at the user.
- Buttons and menu items: **infinitive**, as Windows/macOS/Steam do in Slovak: „Uložiť“, „Zrušiť“,
  „Zavrieť“, „Hrať“, „Odstrániť“, „Nainštalovať“.
  Instructions inside sentences: imperative ty („Vyber mapu“, „Stlač F3“, „Klikni na…“).
- Busy labels: verbal noun + „…“: „Ukladanie…“, „Načítavanie…“, „Inštalácia…“, „Sťahovanie…“,
  „Kopírovanie…“, „Pripájanie…“, „Kontrola…“, „Odosielanie…“. With a name, colon form:
  „Mazanie: {{name}}…“. Where the code adds „…“ itself (match `busy.*`), don't.
- Quotes: „…“ (inner ‚…‘). Decimal comma (1,5 GB, 44,1 kHz). Space before units (5 min, 12 MB,
  30 %). Thousands with a space in prose (16 000); keep „$16,000“ where the game shows money.
  `common:listSep` ", ", `listLastSep` " a ", `sentenceSep` ". ".
- Sentence case for labels and headings (only the first word capitalized), as Slovak UIs do.
- UI names inside sentences: a page, tab, button or option name never stands bare where Slovak would
  decline it. Quote it („Uložiť“ uloží…, vyber „Ktokoľvek s adresou“) or put a noun before it that
  takes the case (na stránke Hrať, na karte Tvoje, v sekcii „Kto sa môže pripojiť“, tlačidlom „Nový
  plugin“, voľba „Odstrániť“). Menu paths always quoted: v „Nastavenia > Zálohy a predvolené“
  (`&gt;` inside markup texts). A UI tab is „karta“ (Slovak Windows term), never „záložka“ (bookmark).
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}, %s): never decline them and
  don't make adjectives or past-tense verbs agree with them. Add a noun that takes the case (režim
  {{modeName}}, na mape {{map}}, na server {{server}}, hra {{game}}, hráč %s) or use a colon /
  parentheses form („Mazanie: {{name}}…“, „Nahlásenie (%s)“).
- Loner-Strike as a subject: prefer verbs that don't show gender (present tense: „Loner-Strike
  beží“) or „aplikácia Loner-Strike“ when an adjective/participle is needed („aplikácia Loner-Strike
  je zatvorená“). Where that reads badly, Loner-Strike is masculine (like „program“): „Loner-Strike
  nenašiel…“, „Loner-Strike nie je nastavený“. {{game}} with a participle: „hra {{game}} je spustená“.
- "Lost track of X": „Stav X už nie je známy.“ / „Nevieme, ako táto úloha dopadla.“ "Lost touch
  with the compiler": „Kompilátor neodpovedá.“ "Lost contact with Loner-Strike": „Spojenie
  s Loner-Strike sa stratilo.“ "and N more": „a ďalšie: N“.
- Plurals (CLDR, the tool asks for `_one`, `_few`, `_other`): `_one` 1 (1 bot, 1 mapa, 1 kolo),
  `_few` 2-4 (2 boti, 3 mapy, 4 kolá), `_other` 0, 5+ (5 botov, 0 máp, 10 kôl). Few form is
  nominative plural: „2 hráči“, unless a preposition governs another case („pre 2 hráčov“). The
  game file's plural keys follow what the tool lists.
- A number with no plural key never gets a declined noun after it („{{n}} jednotiek“): use the
  colon form („poškodenie: {{damage}}“, „vstavané: {{n}}“) or an abbreviation that fits any number:
  j. (jednotky hry), j./s, s, min, h, d (days), FPS, °, ks.
- Ordinals: `_ordinal_other` only, number + dot („každú {{count}}. vlnu“). `RC_PLACE` = „%d.“
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, map names, console commands, cvars, file names.
- Key names: Slovak keyboards print the English labels (Ctrl, Shift, Alt, Delete/Del, Enter, Esc,
  Tab, Insert, Home, End, Page Up, Page Down, Caps Lock, Backspace, Pause); write „Medzerník“ for
  Space, „Šípka nahor/nadol/doľava/doprava“ for arrows; mouse: „Ľavé tlačidlo myši“, „Pravé tlačidlo
  myši“, „Stredné tlačidlo myši“, „Koliesko nahor/nadol“, „Myš 4/5“; numeric keypad „Num“ („Num
  Enter“, „Num {{key}}“). In sentences: „Ctrl+Z vráti späť“.
- In game: á ä č ď é í ĺ ľ ň ó ô ŕ š ť ú ý ž are 2 bytes in UTF-8; chat lines stop at ~190 bytes
  (~150 letters), toasts 128 bytes, menu page 512. Be concise. Menu ON/OFF „Zap.“/„Vyp.“.

## CS gameplay

| English | Slovensky | Notes |
|---|---|---|
| round | kolo | „kolá“, „5 kôl“; players also say „round“ in chat, use kolo in UI |
| match | zápas | Match mode = Zápas (5v5) |
| map | mapa | máp (gen. pl.); map names untranslated |
| mode / game mode | režim / herný režim | „mód“ only for installed mods |
| mod | mod (módy) | |
| bot | bot | boti (nom. pl.), botov; never „počítač“ |
| bot style | štýl botov | |
| difficulty | obtiažnosť | Easy Ľahká, Normal Normálna, Hard Ťažká, Expert Expert |
| Terrorists / T | Teroristi / T | short T as players write |
| Counter-Terrorists / CT | Protiteroristi / CT | players say CT („cétečka“ only in chat lines) |
| team | tím | side T/CT = strana |
| bomb | bomba / céčko (C4) | „bomba“ in UI, „céčko“ in casual lines |
| plant | položiť (bombu), plantnúť | plant in chat |
| defuse | zneškodniť, defusnúť | defuse kit = defuse kit (kliešte) |
| bomb site | bombsite / plant A | „plant B“, „bombsite A“ |
| hostage | rukojemník | rukojemníci, rukojemníkov |
| frag / kill | frag / zabitie | frag in scores (fragy), zabitie in sentences; verb zabiť |
| death | smrť | deaths column = Smrti |
| headshot | headshot / HS | „hlavička“ in casual lines; „zásah do hlavy“ only in explanations |
| spawn / respawn | spawn / respawn | spawn protection = ochrana na spawne; respawnúť (verb) |
| buy / buy time | nákup / čas na nákup | buy menu = nákupné menu |
| money | peniaze / prachy | peniaze in UI, prachy in casual lines; $16,000 kept |
| freeze time | freezetime | „čas zmrazenia“ in tooltips |
| round time / time limit | čas kola / časový limit | |
| friendly fire | friendly fire (FF) | |
| knife | nôž / kudla | knife round = nožové kolo; Knife arena = Nožová aréna |
| AWP | AWP / awpa | AWP in lists |
| Scout / Deagle | Scout / Deagle | Scoutz & Knivez kept |
| HE / flashbang / smoke | HE / flashka / smoke | in lists: Granát HE, Oslepujúci granát, Dymový granát |
| Kevlar | vesta (Kevlar) | Kevlar + helmet = vesta + helma |
| primary weapons | hlavné zbrane | pistols = pištole |
| bunnyhop / bhop | bhop / bunny hop | |
| camp | kempiť / kemp | camper = kemper |
| rush | rush / rushnúť | „rush B“ kept |
| eco | eco | eco round = eco kolo |
| clutch | clutch | |
| spray (logo) | sprej | spraying bullets = spray / sprejovať |
| warmup | rozohrievka (warmup) | |
| half-time / overtime | polčas (výmena strán) / predĺženie | |
| ready | ready / pripravený | `/ready` kept; status label „Pripravené“ |
| pause / tactical pause | pauza / taktická pauza | |
| scrim | scrim / tréningový zápas | |
| draw | remíza | |
| scoreboard | tabuľka skóre | |
| spectate / spectators | sledovať / diváci (spec) | |
| ping / FPS / HUD | ping / FPS / HUD | |
| crosshair | zameriavač | players also say crosshair |
| radar | radar | |
| AFK / lobby | AFK / lobby | lobby is neuter |
| regular (player) | štamgast | |
| hacker / cheater | cheater / hacker | aimbot, wallhack (WH), spinbot, triggerbot kept |
| God mode / noclip | God mode (nesmrteľnosť) / noclip | never „god mód“ |
| callouts | callouty | |
| rock the vote / rtv | hlasovanie o mape (rtv) | rtm = hlasovanie o režime |
| nominate | nominovať | |
| next map / map restart | ďalšia mapa / reštart mapy | |
| kick / ban / mute | vyhodiť (kick) / zabanovať / umlčať | casual: kicknúť; unban odbanovať; unmute zrušiť umlčanie; in prose „dostane kick“ |
| slay / slap / freeze | zabiť / plesknúť / zmraziť | |
| admin | admin | admini |
| server | server | servery |
| nav / navigation mesh | nav (navigačná sieť) | súbor nav (.nav) |
| waypoint | waypoint | waypointy |
| demo | demo | demá, dém |
| revive | zdvihnúť (BR, down state) | Revive ≠ Respawn |
| scope / sniper | puškohľad / sniperka | |

## Game modes

Classic Klasický · Deathmatch · Free for all Každý sám za seba · Jailbreak · Surf · Racing Preteky ·
Fun Zábava · Last Stand Posledný odpor (in sentences „režim Posledný odpor“) · Battle Royale (Duos
Dvojice, Squads Squady) · Match (5v5) Zápas (5v5) · Knife arena Nožová aréna · Grenade War Granátová
vojna · Pistols Only Len pištole · Deagle Only Len Deagle · AWP Only Len AWP · Hide and Seek
Schovávačka · Kreedz (climb) Kreedz (lezenie) · Gun Game (Teams/Solo) Gun Game (tímy/sólo) · Zombie
modes zombie režimy · kept in English: Gun Game, Scoutz & Knivez, Zombie Plague (Advanced), Zombie
Escape, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero, Warcraft 3, Kreedz, Nemesis,
Survivor, Chameleon. Quake sounds Zvuky z Quaku · Roll the Dice Hod kockou. Example Studio modes
keep their English names (Infection, Gun Game Lite, King of the Hill, One in the Chamber,
Juggernaut, The Quest Giver, Rifle Reward). Jailbreak: veliteľ, väzeň, dozorca, freeday, freekill,
na odstrel (KOS), posledné prianie, Simon hovorí, zbrojnica, velín, warday.

## The app

| English | Slovensky | Notes |
|---|---|---|
| Play (page / button) | Hrať | |
| Rules (page) | Pravidlá | |
| Fun / Fun & effects | Zábava / Zábava a efekty | |
| Add-ons | Doplnky | |
| Mods / mod | Módy / mód | |
| plugin | plugin | pluginy |
| Get more | Získať ďalšie | |
| Community | Komunita | |
| Moderation | Moderovanie | |
| Players / Admins | Hráči / Admini | |
| Servers / server | Servery / server | dedicated = dedikovaný server |
| host / hosting | hostovať / hosting | |
| machine (rented Linux) | stroj | linuxový stroj / linuxový server in running text |
| setup / set it up | inštalácia / nastaviť | Run full setup = Spustiť celú inštaláciu |
| Repair | Opraviť | |
| settings | nastavenia | Settings page = Nastavenia; app preferences = nastavenia aplikácie (never „predvoľby“: that is presets) |
| preset | predvoľba | Presets Predvoľby |
| rotation | rotácia | Rotation & extras = Rotácia a extra (Doplnky is the Add-ons page) |
| Tools | Nástroje | |
| editor / map editor | editor / editor máp | |
| Quick bar | Rýchla lišta | |
| learn a map | naučiť botov mapu | button „Naučiť botov túto mapu“ |
| sprite | sprite | sprity |
| skin / player model | skin / model hráča | |
| texture pack / sound pack | balík textúr / balík zvukov | |
| backup / restore | záloha / obnoviť | |
| defaults | predvolené | Restore defaults = Obnoviť predvolené |
| install / update / download | nainštalovať / aktualizácia, aktualizovať / stiahnuť | |
| folder / file / log | priečinok / súbor / log | |
| role: Owner, Admin, Moderator, VIP | Vlastník, Admin, Moderátor, VIP | |
| phone panel | panel v telefóne | |
| personality | povaha | temper (salty/chill trait) = temperament |
| AI Conversation | AI konverzácia | feature name: „Zapnúť AI konverzáciu“ |
| AI agent | AI agent | |
| port / router / firewall | port / router / firewall | |
| relay | relay (preposielanie) | |
| invite | pozvánka / pozvať | |
| player slots | sloty | |
| Save / Cancel / Close / Back | Uložiť / Zrušiť / Zavrieť / Späť | |
| Undo / Redo | Späť / Znova | toast Undo = Vrátiť |
| Try again | Skúsiť znova | |
| Remove / Delete | Odobrať / Odstrániť | Odstrániť where files are deleted; busy „Mazanie…“ |
| Loading… / Saving… / Working… | Načítavanie… / Ukladanie… / Pracujem… | |
| Dismiss | Zavrieť | |
| Reset / Refresh / Restore | Resetovať / Obnoviť (refresh: Obnoviť zoznam) / Obnoviť | keep reset ≠ restore |
| Rebuild | Prestavba / postaviť znova | bot knowledge: Prepočítať znalosti botov; Restore over X = Prepísať X zálohou (never „obnoviť cez“) |
| Worth a look | Stojí za kontrolu | |
| Likes | lajk / lajky / lajkov | |
| Recording (replay/sim .csv) | záznam | |
| heatmap | heatmapa | |

## Feature names (docs/i18n-glossary/feature-names.md)

Game Mode Studio Štúdio herných režimov (v Štúdiu herných režimov) · Studio Štúdio · Creature Studio
Štúdio tvorov · Plugin Studio Štúdio pluginov · Game Mode Menu Menu režimov · Tools Nástroje · Map
viewer Prehliadač máp · Radar maker Tvorca radaru · Spray maker Tvorca sprejov · Nav fixer Opravár
navu · Callouts Callouty · Crosshair & config Zameriavač a config · Replay Prehrávanie (tool name;
the watched thing is „záznam“) · Demo / Demos demo / demá (tool: Demá) · Timeline Časová os ·
Custom Event Vlastná udalosť · Community Komunita · Add-ons Doplnky · Presets Predvoľby · Kit sada
(defuse kit kept) · Badges Odznaky · Beta **Beta** (kept: Slovak software and players say beta) ·
config kept inside „Zameriavač a config“ (players say config / cfg).

Tools page: Editor máp · Doktor máp · Simulátor máp · Opravár navu · Callouty · Tvorca radaru ·
Zameriavač a config · Ľudia botov · Tvorca sprejov · Prehliadač máp · Prehrávanie · Demá · Textúry
a modely · Prehliadač obsahu; groups (renamed in 1.2, the new ones not translated yet) Studios / Test & fix /
Map extras / Watch / Customize / Zdieľanie (Share).

## Editor and Studio terms

node node (nody, nodu, nodom) · pin pin (piny) · wire kábel · flow tok (flow pins piny toku) · event
udalosť · Event Graph kept · graph graf · canvas plátno · Function Funkcia · Macro Makro · variable
premenná · struct štruktúra · enum enum · array pole · map (collection) mapa (kolekcia) · entity
entita · brush brush (brushe) · face stena · texture textúra · classname classname · WAD WAD ·
prefab prefab · grid mriežka · vertex vrchol · creature tvor (tvory, tvorov) · wave vlna · turret
veža (guľometná veža) · perk perk · loot loot · crate debna · compile kompilovať / kompilácia ·
breakpoint breakpoint · overview overview (radar) · box tool kváder · Hollow Vydlabať · Carve
Vyrezať · Merge Zlúčiť · Clip Rez · Cordon Kordón · Outline Štruktúra · Inspector Inšpektor ·
Snapping Prichytávanie · Texture lock Zámok textúr · dock / float Ukotviť / Uvoľniť · leak line
línia leaku · Visgroups Visgroupy · Prefabs Prefaby · Gameplay Hrateľnosť · Mode kits Sady režimov.

Studio node titles: events past-participle style („Kolo sa začalo“, „Hráč zabitý“, „Hráč sa
spawnol“, „Hráč zranený“); actions infinitives („Plesknúť“, „Respawnúť“, „Umlčať hlas“, „Zmeniť
nastavenie“ for Set Cvar, Bot/Tvor/NPC: „Ísť k“, „Držať pozíciu“, „Sledovať“, „Zaútočiť“, „Utiecť
k“, „Zastaviť“); flow: Vetvenie · Sekvencia · Oneskorenie · Opakovať · Odpočet · Urob raz · Urob N× ·
Brána · Cyklus For · Cyklus While · Pre každého hráča · Pre každý (pole) · Získať / Nastaviť
{{name}} · Zostaviť / Rozložiť (Make / Break) · Zavolať funkciu · Negácia (Not). Is-nodes are
questions („Je časovač aktívny“). Pins: Áno/Nie (True/False), Potom, Zakaždým, Hotovo. Help
fragments: „Nechaj prázdne a použije sa nastavenie.“, „Potrebuje kábel.“, „Voliteľné.“
Shared short labels by sense: Volume = Hlasitosť (sound) / Volume (trigger volume); Pitch = Výška
(sound) / Pitch (rotation); Item = Predmet (game item) / Položka (list entry); Times = Násobok;
Round = Zaokrúhliť (math) / Kolo (CS); Clear = Vymazať (action) / Je vidieť (visibility); Dot =
Skalárny súčin (math) / Bodka (shape); Cross = Vektorový súčin (math) / Krížik (shape); By = Podľa /
„Kto zrazil“, „Kto zdvihol“; Viewer = Kto vidí; From/To = Od/Komu (radio), Odkiaľ/Kam (positions);
Tie = Nerozhodne; Normal = Normálny (mode) / Normála (vector).
Radio lines, announcer words and soundtrack names stay English (that's what the game plays).

## Settled while translating

(Add terms here as they get settled; keep the same word everywhere.)

App areas (sidebar): Hrať · Boti · Pravidlá · Efekty · Doplnky · Rotácia a extra · Hráči ·
Moderovanie · Štatistiky · Admini · Uvítacia stránka · Hrať s kamošmi · Hľadať servery · Mapy · Módy
· Skiny a modely · Zvuky · Získať ďalšie · Servery · Nástroje · Nastavenia. Server tabs: Prehľad ·
Kto sa môže pripojiť · Stav (Health) · Web, sťahovanie a Discord · Spoločná správa · Diváci a demá ·
AI a hlas. Visibility: Táto sieť / Ktokoľvek s adresou / V zozname Steamu / Priamo. Heslo
servera · Heslo konzoly · mozog botov · skrytý server.

Bot styles (GMS_GM_BOTSTYLE_V): Pôvodný, Lobby nováčikov, Pub server, Zmiešané lobby, LAN párty,
Matchmaking, Veteráni, Starí harcovníci, Tryhardi (Locked In), Bohovia, Hackeri. Personality
Povaha: Bez povahy / Mierna / Normálna / Silná / Prehnaná. Old-timer = starý harcovník. Quota:
Pevný / Doplniť server / Na hráča. Chatter: Normálne / Minimálne / Len rádio / Vyp. Obey: Zriedka /
Po svojom / Väčšinou / Vždy. Mood: Priateľská / Normálna / Toxická. How blatant (Ako okato): Skryto
/ Zmiešane / Rage. Bots can be rude = Boti môžu byť drzí. Spawn protection = Ochrana na spawne.
Mode rotation: Hráči hlasujú / Ďalší v zozname / Náhodný zo zoznamu. Average Joe = Jožko Mrkvička.
Salty = nasrdený; tilty = tiltujúci; show-off = frajer; chill = pohodár.

Revive: knock-down (BR, kd~ nodes, game) = zdvihnúť („Zdvihnúť“, „Hráč zdvihnutý“, „Kto zdvihol“); the player~down Studio nodes use oživiť („Hráč oživený“, „Kto oživil“) so the two events keep separate titles; Picked Up = Zobraté. Respawn stays respawn.

### Editor, Studio and tools (settled by area)

- Content browser = Prehliadač obsahu
- Content drawer = Zásuvka obsahu
- Mine (content tree) = Moje
- cordon box = rámček (rámčeky, rámčekov)
- Frame (camera to selection) = Zobraziť
- Hints (map hints panel / Hint tool) = Nápovedy / Nápoveda
- Editor menu names = Súbor · Upraviť · Brush · Zobraziť · Výber · Mapa · Nástroje · Pomocník (paths: „Zobraziť > Panely“, „Pomocník > Prehliadka prvej mapy“)
- view names = Pohľad (label) · Zhora · Spredu · Zboku · 3D pohľad
- Editor toolbar tools = Výber · Posun · Otočenie · Mierka · Vrchol · Kváder · Rez · Entita · Textúra · Meranie · Nápoveda
- scale (texture/brush) = mierka
- pane (layout view) = pohľad
- Publish (editor, Community tab, everywhere) = Publikovať / publikovanie / publikované; never „Zverejniť“; in sentences „na karte „Publikovať““
- Playtest = Playtest
- Undo in sentences = „Späť“ (quoted)
- "Pick X first to Y" = „Najprv niečo vyber, potom to môžeš …“ (avoids gendered „aby si mohol“)
- cheat sheet = ťahák
- tube (shape) = rúra
- Function / Macro (Studio Blueprint names, in prose) = Funkcia / Makro (capitalized, like cs)
- snippet = úryvok
- reroute point = bod presmerovania
- Test run = Testovací beh (toolbar „Test“)
- Quick check / Full check = Rýchla kontrola / Úplná kontrola
- Make it mine = Urobiť si vlastný
- My mode (panel) = Môj režim; Details = Podrobnosti; My library = Moja knižnica
- data table = dátová tabuľka; Timeline = Časová os (pl. Časové osi)
- tangent (curve) = dotyčnica
- bookmark (canvas view) = záložka
- Help menu / node help = Pomocník / Pomocník k nodom
- focus mode = režim sústredenia (button „Sústredenie“)
- History & restore = História a obnovenie
- hint kinds = Kemp · Snajperské miesto · Bod obrany · Tlačidlo · Skok · Čupnutie · Zóna, ktorej sa vyhnúť · Preferovaná trasa
- crouch (nav attribute) = Čupnutie; precise = Presný pohyb; no jump = Bez skoku
- drop (nav one-way) = zoskok
- link (nav) = prepojenie / prepojiť; reach check = kontrola dosahu
- tier (creature) = úroveň; enrage = zúrivosť
- wave mix = mix vĺn; lineup = zostava vĺn; pack round = kolo so svorkou
- stand-in (model) = zástupný model
- Recording (Replay) = záznam (also in tools.json)
- Node titles not yet in nodes.json when written (please keep): Aim Point = Bod mierenia, On Tick = Pri ticku

### Studio node catalog (nodes.json)

- X prints what it gives to the server console = Node „X“ vypíše do konzoly servera, čo dáva.
- When a round starts, X runs = Keď sa začne kolo, spustí sa „X“.
- X is read and printed to the server console = prečíta sa „X“ a vypíše sa do konzoly servera
- A wire into the pin of the same name is used instead = Ak do rovnomenného pinu vedie kábel, použije sa ten.
- Goes on when it's done = Pokračuje, keď je hotovo.
- Runs this node = Spustí tento node.
- Pick one: = Vyber jedno:
- and N more (in lists) = a ďalšie (N)
- X: an entity (a thing in the map) = X: entita (vec v mape).
- At entity = Pri entite; At position = Na pozícii; At the entity named = Pri entite s názvom
- Local offset (forward, right, up) = Lokálny posun (dopredu, doprava, nahor)
- Rotation (pitch, yaw, roll) = Otočenie (pitch, yaw, roll); Rotation offset = Posun otočenia
- Spawned / Failed / Success / Moved / Failure reason = Spawnuté / Zlyhalo / Úspech / Posunuté / Dôvod zlyhania
- If the spot is blocked = Ak je miesto zablokované; Retry = Skúšať znova
- component = komponent (masc.)
- Capture point = Bod na obsadenie; Safe zone = Bezpečná zóna; Shrinking zone = Zmenšujúca sa zóna; Damage zone = Zóna poškodenia
- Supply drop = Zhadzovanie zásob (node Supply Drop Landed = Zásoby pristáli); Extraction point = Evakuačný bod; Trap = Pasca
- Upgrade bench = Pracovný stôl na vylepšenia; Perk machine = Automat na perky; Mystery box kept
- Loot container = Kontajner s lootom; Crate = Debna; Tier = Úroveň
- Delay = Oneskorenie; Repeat = Opakovať (pin Each = Zakaždým); Countdown = Odpočet; Times (count) = Koľkokrát
- Do (choice label) = Operácia (math) / Akcia (door etc.)
- Teleport (node) = Teleportovať
- Killer = Kto zabil; Planter = Kto ju položil; Defuser = Kto ju zneškodnil; Capturer = Kto obsadil
- Meeting = Porada; Ejected = Vyhodený
- Reset Components = Resetovať komponenty
- Player About To Be Hurt = Hráč bude zranený; Player Hurt = Hráč zranený; Team Changed = Tím zmenený; Map Started = Mapa sa začala
- Get Transform = Získať transformáciu; Call Function = Zavolať funkciu; Chat Command = Príkaz v chate
- For Each Player/Entity = Pre každého hráča / Pre každú entitu; Arrays > For Each = „Polia > Pre každý“
- Break (loop) = Prerušiť; Only these = Len tieto; Found / None = Nájdené / Nič; Who = Kto; Which = Ktoré
- Team (overrides Who) = Tím (má prednosť pred Kto)
- Players In Radius = Hráči v okruhu; Entities In Radius = Entity v okruhu; Find Entities = Nájsť entity
- Velocity = Rýchlosť; Scale = Mierka; Pay = Odmena; Hit Position = Pozícia zásahu; Hit zone = Zóna zásahu; Hit where = Kam zasiahnutý
- downed = zrazený; finish (a downed player) = doraziť; Revive time = Čas zdvihnutia
- Perks: same names as in game, see „perk names“ below (Odolnosť, Rýchle ruky, Dvojitý zásah, Rýchle zdvihnutie, Ľahké nohy)
- Set Setting (set_cvar) = Zmeniť nastavenie; Glow = žiara (Set Glow = Nastaviť žiaru); Progress Bar = Ukazovateľ priebehu
- Player Modifier = Modifikátor hráča; Times (multiplier) = Násobok; Has it = Má
- Radio sound labels: „Rádio: Go go go“ kept, descriptions translated („Rádio: CT vyhrali“)
- Knock Down = Zraziť; Knocked Down (event) = Hráč zrazený; Get Up = Zdvihnúť; Got Up = Hráč zdvihnutý; Bled Out = Hráč vykrvácal; Is Knocked Down = Je zrazený; Knocked Down On = Zrážanie zapnuté
- By (knock-down) = Kto zrazil / Kto zdvíha / Kto zdvihol
- pickup = pickup (Drop Pickup = Zhodiť pickup; Pickup Taken = Pickup zobratý)
- Mystery box kept; Roll Mystery Box = Zatočiť Mystery boxom; upgrade bench = pracovný stôl
- Say and Choose = Povedať a vybrať; Speaker = Kto hovorí („hovorca“ is a press spokesperson); Line = Riadok; Reply = Odpoveď; Picked = Výber; Timed out = Čas vypršal; Walked away = Odchod
- interactable = interaktívny objekt
- Follow (NPC behavior) = Nasledovať; Stand/Wander/Patrol = Stáť/Potulovať sa/Hliadkovať; Behavior = Správanie
- NPC Look At = NPC: Pozrieť sa na; Target = Cieľ; Prompt = Výzva
- On Hit / On Expired = Pri zásahu / Pri vypršaní; Falloff = Útlm; Trail = Stopa; Bounces = Odrazy; Hitgroup kept
- Healing items: Bandage Obväz, Medkit Lekárnička, Drink Nápoj; How many = Koľko
- Rarity = Vzácnosť; Match HUD = HUD zápasu; Match Feed Line = Riadok feedu zápasu; Kill Feed Line = Riadok kill feedu
- Slap = Plesknúť; Screen Fade = Zafarbenie obrazovky; Screen Shake = Trasenie obrazovky; God Mode / Noclip kept
- Set Visibility = Nastaviť viditeľnosť; See-through = Priehľadný; Light style = štýl svetla
- Kick (node) = Kick (help: „Vyhodí hráča…“, risk „Hráč dostane kick“); Mute Voice = Umlčať hlas; Gag Chat = Umlčať chat; Notify Admins = Upozorniť adminov; Chat To Team = Správa do tímového chatu
- Spawn Prop = Spawnúť prop (propy); Collision = Kolízia; Box = Kváder; Solid = Pevný; Beam = Lúč
- Class (entity) = Trieda; Magazine = Zásobník; Spare = Náhradné
- Status Icon = Stavová ikona; Objective Marker = Značka cieľa; Remove Marker = Odstrániť značku; Seen by = Kto vidí; The wired player = Zapojený hráč
- Set On Fire = Zapáliť; Put Out Fire = Uhasiť; Lit by = Kto zapálil; Trail = Stopa; On (trail) = Na kom; Effect Burst = Efekt
- Swap Places = Vymeniť miesta; Bury / Unbury = Zakopať / Vykopať; Set Camera = Nastaviť kameru; View From = Pohľad z; Return View = Vrátiť pohľad; Drunk View = Opitý pohľad
- Look at = Pozerať sa na; Frame a conversation = Zarámovať rozhovor
- Casting = pretypovanie; As Player / As Creature = Ako hráč / Ako tvor
- Kind Of = Druh entity; Component Kind = Druh komponentu; Switch on Enum = Prepínač podľa enumu
- Fire Custom Event = Spustiť vlastnú udalosť; On Custom Event = Pri vlastnej udalosti; Call Plugin Function = Zavolať funkciu pluginu
- Personality influence = Vplyv povahy; Bots: X node titles = „Boti: Fáza / Nekupovať / Priatelia / Štítok / Uprednostniť vrstvu / Bojovať s tvormi / Cieľ / Zrušiť ciele / Ponuka“
- tag (bots) = štítok; Which bots = Ktorí boti; Layer = Vrstva; loot (verb) = vylootiť
- Weapon Fired = Výstrel; Reloaded = Prebíjanie; Player Said = Hráč napísal; Freeze Time Ended = Freezetime sa skončil
- Bot Go To / Hold / Follow / Free = Bot: Ísť k / Bot: Držať pozíciu / Bot: Sledovať / Bot: Uvoľniť; until freed = do uvoľnenia
- Bot Nature = Povaha bota; Trait = Rys; Skill kept; Aggression Agresivita; Teamwork Tímovosť; Greed Chamtivosť; Playstyle Štýl hry
- Map pack = balík mapy; Call Supply Drop = Privolať zásoby
- Make Downed = Zraziť k zemi; Player Revived (player~down system) = Hráč oživený / Kto oživil; Downed Player Out = Zrazený hráč vypadol; Revive Pay = Odmena za zdvihnutie
- Block/Scale/Set Damage = Zablokovať / Vynásobiť / Nastaviť poškodenie; No Fall Damage = Bez poškodenia pádom
- Saved Value / Save Value = Uložená hodnota / Uložiť hodnotu; Buying = Nákup; Allow Buying = Povoliť nákup
- Round clock = hodiny kola; Round Time Up = Čas kola vypršal; Launch Up = Vystreliť nahor
- Function Entry = Vstup funkcie; Return Node = Návrat; Call = Zavolať; Call Pure = Zavolať pure; Macro Entry/Exit = Vstup makra / Výstup makra
- Then 0 = Potom 0; Completed = Hotovo; Exit = Výstup; Counter = Počítadlo; Enter (gate) = Vstúpiť; Toggle = Prepnúť; Flip Flop kept
- Loop Body = Telo cyklu; First/Last = Prvé/Posledné; For Loop with Break = Cyklus For s prerušením; For Each (array) = Pre každý (pole); Holds = Obsahuje
- Switch on Number/Text/Enum = Prepínač podľa čísla/textu/enumu; Selection = Výber; Default = Predvolené; Cases = Prípady
- If Valid = Ak je platný; Is Valid / Is Not Valid = Je platný / Nie je platný; Retriggerable Delay = Opakovateľné oneskorenie; Looping = V slučke
- Set Timer by Function/Event = Nastaviť časovač podľa funkcie/udalosti; Custom Event = Vlastná udalosť; Call Custom Event = Zavolať vlastnú udalosť
- Creature Go To / Attack = Tvor: Ísť k / Tvor: Zaútočiť; Guard there = Strážiť tam; Resume hunting = Pokračovať v love; Idle For = Nečinný už
- Creature Hold / Resume AI / Flee To = Tvor: Držať pozíciu / Tvor: Obnoviť AI / Tvor: Utiecť k; Creature State/Target = Stav tvora / Cieľ tvora; Creature Idle = Tvor nečinný
- Get Row / Get Cell / For Each Row / Find Rows / Row Count / Row Keys = Získať riadok / Získať bunku / Pre každý riadok / Nájsť riadky / Počet riadkov / Kľúče riadkov; key column = kľúčový stĺpec
- Timeline = Časová os (Časové osi); Play from Start = Prehrať od začiatku; Reverse = Odzadu; Update = Aktualizácia; Finished = Dokončené; tangent = dotyčnica
- Clear Timer = Zrušiť časovač; Is Timer Active = Je časovač aktívny; Print String = Vypísať text; Equal = Rovná sa; Select kept; Pick A = Vybrať A
- Math Function = Matematická funkcia; Truncate = Orezať; Round down/up = Zaokrúhliť nadol/nahor; Clamp = Obmedziť; Lerp kept; Alpha = Alfa; In Range = V rozsahu; Append = Pripojiť
- Make / Break (Vector, Struct, Array, Transform) = Zostaviť / Rozložiť (glossary); struct field = pole (Set Field = Nastaviť pole štruktúry)
- Format Text = Formátovať text; Contains Text = Obsahuje text; Text To Number = Text na číslo; To Text = Na text
- Find Marker / Marker Count / Marker Key / For Each Marker = Nájsť značku / Počet značiek / Kľúč značky / Pre každú značku
- Vector Math = Vektorová matematika; Scale Vector = Vynásobiť vektor; Normalize = Normalizovať; Direction To = Smer k; Distance Between = Vzdialenosť medzi
- Players Array = Pole hráčov; Add/Insert/Remove Item/Remove Index/Set Array Item = Pridať/Vložiť/Odobrať položku/Odobrať index/Nastaviť položku poľa
- Array: Clear Vyprázdniť; Shuffle Zamiešať; Sort Zoradiť; Get Získať; Length Dĺžka; Contains Obsahuje; Find Nájsť; Random Item Náhodná položka
- Map (collection) nodes = „Mapa: Pridať / Odobrať / Vyprázdniť / Nájsť / Obsahuje / Dĺžka / Kľúče / Hodnoty“; Reroute = Presmerovanie
- Hide HUD Parts = Skryť časti HUD; Set Field of View = Nastaviť zorné pole; Set Weapon View Model = Nastaviť model zbrane v ruke; Flashlight = Baterka; Night Vision = Nočné videnie (goggles = okuliare)
- Silent Footsteps = Tiché kroky; Scoreboard Tag = Značka v tabuľke skóre; Scoreboard Team Color = Farba tímu v tabuľke skóre; Force Spectate = Vynútiť sledovanie; Watcher = Sledujúci
- Play Soundtrack = Prehrať soundtrack (track names English, (long) = (dlhá)); Player Pressed Button = Hráč stlačil tlačidlo; Player Command = Príkaz hráča
- Back to normal on death/respawn = Späť na normál po smrti/respawne
- Is Holding Button = Drží tlačidlo; Tell Player To Bind = Povedať hráčovi, nech nabinduje; bind = nabindovať
- cooldown kept; Start/Reset Cooldown = Spustiť/Resetovať cooldown; Is Ready = Je pripravené; Ability = Schopnosť; For (scope) = Pre
- Picked Up = Zobraté (not „zdvihnúť“, reserved for revive); Dropped = Zahodené; Infinite Ammo = Nekonečné náboje; Fire Rate = Kadencia; Recoil = Spätný ráz; Multiplier = Násobiteľ; Reset on death = Resetovať pri smrti
- Saved Text / Save Text / Server Value / Set Server Value / Top Players = Uložený text / Uložiť text / Hodnota servera / Nastaviť hodnotu servera / Najlepší hráči
- Bone = Kosť; Attachment = Úchyt; Players Pass Through Each Other = Hráči prechádzajú cez seba; Pass-through = Priechodná
- Trigger Volume kept (ten volume); Begin/End Overlap = Začiatok/Koniec prekrytia; Sphere = Guľa; Who counts = Kto sa ráta
- Is Overlapping = Prekrýva sa; Entity Touched = Dotyk entity; Bullet Hit = Zásah guľkou; Shooter = Strelec
- Bots Avoid Area / Bots Stop Avoiding = Boti sa vyhýbajú oblasti / Boti sa prestanú vyhýbať; Player Landed = Hráč dopadol
- Deal Damage = Spôsobiť poškodenie; Ignore armor = Ignorovať vestu; damage kinds: Všeobecné, Guľka, Sek (nôž), Popálenie, Výbuch, Pád, Elektrina, Rozdrvenie, Jed, Mráz
- Get/Set Entity Property = Získať/Nastaviť vlastnosť entity; Render mode = Režim vykresľovania; Additive kept
- Big HUD Text = Veľký text v HUD; Colored Chat = Farebný chat; Color of = Farba hráča; Player Movement State = Stav pohybu hráča
- Push = Strčiť; Lift = Nadvihnutie; Jump Rules = Pravidlá skákania; Grenade Thrown/Exploded = Granát hodený / Granát vybuchol; Thrower = Kto hodil; Set Grenade Fuse = Nastaviť roznetku granátu
- Play Animation = Prehrať animáciu; Sequence = sekvencia; Attach To / Detach = Pripojiť k / Odpojiť; Parent = Rodič
- On Map Entity Fired = Pri spustení entity mapy; Activator = Aktivátor; Caller = Volajúci; Remove Map Objectives = Odstrániť ciele mapy; Map Type = Typ mapy
- Weapon Switched = Zbraň prepnutá; Voice Rules = Pravidlá hlasu; Voice Override = Prepísanie hlasu
- Play Radio = Prehrať rádio; radio line = hláška; Announcer = Hlásateľ (lines stay English)
- In Map Zone = V zóne mapy; Entered/Left Map Zone = Vstup do zóny mapy / Odchod zo zóny mapy; Show Info Window = Ukázať informačné okno
- NPC Move To / Follow Path / Stop = NPC: Ísť k / NPC: Ísť po trase / NPC: Zastaviť; Arrived = Dorazilo; At point = Na bode
- Round End Rules = Pravidlá konca kola; Has Admin Flag = Má admin flag
- Start Vote = Spustiť hlasovanie; Vote Count = Počet hlasov; Tie = Nerozhodne; No votes = Bez hlasov; Who votes = Kto hlasuje
- Hostage Follow / Stop = Rukojemník: Nasledovať / Rukojemník: Zastaviť; Leader = Vodca; Is Following = Nasleduje
- Add/Remove Bots = Pridať/Odobrať botov; Beam Between Entities = Lúč medzi entitami; Wobble = Vlnenie; Icon Over Player = Ikona nad hráčom; Only Viewer = Len „Kto vidí“
- Sprite At = Sprite na mieste; Tracer = Stopa guľky; Radar Blip = Bodka na radare; Take off (blip/icon) = Skryť / Odstrániť (never „zložiť“); Show Team Score = Ukázať skóre tímu
- Set Weather / Set Fog = Nastaviť počasie / Nastaviť hmlu; Thickness = Hustota; Dynamic Light = Dynamické svetlo; Fade = Útlm
- Place Decal = Umiestniť decal; Reach = Dosah; Break Into Gibs = Rozbiť na kusy; Pieces = Kusy
- Beam Ring = Kruh z lúča; Play Sound 2D / at Location / on Entity = Prehrať zvuk 2D / na mieste / na entite; Heard (falloff) = Počuť; Loop Sound = Zvuková slučka; Stop Sound = Zastaviť zvuk; Handle = Odkaz; Channel = Kanál
- Spawn Entity = Spawnúť entitu; Spawn Weapon On Ground = Spawnúť zbraň na zem; Reserve ammo = Rezervné náboje; Back after = Vrátiť po
- Players In Radius / Nearest Player / Entities In Radius / Nearest Entity = Hráči v okruhu / Najbližší hráč / Entity v okruhu / Najbližšia entita; Around point/entity = Okolo bodu/entity
- Line of Sight = Priama viditeľnosť; Clear (LOS) = Je vidieť; Random Chance = Náhodná šanca; Random Bool = Náhodné áno/nie; Weighted Random Pick = Vážený náhodný výber; Weights = Váhy
- Map Range = Previesť rozsah; In/Out Min/Max = Vstup/Výstup min/max; Nearly Equal = Takmer rovné; Tolerance = Tolerancia; Split Text = Rozdeliť text; Separator = Oddeľovač; Replace Text = Nahradiť text; With = Čím
- Substring = Podreťazec; Upper/Lower Case = Veľké/Malé písmená; Trim Text = Orezať text; Starts/Ends With = Začína na / Končí na; Join Array = Spojiť pole; Format Time/Number = Formátovať čas/číslo
- Sum = Súčet; Array Min/Max = Minimum/Maximum poľa; Average = Priemer; Reverse = Obrátiť; Slice = Výrez
- Dot/Cross Product = Skalárny/Vektorový súčin (pin Súčin); Random Point In Radius = Náhodný bod v okruhu; Rotate Vector = Otočiť vektor; Lerp Vector = Lerp vektora; Direction To Angles = Smer na uhly; Angles To Forward Vector = Uhly na vektor dopredu
- To Local/World Space = Do lokálneho priestoru / Do priestoru sveta; Relative Position Of = Relatívna pozícia; Angle To = Uhol k; Is In Front / Is Behind = Je vpredu / Je za; Cone = Kužeľ
- Eye Position = Pozícia očí; Aim Direction / Aim Point = Smer mierenia / Bod mierenia; Multi Gate kept (pins Výstup 0..); Do Once Per Player = Urob raz na hráča; Toggle Variable = Prepnúť premennú; On Tick = Pri ticku
- Draw Debug Line/Box/Point = Nakresliť ladiacu čiaru / ladiaci kváder / ladiaci bod; Log Line = Riadok do logu; Bitwise = Bitové operácie
- Find Free Spot Near = Nájsť voľné miesto blízko; hull kept; Player Language = Jazyk hráča; As NPC/Projectile/Trigger Volume/Objective Marker/Component = Ako NPC / projektil / Trigger Volume / značka cieľa / komponent
- Set Entity Transform = Nastaviť transformáciu entity; Color = Farba; Make/Break Color = Zostaviť/Rozložiť farbu; Blend Colors = Zmiešať farby; Amount (blend) = Miera; Color From Hue = Farba z odtieňa; Hue/Saturation/Brightness = Odtieň/Sýtosť/Jas
- File Name Of = Názov súboru

### Game, servers, hosting

- Shared control = Spoločná správa (tab name, from glossary)
- Website, downloads & Discord = Web, sťahovanie a Discord
- install record = záznam inštalácie
- locked with a password (backup) = zamknuté heslom
- Kill on sight (KOS, Jailbreak) = na odstrel
- warden / prisoner / guard (JB) = veliteľ / väzeň / dozorca
- Simon Says (JB) = Simon hovorí
- Red light, green light (JB) = Červená, zelená
- Meeting (social deduction) = porada; voted out = letí von
- Extraction = evakuácia
- perk names: Tough Odolnosť, Quick hands Rýchle ruky, Double tap Dvojitý zásah, Quick revive Rýchle zdvihnutie, Light feet Ľahké nohy
- rarity = Bežné, Neobvyklé, Vzácne, Epické, Legendárne
- hidden server = skrytý server; bot brain = mozog botov
- CrossOver bottle = fľaša (bottle) CrossOver
- machine (VPS) = stroj; Rebuild from scratch = prestavba od nuly; Wipe and rebuild = Vymazať a postaviť znova
- fast downloads = rýchle sťahovanie; mirror = zrkadlo
- Security and health (panel) = Bezpečnosť a stav
- latency (column) = Odozva
- snippet (Studio) = úryvok; library item = položka knižnice
- place name (nav) = názov miesta; area (nav) = oblasť
- face (editor) = stena; Carve = Vyrezať; shear = skosiť
- claim (roles) = prevziať / prevzatie (server), unclaim = zrušiť prevzatie
- Away (AFK) = neaktivita / neaktívni hráči
- Fill-ins (chat message tokens) = Vložky

## Settled by the validation (2026-12)
- keyboard key = **kláves** (masculine everywhere: „Vyber kláves“, „Druhý kláves“, „bez klávesu“, „klávesom T“, „Sada klávesov“, „{{count}} klávesov“); data/map key = kľúč
- Studio shared short labels by node: Pitch on Rotate Vector = Pitch; Key on Tell Player To Bind = Kláves; Play Radio From/To = Od/Komu; None for plugin arguments = Žiadny; Fractions (Random Number) = Desatinné
- Used by (lists of maps/modes using a thing) = Kde sa používa; editor content browser Used = Použitie + „{{count}} entity“
- kill count in stats/scores = fragy (Fragy, fragy mínus smrti); team kills = teamkilly
- „runs out / ends {{when}}“ ({{when}} = „o 5 minút“) = vyprší {{when}} (never „platí do {{when}}“)
- Asking… busy labels = Čaká sa na odpoveď… / Čaká sa na odpoveď routera…
- „Reinstalling the app should fix it“ = Malo by pomôcť preinštalovanie aplikácie (neuter)
- name clash = kolidovať (never „biť sa“)
- spare PC = nevyužitý PC; Made by X (credit) = Autor: X
- Mystery box kept in game too (CP_*); upgrade bench in game = Pracovný stôl
- War3 ultimate = ultimate (never „ultimát“ = ultimatum)
- karts = motokáry; 2000s = nulté roky; splatter = fŕkance krvi
- team names lowercase in running text (teroristi, protiteroristi); capitalized only as option labels
- Teaching bots the map… = Boti sa učia mapu…
- Paste special = Vložiť špeciálne; Bottoms/Tops (line up) = Spodné okraje / Horné okraje
- downloaded archive in errors = stiahnutý balík (…preto sa nenainštaloval)
- Hook add-on = Hák (as in game GM_ADDON_NAME_HOOK); in sentences „Doplnok „Hák““
- status page (webStatus) = stavová stránka


## Studio checks, plugin diagnostics, quit dialog (2026-12-06)
- Unsaved changes = Neuložené zmeny; quitGuard.where.* carry their preposition („v editore máp“, „v Štúdiu pluginov“, „na inej stránke“), so `text` is „Máš neuložené zmeny {{what}}.“; Don't save = Neukladať; Quit / Update / Restart without saving = Ukončiť / Aktualizovať / Reštartovať bez uloženia
- recovery copy = záchranná kópia; draft = koncept; Recover / Discard = Obnoviť / Zahodiť; Untitled = Bez názvu
- bad or repeated id = zlé alebo opakované id; orphaned = osirelý; plain punctuation = bežná interpunkcia; Run-time error = Chyba za behu; crashed = spadol; Pure Function = Pure Funkcia
- Problems list: `{{node}}` mid-sentence in „…“ or after „nodu“, at the start „{{node}}: …“; `{{label}}` in colon form („{{label}}: chýba číslo.“); `studio.check.what.*` nominative (Funkcia, Makro, Štruktúra, Vlastná udalosť) used as „{{what}} „X“: …“
- Pawn diagnostics: array = pole; declaration = deklarácia; expression = výraz; statement = príkaz; tag/const/forward/native kept; deprecated = zastarané; indentation = odsadenie; nesting = vnorenie; public function = public funkcia
