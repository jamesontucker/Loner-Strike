# Czech (cs) glossary

AMX Mod X code: `cz` (file `loner_cz.txt`). Readers: Czech CS 1.6 / CZ players (old pubs, clan
servers, LAN parties, herny, forums and Discords like cs-portal / gamesites, YouTube). Write what
they say in game and on forums, not textbook Czech: lots of English loanwords with Czech grammar on
top (boti, mapa, kolo, fragy, respawn, kempit, rushnout, zabanovat, kicknout). A Slovak translation
comes separately; don't use Slovak forms.

## Tone and typography

- Address the user as **ty** (informal 2nd person singular: ty, tvůj, tobě), lowercase, never „Vy“.
- **No gendered past tense for the user** („uložil jsi / uložila jsi“). Use impersonal or passive
  forms: „Uloženo“, „Nepodařilo se uložit“, „Hotovo“, „Smazáno“, or present/future („Uložíš to v…“).
  Same for other people: player events in game in present tense („%s se připojuje“, „%s hlasuje“),
  no „(a)“ hacks; use a noun or colon form („Rozhodnutí: X“, „autor: X“, „Umlčeno: X“).
- Buttons and menu items: **infinitive**, as Windows/macOS/Steam do in Czech: „Uložit“, „Zrušit“,
  „Zavřít“, „Hrát“, „Smazat“, „Nainstalovat“.
  Instructions inside sentences: imperative ty („Vyber mapu“, „Stiskni F3“, „Klikni na…“).
- Busy labels: verbal noun + „…“: „Ukládání…“, „Načítání…“, „Instalace…“, „Stahování…“, „Kopírování…“,
  „Připojování…“, „Kontrola…“. With a name, colon form: „Mazání: {{name}}…“. Where the code adds „…“
  itself (match `busy.*`), don't.
- Quotes: „…“ (inner ‚…‘). Decimal comma (1,5 GB). Non-breaking-ish space before units (5 min,
  12 MB, 30 %). Thousands with a space in prose (16 000); keep „$16,000“ where the game shows money.
  `common:listSep` ", ", `listLastSep` " a ", `sentenceSep` ". ".
- Sentence case for labels and headings (only the first word capitalized), as Czech UIs do.
- UI names inside sentences: a page, tab, button or option name never stands bare where Czech would
  decline it. Quote it („Uložit“ uloží…, vyber „Kdokoli s adresou“) or put a noun before it that
  takes the case (na stránce Hrát, na kartě Tvoje, v sekci „Kdo se může připojit“, tlačítkem „Nový
  plugin“, volba „Smazat“). Menu paths always quoted: v „Nastavení > Zálohy a výchozí“. A UI tab is
  „karta“ (Czech Windows term), never „záložka“ (záložka = bookmark).
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}): never decline them and
  don't make adjectives or past-tense verbs agree with them. Add a noun that takes the case (režim
  {{modeName}}, na mapě {{map}}, na server {{server}}, hra {{game}}) or use a colon / parentheses form
  („Mazání: {{name}}…“, „Hlášení (%s)“).
- Loner-Strike as a subject: prefer verbs that don't show gender (present tense: „Loner-Strike
  běží“) or „aplikace Loner-Strike“ when an adjective/participle is needed („aplikace Loner-Strike je
  zavřená“). Where that reads badly, Loner-Strike is treated as masculine (like „program“):
  „Loner-Strike nenašel…“, „Loner-Strike není nastavený“. Never feminine/neuter for the bare name.
  {{game}} with a participle: „hra {{game}} je spuštěná“.
- "Lost track of X": „Stav X už není známý.“ / „Nevíme, jak dopadla tahle úloha.“ "Lost touch with the compiler": „Kompilátor neodpovídá.“ "and N more": „a dalších N“.
- Plurals (CLDR, the tool asks for `_one`, `_few`, `_other`): `_one` 1 (1 bot), `_few` 2-4 (2 boti,
  3 mapy, 4 kola), `_other` 0, 5+ (5 botů, 0 map, 10 kol). Few form is nominative plural: „2 hráči“,
  unless a preposition governs another case anyway („pro 2 hráče“).
- A number with no plural key never gets a declined noun after it („{{n}} jednotek“): use the
  colon form („poškození: {{damage}}“, „vestavěné: {{n}}“) or an abbreviation that fits any number:
  j. (jednotky hry), j./s, s, min, h, d (days), FPS, °, ks.
- Ordinals: `_ordinal_other` only, number + dot („každou {{count}}. vlnu“).
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod
  X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, map names, console commands, cvars, file names.
- Key names: Czech keyboards print the English labels (Ctrl, Shift, Alt, Delete/Del, Enter, Esc, Tab,
  Insert, Home, End, Page Up, Page Down, Caps Lock, Backspace); write „Mezerník“ for Space, „Šipka
  nahoru/dolů/vlevo/vpravo“ for arrows, mouse: „Levé tlačítko myši“, „Pravé tlačítko myši“, „Kolečko
  myši“, „Kolečko nahoru/dolů“, „Myš 4/5“, numeric keypad „Num“ („Num Enter“, „Num {{key}}“).
- In game: á č ď é ě í ň ó ř š ť ú ů ý ž are 2 bytes in UTF-8; chat lines stop at ~190 bytes (~150
  letters), toasts 128 bytes. Be concise.

## CS gameplay

