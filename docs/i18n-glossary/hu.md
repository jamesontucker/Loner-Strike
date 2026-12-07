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
