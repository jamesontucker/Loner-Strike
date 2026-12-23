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
| kick / ban / unban | kirúg (kick; kickel in chat-like lines) / ban, bannol, bannolás / ban feloldása | Hungarian players say ban/bannol, never „kitilt”: „Ban 1 órára”, „Végleg bannolva: {{name}}”, „Bannolás (d)” admin flag, in game „%s bannolása %d percre?”. Kick menu item „Kirúgás” |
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
Battle Royale, Last Stand (a mode name like Zombie Escape; never „Utolsó védvonal”;
„Last Standet”), Scoutz & Knivez, Match (5v5) → „Meccs (5v5)”. Hungarian players say „zombi
szerver”, „JB szerver”, „surf pálya”. Translated: Classic „Klasszikus”, Free for all „Mindenki
mindenki ellen”, (Teams) „(csapatok)”, (Solo) „(egyéni)”, Knife Arena „Késaréna”, Pistols Only
„Csak pisztoly”, Deagle Only „Csak Deagle”, AWP Only „Csak AWP”, Grenade War „Gránátháború”,
Fun „Fun” (Hungarian servers call it fun szerver), Racing „Verseny”, Hide and Seek „Bújócska”, Duos „Párosok”, Squads „Osztagok”.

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
| ban for good / timed ban | végleges ban / időszakos ban | |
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
| Playtest / Publish | Tesztjáték / Közzététel | same word in the editor and the Studio |
| leak / pointfile | leak / pointfile | |
| prefab / visgroup / grid | prefab / visgroup / rács | |
| snap to grid | rácshoz igazítás | |
| hollow / carve / merge / clip | Kivájás / Kivonás / Összevonás / Vágás | carve is CSG subtract; „Kivágás” is only the clipboard Cut |
| unit (map) | egység | „32 egységes doboz” |
| vertex | csúcs (vertex) | |
| wireframe / collision | drótváz / ütközés | |
| orbit / pan | körbeforgatás / pásztázás (map editor), mozgatás elsewhere | |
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

## Studio and Game Mode Studio nodes (settled while translating)


Node title style: events = noun + past participle („Kör elindult”, „Játékos meghalt”,
„Játékos spawnolt”, „Bomba élesítve”); actions = object + verb noun („Fegyver adása”,
„Életerő beállítása”); Get X = noun („Életerő”), Set X = „X beállítása”; checks = short
questions („Bot?”, „Él?”, „Érvényes?”). „{{name}}” never takes a suffix: „{{name}} beállítása”,
„{{name}} hívása”.