| English | Česky | Notes |
|---|---|---|
| round | kolo | „kola“, „5 kol“; players also say „round“ in chat, use kolo in UI |
| match | zápas | Match mode = Zápas (5v5) |
| map | mapa | map names untranslated |
| mode / game mode | režim / herní režim | „mód“ only for installed mods |
| mod | mod (módy) | |
| bot | bot | boti (nom. pl.), botů; never „počítač“ |
| bot style | styl botů | |
| difficulty | obtížnost | Easy Lehká, Normal Normální, Hard Těžká, Expert Expert |
| Terrorists / T | Teroristé / T | the Czech game uses Teroristé; short T as players write |
| Counter-Terrorists / CT | Protiteroristé / CT | players say CT („cétéčka“ only in chat lines) |
| team | tým | side T/CT = strana |
| bomb | bomba / céčko (C4) | „bomba“ in UI, „céčko“ in casual lines |
| plant | položit (bombu), plantnout | plant in chat |
| defuse | zneškodnit, defusnout | defuse kit = defuse kit (kleště) |
| bomb site | bombsite / plant A | „plant B“, „bombsite A“ |
| hostage | rukojmí | (indeclinable-ish: rukojmí, rukojmích) |
| frag / kill | frag / zabití | frag in scores (fragy), zabití in sentences; verb zabít |
| death | smrt | deaths column = Smrti |
| headshot | headshot / HS | „hlavička“ in casual lines; „zásah do hlavy“ only in explanations |
| spawn / respawn | spawn / respawn | spawn protection = ochrana na spawnu; respawnout (verb) |
| buy / buy time | nákup / čas na nákup | buy menu = nákupní menu |
| money | peníze / prachy | peníze in UI, prachy in casual lines; $16,000 kept |
| freeze time | freezetime | „čas zmrazení“ in tooltips |
| round time / time limit | čas kola / časový limit | |
| friendly fire | friendly fire (FF) | |
| knife | nůž / kudla | knife round = nožové kolo; Knife arena = Nožová aréna |
| AWP | AWP / awpa | AWP in lists |
| Scout | Scout | Scoutz & Knivez kept |
| Deagle | Deagle | |
| HE / flashbang / smoke | HE / flashka / smoke | granát HE, oslepující granát, kouřový granát in lists |
| Kevlar | vesta (Kevlar) | Kevlar + helmet = vesta + helma |
| primary weapons | hlavní zbraně | |
| bunnyhop / bhop | bhop / bunny hop | |
| camp | kempit / kemp | camper = kempař |
| rush | rush / rushnout | „rush B“ kept |
| eco | eco | eco round = eco kolo |
| clutch | clutch | |
| spray (logo) | sprej | spraying bullets = spray / sprejovat |
| warmup | rozehřívačka (warmup) | |
| half-time / overtime | poločas (výměna stran) / prodloužení | |
| ready | ready / připraveno | `/ready` kept; status label „Připraveno“ |
| pause / tactical pause | pauza / taktická pauza | |
| scrim | scrim / tréninkový zápas | |
| draw | remíza | |
| scoreboard | tabulka skóre | |
| spectate / spectators | sledovat / diváci (spec) | |
| ping / FPS / HUD | ping / FPS / HUD | |
| crosshair | zaměřovač | players also say crosshair |
| radar | radar | |
| AFK / lobby | AFK / lobby | |
| regular (player) | štamgast | |
| hacker / cheater | cheater / hacker | aimbot, wallhack (WH), spinbot, triggerbot kept |
| God mode / noclip | God mode (nesmrtelnost) / noclip | never „god mód“ (mód = an installed mod) |
| callouts | callouty | |
| rock the vote / rtv | hlasování o mapě (rtv) | rtm = hlasování o režimu |
| nominate | nominovat | |
| next map / map restart | další mapa / restart mapy | |
| kick / ban / mute | vyhodit (kick) / zabanovat / umlčet | kick verb in casual: kicknout; unban odbanovat; unmute zrušit umlčení |
| slay / slap / freeze | zabít / plácnout / zmrazit | |
| admin | admin | admini |
| server | server | servery |
| nav / navigation mesh | nav (navigační síť) | soubor nav (.nav) |
| waypoint | waypoint | waypointy |
| demo | demo | dema, dem |

## Game modes

Classic Klasický · Deathmatch · Free for all Každý sám za sebe · Jailbreak · Surf · Racing Závody ·
Fun Zábava · Last Stand Poslední vzdor (in sentences „režim Poslední vzdor“) · Battle Royale (Duos
Dvojice, Squads Squady) · Match (5v5) Zápas (5v5) · Knife arena Nožová aréna · Grenade War Granátová
válka · Pistols Only Jen pistole · Deagle Only Jen Deagle · AWP Only Jen AWP · Hide and Seek
Schovávaná · Kreedz (climb) Kreedz (šplhání) · Gun Game (Teams/Solo) Gun Game (týmy/sólo) · Zombie
modes zombie režimy · kept in English: Gun Game, Scoutz & Knivez, Zombie Plague (Advanced), Zombie
Escape, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero, Warcraft 3, Kreedz, Nemesis,
Survivor, Chameleon. Quake sounds Zvuky z Quake · Roll the Dice Hod kostkou.

## The app

