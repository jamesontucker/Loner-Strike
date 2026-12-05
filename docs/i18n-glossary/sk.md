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
| settings | nastavenia | Settings page = Nastavenia |
| preset | predvoľba | Presets Predvoľby |
| rotation | rotácia | Rotation & extras = Rotácia a doplnky |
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
| personality | povaha | |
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
| Rebuild | Prestavba / postaviť znova | |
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
a modely · Prehliadač obsahu; groups Tvoriť / Nástroje máp / Prispôsobenie / Sledovanie a prieskum
/ Zdieľanie.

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