| English | Hungarian | note |
|---|---|---|
| Round Started / Player Killed / Player Spawned | Kör elindult / Játékos meghalt / Játékos spawnolt | starter events |
| Branch / Sequence / Delay / For Each Player | Elágazás / Sorozat / Késleltetés / Minden játékosra | |
| Then / True / False / Flow | Utána / Igaz / Hamis / Végrehajtás | pins |
| Function / Pure Function / Macro | Függvény / Tiszta függvény / Makró | |
| Promote to Variable / Local Variable | Változóvá alakítás / Helyi változóvá alakítás | |
| Collapse to Function/Macro | Összevonás függvénybe/makróba | |
| Custom Event | Egyéni esemény | |
| reroute point | terelőpont | breakpoint = töréspont |
| comment (box) | megjegyzés | |
| bookmark | könyvjelző | |
| minimap | minitérkép | |
| canvas | vászon | |
| Quick check / Full check | Gyors ellenőrzés / Teljes ellenőrzés | |
| Test run / Playtest / Install | Tesztfutás / Tesztjáték / Telepítés | |
| map marker / map kit / map advice | pályajelölő / pályakészlet / pályaajánlás | |
| My mode (panel) / Your modes / Make it mine | Saját mód / Módjaid / Legyen az enyém | |
| casting | típusellenőrzés (casting) | |
| Starter library / My library | Kezdőkönyvtár / Saját könyvtár | |
| host setting (Setting) | beállítás (hostok által módosítható) | |
| Get Variable / Get {{name}} | Változó lekérése / {{name}} lekérése | Set: {{name}} beállítása; Add: hozzáadás |
| Debugging / Resume | hibakeresés / Folytatás | |
| Playtest build | tesztjáték-build | |
| scope (variable) | hatókör | |
| Call {{name}} / Set Timer by {{name}} | {{name}} hívása / Időzítő beállítása: {{name}} | |
| Find Marker | Jelölő keresése | |
| event graph (generic) | eseménygráf | „Event Graph” stays as the name |
| Details · X | Részletek · X | |
| label (setting) / choices | felirat / lehetőségek | |
| start value | kezdőérték | |
| Make X / Break X / Set Field | X létrehozása / X szétbontása / Mező beállítása | struct, vector, color… |
| Timeline: {{name}} | Idővonal: {{name}} | |
| My library / Save to my library | Saját könyvtár / Mentés a könyvtáramba | |
| attachment / bone (model) | csatolási pont / csont | |
| Step (setting) / Smallest / Largest | Lépésköz / Legkisebb / Legnagyobb | admin menu buttons „Kevesebb”/„Több” |
| Switch on X / pins.switch | Switch: X | node titles Switch on Number „Switch (szám)” |
| Then {{n}} / Out {{n}} | Utána {{n}} / Kimenet {{n}} | |
| Macro In/Out | {{name}}: be / {{name}}: ki | |
| For Loop / While Loop / Repeat / Countdown / Menu | For ciklus / While ciklus / Ismétlés / Visszaszámlálás / Menü | |
| Get Row / Get Cell / For Each Row | Sor lekérése / Cella lekérése / Minden sorra | |
| Aim Point / On Tick / Player Command / Top Players | Célzott pont / Tickenként / Játékosparancs / Legjobb játékosok | used in limits.* |
| Trigger Volume / Objective Marker / Sound Loop | Triggerzóna / Céljelölő / Hangloop | types |
| As Creature (cast) | Lényként | |
| Set Timer by Event | Időzítő beállítása eseménnyel | |
| example names | Fertőzés, Gun Game Lite, A domb királya, Egy a csőben, Juggernaut, A küldetésadó; Puskajutalom, Last Stand | |
| ease curves | Lineáris / Állandó / Gyorsuló / Lassuló / Gyorsuló-lassuló | |
| keyframe | kulcskocka | |
| Handles (type group) | Leírók | |
| X Of (getter on a player/entity) | owner + possessive: Játékos életereje, Játékos neve, Játékos osztaga, Entitás fajtája, Fájl neve | a bare „Neve” has no owner; plain world values stay nouns |
| Is Alive / Is Bot / Is Team / Is Valid | Él? / Bot? / Csapatban van? / Érvényes? | |
| Compare / And / Or / Not / Math / Random Number | Összehasonlítás / És / Vagy / Nem / Számítás / Véletlen szám | |
| Each (Repeat pin) / Done | Minden alkalommal / Kész | Done as a yes/no result (did it work) = „Sikerült” |
| Give Weapon / Strip Weapons / Switch To Weapon | Fegyver adása / Fegyverek elvétele / Váltás fegyverre | |
| stock help | „Továbblép, ha végzett.” „Lefuttatja ezt a csomópontot.” „Hagyd üresen a beállítás használatához.” „Vezeték kell bele.” „Nem kötelező.” „Az azonos nevű pinbe kötött vezeték felülírja.” „Válassz: …” „X: egy entitás (egy dolog a pályán).” | |
| examples | „Amikor elindul egy kör, lefut a(z) „T”.” / „… a(z) „T” értéke kiolvasódik, és kiíródik a szerverkonzolra.” / „A(z) „T” kiírja a szerverkonzolra, amit ad.” | article chosen by title |
| Holds (array type pin) | Tartalom | |
| To (teleport target) / To (radio recipients) / From (radio sender) | Cél / Kinek / Feladó | |
| Get Transform / Get Entity Transform | Transzformáció / Entitás transzformációja | Set: … beállítása |
| At entity / At position / Local offset / Rotation offset | Entitásnál / Pozíción / Helyi eltolás / Forgatási eltolás | |
| Velocity / Speed / Scale | Sebességvektor / Sebesség / Méretarány | |
| Spawned / Failed / Success / Moved / Failure reason | Spawnolt / Sikertelen / Siker / Elmozdítva / Hiba oka | |
| knocked down / Get Up / Bled Out | leütve, földön / Felsegítés / Elvérzett | |
| Play Sound 2D / at Location | 2D hang lejátszása / Hang lejátszása helyszínen | |
| Casting nodes | Játékosként / Lényként / NPC? / Fajtája | |
| Switch on Enum/Number/Text | Switch (enum) / Switch (szám) / Switch (szöveg) | |
| Fire Custom Event / On Custom Event | Egyéni esemény küldése / Egyéni eseménykor | |
| Objective Marker / Remove Marker | Céljelölő / Jelölő eltávolítása | |
| turret / perk / pickup | lövegtorony / perk / felvehető tárgy | |
| third/first person | külső nézet / belső nézet | |
| Kill Feed Line | Killfeed-sor | |
| radio lines / soundtrack track names | kept in English (as the game plays them) | |
| Bots orders | „Botok: …” (Fázis, Cél, Ajánlat, Terület elkerülése); one bot „Bot: Odamenés/Pozíció tartása/Követés/Szabadon engedés”; „Lény: Odamenés/Támadás/Helyben marad/MI folytatása/Menekülés ide” | |
| Map collection nodes | „Map: Hozzáadás/Eltávolítás/Keresés/Kulcsok/Értékek”; the map pin is „Map” (never „Pálya”) | array item = elem / items = elemek (never „Tárgy”, that's a game item) |
| Trigger volume / Begin/End Overlap | Triggerzóna / Átfedés kezdődik / Átfedés véget ér | |
| cooldown | cooldown (cooldownt, cooldownja; „Kész?”) | gamers say cooldown/CD; „újratöltődés” clashes with reload „újratöltés” |
| Personality influence | Személyiség befolyása | |

### Settled by the validation review

Studio pins share English words with different senses; translate each node's pin by its own meaning:

| English | Hungarian | Note |
|---|---|---|
| Map (collection pin) / Map (level) | Map / Pálya | |
| Round (rounding) / Round (CS) | Kerekítés / Kör | |
| Clear (line of sight) / Clear (weather) / Clear (empty a list) | Szabad / Tiszta idő / Ürítés | |
| Volume (sound loudness) / Volume (trigger) | Hangerő / Zóna | |
| Pitch (rotation) / Pitch (sound) | Pitch / Hangmagasság | |
| Key (keyboard) / Key (map, table) | Billentyű / Kulcs | |
| Dot / Cross (vector product results) | Szorzat | radar dot „Pötty”, icon „Kereszt” |
| By (search criterion) / By (who did it) | Mi alapján / Ki által | |
| On (entity a trail goes on) / On (switch) | Entitás / Be | |
| Normal (default level, look, difficulty) / normal (surface) | Normál / Normális | |
| Viewer (the one player who sees it) / Only Viewer | Címzett / Csak a „Címzett” | „Néző” is a spectator |
| Alive (count, group choice) / Is Alive | Élők / Él? | |
| Left / Right (HUD slot choices, direction pins) | Balra / Jobbra | |
| Beam (effect) / Radius | Fénysugár / Sugár | |
| prop (spawned model) | prop (propok) | „Tárgy” is a pickup/shop item |
| Reset on death / Back to normal on death | Visszaállítás halálkor | not „Nullázás”, not „Vissza normálba” |
| Open (gate input) | Nyitás | state toggles stay „Nyitva” |
| Amount (money) / Amount (blend 0–1) | Összeg / Mérték | |
| Reloaded (event title) | Újratöltés indult | event titles are statements |
| Is Valid (title) | Érvényes? | |
| Unkillable | Halhatatlan | |
| C4 Timer | C4-időzítő | |
| m:ss / h:mm:ss | p:mp / ó:pp:mp | |

| English | Hungarian | Note |
|---|---|---|
| banter / trash talk | ugratás / oltogatás | „szívatás” is pranking someone |
| salty / get salty | sós / besózik („Sós veterán”) | never „sózós”, „elsózza” |
| caller (team) | caller („a csapat callere”) | never „hívó” |
| a well-off bot | pénzes bot | |
| overview (map picture) | áttekintő (áttekintője) | never „overview” in text |
| debugger | hibakereső | |
| Secure / Not secure (VAC, server browser) | Biztonságos / Nem biztonságos | as Steam says |
| Show more ({{left}} left) | Továbbiak ({{left}} maradt) | |
| Which maps / demos | Mely pályák / Mely demók | „melyik” takes a singular noun |
| fills in (a page waiting for data) | itt megjelenik minden | never „megtelik” |
| replace (a value, a sound) | lecserél / felülír | never „felvált” |
| compiled away | fordításkor kiesik | |
| score 0 - 0 | 0:0 („0:0-ról”) | |
| Keep {{map}} | Marad: {{map}} | |
| Spectating (game) | Néző vagy. | |
| Arcade (preset) | Arcade | not „Árkád” |
| a quoted name starting with a vowel or with F L M N R S X as a letter | az: „az „Összes megölése””, „az „NPC spawnolása”” | |

## Map editor and tools (settled while translating)

Pan: „pásztázás” in the map editor (where move and pan appear together), „mozgatás” elsewhere. Mode kits tab: „Módkészletek”. Node titles: Do Once „Egyszer”, Do N „N-szer”, Gate „Kapu”, Print String „Szöveg kiírása”.

English | Hungarian | note
recording (Replay) | felvétel | as in health.json
map knowledge / bot knowledge | pályatudás / a botok pályatudása | as in health/nav
Studios / Test & fix / Map extras / Watch / Customize / Share | (English for now) / Megosztás | tool groups, renamed in 1.2, the new ones not translated yet
sprite frame | képkocka | „{{number}}. képkocka”
frame (camera, verb) | … a nézetbe | „Minden a nézetbe”, „A kijelölés a nézetbe”
History & restore | Előzmények és visszaállítás |
focus mode | fókusz mód; „Kilépés a fókuszból” | as in existing hu
spot / Go to / bookmark | hely / Ugrás ide / könyvjelző |
reroute point | terelőpont | as in studio.json
hint kinds | Kempelőhely / Sniperhely / Tartópont / Gomb / Ugrás / Guggolás / Kerülendő zóna / Javasolt útvonal |
Do Once / Do N / Gate / Print String | Egyszer / N-szer / Kapu / Szöveg kiírása | nodes.json not filled yet; others match studio.json (Sorozat, Minden játékosra, For ciklus, While ciklus, Sor lekérése, Minden sorra, Létrehozás, Szétbontás)
link (nav) / both ways / one way / drop | link / kétirányú / egyirányú / leesés | „Összekötés” as tool button
reach check | elérhetőség-ellenőrzés |
hiding spot | búvóhely |
beam / ledge | gerenda / párkány |
middle-/right-drag | középső / jobb gombos húzás |
orbit / fly / top-down (camera) | Körbeforgatás (Körbe) / Repülés / Felülnézet |
duplicate | Duplikálás | as in server.json editor errors
Budget (editor panel) | Keret |
Precache | Precache; precache-elt |
Content browser / Content drawer / Mine | Tartalomböngésző / Tartalomfiók / Sajátok |
dock / float | dokkolás / lebegtetés |
dock tabs Content/Inspect/Outline/Gameplay/Compile/Project/Hints | Tartalom / Tulajdonságok / Szerkezet / Játékmenet / Fordítás / Projekt / Jelölések |
component / mode kit / marker | komponens / módkészlet (short of mód-pályakészlet) / jelölő |
creature guard (ls_creature_reserve) | lényőr |
headroom | tartalék |
cordon / seal | Cordon / lezárás (égbolt / fekete) |
Paste special | Speciális beillesztés |
Transform | transzformáció |
set off / sets off / set off by | kivált / Ezt váltja ki / Kiváltja | as panels.json
texture lock / scale lock | textúrazár / méretezészár |
frame (camera, button) | Nézetbe; „… a nézetbe” |
tool bar names | Kijelölés, Mozgatás, Forgatás, Méretezés, Csúcs, Doboz, Vágás, Entitás, Textúra, Mérés, Jelölés |
shapes | Henger, Ék, Tüske, Gömb, Ív, Kúp, Tórusz |
group / ungroup / tie to entity / move to world | Csoportosítás / Csoport felbontása / Entitáshoz kötés / Áthelyezés a worldbe |
Pick groups / objects / brushes | Csoportonként / Objektumonként / Brushonként |
pan / orbit | pásztázás (editor), mozgatás (navfix/tools) / körbeforgatás |
Top / Front / Side (views) | Felül / Elöl / Oldal; Felülnézet / Elölnézet / Oldalnézet |
menus File Edit Brush View Select Map Tools Help | Fájl Szerkesztés Brush Nézet Kijelölés Pálya Eszközök Súgó |
key set | billentyűkiosztás |
leak (verb) | leakel |
world (entity 0) | world (a worldbe, a worldben) |
First map tour | Bemutató: az első pályád |

## In game and creatures (settled while translating)

English | Hungarian | note
---|---|---
spot (saved position) | pozíció | „Pozíció mentése”, /save /tp
Game Mode Menu breadcrumb | Játékmód-menü \d> … | menu titles
quick actions (F4) | gyorsműveletek |
Player tools / Admin tools / Match settings | Játékoseszközök / Admineszközök / Meccsbeállítások | F3 menu items
seconds in GMS values | „5 mp”, „0,5 mp”; minutes „10 perc”; multipliers „1,5x” |
kill on sight (KOS) | KOS, lőhető | JB_KOS „KOS, lőhető”; HUD „KOS: %s”
JB duels | Lövés lövésért / Fegyverdobás / No-scope / Kidobós (HE) / Orosz rulett / Verseny |
Simon Says / red light, green light | Simon mondja / Piros lámpa, zöld lámpa | JB_SIMON_* start with „Simon mondja”
armory / control room / vent (JB) | fegyvertár / irányítóterem / szellőző |
warday / hide and seek day | warday / bújócskanap |
JB_WHY_* reasons | finite verbs: „kinyitotta a cellákat”, „utolsóként ugrott”, „megtalálták” |
power-ups (LST) | Teljes utántöltés / Dupla fizetés / Egylövéses killek / Légicsapás |
sentry turret / turret | őrlöveg (LST item) / lövegtorony |
extraction | evakuálás | CP_EXTRACTION_*
meeting / voted out / skip | gyűlés / kiszavazva / Kihagyás | social deduction
upgrade bench / mystery box | fejlesztőpad / mystery box |
perks | Szívós, Gyors kezek, Double Tap, Quick Revive, Könnyű léptek | tags SZV GYK DT QR KL
rarity tags | G N R E L | Gyakori, Nem gyakori, Ritka, Epikus, Legendás
healing items | Kötszer, Medkit, Energiaital |
direction words | előtted / mögötted / tőled balra / tőled jobbra | „%d m %s”
RC_PLACE | %d. | added by hand (tool rejects % vs English "-")
creature templates | Zombi, Futó, Behemót, Köpködő, Kopó, Lövegtorony, Katona; HL names kept (Headcrab, Vortigaunt, Gonarch, Snark, Baby garg, Baby crab, Assassin) |
tier / enraged | szint („2. szint”) / feldühödés, feldühödve |
stand-in (model) | helyettesítő (modell) |
home range | mozgási terület |
wave spawner | hullámspawner |

## Checks, plugin diagnostics, drafts (settled 2026-12, tools graduation)

English | Hungarian | note
---|---|---
unsaved changes / Don't save / Quit without saving | mentetlen módosítások / Mentés nélkül / Kilépés mentés nélkül | quit guard; `{{what}}` after a colon: „…itt: {{what}}.”
recovery copy / draft / Recover / Discard | helyreállítási másolat / piszkozat / Helyreállítás / Elvetés |
hidden server / stock map | rejtett szerver / alappálya | test run steps are action nouns („A mód betöltése”)
run-time error | futásidejű hiba |
tag (Pawn) / deprecated / forward / native / public | tag (tagelt érték) / elavult / forward / native / public | code words stay
orphaned (pin) | árva |
`{{node}}`, `{{label}}` in checks | „{{node}}”: … colon form; never a suffix on the quote |
`check.what.*` | bare noun without article („Függvény”, „Makró”, „Struct”, „Egyéni esemény”) before „{{name}}”: |
interactable | interaktív tárgy |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar,
tabs, sentences, server.json, Studio nodes, loner_hu.txt, bot chat. Inflect the native words
like any noun.

- Career → **Career** (name, Latin letters, never „karrier”). The mode/section: „Career mód” („a Career módban”). One career in a sentence: prefer a helper noun („a Career módod”, „új Career indítása”); where a suffix is unavoidable glue it like other names (r is pronounced, no hyphen): „Careert”, „Careerben”, „Careered”, „Careerek”
- Careers (list) → **Careerek** (page title; „Careerjeid” in a sentence)
- New career → **Új Career**
- Home (career tab) → **Főoldal**
- The week / Week → **A hét / Hét**
- Locker room → **Öltöző** (the clan's IRC chat; the team's own room)
- Team (tab) → **Csapat**
- League → **Liga**
- Web (in-app browser) → **Web**
- Career settings → **Career-beállítások**
- Living world → **Élő világ**; Focused / Lively / Full → Fókuszált / Élénk / Teljes
- Custom world → **Egyéni világ**
- clan → **klán** (klánt, klánok; never „klub”, „céh”)
- clan tag → **klánjelzés** (the [aSc] bracket; „klántag” would read as clan member)
- clan fund → **klánkassza**
- night → **este** (one evening's game, never „éjszaka”): meccsest, scrimest, kupaest
- match night → **meccsest**
- scrim → **scrim** (glossary; scrimet, scrimek)
- rest night / free day → **pihenőest / szabadnap**
- Play it / Watch / Let bots play → **Én játszom / Nézem / A botok játsszák**
- hidden server → **rejtett szerver** (glossary)
- Match simulation → **Meccsszimuláció**; Quick / Light / Balanced / Full → Gyors / Könnyű / Kiegyensúlyozott / Teljes
- Tryouts → **Próbajáték** (football word Hungarian clans used)
- Transfers → **Átigazolások** (átigazolás)
- roster lock → **keretzár**
- ringer → **beugró** (beugró játékos, one night only)
- bench → **kispad** („a kispadon”); the player: cserejátékos
- Captain / Coach (role) → **Kapitány / Edző** (csapatkapitány in sentences; „Edző” as the app already ships)
- caller / in-game leader (IGL) → **caller / IGL (in-game leader)** (glossary: never „hívó”)
- Entry, AWPer, Lurker, Support, Anchor → **Entry, AWP-s, Lurker, Support, Anchor** (HU players say „AWP-s”)
- morale / form / nerve → **morál / forma / idegek**; on fire / steady / a bit cold → lángol / stabil / kicsit hideg
- Played together (chemistry) → **Együtt játszottak** (concept: összeszokottság)
- Scrim reputation → **Scrim-hírnév**
- rival / Rival skill → **rivális / Ellenfelek ereje**; Gentle / Normal / Steep → Enyhe / Normál / Kemény
- Consequences → **Következmények**; Relaxed / Standard / Hardcore → Laza / Normál / Hardcore
- Pace → **Tempó**; Your own pace / Real time → Saját tempó / Valós idő
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **rájátszás / elődöntő / döntő / tabella**
- Weekend cup / Regional cups → **Hétvégi kupa / Regionális kupák**
- World Cyber Gathering → **kept**
- Hall of Fame / Legacy / finale → **Hírességek csarnoka / Örökség / finálé** (the story's last season; „döntő” is the final match)
- Trophy cabinet / Scoreboards → **Trófeavitrin / Eredménytáblák**
- Gear (era hardware from the fund) → **Hardver** („felszerelés” is in-game gear)
- Away → **Távol** (távollét)
- Make a player → **Játékos készítése**
- Co-op / officer → **Co-op / tiszt** (Hungarian guilds' word for a member with admin rights)
- Practice → **Gyakorlás**
- Drills → **Gyakorlatok**
- Dry run → **Szárazgyakorlat**
- Practice match / sparring clan → **Edzőmeccs / sparringklán**
- Lineup library / Jump throw key → **Lineup-gyűjtemény / jumpthrow-billentyű**
- Tactics (tool) → **Taktikák**
- plan / Playbook / Saved throws → **terv / Playbook / Mentett dobások**
- Plan trail → **Tervnyomvonal**
- Quick play → **Gyors játék**
- Match reviews / the coach → **Meccselemzések / az edző**; a review → elemzés
- Quick bot test → **Gyors botteszt**
- test range → **lőtér**
- Weapon Studio / Class Studio / Skin Studio → **Fegyverstúdió / Kasztstúdió / Skinstúdió** (pattern of Lénystúdió)
- Weapons & items → **Fegyverek és tárgyak**
- base weapon → **alapfegyver**
- class → **kaszt** (kasztot, kasztok; the RPG word HU gamers use; never „osztály”)
- power / ability → **erő / képesség** (a képesség fires up to 4 erő)
- sticker / recolor → **matrica / átszínezés** (átszínez)
- Mode balance / Bot people / Bot chat → **Módegyensúly / Botemberek / Botchat**
- AI Conversation → **MI-beszélgetés** (glossary; never Chatty bots / Smarter chat)
- Bot voices → **Bothangok**
- voice pack / pack lines / live lines → **hangcsomag / csomagmondatok / élő mondatok**
- Talk vs type → **Beszéd vagy gépelés**
- Mic spammers → **Mikrofonspammerek**
- Men and women → **Férfiak és nők**
- Memory / Bots remember you → **Emlékezet / A botok emlékeznek rád**
- Bot friends → **Bothaverok** (matches „Haverokkal”)
- looks (Photo, Model, Voice) → **Kinézet (Fotó, Modell, Hang)**
- AI & voice (server tab) → **MI és hang** (glossary)
- Overlay / overlay key → **átfedés / átfedésbillentyű** (what Steam and Discord say in Hungarian)
- In-game menu → **Játékon belüli menü**
- Phone page / Use on your phone → **Telefonos oldal / Használat telefonon** (glossary)
- borderless window → **keret nélküli ablak**
- Share / share card → **Megosztás / megosztókártya**
- Steam Deck controls → **Steam Deck-irányítás**
- Get maps & more (page) → **Pályák és továbbiak** (was „Továbbiak”; „a „Pályák és továbbiak” oldalon”)
- Library (sidebar group) → **Gyűjtemény** (as servers.json; „a Gyűjteményben”)
- invalid solid / Triangulate (map editor) → **érvénytelen brush / Háromszögelés** (háromszögel)
- Terrain (map editor tool) / sculpt / heightmap → **Terep / formázás / magasságtérkép**
- sky box / decal / texture light (map editor) → **skybox / decal / textúrafény** (mappers keep skybox, decal)
- compile profile / switch (compiler option) → **fordítási profil / kapcsoló**
- Bring a ringer (Team button) → **Beugró hívása** (Locker room hints: „Csapat > Beugró hívása”)
- Host (sidebar hub) / Create (sidebar hub, was Tools) → **Hosting / Alkotás** („Hosting › Új szerver”, „Alkotás › Játékmód-stúdió”; Hosting matches the shipped group name)
- ready check (Career co-op) → **készenlét-ellenőrzés** (Ready / Can't tonight: Ott leszek / Ma nem megy)
- Lineup / Scout them / Get ready (Career steps and buttons) → **Felállás / Felderítés / Felkészülés**
- soundboard (mic spammers) → **soundboard** (soundboardhoz, soundboardon; HLDJ-era word HU players keep)
- grudge (rivalry tag) / derby → **revans / derbi** (badge caps: REVANS, DERBI); Bad blood → Ellenséges
- sign (a player) / Scouting (tab) → **leigazol / Felderítés**; scouting report → felderítési jelentés
- Utility (player stat) → **Utility** (in sentences „utility”, „utilityre”); reputation → hírnév
- Crest & tag (clan tab) → **Címer és klánjelzés**; Locker room memory (setting) → Öltöző emlékezete
- forfeit / no-show (Career) → **játék nélküli vereség / meg nem jelenés** (sports wording; „Játék nélküli vereség: …”)
- off-season → **szezonszünet**; tier (league editor) → **osztály** („{{n}}. osztály”, as HU leagues say)
- transfer file (.lscareer, move to another computer) → **átviteli fájl** (not „átigazolás”, that's player transfers)
- memorial / Graveyard (Hardcore) → **emlékoldal / Temető**; More (Career menu) → **Továbbiak**
- Jump to (search palette, nav:jump) → **Ugrás** (button „Ugrás…”; in sentences „az „Ugrás” keresőben”)
- Tools groups Studios / Test & fix / Map extras / Watch / Customize → **Stúdiók / Teszt és javítás / Pályaextrák / Nézés / Személyre szabás**
- Weapon events (nodes) On Weapon Fire / On Weapon Hit / On Projectile Land → **Fegyver tüzelt / Fegyver talált / Lövedék becsapódott**; Set Class → Kaszt beállítása
- Fire modes Semi / Auto / Burst / Pump / Bolt → **Félautomata / Automata / Sorozat / Pumpás / Ismétlő**; spread Laser / Cone / Pattern → Lézer / Kúp / Minta
- ricochet → **geller** (gellert kap); split child (projectile) → gyerek-lövedék; Part only → Csak rész; fuse → gyújtó(idő)
- Tactics stop / spot (post-plant) / group → **állomás / pozíció / csoport**; When broke → Pénz nélkül; Buy anyway → Force buy
- Skin Studio recolor modes Tint / Hue / Color → **Színezés / Árnyalat / Szín**; model slots First person / In hands / On the ground → Belső nézet / Kézben / A földön
- Shop prices (lst_shop_scale) → **Bolti árak**; players with their own copy of the game (Reunion) → saját játékpéldánnyal érkező játékosok
- Named bot / Named bots (People tab) → **nevesített bot / Nevesített botok**; Kind of person → Embertípus (as people.json)
- off-night (Practice/Career) → **szabad este** (as coop.json); practice session → **alkalom** (Alkalmak); sparring side → sparringcsapat
- Get maps (button/link to the downloads page) → **Pályák beszerzése** (as maps.json); radar (was overview, 2.0) → **radar** („Van radarja”, „Radar készítése”), overview key stays „áttekintő billentyű”
- Mic spammer options Rare / Some / Lots, Now and then / Often / Constantly → **Ritka / Néhány / Sok, Néha / Gyakran / Folyamatosan**; Talk vs type „Like a pub” → Mint egy pubon
- position (Career player role slot) → **poszt** („Nincs ilyen poszt”, „posztot cserél”); map pool → **pályapool**; map veto → **pályavétó**
- career file / league file → **Career-fájl / ligafájl**; game feel (Career setting) → **játékélmény**
- co-op host (the friend whose app runs the career) → **host** („a host Loner-Strike-ja”, „Kérj új meghívót a hosttól”)
- fence (gamelimits, Linux sandbox) → **kerítés** (as servers.json); CZ player class (servercontent) → **karakter** (not „kaszt”, that's Class Studio)
- custom weapon (Weapon Studio) / stock weapon → **egyéni fegyver / beépített fegyver**; nodes: Fegyver elővéve, Fegyver ölt, Tárgy használva, Egyéni fegyver megvéve, Kézben lévő egyéni fegyver, Egyéni fegyver elvétele, Fegyvermenü megnyitása; Muzzle → Csőtorkolat
- Class nodes → **Kaszt kiválasztva / Képesség használva / Játékos kasztja / Ez a kasztja? / Képesség használata / Képesség cooldownjának nullázása / Kasztmenü megnyitása**; „Ability 3” → „3. képesség”
- powers (Apply Power) → **Erő alkalmazása / Erők megszüntetése / Hat rá az erő?**; Lassítás, Fagyasztás, Égetés, Mérgezés, Megjelölés (vörös fény), Hátralökés, Gyógyítás, Gyorsaság, Pajzs, Sebzésnövelés, Láthatatlanság, Gravitáció, Dupla ugrás, Falmászás, Jetpack; Strength → Erősség
- Hint Spot nodes → **Legközelebbi / Véletlen / Összes jelölés**; Base spot (hint kind) → Bázishely
- JB node events → **Parancsnok lett / Parancs kiadva / Lázadó lett / Freekill történt / LR elindult / LR véget ért / Cellák kinyíltak**; Give Order → Parancs kiadása; „az „LR …”” article
- Race / ZE node events → **Verseny elindult / Checkpoint teljesítve / Versenykör teljesítve (lap, not round) / Célba ért / Verseny véget ért / Versenyhelyezés; Első zombi kiválasztva / Játékos megfertőződött / Ember megnyomott egy gombot / Menekülőút megnyílt / Elmenekült / Menekülős kör véget ért**
- Bot Say (node) → **Bot: Chatüzenet** (like „Bot: Odamenés”); Said → Elküldve
- In game (game-01): Timeout (Career menu) → **Időkérés**; custom weapon (Weapon Studio, JB duel) → **egyéni fegyver**; match point → **MECCSLABDA**; scrapbook (CF_) → **Eredménytáblák** (as the app); lo3 lines „LIVE ON %d”, „Good luck, have fun” kept
- Mode groups (GM_GROUP_*) → **Klasszikus / Deathmatch / Csak egy fegyver / Zombik / Túlélés / Mozgás / Partijátékok / RPG / További módok**; Death Race kept as a mode name
- Practice in game: bomb spot (drill builder) → **bombapont**; bot spot → bothely; Target drills → Célpontgyakorlatok; Shooting aids → Lövéssegédek; Range and room → Lőtér és terem; meeting points (exec coach) → találkozópontok
- Settings: supply drops → **ellátmányledobás**; slipstream (Death Race) → **szélárnyék**; Seekers' slash (HNS) → Keresők halálos szúrása; „(the game's)” default → „(alap)”
- GMS option labels (game-01, quoted in rules notes): Bots use tactics → **A botok taktikát használnak** (Soha / Néha / Mindig); Talk vs type values → Mindig gépelnek / Főleg gépelnek / Néha beszélnek / Mint egy pubon / Főleg beszélnek / Mindig beszélnek; How many bots → Hány bot; How often they play → Milyen gyakran spammelnek; Music on the mic → Zene a mikrofonon; Sound spam → Hangspam; Show what voice heard → Mit hallottak a botok
- GMS kept/removed/allowed values: Kept → **Megtartva**, Removed → Eltávolítva, Allowed → Engedélyezve, Not allowed/Blocked → Tiltva; Auto → Automatikus; Scarce → Kevés; Drop in from the sky → Ugrás az égből; Saved / This map only → Mentve / Csak ez a pálya; Classic / Faster / Everything open (BB unlocks) → Klasszikus / Gyorsabb / Minden nyitva; Round table (LST fliers) → A hullámtábla szerint; (classic ZE) → (klasszikus ZE)
- HNS: hiders / seekers → **bújók / keresők**; boosting → boostolás (Csapattársra nem / Senkire nem); ZP leap → Zombik nagy ugrása; zombie classes (ZP) → Zombikasztok; ammo pack stays „ammo pack” (as shipped)
- claim (Career: a protest against a clan that beat you) → **óvás** („Szezononként egy óvás”); approach (offer to another clan's player) → **megkeresés**
- creatures: flier → **repülő (lény)**; volley → **sortűz**; hover range → **lebegési távolság**
- Class Studio passive trigger → **passzív trigger**; compile stage (csg/bsp/vis/rad) → **szakasz** (as shipped editor.json); Steam's Verify integrity of game files → „Játékfájlok sértetlenségének ellenőrzése” (as Steam shows it)
- Career chat voice (Locker room IRC lines, `events.*` say/choices/reply, `talk.w.*`, shoutbox, #findclan posts) → **lowercase, no accents** like the hu bot chat („kosz fonok”, „valszeg”); narrator/system lines (`irc.grew.*`, „Sable belépett”, `tryouts.irc.great`) keep full spelling
- Career site/forum: Shoutbox / Who's online / Clan radio → **Shoutbox / Ki van fent? / Klánrádió**; head to head → **egymás elleni mérleg**; rivalry heat Hot/Warm/Cold/Friendly → FORRÓ / LANGYOS / HIDEG / BARÁTI
- Career coach/result: opening duel → **nyitó párbaj**; full buy / save / force buy kept; third-place game → **bronzmeccs**; wild card → **szabadkártya**; verdict Cleared / Not proven / Guilty → **Tisztázva / Nem bizonyított / Bűnös**
- Bot memory: nickname → **becenév**; Forget me → **Felejts el**; worn out / tired (Career) → **kimerült / fáradt**; Recruit (Career page) → **Toborzás**
- Build a drill (Practice) / drill spot → **Gyakorlat készítése / pozíció**; ability menu (Class Studio) → **képességmenü**; nemesis (bot chat) → **mumus**
- order model / speech model / phrase matcher (Downloads) → **parancsmodell / beszédmodell / kifejezésillesztő**; Downloads & features → Letöltések és funkciók; league table heads P W L D → **M Gy V D**
- Practice in game (game-01): Executes / execute → **exec** (execek); Prefire / Retakes → prefire / retake; lineup → lineup (lineupok); Path preview / Real path → **Röppálya-előnézet / Valódi röppálya**; Flash check → **Flash-ellenőrzés**; jump throw → jumpthrow; Kill challenge → Killkihívás; Rethrow → Újradobás; Back to the spot → Vissza oda, ahonnan dobtam
- Loner-Strike in-game menu (GM_LS_*): Orders → Parancsok; Timeout → Időkérés; (locked) → (zárolva); order items Kövess / Várj itt / Irány B / Mentsd a fegyvered / Dobj egy AWP-t; custom weapon menu „Egyéni fegyverek”; class menu „Válassz kasztot”, Abilities → Képességek
- Locker room chat voice (lockerroom say/label/reply): lowercase, **no diacritics** (as the hu botchat files: „keretzar”, „koszi”, „valszeg”); IRC client lines starting „* ” keep full spelling: „* a téma módosult: "…"”, „* {{name}} új neve: {{name}}|…”, „* {{name}} kilépett (…)”; `[{{league}}]` admin-bot lines are formal with full spelling; scores „{{us}}:{{them}}”; forfeit in chat → „zöld asztalnál bukni”
- dispute (league, Locker room) → **óvás** (óvást nyújt be), same word as Career claim
- Quick bot test views (insights): Timings → **Időzítések**; heat map → **hőtérkép**; Hot spots → **Forró pontok**; Stuck spots → **Elakadási helyek**
- Surf ramp tool (editor) → **Surf rámpa / Rámpa**; Bank → Dőlés; End caps → Végzáró; Terrain tool: Raise/Lower/Flatten/Smooth/Noise/Walkable → Emelés / Süllyesztés / Lapítás / Simítás / Zaj / Bejárható; Resample → Újramintázás; falloff → lecsengés
- Weapon test (health) → **Fegyverteszt**; Time to kill → Ölési idő; Win share → Győzelmi arány
- Locker room / IRC chat voice (lockerroom say/reply/label/chat): lowercase, no accents (ékezet nélkül, like 2004 IRC and the shipped hu bot chat); context, hints, mem.* keep full spelling. IRC client lines keep full spelling (see the line above: „* a téma módosult: …”, „* {{name}} új neve: …”, „* {{name}} távol van: …”); the topic text itself is typed chat (no accents).
- New option labels quoted in rules notes (not yet in loner_hu.txt): Bots use tactics Never/Sometimes/Always → **Soha / Néha / Mindig**; Guns & classes unlock Classic/Faster/Everything open → **Klasszikus / Gyorsabb / Minden nyitva**; Save XP Saved/This map only → **Mentve / Csak ez a pálya**; Map doors Removed/Kept → **Eltávolítva / Megtartva**; Enemies at once Auto → **Automatikus**; Bots per base No limit → **Nincs korlát**; Ammo Scarce/Normal → **Kevés / Normál**
- ZP/BB zombie and human classes → **zombikaszt / emberi kaszt** (same „kaszt” word); test range (lőtér) power fragments lowercase after „Erő: ”; multipliers as „{{mult}}×” (never a suffix on the number)
- Overlay → **átfedés** (Beállítások › Átfedés; „Játék indítása keret nélküli ablakban”); nav hubs Career / Játék / Hosting / Alkotás / Gyűjtemény / Közösség; Bot memory page → Botok emlékezete
- Talk to the bots (voice orders feature) → **Beszélj a botokhoz** (as downloads); voice key / push to talk → voice billentyű / push to talk
- Weapon Studio stats: recoil → **recoil** (kept, „recoilt”); spread → **szórás**; clip / spare ammo → **tár / tartalék lőszer**; pellets → **sörétek**; projectile / split child → **lövedék / gyerek-lövedék**; bounce → **pattanás**; fuse → **gyújtó(idő)**; power-up → **power-up** (power-upok); kill feed → **killfeed**; Alt fire → **Másodlagos tüzelés**
- Share card sizes Wide / Square / Story / Whole page → **Széles / Négyzet / Történet / Teljes oldal** (Story as Instagram's Hungarian UI); caption → **képaláírás**; post → posztolás
- Accessibility / Color vision (Settings) → **Akadálymentesség / Színlátás**; Export for any server (Studios) → **Exportálás bármely szerverre**; Chat commands (Rotation & extras) → **Chatparancsok**
- Tactics: plan stop / post-plant spot → **állomás / pozíció**; template plan names stay CS slang (Rush, Execute, Split, Default, Fake, Contact, Stack, Eco rush, Anti-eco); Pistol round → **Pisztolykör**; Gun rounds → **Fegyveres körök**
- Weapon/class nodes (nodes-01): On Alt Fire → **Másodlagos tüzelés használva**; On Projectile Touch / Bounce → Lövedék hozzáért / Lövedék pattant; On Weapon Reload → Fegyver újratöltése indult; Is Holding Custom Weapon → Egyéni fegyver a kezében?; Has Custom Weapon → Van egyéni fegyvere?; pins Aim / Aim position / Aimed at / Touched → Célzás / Célzott pozíció / Célpont / Érintett; Used from the pocket → Zsebből használva; Get Warden → Parancsnok; Is Rebel → Lázadó?; Is Zombie → Zombi?; pins Prisoner / Guard / Loser → Rab / Őr / Vesztes
- division (league tier) → **osztály** (never „divízió”)
- Career app-02 (settled): cheating claim → **csalási vád**; poaching → **csábítás**; Gear shop → **Hardverbolt**; LAN café (generic) → **netkávézó**; burnout / tiredness → **kiégés / fáradtság**; away message → **away üzenet**; tryout night → **próbajáték-este**; highlights → **kiemelt pillanatok**; Great rounds → **Nagy körök**; coach goals (contracts) → **edzői célok**
- Career looks: Earned (Skin Studio mark) → **Kiérdemelt**; engraved gun / clutch decal / MVP gold trim / jersey patch → **gravírozott fegyver / clutch-matrica / MVP arany díszítés / mezfelvarró**; World code / World seed → **Világkód / Világseed**
- Career player stats: Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → **Célzás / Reflexek / Idegek / Csapatjáték / Utility / Agresszió**; Team buttons Swap… / Bench… / Put in lineup… → **Csere… / Kispadra… / Felállásba…**; Real time badge lost → „Volt valós idejű”
- Career claim: the page, menu and news say „Csalási vád”; filing it in a sentence is „óvás” (óvást tenni) — both fine together

- (top-up) Add existing servers: nav Add one you already run → **Meglévő szerver hozzáadása**; Remove from this computer only → **Eltávolítás csak erről a számítógépről**; Look for servers → **Szerverek keresése**