| English | Česky | Notes |
|---|---|---|
| Play (page / button) | Hrát | |
| Rules (page) | Pravidla | |
| Fun / Fun & effects | Zábava / Zábava a efekty | |
| Add-ons | Doplňky | |
| Mods / mod | Módy / mód | |
| plugin | plugin | pluginy |
| Get more | Získat další | |
| Community | Komunita | |
| Moderation | Moderace | |
| Players / Admins | Hráči / Admini | |
| Servers / server | Servery / server | dedicated = dedikovaný server |
| host / hosting | hostovat / hostování | |
| machine (rented Linux) | stroj | linuxový stroj / linuxový server in running text; „Linux server (VPS)“ and „Nastavení Linux serveru“ only as UI labels |
| setup / set it up | instalace / nastavit | Run full setup = Spustit celou instalaci |
| Repair | Opravit | |
| settings | nastavení | |
| preset | předvolba | Presets Předvolby |
| rotation | rotace | Rotation & extras = Rotace a doplňky |
| Tools | Nástroje | |
| editor / map editor | editor / editor map | |
| Quick bar | Rychlá lišta | |
| learn a map | naučit boty mapu | button „Naučit boty tuto mapu“ |
| sprite | sprite | sprity |
| skin / player model | skin / model hráče | |
| texture pack / sound pack | balíček textur / balíček zvuků | |
| backup / restore | záloha / obnovit | |
| defaults | výchozí | Restore defaults = Obnovit výchozí |
| install / update / download | nainstalovat / aktualizace, aktualizovat / stáhnout | |
| folder / file / log | složka / soubor / log | |
| role: Owner, Admin, Moderator, VIP | Vlastník, Admin, Moderátor, VIP | |
| phone panel | panel v telefonu | |
| personality | povaha | |
| AI Conversation | AI konverzace | feature name, capitalized: „Zapnout AI konverzaci“ |
| AI agent | AI agent | |
| port / router / firewall | port / router / firewall | |
| relay | relay (přeposílání) | |
| invite | pozvánka / pozvat | |
| player slots | sloty | |
| Save / Cancel / Close / Back | Uložit / Zrušit / Zavřít / Zpět | |
| Undo / Redo | Zpět / Znovu | toast Undo = Vrátit |
| Try again | Zkusit znovu | |
| Remove / Delete | Odebrat / Smazat | Smazat only where files are deleted |
| Loading… / Saving… / Working… | Načítání… / Ukládání… / Pracuji… | |
| Dismiss | Zavřít | |

## Settled in validation (app)

- Reset (settings back to defaults) = Resetovat / Resetování…; „Obnovit“ stays restore/refresh.
- Rebuild (server) = Přestavba; nav rebuild = Přestavba / postavit navigaci znovu. Generate a password = Vygenerovat.
- Kick in prose = „dostane kick“ (never „bude vyhozen“); ban prompts name the noun: „Zabanovat hráče {{player}}…“.
- Other people: colon or noun forms: „autor: X“, „Rozhodnutí: X“, „Další přezdívky: X“, „poprvé {{ago}}“, „Má ban“, „Návštěvy: N“, „umírá“ (kill feed).
- Worth a look = Stojí za kontrolu / „ke kontrole“. Likes = lajk / lajky / lajků. Heatmap = heatmapa. Rage stays rage (not „zuření“).
- Recording (Replay/simulator .csv) = záznam everywhere. Spot light = reflektor. Average Joe = Franta Vomáčka. Clan recruiter = Verbíř do klanu.
- Windows/macOS paths quoted with „>“: „Nastavení > Síť a internet“, „Soukromá síť“. In-game CS menus keep English names (Find Servers, New Game).
- Bot command examples (misc botCommands.lines.*) stay English: the bots only parse English for now.
- „pro + verbal noun“ calques („pro zastavení“, „pro souhlas“) become a clause: „dalším stiskem ho zastavíš“, „Souhlasíš? Napiš …“. Short in-game HUD hints („klikni pro použití“) may keep it for bytes.

## Feature names (docs/i18n-glossary/feature-names.md)

Game Mode Studio Studio herních režimů (ve Studiu herních režimů) · Studio Studio · Creature Studio
Studio tvorů · Plugin Studio Studio pluginů · Game Mode Menu Menu režimů · Tools Nástroje · Map
viewer Prohlížeč map · Radar maker Tvůrce radaru · Spray maker Tvůrce sprejů · Nav fixer Opravář navu ·
Callouts Callouty · Crosshair & config Zaměřovač a config · Replay Přehrávání (tool name; the
watched thing is „záznam“) · Demo / Demos demo / dema (tool: Dema) · Timeline Časová osa ·
Custom Event Vlastní událost · Community Komunita · Add-ons Doplňky · Presets Předvolby · Kit sada
(defuse kit kept) · Badges Odznaky ·
config kept inside „Zaměřovač a config“ (players say config / cfg).

## Editor and Studio terms

node node (nody, nodu, nodem; Czech Unreal tutorials say nody) · pin pin (piny) · wire kabel ·
flow tok (flow pins piny toku) · event událost · Event Graph kept · graph graf · canvas plátno ·
Function Funkce · Macro Makro · variable proměnná · struct struktura · enum enum · array pole ·
map (collection) mapa (kolekce) · entity entita · brush brush (brushe) · face stěna · texture
textura · classname classname · WAD WAD · prefab prefab · grid mřížka · vertex vrchol · creature tvor
(tvorové, tvorů) · wave vlna · turret věž (kulometná věž) · perk perk · loot loot · crate bedna ·
compile kompilovat / kompilace · breakpoint breakpoint · overview overview (radar).

