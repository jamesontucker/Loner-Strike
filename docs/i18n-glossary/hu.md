# Hungarian (hu) glossary

AMX Mod X code `hu`. Written for Hungarian CS 1.6 / CZ players: the generation that grew up on
net café LANs and Hungarian public servers (zombi, JB, DM, fun szerverek), and today's mix and
clan players on Discord. Hungarian CS talk mixes English terms with Hungarian suffixes (botok,
spawnol, kempel, rusholni, fraggel, kickel, bannol) next to plain Hungarian words (pálya, kör,
meccs, csapat, célkereszt). Write what they type in chat and on forums, not a dictionary.

## Tone

- **Informal „te”** (te, a te, neked; imperative „Válassz”, „Nyomd meg”, „Indítsd el”). Loner-Strike
  talks like a teammate; Hungarian gaming communities, Discord and server plugins all say te.
  Never „Ön/Önök” or „kérjük”.
- **Buttons and menu items: noun of action (-ás/-és) or short noun**, as in Windows, macOS and
  Steam in Hungarian: „Mentés”, „Mégse”, „Bezárás”, „Vissza”, „Telepítés”, „Pályaváltás”.
  When a noun is clumsy, a short imperative is fine on buttons that act on something concrete
  („Csatlakozás” rather than „Csatlakozz”). **Instructions in sentences: imperative te**
  („Válassz egy pályát”, „Nyomd meg az F3-at”, „Kattints a „Javítás” gombra”).
- **Busy labels** (shown next to a spinner, ending in „…”): action noun + „…”, the Hungarian
  software norm (Steam: „Letöltés…”, „Betöltés…”): „Mentés…”, „Betöltés…”, „Olvasás…”,
  „Telepítés…”, „Küldés…”, „Importálás…”, „Feldolgozás…”; with an object: „{{map}} másolása…”,
  „Csatlakozás: {{name}}…”. The done state is the adverbial participle: „Mentve”,
  „Telepítve”, „Hozzáadva”, „Visszavonva.”
- **Errors**: „Nem sikerült …-ni” („Nem sikerült elérni az appot.”, „Nem sikerült hozzáadni a
  fájlt.”); with an outside reason in parentheses: „Nem sikerült megnyitni a linket ({{reason}}).”
  Something wrong: „Hiba történt. Próbáld újra.”
- **Length**: Hungarian runs ~20-30% longer than English and words are long (agglutination).
  Tabs, sidebar items and buttons take the shortest common word.
- **Typography**: quotes „…” (inner »…«), en dash „–” with spaces, decimal comma („4,2 MB”,
  „0,5 mp”), thousands with a space in prose („16 000”) but keep „$16,000” where the text
  shows the game's own money. Times „1:45”. Always ő ű (double acute); never õ û or ô.
  No space before : ? !. Sentence case everywhere (only the first word capitalized: „Pálya
  váltása”, „Mentések és alapértelmezések”).
- **Units**: KB, MB, GB, ms, mp (másodperc), perc, ó (óra), nap; compact spots „p” and „n” are
  avoided: „{{n}} perc”, „{{n}} ó”, „{{n}} napja”. „{{n}} órája” / „{{n}} napja” for „ago”.
- **Lists**: `listSep` „, ”, `listLastSep` „ és ” (no comma before és). `sentenceSep` „. ”.
- **UI names inside a sentence go in „…”** (pages, tabs, buttons, options, pins, node titles),
  and the suffix goes on a helper noun after the quote: „a „Javítás” gombra”, „a „Ki csatlakozhat”
  fülön”, „a „Beállítások” oldalon”, „a „Demó rögzítése” beállítást”. Never glue a case suffix
  to a quoted name („Javítás”-ra).
