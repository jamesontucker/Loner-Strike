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
(defuse kit kept) · Badges Odznaky · Beta **Beta** (kept: Czech software and players say beta) ·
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