## Settled terms (used across the app; keep them)

App areas: Hrát · Pravidla · Doplňky · Módy · Získat další · Komunita · Moderace · Admini · Servery ·
Nástroje · Nastavení · Předvolby · Rotace a doplňky. Server tabs: Přehled · Kdo se může připojit ·
Stav · Web, stahování a Discord · Společná správa · Diváci a dema · AI a hlas. Visibility: Tato síť /
Kdokoli s adresou / Na seznamu Steamu / Napřímo. Heslo k serveru · Heslo konzole · mozek botů ·
skrytý server · stroj · AI konverzace (feature name) · „Nastavení > Zálohy a výchozí“.

Tools: Editor map · Doktor map · Simulátor map · Opravář navu · Callouty · Tvůrce radaru · Zaměřovač a
config · Lidé botů · Tvůrce sprejů · Prohlížeč map · Přehrávání (Replay) · Dema · Textury a modely ·
Prohlížeč obsahu; groups (renamed in 1.2, the new ones not translated yet)
Studios / Test & fix / Map extras / Watch / Customize / Sdílení (Share).

Bot styles: Původní, Lobby nováčků, Pub server, Smíšené lobby, LAN party, Matchmaking, Staří kozáci,
Veteráni, Plné soustředění, Bohové, Cheateři. Quota Pevný / Doplnit server / Na člověka. Obey
Málokdy / Po svém / Většinou / Vždy. Mood Přátelská / Normální / Toxická. Jak okatě: Skrytě /
Smíšeně / Rage. Personas: štamgast, kempař, nožař, granátník, Starý kozák.

Modes: Klasický · Každý sám za sebe · Zápas (5v5) · Nožová aréna · Jen pistole/Deagle/AWP · Granátová
válka · Schovávaná · Kreedz (šplhání) · Zábava · Závody · Poslední vzdor · Battle Royale: Dvojice/Squady
· Gun Game. Example Studio modes keep their English names (Infection, Gun Game Lite, King of the Hill,
One in the Chamber, Juggernaut, The Quest Giver, Rifle Reward). Jailbreak: velitel, vězeň, dozorce,
freeday, freekill, k odstřelu (KOS), poslední přání, Simon říká, zbrojnice, velín, warday.

Perks: Tvrďák · Rychlé ruce · Double tap · Quick revive · Lehký krok. Rarity: Běžný / Neobvyklý /
Vzácný / Epický / Legendární. In game ON/OFF „Zap.“/„Vyp.“.

Editor: kvádr (box tool, box-select rámeček) · Vydlabat (Hollow) · Vyřezat (Carve) · Sloučit · Řez
(Clip) · Kordon · Struktura (Outline panel) · Inspektor · Rozpočet · Kontroly · Nápovědy (Hints) ·
Zobrazit (Frame) · Přichytávání · Zámek textur · Ukotvit / Uvolnit (dock / float) · linie leaku ·
Visgroupy · Prefaby · Hratelnost (Gameplay) · Sady režimů (Mode kits) · Značky mapy.

Studio node titles (nodes.json; the Studio text names nodes by these): Kolo začalo · Hráč zabit ·
Hráč se spawnul · Hráč zraněn · Hráč bude zraněn · Větvení · Sekvence · Zpoždění · Opakuj · Odpočet ·
Udělej jednou · Udělej N× · Brána · Cyklus For · Cyklus While · Pro každého hráče · Pro každý (pole) ·
Pro každý řádek · Přepínač podle čísla/textu/enumu · Pokud je platný / Je platný · Vypiš text ·
Získat / Nastavit {{name}} · Sestavit / Rozložit (Make / Break) · Zavolat Funkci · Vlastní událost ·
Zavolat vlastní událost · Nastavit časovač podle události/Funkce · Získat řádek / Získat buňku ·
Najít značku · Jako hráč / Jako tvor (casting = přetypování). Pins: Ano/Ne (True/False), Pak, Pokaždé,
Hotovo, Spawnuto/Selhalo/Úspěch/Posunuto/Důvod selhání. Set-cvar-style world nodes: „Nastavit
gravitaci“ etc. Help fragments: „Nech prázdné a použije se nastavení.“, „Potřebuje kabel.“,
„Volitelné.“, „Místo toho se použije kabel do stejnojmenného pinu.“, „X: entita (věc v mapě).“
Radio lines and announcer words stay English (that's what the game plays); soundtrack track names too.

Settled in validation (per-key, shared short labels split by sense): Volume = Hlasitost on sound
nodes, „Volume“ only for the trigger volume (masculine: ten volume); Pitch = Výška on sounds, Pitch on
Rotate Vector; Item = Předmět for game items, Položka for list entries; Times = Násobek; At = U entity
(spawn-style pins) / Na entitu (Look At, supply drop); By = Podle (find by), Kdo srazil / Kdo zvedl /
Kdo zvedá / Kdo zapálil / Kdo oživil (no bare past tense as a pin name); Viewer = Kdo vidí (Divák
stays the spectator); From/To = Od/Komu on radio, Odkud/Kam for positions; Tie = Nerozhodně (votes).
Get Up / Got Up = Zvednout / Zvednut (revive = zvednout, also in game: „na zvednutí“). Action node
titles are infinitives: Plácnout (Slap), Respawnout, Seskočit, Umlčet hlas, Změnit nastavení (Set
Cvar), Negace (Not), Bot/Tvor/NPC: Jít k · Držet pozici · Sledovat · Uvolnit · Zaútočit · Utéct k ·
Zastavit, Rukojmí: Následovat. Is-nodes are questions: Je časovač aktivní. Zabarvení obrazovky
(Screen Fade), Zpráva do týmového chatu, Bod respawnu, Lobby skončilo (lobby is neuter), Vliv povahy.
Scope = puškohled, sniper = sniperka. Grenades in lists: Granát HE, Oslepující granát, Kouřový granát.

## Studio checks, plugin diagnostics, quit dialog (2026-12-06)

Unsaved changes Neuložené změny · quitGuard.where.* carry their preposition („v editoru map“, „ve Studiu
pluginů“, „na jiné stránce“), so `text` is „Máš neuložené změny {{what}}.“ · Don't save Neukládat · Quit /
Update / Restart without saving Ukončit / Aktualizovat / Restartovat bez uložení · recovery copy záchranná kopie ·
draft koncept · Recover / Discard Obnovit / Zahodit · Untitled Bez názvu · bad or repeated id špatné nebo
opakované id · orphaned osiřelý · plain punctuation běžná interpunkce · Run-time error Chyba za běhu · crashed
spadl · Pure Function Pure Funkce · Problems list: `{{node}}` mid-sentence in „…“ or after „nodu“, at the start
„{{node}}: …“; `{{label}}` in colon form („{{label}}: chybí číslo.“) · `studio.check.what.*` are nominative
(Funkce, Makro, Struktura, Vlastní událost) used as „{{what}} „X“: …“.
Pawn diagnostics: array pole · include include · declaration deklarace · expression výraz · statement příkaz ·
tag tag · const const · deprecated zastaralé · indentation odsazení · forward / native kept · public function
public funkce · nesting vnoření · brace závorka }.

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar, tabs,
page titles, sentences, server.json, Studio nodes, loner_cz.txt. Decline them like any noun.