- **Inserted names `{{name}}`, `{{map}}`, `{{game}}`, `{{mode}}`…**: never put a suffix on the
  placeholder (vowel harmony and the a/az article can't be known). Use a helper noun that takes
  the suffix („a(z) {{map}} pályán”, „a(z) {{name}} szerverhez”, „a(z) {{mode}} módot”), a colon
  form („Pálya: {{map}}”, „Csatlakozás: {{name}}…”), or a postposition that needs no suffix
  („{{name}} számára”, „{{game}} mellett”, „{{name}} nélkül”). The article before a placeholder is
  „a(z)”; drop it where the sentence allows. Numbers go before an unsuffixed noun: „{{count}}
  bot”, „{{n}} perc”. Same for `%s` in game: „Pálya: %s”, „%s kirúgva” style.
- **Plurals**: `_one` and `_other` (CLDR). A noun after a number stays singular in both forms,
  and so does the verb: „1 bot csatlakozott” / „5 bot csatlakozott”, „3 pálya”, „10 kör”.
  The two forms are often identical; that's correct. **Ordinals**: `_ordinal_other` only,
  number with a dot: „minden {{count}}. hullám”.
- **Things, not people**: „Lost track of X” = „Elvesztettük a(z) X nyomát.” / „Nem követhető
  tovább: X.”
- **Game and OS menus** keep the names the user sees: CS 1.6 in English shows „New Game”, „Find
  Servers”; Windows/macOS in Hungarian („Alkalmazások”, „Kuka”, „Engedélyezés”).
- **Loanword suffixes**: hyphen only when the written word ends in a letter not pronounced or
  pronounced differently (node → not used; „config” → „configot”, „spawn” → „spawnt”, „nav” →
  „navot”, „AWP-t”, „HUD-ot”, „FPS-t”, „CT-k”, „T-k”, „F3-at”, „de_dust2-n” avoided: „a
  de_dust2 pályán”).

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X,
Metamod-P, ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB, E-Bot,
playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`,
`/ready`, `nominate`), cvars, file names, key names in `{{...}}`, MR12/MR15, HLTV, RCON, UPnP,
SteamID, Quake announcer lines (First blood, Headshot, Godlike), mode names players type.

## Game terms

| English | Hungarian | Note |
|---|---|---|
| game mode / mode | játékmód / mód (módot, módok) | „mod” only for installed content |
| mod | mod (modot, modok) | installed content |
| add-on | kiegészítő | extras on top of any mode |
| map | pálya (pályát, pályák) | Hungarian CS players say both; app text uses „pálya”; map names never translated; compounds: pályalista, pályaváltás |
| round | kör | „5. kör” |
| match | meccs | |
| Match mode | Meccs mód | 5v5 |
| scrim / pick-up game | scrim / mix | |
| warmup | bemelegítés (warmup) | |
| knife round | késes kör | |
| half-time | félidő | |
| overtime | hosszabbítás | |
| freeze time | freezetime | buying time at round start |
| tactical pause | taktikai szünet | |
| captain | csapatkapitány | |
| side | oldal | |
| draw | döntetlen | |
| bot | bot (botot, botok) | |
| bot style | botstílus | |
| bot difficulty | botnehézség | Könnyű / Normál / Nehéz / Szakértő |
| personality | személyiség | |
| tilt | tiltel, tilt | |
| learn a map / teach bots a map | pálya megtanulása / pályát tanítani a botoknak | builds the .nav |
| nav / navigation mesh | nav (nav fájl, .nav) / navigációs háló | |
| waypoint | waypoint | other bot programs' paths |
| hint (map tool) | jelölés | camp/sniper marks for bots |
| team / teammate | csapat / csapattárs | |
| Terrorists / Counter-Terrorists | terroristák / terroristaelhárítók | short: T / CT (a T-k, a CT-k) |
| frag / kill | frag / kill, ölés | „ölések” on scoreboards |
| death | halál | |
| headshot | headshot (HS), fejlövés | |
| spawn / respawn | spawn / respawn; spawnol / respawnol (újraéled) | spawn point: spawnpont |
| spawn protection | spawnvédelem | |
| knocked down / down (revivable) | leütve / földön | never „meghalt” |
| fall | esés, leesik | |
| walk (key) | sétálás; „A botok sosem futnak” | |
| buy / buy time / buy menu | vásárlás / vásárlási idő / vásárlómenü | |
| money | pénz | „$16,000” stays |
| bomb / bomb site | bomba / bombahely (A / B) | |
| plant / defuse | élesít (plantol) / hatástalanít (defuse) | as the Hungarian CS client says: „A bomba élesítve”; planter: bombaélesítő |
| defuse kit | hatástalanító készlet (defuse kit) | |
| hostage / rescue | túsz / kiment | |
| knife | kés | |
| AWP, Scout, Deagle, HE grenade | AWP, Scout, Deagle, HE gránát | weapon names as the game shows |
| nade / flash / smoke | gránát / flash (vakító) / smoke (füst) | |
| friendly fire | friendly fire (csapatsebzés) | |
| bunnyhop | bunnyhop, bhop | |
| camp / camper | kempel / kemper | |
| rush | rush, rusholni | |
| eco / clutch | eco / clutch | |
| spray | spray (logo); sprayel (bullets) | |
| wallhack, aimbot, spinbot, triggerbot | wallhack, aimbot, spinbot, triggerbot | |
| crosshair | célkereszt | |
| unlimited / infinite | végtelen (lőszer, pénz, gránát) | |
| races (Warcraft 3) | fajok | |
| say (chat command) | „írd be: /rtv” | |
| hacker (bot style) | hacker | |
| lobby / regular | lobbi / törzsjátékos | |
| player slot | slot (helyek) | |
| scoreboard | eredménytábla | |
| spectator | néző | |
| vote / rock the vote | szavazás / Rock the Vote (rtv) | |
| nominate | jelöl | |
| map rotation / map change / next map | pályarotáció / pályaváltás / következő pálya | |
| time limit | időkorlát | |
| callouts | callout-ok (helynevek) | |
| demo | demó (demót, demók) | |
| God mode / noclip | God mode / noclip | |
| kick / ban | kirúg (kick), kitilt (ban); kickel / bannol in chat-like lines | menu items: „Kirúgás”, „Kitiltás 1 órára” |
| mute | némít | |
| slay / slap | slay / slap | |
| skin / player model | skin / játékosmodell (modell) | |
| HUD / FPS / ping / radar | HUD / FPS / ping / radar | |
| texture pack / sound pack | textúracsomag / hangcsomag | |
| round-end music | kör végi zene | |
| Quake sounds | Quake hangok | |
| Game Mode Menu | Játékmód-menü | F3 |
| Quick bar | Gyorssáv | F4 quick menu: gyorsmenü |
| AI Conversation | MI-beszélgetés | |
| AI & voice (server tab) | MI és hang | |

## Game modes

Kept as players say them: Deathmatch (DM), Gun Game, Zombie Plague, Zombie Escape, Surf,
Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak (JB), Base Builder, SoccerJam, SuperHero,
Battle Royale, Scoutz & Knivez, Match (5v5) → „Meccs (5v5)”. Hungarian players say „zombi
szerver”, „JB szerver”, „surf pálya”. Translated: Classic „Klasszikus”, Free for all „Mindenki
mindenki ellen”, (Teams) „(csapatok)”, (Solo) „(egyéni)”, Knife Arena „Késaréna”, Pistols Only
„Csak pisztoly”, Deagle Only „Csak Deagle”, AWP Only „Csak AWP”, Grenade War „Gránátháború”,
Fun „Fun” (Hungarian servers call it fun szerver), Racing „Verseny”, Last Stand „Utolsó
védvonal”, Hide and Seek „Bújócska”, Duos „Párosok”, Squads „Osztagok”.

## App terms

| English | Hungarian | Note |
|---|---|---|
| app | app (appot, appban) | Loner-Strike itself |
| game | játék | |
| phone / phone panel | telefon / telefonos panel | |
| server / dedicated server | szerver / dedikált szerver | |
| host / hosting | hostol / hosztolás → „szervert futtat”, hosting | |
| machine | gép (Linux gép) | rented server box |
| setup / set it up | beállítás, telepítés / beállítani | wizard: „Telepítő”; „Teljes telepítés” |
| Repair | Javítás | |
| build / compile | fordítás, lefordít | |
| plugin | plugin (plugint, pluginok) | |
| settings | beállítások | |
| admin / moderator / owner / VIP | admin / moderátor / tulajdonos / VIP | |
| role | szerep | |
| backup / restore | biztonsági mentés (mentés) / visszaállítás | |
| defaults / original | alapértelmezés / eredeti | |
| editor | szerkesztő | |
| update | frissítés, frissít | |
| download | letöltés, letölt | |
| install / uninstall | telepít / eltávolít | |
| folder / file | mappa / fájl | |
| log | napló | |
| preset | preset (presetet, presetek) | |
| token | token | |
| AI agent | MI-ügynök | |
| port / router / firewall | port / router / tűzfal | |
| relay | relay (továbbító) | |
| console | konzol | |
| favorite | kedvenc | |
| hidden | rejtett | |
| built in | beépített | |
| card (tile) | kártya | |
| pack | csomag | |
| remix | remix | |
| Show in folder | Megjelenítés a mappában | |

## Page names (keep identical everywhere)

| English | Hungarian |
|---|---|
| Play | Játék |
| Bots | Botok |
| Rules | Szabályok |
| Fun / Fun & effects | Fun / Fun és effektek |
| Add-ons | Kiegészítők |
| Rotation & extras | Rotáció és extrák |
| Players | Játékosok |
| Moderation | Moderálás |
| Stats | Statisztika |
| Admins | Adminok |
| Welcome page | Üdvözlőoldal |
| Play with friends | Haverokkal |
| Find servers | Szerverkereső |
| Maps | Pályák |
| Mods | Modok |
| Skins & models | Skinek és modellek |
| Sounds | Hangok |
| Get more | Továbbiak |
| Servers | Szerverek |
| Tools | Eszközök |
| Settings | Beállítások |
| Health (server tab) | Állapot |
| Overview (server tab) | Áttekintés |

## UI verbs

| English | Hungarian |
|---|---|
| Save / Cancel / Close / Back / OK | Mentés / Mégse / Bezárás / Vissza / OK |
| Try again / Retry | Újra / Próbáld újra (sentences) |
| Undo / Redo | Visszavonás / Mégis |
| Add / Remove / Delete | Hozzáadás / Eltávolítás / Törlés |
| Install / Reinstall / Update | Telepítés / Újratelepítés / Frissítés |
| Start / Restart / Stop | Indítás / Újraindítás / Leállítás |
| Switch / Change | Váltás / Módosítás |
| Copy / Rename / Edit | Másolás / Átnevezés / Szerkesztés |
| Search / Show / Hide | Keresés / Megjelenítés / Elrejtés |
| Pick / Choose | Kiválasztás / Választás… |
| Look again / Check again | Keresés újra / Ellenőrzés újra |
| Got it / Done | Értem / Kész |
| Dismiss | Elvetés |
| Forget | Elfelejtés |

## Keys

Hungarian keyboards print mostly English labels; Windows names them in Hungarian where there
is no label: Ctrl, Cmd, Shift, Alt, Delete (Del), Backspace, Enter, Esc, Szóköz, Tab, Insert,
Home, End, Page Up, Page Down, Caps Lock, Pause; arrows Fel / Le / Balra / Jobbra; Bal egérgomb,
Jobb egérgomb, Középső egérgomb, Egér 4, Egér 5, Görgő fel, Görgő le; Num Enter, Num {{key}}.

## In game (loner_hu.txt)

- Accented letters (á é í ó ö ő ú ü ű) are 2 bytes each: chat ~190 bytes, toasts 128, menu page
  512. Keep lines short; prefer short words.
- Same tone (te). Chat tags stay short: „Játékmód”, gyorsműveletek.
- Jailbreak: warden „parancsnok” (Warden), guard „őr”, prisoner „rab”, rebel „lázadó”, freeday,
  freekill, last request (LR) stay as the HU JB scene says them; kill on sight „KOS: lőni”.
- Battle Royale: zone „zóna”, safe zone „biztonságos zóna”, loot „loot”, crate „láda”, supply
  drop „ellátmány”, squad „osztag”, drop in „ugrás”, rarity Gyakori / Nem gyakori / Ritka /
  Epikus / Legendás.
- Last Stand: wave „hullám”, armory „fegyvertár”.
- compass: É, ÉK, K, DK, D, DNy, Ny, ÉNy.
- revive „feléleszt, felélesztés”; down „FÖLDÖN”.

## Server hosting terms

| English | Hungarian | Note |
|---|---|---|
| join (a server) | csatlakozás, csatlakozik; button „Csatlakozás” | |
| join password / console password | csatlakozási jelszó / konzoljelszó | RCON stays |
| Who can join | Ki csatlakozhat | |
| this computer | ez a számítógép / a gép, amin a Loner-Strike fut | |
| Wipe and rebuild | Újraépítés tisztán | |
| Valve's server files | a Valve szerverfájljai | |
| bot brain | botagy | |
| tick rate | tickrate | |
| start options | indítási beállítások | |
| Public address | Nyilvános cím | |
| crash | összeomlás | |
| fast downloads | gyors letöltés (FastDL) | |
| service | szolgáltatás | |
| SSH key / fingerprint | SSH-kulcs / ujjlenyomat | |
| provider / plan | szolgáltató / csomag | |
| AFK players | AFK játékosok | |
| Daily restart | Napi újraindítás | |
| invite | meghívó, meghív | |
| report (/report) | jelentés, jelent | |
| chat log | chatnapló | |
| swear filter | káromkodásszűrő | |
| ban for good / timed ban | végleges kitiltás / időszakos kitiltás | |
| player history | játékoselőzmények | |
| stats & ranks | statisztika és rangok | K/D, HS stay |
| claim (a server) | igénylés, igényel | |
| supporter (VIP) | támogató (VIP) | |
| application (moderator) | jelentkezés | |
| VIP perks / spawn gear | VIP-előnyök / spawnfelszerelés | |
| abilities | képességek | dupla ugrás, csáklya, noclip, God mode |
| delay (HLTV) / broadcast | késleltetés / közvetítés | |
| Find servers tabs | Internet / Kedvencek / Előzmények / LAN | |

## Map editor (editor)

| English | Hungarian | Note |
|---|---|---|
| pick / selection | kijelöl / kijelölés | |
| brush / world brush / brush entity / point entity | brush / world brush / brush entitás / pont entitás | mappers keep brush |
| entity / classname / key / value | entitás / classname / kulcs / érték | |
| face | lap (face) | |
| texture / WAD | textúra / WAD | |
| compile | fordítás (lefordít) | |
| Playtest / Publish | Teszt játék / Közzététel | |
| leak / pointfile | leak / pointfile | |
| prefab / visgroup / grid | prefab / visgroup / rács | |
| snap to grid | rácshoz igazítás | |
| hollow / carve / merge / clip | Kivájás / Kivágás / Összevonás / Vágás | |
| unit (map) | egység | „32 egységes doboz” |
| vertex | csúcs (vertex) | |
| wireframe / collision | drótváz / ütközés | |
| orbit / pan | körbeforgatás / mozgatás | |
| right-drag / left-drag | jobb gombos húzás / bal gombos húzás | |
| Outline / Inspect / Checks / History | Szerkezet / Tulajdonságok / Ellenőrzések / Előzmények | |
| button (map entity) | gomb (pályán) | |

## Tools and Game Mode Studio

| English | Hungarian | Note |
|---|---|---|
| node / pin / wire | csomópont / pin (pint, pinek) / vezeték | Blender's Hungarian also says csomópont |
| graph | gráf | |
| event / function / macro | esemény / függvény / makró | |
| variable / struct / enum / array / map (collection) | változó / struct / enum / tömb / map (szótár) | |
| flow (pins) | végrehajtás (végrehajtási pinek) | |
| Then / True / False | Utána / Igaz / Hamis | |
| Event Graph | Event Graph | Blueprint name |
| data table / track / key (keyframe) | adattábla / sáv / kulcskocka | |
| breakpoint / test run | töréspont / tesztfutás | |
| snippet / library | snippet / könyvtár | |
| map maker | pályakészítő | |

Node titles: events are noun + past participle or simple statement („Kör elindult”, „Játékos
meghalt”, „Bomba élesítve”); actions are action nouns or object + verb noun („Fegyver adása”,
„Életerő beállítása”, „Kör befejezése”, „Pályaváltás”); getters are nouns („Életerő”, „Csapat”,
„Pénz”); checks are questions as phrases („Bot-e”, „Életben van-e” → shorter „Él?”: use „Bot?”,
„Él?”, „Érvényes?”). Help text quotes node and pin names in „…”.

## Feature names

Follows docs/i18n-glossary/feature-names.md.

| English | Hungarian |
|---|---|
| Game Mode Studio / Studio (short) | Játékmód-stúdió / Stúdió |
| Creature Studio / Plugin Studio | Lénystúdió / Pluginstúdió |
| Game Mode Menu (in game) | Játékmód-menü |
| Tools | Eszközök |
| Map viewer / Radar maker / Spray maker / Nav fixer | Pályanéző / Radarkészítő / Spraykészítő / Nav-javító |
| Callouts | Callout-ok (kept: Hungarian players say „callout”, „callolni”) |
| Crosshair & config | Célkereszt és config („config” kept: what players call cfg) |
| Replay | Visszajátszás |
| Demo / Demos | demó / demók (Hungarian spelling of the word players use) |
| Timeline / Custom Event | Idővonal / Egyéni esemény |
| Community | Közösség |
| Add-ons / Presets | Kiegészítők / Presetek (kept: Hungarian gamers say preset) |
| Kit | készlet (defuse kit: hatástalanító készlet) |
| Badges | Jelvények |
| Beta | Béta |
| Effects, Rotation, Overview, Mods, Skins | Effektek, Rotáció, Áttekintés, Modok, Skinek |

## Community, creatures, spray, people

| English | Hungarian |
|---|---|
| creation | alkotás |
| publish / unlist | közzététel / listázás visszavonása |
| entry | bejegyzés |
| credits | közreműködők, készítők |
| permission | engedély |
| Browse / Installed / Publish / Yours | Böngészés / Telepítve / Közzététel / Tieid |
| creature / NPC | lény / NPC |
| health (HP) | életerő (HP) |
| wave | hullám |
| turret | lövegtorony |
| melee / ranged | közelharci / távolsági |
| spray layer / canvas / template | réteg / vászon / sablon |
| play styles Rusher, Roamer, Lurker, Camper, Ninja | stay |

## Setting option labels (game file `loner_hu.txt`, GMS_*; quoted in rules notes)

| English | Hungarian |
|---|---|
| Fixed / Fill server / Per human (bot_quota_mode) | Fix / Szerver feltöltése / Emberenként |
| Normal / Minimal / Radio / Off (bot_chatter) | Normál / Minimális / Rádió / Ki |
| Friendly / Normal / Toxic (lobby mood) | Barátságos / Normál / Toxikus |
| Closet / Mixed / Rage (hack level) | Rejtett / Vegyes / Rage |
| Plain / Mild / Normal / Strong / Exaggerated (personality) | Egyszerű / Enyhe / Normál / Erős / Eltúlzott |
| Rarely / Their own way / Mostly / Always (obey) | Ritkán / A maguk módján / Többnyire / Mindig |
| Players vote / Next on the list / Random from the list | A játékosok szavaznak / Következő a listán / Véletlen a listáról |
| Bots can be rude / Bots answer you | A botok bunkók lehetnek / A botok válaszolnak neked |
| Spawn protection / Welcome screen | Spawnvédelem / Üdvözlőképernyő |
| None / Remove / Random | Nincs / Eltávolítás / Véletlen |

Bot styles (games): Eredeti, Kezdő lobbi, Pub szerver, Vegyes lobbi, LAN-parti, Matchmaking,
Öreg motorosok, Veteránok, Fókuszált (Locked in), Istenek (Gods), Hackerek.

Server UI names: Shared control „Közös irányítás”, Who can join „Ki csatlakozhat”, Direct
„Közvetlen”, Anyone with the address „Bárki a címmel”, Listed on Steam „Listázva a Steamen”, This
network „Ez a hálózat”, Player slots „Játékoshelyek”, Backup & restore „Mentés és visszaállítás”,
Backups & defaults „Mentések és alapértelmezések”, Run full setup „Teljes telepítés futtatása”,
Copy diagnostics „Diagnosztika másolása”, Use on your phone „Használat telefonon”, My plugins
„Pluginjaim”, Website, downloads & Discord „Weboldal, letöltések és Discord”, Security and health
„Biztonság és állapot”, AI & voice „MI és hang”.

## Tool names and more settled terms (2026-12-04)

| English | Hungarian |
|---|---|
| Map editor / Map doctor / Map simulator / Map viewer | Pályaszerkesztő / Pályadoktor / Pályaszimulátor / Pályanéző |
| Radar maker / Spray maker / Sprite maker / Nav fixer | Radarkészítő / Spraykészítő / Sprite-készítő / Nav-javító |
| Bot people / Textures & models | Botemberek / Textúrák és modellek |
| My library (sidebar group) | Gyűjteményem |
| My mode (Studio panel) / Your modes | Saját mód / Módjaid |
| creature (Creature Studio) | lény, pl. lények |
| prefab / snippet / library item | prefab / snippet / könyvtárelem |
| Details (panel) | Részletek |
| Timeline / Custom Event (in sentences) | idővonal / egyéni esemény (lowercase mid-sentence) |
| map marker / map kit / mode map kit | pályajelölő / pályakészlet / mód-pályakészlet |
| place name (nav) / area (nav) | helynév / terület |
| hint (bot map mark) | jelölés |
| leak line | leakvonal |
| cover card (community) | borítókártya |
| playtest | tesztjáték |
| report (simulation) | jelentés |
| bot-minute | botperc |
| unit (map) | egység |
| face (brush) | lap |
| corner / vertex | csúcs |
| busy “Working…” | Feldolgozás… |
| Undone. / Done. | Visszavonva. / Kész. |
| Lost track of X | Elvesztettük a(z) X nyomát. |
| Couldn't reach the app. | Nem sikerült elérni az appot. |
| Try again (button) | Újra |
| … isn't there any more | … már nincs meg |

Inserted names: „Pálya: {{map}}”, „{{name}} eltávolítása…” (the action noun after a name needs no
suffix on the name), „Eltávolítod: {{name}}?”, „a(z) {{name}} szerveren”. Never „{{name}}-t”,
„{{map}}-on”, „{{version}}-s”.