- Career → **Career** (product name, Latin letters, never „kariéra“; indeclinable, agrees as feminine like „kariéra“: „Nová Career“, „tvoje Career“, „v Career“); where a case would show or a noun is needed: „režim Career“, „v režimu Career“, „nastavení Career“
- Careers (list) → **Tvoje Career** (list title); in sentences „seznam Career“, „všechny tvoje Career“
- New career → **Nová Career**
- Home (career tab) → **Úvod** („Přehled“ is already the server tab)
- The week / Week → **Týden** („Tento týden“)
- Locker room → **Šatna** (the clan's IRC chat; „v šatně“)
- Team (career tab) → **Tým** (pětka, lavička, karty); "your team" in sentences = „tvůj klan“ / „tvůj tým“
- League → **Liga**
- Web (in-app browser) → **Web** (stránka klanu, fórum, novinky)
- Career settings → **Nastavení Career**
- Living world → **Živý svět**; presets Focused / Lively / Full → Soustředěný / Rušný / Plný
- Custom world → **Vlastní svět** (pískoviště: bez limitu bodů, mimo Síň slávy)
- clan → **klan** (never „klub“, „gilda“)
- clan tag → **tag klanu** (short „tag“)
- clan fund → **klanová kasa** (header short „Kasa“); chip in → složit se (sbírka)
- night → **večer** (one evening's game, never „noc“): zápasový večer, večer scrimu, pohárový večer
- match night → **zápasový večer** (ligový zápas, počítá se do tabulky)
- scrim → **scrim** (glossary; scrimy, scrimu, na scrimu)
- rest night / free day → **volný večer / volný den**
- Play it / Watch / Let bots play → **Hrát / Sledovat / Ať hrají boti** („Hrát“ = start the match)
- hidden server → **skrytý server** (glossary)
- Match simulation → **Simulace zápasů**; Quick / Light / Balanced / Full → Rychlá / Lehká / Vyvážená / Plná
- Tryouts → **Tryouty** (what Czech clans say: „hráč na tryoutu“, „večer tryoutů“; „zkoušky“ = exams in Away)
- Recruit (career page) → **Nábor**
- Transfers → **Přestupy** (přestup, football word)
- roster → **soupiska**; roster lock → **uzávěrka soupisek**
- ringer → **záskok** („hráč na záskok“, „vzít někoho jako záskok“)
- bench → **lavička** („na lavičce“); the player: **náhradník**; tab label „Lavička“
- sign a player → **přijmout do klanu** (short „Přijmout“)
- Captain / Coach (role) → **Kapitán / Trenér**
- caller / in-game leader (IGL) → **caller / herní lídr (IGL)**; short „caller“, „IGL“; verb „callovat“ in chat lines
- Entry, AWPer, Lurker, Support, Anchor → **kept** (Czech players use the English role words; „na pozici Entry“, awpera, lurkera, supporta, anchora)
- morale / form / nerve → **morálka / forma / nervy**; on fire / steady / a bit cold → v ráži / stabilně / bez rytmu (no gendered adjectives)
- Played together (chemistry) → **Sehranost**
- Scrim reputation → **Pověst na scrimech**
- rival / Rival skill → **rival** / **Síla rivalů**; Gentle / Normal / Steep → Mírná / Normální / Vysoká
- Consequences → **Následky**; Relaxed / Standard / Hardcore → Mírné / Standardní / Hardcore
- Pace → **Tempo**; Your own pace / Real time → Vlastní tempo / Reálný čas
- Open, Main, Premier, Invite → **kept** (division names); league tier „Tier {{n}}“ → **divize** („Divize 2“)
- season → **sezóna**
- playoffs / semifinal / final / table → **play-off / semifinále / finále / tabulka**
- Weekend cup / Regional cups → **Víkendový pohár / Regionální poháry**
- World Cyber Gathering → **kept**; all parody names per career-names.md kept
- Hall of Fame / Legacy / finale → **Síň slávy / Odkaz / poslední sezóna** („finále“ is the final match)
- Trophy cabinet / Scoreboards → **Vitrína trofejí / Tabulky skóre** (scrapbook = the same „Tabulky skóre“)
- Gear (era hardware from the fund) → **Vybavení** (CRT, optická myš, headset); gear shop → **Obchod s vybavením**; spare parts box → krabice s náhradními díly
- Away → **Absence** (tab); a person: „absence: zkoušky, práce, stěhování“ (no gendered „nepřítomný/-á“)
- Make a player → **Vytvořit hráče**
- Co-op / officer → **Co-op / zástupce** (a friend with admin rights in the clan)
- ready check (co-op) → **kontrola připravenosti** (ready); off-night → **večer bez zápasu**
- forfeit / no-show → **kontumace / nedostavení se** („prohra kontumačně“); wild card → **divoká karta**
- dispute (league) → **protest** („podat protest“); cheating claim / reputation → **obvinění z cheatování / pověst**
- Scouting / scouting report → **Průzkum soupeře / zpráva z průzkumu**
- trade (avenge a teammate) → **trade** / tradnout; pcw in Šatna chat → **pcw** (as Czech clans typed it)
- Crest & tag → **Erb a tag**; transfer file (move a career) → **soubor pro přesun**; Graveyard / memorial → **Hřbitov / pamětní stránka**; Custom badge → **Vlastní** (caps VLASTNÍ); Go on (resume a night) → **Pokračovat**
- Practice → **Trénink** (section and Career practice; in-game text: stránka „Trénink“)
- Drills → **Cvičení**; Build a drill → **Postavit cvičení**
- Dry run → **Nanečisto** („projít plány nanečisto“)
- Practice match / sparring clan → **Sparing / sparingový klan** („tréninkový zápas“ stays the glossary's scrim gloss)
- Lineup library / Jump throw key → **Knihovna lineupů / klávesa pro jumpthrow** (lineup, jumpthrow: Czech players' words); bomb spot (drill) → **místo plantu**
- Tactics (tool) → **Taktiky**
- plan / Playbook / Saved throws → **plán / Rozpis** (which plan in which round) **/ Uložené hody**; tactics templates keep the clan words (Rush, Execute, Split, Default, Fake, Stack, Anti-eco); force buy → force buy; post-plant → po plantu
- Plan trail → **Stopa plánu**
- Quick play → **Rychlá hra**
- Match reviews / the coach → **Rozbory zápasů / trenér**; a review → „rozbor“
- Quick bot test → **Rychlý test s boty**
- test range → **střelnice**
- Weapon Studio / Class Studio / Skin Studio → **Studio zbraní / Studio tříd / Studio skinů** (like Studio tvorů; ve Studiu zbraní, ze Studia tříd)
- Weapons & items → **Zbraně a předměty**
- base weapon → **základní zbraň**; custom weapon → **vlastní zbraň**
- class → **třída** (třída hráče)
- power / ability → **síla / schopnost** (schopnost spustí až 4 síly; "Special powers" = „Zvláštní síly“; Weapon Studio behavior = the same „síla“)
- sticker / recolor → **nálepka / přebarvení** (přebarvit)
- Mode balance / Bot people / Bot chat → **Vyváženost režimu / Lidé botů / Chat botů** (first two shipped)
- recoil / knockback / spread / pellets / clip / spare ammo → **zpětný ráz / odhození / rozptyl / broky / zásobník / náhradní munice**
- Studio 2.0 "On X" event nodes → **„Při …“** (Při výběru třídy, Při použití schopnosti, Při přebíjení, Při infekci); Bot Say → **Bot: Napsat**
- HNS hider / seeker → **schovávající / hledající**
- AI Conversation → **AI konverzace** (glossary; never Chatty bots / Smarter chat)
- Bot voices → **Hlasy botů**; Play voice (voice orders) → **Hlasové příkazy** (shipped)
- voice pack / pack lines / live lines → **balíček hlasů / hlášky z balíčku / živé hlášky**; voice model → **hlasový model**; soundboard → **soundboard**
- Talk vs type → **Mluvit, nebo psát**
- Mic spammers → **Spameři na mikrofonu** (hudba a zvuky do micu)
- Men and women → **Muži a ženy**
- Memory / Bots remember you → **Paměť / Boti si tě pamatují**; Šatna memories said to the user use noun forms, no gendered past („Tvůj slib: místo v sestavě“)
- Bot friends → **Botí kamarádi**
- looks (Photo, Model, Voice) → **Vzhled (Fotka, Model, Hlas)**
- AI & voice (server tab) → **AI a hlas** (glossary)
- Overlay / overlay key → **overlay / klávesa overlaye** (ten overlay; what Czech players say)
- In-game menu → **Menu ve hře**
- Phone page / Use on your phone → **Používat v telefonu** (shipped)
- borderless window → **okno bez okrajů**
- Share / share card → **Sdílet / karta ke sdílení** (inside the Share dialog short „karta“)
- Steam Deck controls → **Ovládání Steam Decku**
- Create / Host / Library (hub sections) → **Tvořit / Hostovat / Knihovna**; Get maps & more → **Získat mapy a další**
- Tools groups: Studios / Test & fix / Map extras / Watch / Customize → **Studia / Test a opravy / Doplňky map / Sledování / Přizpůsobení**
- Jump to (command palette) / Back to game (overlay) → **Přejít na / Zpět do hry**; Named bots → **Pojmenovaní boti**
- Career chat voice (IRC/Šatna lines: irc.*, events/more.* say/label/reply, coop, kick.irc, lockerroom say/label/reply, site shoutbox): lowercase without diacritics, like the shipped Czech bot chat („gg, to byl vecer“); help, guide, context and UI text keep full spelling
- Mode groups (game menu) → **Klasika / Deathmatch / Omezené zbraně / Zombie / Přežití / Pohyb / Párty / RPG / Další režimy**
- Weapon Studio "On X" event nodes → **„Při … zbraně“** (Při výstřelu zbraně, Při přebíjení zbraně, Při zásahu zbraní), clearly apart from shipped Výstřel / Přebíjení; Apply / Clear / Has Power → **Dát sílu / Zrušit síly / Má sílu**
- powers → **Zpomalení, Zmrazení, Hoření, Jed, Označení (červená záře), Odhození, Léčení, Rychlost, Štít, Bonus k poškození, Neviditelnost, Gravitace, Dvojskok, Lezení po zdi, Jetpack**; abilities in game: „Schopnost 1“, HUD „připraveno / vyčerpáno“
- hint spot (Studio nodes) → **místo nápovědy**; kinds as toolsCommon: Kemp, Snajperské místo, Bod obrany, Tlačítko, Místo základny, Skok, Dřep, Zóna k vyhnutí
- Practice in game: lineup, jumpthrow, prefire, retake (retaky), execute (executy) kept; Flash check → **Kontrola flashe**; bot spot → **místo bota**; game units → „j.“ („%d j.“, „j./s“)
- Career night in game: LIVE / LIVE ON 3 / Good luck, have fun kept; OVERTIME → **PRODLOUŽENÍ**; MATCH POINT → **MEČBOL**; Timeout → **Time-out**
- Jailbreak words a player types: Czech only where orders/cs.ini maps them (za mnou, seřaďte se, běžte = go); open the cells, freeze, Simon says stay English („anglicky …“)
- Get ready (Career night button) → **Připravit se**; League report (Quick sim result) → **ligové hlášení**; rival curve (co-op) → **křivka rivalů**; pickup game (co-op off-night) → **mix** (#pickup kept)
- Bot chat page: line / section / condition / flag / thread → **hláška / sekce / podmínka / příznak / vlákno**; Loner-Strike's lines vs your lines → **hlášky od Loner-Strike / tvoje hlášky**; section names in present tense, no gendered past for the bot („Umře“, „Dá headshot“, „Otázka, kolik má peněz“, „Pokyn: …“, „Prosba: …“)
- Party-game names in bot chat sections: red light, green light → **cukr, káva, limonáda**; tag → **na honěnou**; conga line → **vláček**; hide and seek → **schovávaná**
- Downloads & features → **Stahování a funkce** (title-bar button „Stahování“); speech model / order model → **model řeči / model příkazů**; size tiers Base/Small/Big kept in English (as shipped misc:voiceChoice); AI Conversation tiers Light/Full = **Lehký/Plný** (as shipped bots:tierLight/tierFull)
- Coach review lines name players in present tense („{{by}} zabíjí {{of}}“); tips to the user use counts/colon forms, never „umřel jsi“
- Earned looks (Trophy cabinet, Skin Studio mark) → **Vysloužené vzhledy** (label „Vysloužené“); jerseys / patch / engraved gun / clutch decal / MVP gold trim → **dresy / nášivka / zbraň s rytinou / clutch nálepka / zlatý lem MVP**
- Game feel in matches → **Atmosféra v zápasech**; highlights → **highlighty**; match report (MOTD) → **zpráva ze zápasu**; announcer → **hlasatel**; coach contracts / goals → **úkoly od trenéra / cíle**
- World code / world seed → **kód světa / seed světa**; New career with carry-overs → **Nová Career s přenosem**; Practice partner (league editor) → **sparingový partner**; map pool → **map pool** (as Czech players and the news/lockerroom lines say; „Limit map poolu“)
- Night stops: Stops → **Zastavení**; benefit of the doubt → **v dobré víře**; counted as leaving → **počítá se jako odchod**
- Transfers: loyalty / pull (other clan's) → **loajalita / přitažlivost** („tah“ reads as a move/turn); approach (a player) → **oslovit / pokus přetáhnout**
- Bot chat Locker reminders: English {said}/{ask} from code framed after a colon („{other} v ircu: {said}“, „dneska teda: {ask}“); Jailbreak warden bot lines use the game's order names (simon říká, červená zelená, freeday, do ringu)
- server.json (rust): fence (gamelimits, Linux sandbox) → **sandbox hry**; dry run in messages → **průchod nanečisto**; Steam's Verify integrity → **„Ověřit integritu herních souborů“**; path corners (editor) → **body** cesty
- server.json counts without a plural key use colon/limit forms („Počet bodů rampy: nejvýš {{max}}.“, „max. znaků: {{max}}“); info_compile_parameters field names (Map (BSP), Brushes (CSG), Normal) stay English
- Skin Studio slots → **První osoba / V rukou / Na zemi / Model hráče**; recolor modes Tint / Hue / Color → **Tón / Odstín / Barva**; put in my game / take out → **Dát do hry / Vyndat**; Send to my server / Take off → **Poslat na můj server / Sundat**
- Tactics: stop → **bod**; post-plant spot → **pozice**; group → **skupina**; pistol round → **pistolové kolo** (short „Pistolovka“); Buy anyway → **Force buy**; Only when asked → **Jen na povel**; template names kept where clans keep them (Rush, Execute, Split, Default, Fake, Stack, Eco rush, Anti-eco), others Czech (Prázdný plán, Kontakt, Pick a jedem, Plant a držet, Push a ústup, Držet a retake)
- Weapon Studio: fire modes Semi / Auto / Burst / Pump / Bolt → **Jednotlivě / Automat / Dávka / Pumpa / Opakovačka**; split / child → **rozpad / dílčí projektil**; triggers Fire / Alt fire → **Střelba / Alt. střelba**; weapon logic / logic graph → **logika zbraně / graf logiky**; Part only → **Jen část**
- Export for any server → **Export pro jakýkoli server**; chat commands (server aliases) → **Chatové příkazy**; Color vision → **Barevné vidění**
- Map editor 2.0: invalid solid → **neplatné těleso** (neplatná tělesa); Triangulate → **Triangulovat** (menu „Úpravy › Triangulovat neplatná tělesa“); Terrain tool → **Terén** (Vytvořit / Tvarovat / Malovat; Zvednout, Snížit, Zarovnat, Vyhladit, Šum, Schůdné; falloff = útlum, cell = buňka); Ramp tool → **Rampa** / Surf ramp → **surf rampa**; Background pictures → **Obrázky na pozadí**; Texture lights → **Světelné textury**; decal → **decal** (decaly; tool „Decal“); sky box kept; compile profile → **profil kompilace**, switch → **přepínač**; path corner → **bod cesty**
- Quick bot test panels: Timings → **Časy**; hot spot → **horké místo**; stuck spot → **místo zaseknutí**; Map simulator weapon test → **Test zbraně** (Time to kill = Čas na zabití, Win share = Podíl výher)
- Šatna chat lines (lockerroom say/reply/label): lowercase colloquial Czech WITHOUT diacritics, as line "Career chat voice" above (bejt, jedem, novej; lead 2026-12-22), no first-person past for a bot or the captain (present tense or nouns); IRC formats: „* téma změněno: „…““, „* {{name}} má teď nick {{name}}|x“, „* {{name}} je pryč: …“, „* {{name}} opouští #kanál“, „* {{name}} odchází (důvod)“; fx chips colon form („{{who}}: morálka stoupne“, fx.someone „Člen klanu“)
- Bot friend tag "Friend" → **V přátelích** (gender-neutral); Add friend → **Přidat do přátel**; "X is your friend now" → „Přidáno do přátel: X.“; Spray pool → **Spreje botů**; Soundboard kept
- Bot memory moments: noun/colon forms with arrows, no gendered past („Zabití nožem na mapě {{map}}: {{bot}} → ty“); feelings „má tě v oblibě / moc tě nemusí / nemůže tě vystát“
- Career seasons **Jaro / Léto / Podzim / Zima**; lineup moods (−5…5): Má tě po krk · Zuří · Má na tebe pifku · Mračí se · Drží si odstup · Neutrální · V pohodě · Má radost · Drží s tebou · Skočí za tebe do ohně · Rodina
- Clan names in news/headlines: present tense singular verb („{{w}} poráží {{l}}“) or „klan {{clan}}“; grudge tag, label and HLTV reason **ZÁŠŤ / Zášť** (one word; «odveta» means rematch); reputation Pochybná / Neznámá / Uznávaná / Slavná
- Šatna memories (lockerroom mem.*): full spelling, noun/colon forms „Tvoje rada: …“, „Tvůj slib: …“; system IRC lines and [league] admin lines keep diacritics
- People: hobby → **koníček**; named-bot skills **Míření / Reflexy / Agresivita / Týmovost**, levels **Nováček / Průměr / Dobrý / Profík**; never-together pair → dvojice **„nikdy spolu“**
- Playtest → **„Vyzkoušet ve hře“**; Play (section, in running text) → „v části Hrát“
- Practice: practice review → **Rozbor**; era demos → **Dobová dema**; dry run → **Nanečisto**; build a drill → spots **místo bota / spawn / místo plantu**; jumpthrow kept
- Test range: power captions after a colon as lowercase fragments; units **j.**, speed **j./s**; knockback → **odhození**; Stock player → **běžný hráč**; cooldown kept
- Base Builder: builder → **stavitel** (bot stavitel); ZP ammo packs kept („ammo pack“); extra items → **Extra předměty**
- Add existing servers (servers:adoptServers / addExisting / server:adopt.*) → **Přidat server, který už provozuješ** (shipped label, quoted the same everywhere); Remove from this computer only → **Odebrat jen z tohoto počítače**; Look for servers → **Hledat servery**; Try N (night stops) → **Pokus N**
