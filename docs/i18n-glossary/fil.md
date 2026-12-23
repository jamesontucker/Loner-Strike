# Glossary: Filipino (fil)

App code `fil`, AMX Mod X code `tl` (file `loner_tl.txt`). Readers are Filipino CS 1.6 / CZ
players: the computer-shop ("comshop", "pisonet") generation that grew up on LAN and public
servers, today's public servers, mix and scrim teams, Facebook groups ("CS 1.6 Philippines"),
Discord and YouTube. They talk and type **Taglish**: Filipino grammar and everyday words, with the
CS and computer words in English: bot, map, round, frag, kill, headshot, respawn, spawn, camp,
rush, clutch, eco, AWP, server, ping, admin, kick, ban, settings, config, mod, plugin, file,
folder, download, install, update. We write the UI the way Filipino apps (GCash, Shopee, Facebook
in Filipino) and Pinoy gamers write: Filipino sentences, English nouns where people really say
them, English verbs with Filipino affixes ("i-save", "i-install", "na-download"). Never deep or
textbook Tagalog ("pantipon", "talaksan", "kompyuter", "luklukan", "sipiin"), never word for word.

## Tone and address

- **Casual "ka / mo / ikaw / iyo"**, like a teammate at the comshop. **No "po/opo"** in UI text
  (it reads like a bank or a call center); never "Kayo/ninyo" for one reader. Plural reader
  ("everyone on the server") = "kayo / ninyo" in chat lines only.
- The app never says "ako" about itself: "Gagawin ito ng Loner-Strike…", or no subject.
- Short, friendly, direct: "Tapos na.", "Wala pang laman dito.", "May nagka-problema."
- **Buttons and menu items: the imperative verb, sentence case.** Filipino words where PH apps use
  them, "i-" + English where that's what people say:
  I-save, Kanselahin, Isara, Bumalik, OK, Subukan ulit, I-install, I-delete, Alisin, Buksan,
  Simulan, Ihinto, I-restart, Maglaro, Idagdag, Kopyahin, I-edit, I-update, I-download, I-upload,
  I-import, I-export, I-reset, I-refresh, Hanapin, Ipakita, Itago, Pumili, Palitan, Sumali.
  The "i-" prefix keeps its hyphen before an English stem (i-save, i-on); capitalized only at the
  start ("I-save"), lower case inside a sentence ("i-click ang “I-save”").
- **Busy labels: progressive aspect + "…"**, English stems with reduplicated first syllable:
  Sine-save…, Nilo-load…, Ini-install…, Dina-download…, Ina-upload…, Ina-update…, Dine-delete…,
  Nire-restart…, Kino-compile…, Bina-backup…, Iniimport…, Ine-export…, Tinitingnan… (Checking…),
  Pinoproseso… (Working…), Hinahanap… (Searching…), Kumokonekta… (Connecting…),
  Sinisimulan… (Starting…), Hinihinto… (Stopping…), Kino-kopya… → write "Kinokopya…".
  Where the code adds "…" itself, don't add it. Moderation: Kini-kick…, Bina-ban…, Ina-unban…,
  Mini-mute…, Sini-slay…, Sini-slap….
- **Done states: "na-" + stem or "-in-" form**: Na-save, Na-install, Na-download, Na-delete,
  Nakopya, Naalis: {{name}}, Tapos na.
- **Errors**: "Hindi ma-X …" for couldn't ("Hindi ma-save ang file ({{reason}}).", "Hindi
  mabuksan ang folder."), "Hindi makakonekta sa …" for can't reach. The reason in parentheses
  stays at the end. "Something went wrong" = "May nagka-problema." "Try again" = "Subukan ulit."
- **Lost track of X**: "Hindi na masubaybayan ang X." ("Hindi na masubaybayan ang download.");
  never a literal "nawala ang bakas".
- Descriptions say what something does ("Nagdadagdag ng mga bot sa match."), not orders.
- No grammatical gender in Filipino: other players are "player", "siya", "sila". Fine as is.
- Instructions: imperative ("Pumili ng map.", "Pindutin ang F3.", "Subukan ulit mamaya.").
- Contractions as people write them: "'di" only in chat lines; UI writes "hindi". "Pwede"
  (not "puwede"), "ngayon", "ulit" (not "muli" in short UI; "muli" fine in prose).

## Placeholders and inserted names

- Filipino has no case endings, but it has **linkers** ("-ng", "na") and markers (ang/ng/sa/si).
  **Never glue a linker or suffix to a placeholder** ("{{name}}ng", "{{map}}-ng"): write
  "ang map na {{map}}", "ang player na si {{name}}", or a colon form "Naalis: {{name}}".
- Put a noun in front where it reads better: "map {{map}}", "game na {{game}}", "mode na {{mode}}",
  "player na si {{name}}". Markers before names are normal and don't change the name: "ni {{name}}",
  "kay {{name}}" (use them only where {{name}} is surely a person).
- `{{count}}` goes before the noun unchanged with no linker: "{{count}} bot", "{{count}} file".

## Plurals and numbers

- CLDR fil: **one / other**. "one" covers 1, 2, 3 and any integer not ending in 4, 6 or 9, so the
  forms are not "singular/plural": **write the same text in `_one` and `_other`** (nouns don't
  change). In game `_ONE` / `_OTHER` likewise.
- After a number: no "mga", no linker: "5 bot", "{{count}} round", "3 map", "1 file", "{{count}}
  player". "mga" marks unspecified plurals: "mga bot", "lahat ng bot", "ang mga player".
- English "s" plurals of kept words drop the s after "mga" and numbers: "mga map", "3 server",
  "mga Add-on" (UI names like "Mods", "Settings" stay as named).
- Ordinals: "ika-" + number: "ika-3 round", "bawat ika-3 wave"; `RC_PLACE` = "Ika-%d";
  "una" (1st) in prose.
- **Decimal point, thousands comma** (as in the Philippines): 1.5 segundo; 16,000; 0.5x. Money as
  the game prints it ($16,000).
- Units: segundo, minuto, oras, araw; "seg" / "s", "min", "ms" in tight labels; MB/GB/KB, kHz,
  FPS kept.
- Times: "5 minuto ang nakalipas", "sa loob ng 10 segundo", "kanina lang" (just now), "mamaya"
  (later).

## Typography

- Quotes **“…”** (U+201C/U+201D), inner ‘…’. UI names inside a sentence are quoted: I-click ang
  “I-save”. Menu paths as “Settings > App” (written `&gt;` inside markup texts).
- `common:listSep` ", ", `listLastSep` " at ", `sentenceSep` ". ", `quoted` “{{text}}”.
- Sentence case everywhere (titles too): "Settings ng server", not "Settings Ng Server".
- No space before : ? ! ; ellipsis "…" (one character).
- Examples: "hal. …" (halimbawa).
- In game (loner_tl.txt): straight quotes "…" to save bytes (curly quotes are 3 bytes each).

## Key names

Philippine keyboards are US layout and print the English labels, and Pinoy players say them in
English: Ctrl, Shift, Alt, Tab, Enter, Esc, Space, Delete, Backspace, Insert, Home, End, Page Up,
Page Down, Caps Lock, Pause, F1–F12, Up/Down/Left/Right arrows (kept English: "arrow up" is what
people say). Mouse: "Left click", "Right click", "Middle click", "Mouse 4/5", "Scroll up",
"Scroll down"; "Keypad Enter", "Keypad {{key}}". In sentences: "pindutin ang Ctrl+Z", "i-hold ang
Shift", "i-right click", "i-drag gamit ang right click". `alternatives` = "{{first}} o {{second}}".

## In game (bytes)

Filipino is plain ASCII (1 byte a letter, ñ is rare) but about 1.3× longer than English: be
concise. Chat stops at ~190 bytes, toasts at 128, a menu page at 512. Keep `%s %d` order,
`^1..^4`, `^n`, `\y \r \w \d`; single line. Short forms allowed in tight lines: "seg" (segundo).
No chat abbreviations ("lng", "nyo", "d2") in UI text.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, YaPB, PODBot, map names (de_dust2), console commands,
cvars, file names and extensions, Half-Life soundtrack names, CS radio/announcer lines (as the
game says them), bot command examples (go b, rush a: the bots' parser reads English), Tick, Update
(Studio pin names), Roll the Dice.

## CS gameplay

| English | fil | Notes |
|---|---|---|
| round | round | "panalo sa round", "pistol round"; never "yugto" |
| match | match / laban | "match" in UI; "laban" in prose and for a fight; Match (5v5) mode = Competitive (5v5) |
| game (a running session) | game | "start a game" = magsimula ng game; the program is also "game" |
| map | map | never "mapa" in UI (mapa = a real map); map names untranslated |
| mode / game mode | mode / game mode | |
| bot | bot | "lahat ng bot", "5 bot", "mga bot" |
| difficulty | difficulty / hirap | Easy Madali · Normal Normal · Hard Mahirap · Expert Expert |
| Terrorists / T | Terrorist / T | team names as the game shows; short "T" |
| Counter-Terrorists / CT | Counter-Terrorist / CT | |
| team / side | team / side | "team T", "side ng CT"; teammate = kakampi; enemy = kalaban |
| kill / frag | kill / frag | verb "patayin / pumatay"; stats "Kill" |
| death | death / namatay | stats column "Death" |
| headshot | headshot | HS in tight columns |
| spawn / spawn point | spawn / spawn point | spawn protection = spawn protection |
| respawn | respawn | "magre-respawn ang bot pagkalipas ng 3 segundo" |
| revive (teammate up) | buhayin / i-revive | "Buhayin" in buttons; never "respawn" (different thing) |
| bomb / C4 | bomba / C4 | |
| plant | i-plant ang bomba | "na-plant na ang bomba" |
| defuse | i-defuse | "na-defuse ang bomba"; defuse kit = defuse kit |
| bomb site | bombsite / site | "site A", "site B" |
| hostage | hostage | rescue = iligtas; "bihag" never in UI |
| VIP (as_ maps) | VIP | |
| buy / buy menu / buy zone | bumili / buy menu / buy zone | buy time = buy time |
| money | pera | |
| freeze time / warmup | freeze time / warmup | |
| round time / time limit | oras ng round / time limit | |
| friendly fire | friendly fire (FF) | "pagbaril sa kakampi" in explanations |
| knife | knife / kutsilyo | "knife round", "Knife Arena"; "kutsilyo" in prose about the weapon |
| AWP / Scout / Deagle / AK / M4 | AWP / Scout / Deagle / AK / M4 | weapon names as in game |
| HE grenade / flashbang / smoke | HE grenade / flash / smoke | nade(s) = granada |
| Kevlar / helmet | armor / helmet | |
| primary / secondary weapon | primary / pistol (secondary) | |
| bunnyhop / bhop | bhop | |
| camp / camper | camp, mag-camp / camper | |
| rush / eco / force buy / clutch | rush / eco / force buy / clutch | |
| spray (logo) / spray (bullets) | spray / spray | |
| half-time / overtime | half-time (palit side) / overtime | |
| ready / pause | ready / pause | `/ready` kept; tactical pause = tactical pause |
| scrim / mix | scrim / mix | |
| draw | tabla | |
| scoreboard | scoreboard | |
| spectate / spectator | manood (spectate) / spectator | spectator mode = spectator mode |
| ping / FPS / lag | ping / FPS / lag | |
| AFK / lobby | AFK / lobby | |
| teabag / trash talk / tilt | teabag / trash talk / tilt | "asar" in prose |
| hacker / cheats | cheater / cheat | wallhack, aimbot, spinbot, triggerbot kept |
| God mode / noclip | god mode / noclip | |
| callouts | callouts | |
| rock the vote / rtv | botohan ng map (rtv) | keep `rtv`, `rtm` as typed |
| nominate / vote / map vote | i-nominate / vote, bumoto / vote ng map | next map = susunod na map |
| map restart | i-restart ang map | |
| demo / crosshair / radar / HUD | demo / crosshair / radar / HUD | |
| nav / navigation mesh | nav / navigation mesh (nav) | the bots' .nav file |
| waypoint | waypoint | |
| kick / ban / unban | kick / ban / unban | verbs "i-kick", "i-ban", "i-unban"; done "na-kick", "na-ban" |
| mute / gag | mute / gag | |
| slay / slap / freeze | slay / slap / i-freeze | AMXX command names kept |
| admin / owner / moderator / VIP | admin / may-ari / moderator / VIP | never "mod" for moderator (Mod = Mods page) |
| regular (player/bot) | suki | the regulars = ang mga suki (Pinoy word for a regular) |
| player | player | "mga player"; "manlalaro" never in UI |
| player slot | slot | |
| kill feed | kill feed | |
| personality | personalidad | Plain Simple · Mild Banayad · Normal Normal · Strong Malakas · Exaggerated OA |

## Game modes

Translated: Classic Klasiko · Free for all Free for all (kept, what players say) · (Teams) (Team)
· (Solo) (Solo) · Match (5v5) Competitive (5v5) · Knife Arena Knife Arena (kept) · Pistols Only
Pistol lang · Deagle Only Deagle lang · AWP Only AWP lang · Grenade War Giyera ng granada · Fun
Katuwaan · Racing Karera · Last Stand Huling laban · Hide and Seek Taguan · Duos Duo · Squads
Squad · Kreedz (climb) Kreedz (akyatan) · Quake sounds Quake sounds (lines stay English).
Kept: Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale,
Scoutz & Knivez, Nemesis, Survivor. "zombie modes" = mga zombie mode.

## Bot styles and options

Original Original · Newbie lobby Lobby ng mga baguhan · Pub server Pub server · Mixed lobby
Halo-halong lobby · LAN party Comshop (where the Philippines played CS 1.6) · Matchmaking
Matchmaking · Old-timers Mga oldies · Veterans Mga beterano · Locked in Seryoso · Gods Mga diyos ·
Hackers Mga hacker. Mood: Toxic Toxic · Friendly Mabait. Often / Sometimes / Rarely = Madalas /
Minsan / Bihira. Fixed Nakapirmi · Fill server Punuin ang server · Per human Bawat tao · Minimal
Minimal · None Wala · Players vote Botohan ng player · Next on the list Susunod sa listahan ·
Random from the list Random sa listahan · Always Palagi · Mostly Kadalasan · Their own way Sariling
diskarte.

## App terms

| English | fil | Notes |
|---|---|---|
| app | app | "the app" = ang app |
| computer / phone | computer / phone | phone panel = panel sa phone |
| Play (page / button) | Maglaro | |
| Servers / server | Mga server / server | |
| dedicated server | dedicated server | |
| host (person) / host a game | host / mag-host | "a game you host" = game na hino-host mo |
| machine (rented Linux) | machine | |
| Settings / setting | Settings / setting | "a setting" = setting; mode settings = settings ng mode |
| install / reinstall / uninstall | i-install / i-reinstall / i-uninstall | busy Ini-install… |
| setup (first run) / set up | setup / i-set up | Run full setup = Patakbuhin ang buong setup |
| update (noun / verb) | update / i-update | "May bagong update" |
| download / upload | download / upload | i-download / i-upload; busy Dina-download… / Ina-upload… |
| Repair | Ayusin | |
| file / folder | file / folder | never "talaksan" |
| log | log | game log = log ng game; activity log = activity log |
| backup / back up / restore | backup / i-backup / i-restore | "Backup & restore" = Backup at restore |
| defaults | default | "Restore defaults" = Ibalik sa default |
| Reset / Refresh | I-reset / I-refresh | never mix them |
| Rules (page) | Patakaran | |
| Mods (page) / mode | Mods / mode | |
| Add-ons | Add-ons (kept) | |
| plugin / preset | plugin / preset | |
| rotation | rotation ng map | Rotation & extras = Rotation at extras |
| Get more | Kumuha pa | the downloads page (maps, mods, packs) |
| Community | Komunidad | |
| Moderation / Stats | Moderation / Stats | |
| Players / Friends / Admins | Mga player / Mga kaibigan / Mga admin | Play with friends = Maglaro kasama ang barkada |
| Tools | Tools | |
| editor / map editor | editor / map editor | |
| Studio | Studio | |
| node / pin / wire | node / pin / wire | |
| entity / brush / texture / sprite | entity / brush / texture / sprite | mappers keep these |
| skin / player model | skin / player model | |
| sound pack / track | sound pack / kanta (track) | |
| pack (maps) | pack | map pack |
| favorite / hidden | paborito / nakatago | |
| Delete / Remove / Clear | I-delete / Alisin (from a list or server; keeps files) / I-clear | |
| Save / Cancel / Close / Back | I-save / Kanselahin / Isara / Bumalik | |
| Try again / Retry | Subukan ulit | |
| Start / Stop / Restart | Simulan / Ihinto / I-restart | |
| Open / Add / Copy / Copied | Buksan / Idagdag / Kopyahin / Nakopya | |
| Undo / Redo | I-undo / I-redo | |
| Import / Export | I-import / I-export | |
| Rename | Palitan ang pangalan | |
| Search / Look again | Hanapin / Hanapin ulit | |
| Show / Hide / Sort | Ipakita / Itago / Ayusin ayon sa… (Sort) | short label "Sort" fine where tight |
| Switch / Pick / Choose | Lumipat, Palitan / Pumili / Pumili | |
| Got it | Sige, gets ko | |
| Leave them (discard) | Itapon ang mga binago | |
| Loading… / Saving… / Working… | Nilo-load… / Sine-save… / Pinoproseso… | |
| Couldn't reach the app | Hindi makakonekta sa app | |
| on / off (state) | naka-on / naka-off | turn on/off = i-on / i-off; toggles "On/Off" where tight |
| Welcome screen / page | Welcome screen / Welcome page | |
| Overview (tab) | Overview | |
| Health (tab) | Health | server/map Health tab kept English like Overview, Moderation, Stats; HP of a player/creature is "HP" / "buhay" |
| just now / side by side | kanina lang / magkatabi | |
| My library | Library ko | |
| AI agent / AI Conversation / AI & voice | AI agent / Usapang AI / AI at boses | |
| token, QR code, port, router, firewall, relay | token, QR code, port, router, firewall, relay | |
| password | password | Join password = password sa pagsali; console = console (RCON = password ng console) |
| CrossOver bottle | CrossOver bottle | |
| Find servers | Maghanap ng server | |
| sign in / sign out | mag-sign in / mag-sign out | |
| invite | imbitasyon / imbitahin | Make an invite = Gumawa ng imbitasyon |
| join | sumali | button "Sumali" |

## Servers, sharing and moderation

| English | fil | Notes |
|---|---|---|
| run (server runs) | tumatakbo | badge "Tumatakbo"; keeps running = tuloy ang takbo |
| run (a program/command) | patakbuhin | |
| listed / unlisted | nakalista / hindi nakalista | Listed on Steam = Nakalista sa Steam |
| This network / Anyone with the address | Network na ito / Kahit sino na may address | |
| Spectators & demos | Spectators at demo | |
| Shared control | Shared control | helper / owner = helper / may-ari |
| take away access | bawiin ang access | |
| start options / tick rate | start options / tick rate | |
| bot brain | utak ng bot | |
| Wipe and rebuild | Burahin at buuin ulit | |
| Can't reach (badge) | Hindi maabot | |
| crash | crash / nag-crash | |
| fast downloads / mirror | fast download (FastDL) / mirror | |
| webhook / link / unlink | webhook / i-link / i-unlink | |
| SSH key / fingerprint / passphrase | SSH key / fingerprint / passphrase | |
| provider | provider | |
| Browse (file picker) | Mag-browse | |
| Daily restart | Araw-araw na restart | |
| vote kick / vote ban | vote kick / vote ban | |
| chat log / swear filter | chat log / filter ng mura | star it out = i-asterisk |
| report / handled | report / naasikaso na | |
| for good | permanente | |
| claim / unclaim | i-claim / i-unclaim | |
| application / applicant | aplikasyon / aplikante | |
| supporter / DM / VIP perks / reserved slot | supporter / DM / perks ng VIP / reserved slot | |
| Stats & ranks / rank | Stats at rank / rank | K/D, HS kept; Acc. = Accuracy |
| activity log lines | "Sinimulan ang server" (past, completed aspect) | |

## Map editor, Studio, tools

| English | fil | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | Hindi ma-X ({{reason}}). | |
| creature / NPC | creature / NPC | Pinoy gamers say "creature", "monster"; "halimaw" = monster in prose |
| graph / Event Graph | graph / Event Graph | |
| map kit / mode kit | map kit / mode kit | |
| screenshot / source / include | screenshot / source / include | |
| brush / face / entity / vertex / grid | brush / face / entity / vertex / grid | snap to grid = i-snap sa grid |
| shear / extrude / hollow / carve / merge | shear / extrude / hollow / carve / pagsamahin (merge) | mapper words kept |
| prefab, visgroup, WAD, decal, overview, leak, pointfile | kept | |
| compile / playtest / publish | i-compile / playtest / i-publish | busy "Kino-compile…" |
| key / value (entity) | key / value | keyboard key = key / pindutan |
| Inspect / Outline / History | Inspect / Outline / History | editor panel names kept, like Hammer/Unreal |
| Top / Front / Side views | Top / Front / Side | |
| tools Select, Move, Rotate, Scale... | Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure, Hint (kept, editor tool names) | |
| wireframe / textured / flat | wireframe / textured / flat | |
| Zoom in / Zoom out | Zoom in / Zoom out | |
| recording (Replay) / bot thoughts | recording / iniisip ng bot | |
| area (nav) / units | area / unit | |
| check passed / Fix all safe | pasado / Ayusin lahat ng ligtas | |
| get stuck | maipit / naiipit | |
| wave / boss | wave / boss | "bawat ika-3 wave" |
| design / layer / canvas / sticker | design / layer / canvas / sticker | spray maker |

## Studio (studio, studio/nodes)

Blueprint words as Pinoy Unreal users say them, all English nouns: node · pin · wire · flow ·
Event Graph · function · pure function · macro · variable, local variable · struct · enum · array
· map (collection) written "Map ng {{key}} papuntang {{type}}" so it reads apart from game maps ·
data table · Timeline · key (Timeline keyframe) · compile · breakpoint · debugger · snippet ·
library · canvas · comment · reroute point.

- **Titles** short, sentence case; Filipino verb for actions, English noun kept: Set X "I-set ang
  X" or "Itakda ang X", Get X "Kunin ang X", Give X "Bigyan ng X", Spawn X "I-spawn ang X",
  Remove X "Alisin ang X", Find X "Hanapin ang X", Play Sound "Magpatugtog ng sound".
  Quoted “…” in running text exactly as titled.
- **Events**: "Round started" = "Nagsimula ang round", Player Killed "Napatay ang player", Player
  Spawned "Nag-spawn ang player", Player Joined/Left "Sumali / Umalis ang player".
- **Questions** end with "?": Is Alive "Buhay pa?", Is Bot "Bot ba?", Is Valid "Valid ba?".
- **Pins**: Then "Tapos" · True/False "Oo"/"Hindi" · Each "Bawat isa" · Done "Tapos na" · Result
  "Resulta" · Value "Value" · Item (array) "Item" · Condition "Kondisyon" · Who "Sino" ·
  Attacker "Umatake" · Victim "Biktima".
- **Word-sense traps**: Round (math) "I-round off" vs round (CS) "round"; Volume (sound)
  "Volume" vs volume (zone) "trigger volume"; Pitch (sound) "Pitch ng tunog" vs pitch (angle)
  "Pitch"; Dot / Cross (math) "Dot product / Cross product"; Clear (array) "I-clear"; Item
  (array) vs item (game) both "item" but "array item" in help; Key (keyboard) "key" vs key (table)
  "key"; Times (multiplier) "Multiplier"; Normal (vector) "Normal".
- **Stock phrases**: "Runs this node." "Pinapatakbo ang node na ito." · "Goes on when it's done."
  "Tutuloy kapag tapos na." · "Optional." "Opsyonal." · "Needs a wire." "Kailangan ng wire."

## In game (loner_tl.txt)

| English | fil | Notes |
|---|---|---|
| On / Off | On / Off | Yes / No = Oo / Hindi |
| seconds in values | `5 seg`, `0.5 seg` | |
| USE (the use key) | USE | "i-hold ang USE" |
| Jailbreak | preso (prisoner), guard, Simon (warden), rebelde | freeday, freekill, warday, LR kept |
| wave / armory / barricade / power-up | wave / armory / barikada / power-up | |
| down / out (LST, BR) | bagsak (BAGSAK) / out | revive = buhayin |
| loot / crate / squad | loot / crate / squad | |
| supply drop / zone / safe zone | supply drop / zone / safe zone | |
| rarity | Common, Uncommon, Rare, Epic, Legendary (kept, gamer words) | |
| compass | H, HS, S, TS, T, TK, K, HK | Hilaga, Silangan, Timog, Kanluran |
| race place | `Ika-%d` | lap, checkpoint kept |

## Feature names

Follows docs/i18n-glossary/feature-names.md.

| English | fil | |
|---|---|---|
| Game Mode Studio | Game Mode Studio | |
| Studio (short) | Studio | |
| Creature Studio | Creature Studio | |
| Plugin Studio | Plugin Studio | |
| Game Mode Menu | Menu ng mode | in game `\yMenu ng mode \d> ...` |
| Tools | Tools | |
| Map viewer | Map viewer | |
| Radar maker | Radar maker | |
| Spray maker | Spray maker | |
| Nav fixer | Nav fixer | |
| Callouts | **Callouts** (kept) | |
| Crosshair & config | **Crosshair at config** (kept words) | |
| Replay (tool) | **Replay** (kept) | |
| Demo / Demos | **demo** (kept) | |
| Timeline (Studio) | **Timeline** (kept) | |
| Custom Event | Custom event | |
| Community (tool) | Komunidad | |
| Add-ons / Presets / Kit | **Add-ons / Preset / kit** (kept) | |
| Badges | Mga badge | |
| Effects / Rotation / Overview / Mods / Skins | Effects / Rotation / Overview / Mods / Skins | |

Why kept: Filipino software and Filipino gamers keep English nouns for product, tool and panel
names; PH apps (GCash, Shopee, Facebook Filipino) and every PH gaming YouTube title write "Game
Mode", "Studio", "Tools", "Map viewer", "Replay", "Demo", "Preset", "Add-ons". The Filipino forms
("Tagatingin ng mapa", "Gawaan ng radar", "Muling pagpapalabas") read like a textbook and no
player says them. Filipino stays in everything around the name: verbs, linkers, sentences.

## Settled while translating (2026-12)

### Helper notes (merged 2026-12-05)

#### Studio nodes

Full node title list (EN<TAB>fil): work/fil/a/titles.tsv. Use these exact titles in studio.json.
- Patterns: Set X = I-set ang X · Get X = Kunin ang X · Give X = Bigyan ng X · Spawn X = I-spawn ang X · Remove X = Alisin ang X · Find X = Hanapin ang X · Make X = Gumawa ng X · Break X (struct/vector/color) = Hatiin ang X · X Of (getter) = X ng player / X ng entity · Is X = X ba? · events = completed aspect (Nagsimula ang round, Napatay ang player)
- Starters: Round Started = Nagsimula ang round · Player Killed = Napatay ang player · Player Spawned = Nag-spawn ang player
- For Each Player = Para sa bawat player · For Each (array) = Para sa bawat isa · For Each Row = Para sa bawat row · For Each Creature = Para sa bawat creature
- Call Function = Tawagin ang function · Call = Tawagin · Call Custom Event = Tawagin ang custom event · Custom Event = Custom event · Set Timer by Function/Event = I-set ang timer gamit ang function/event · Switch on Number/Text/Enum = Switch sa numero/text/enum
- Studio.json name patterns: Set Timer by {{name}} = I-set ang timer gamit ang {{name}} · Switch on {{name}} = Switch sa {{name}} · Call {{name}} = Tawagin ang {{name}} · Get/Set {{name}} = Kunin ang {{name}} / I-set ang {{name}} · Make/Break {{name}} = Gumawa ng {{name}} / Hatiin ang {{name}}
- Function Entry = Simula ng function · Return Node = Return node · Macro Entry/Exit = Pasukan / Labasan ng macro · Sequence = Sequence · Multi Gate = Multi gate · Reroute = Reroute point · Timeline = Timeline · Find Marker = Hanapin ang marker · Get Row = Kunin ang row · Player Command = Command ng player · Aim Point = Aim point · On Tick = Bawat tick · Top Players = Mga top player
- Branch = Branch (kept, Blueprint) · Delay = Maghintay · Print String = I-print ang text · Select = Pumili ng value · Is Valid = Valid ba?
- Pin types: Flow, Player, Entity, Team, Numero, Oo/Hindi, Text, Vector, Timer, Enum, Struct, Kahit ano, Model, Sprite, Sound, Decal, Model o Sprite, Kulay, NPC, Creature, Projectile, Trigger volume, Objective marker, Component, Sound loop, Variable
- Stock: Runs this node = Pinapatakbo ang node na ito · Goes on when it's done = Tutuloy kapag tapos na · Optional = Opsyonal · Needs a wire = Kailangan ng wire · Leave it empty to use the setting = Iwanang blangko para gamitin ang setting ng node · an entity (a thing in the map) = entity (isang bagay sa map) · nobody = walang tao (empty player)
- Examples: "X prints what it gives to the server console." = Ipi-print ng “X” sa server console ang ibinibigay nito. · "When a round starts, X runs." = Pagsimula ng round, tatakbo ang “X”.
- Downed/knock down: knocked down = bagsak (Pabagsakin, Bumagsak ang player); downed (components) = downed (Gawing downed, Downed ba?); revive = i-revive
- Pins: Then = Tapos · Done = Tapos na · Each = Bawat isa · True/False = Oo/Hindi · At entity = Sa entity · At position = Sa posisyon · Spawned = Na-spawn · Failed = Pumalya · Success = Tagumpay · Moved = Nailipat · Failure reason = Dahilan ng pagpalya · Victim/Attacker = Biktima/Umatake · Winner = Nanalo · Value = Value · Amount = Halaga · Seconds = Segundo
- Spawn collision choices: Laging i-spawn, huwag pansinin ang banggaan · Subukan ang malapit na pwesto, pero laging i-spawn · Subukan ang malapit na pwesto, huwag i-spawn kung may harang pa rin · Huwag i-spawn kung may harang · Subukan ulit bawat N segundo hanggang M beses
- Picked from this mode's own pieces = Pinili mula sa sariling mga piyesa ng mode na ito · A wire into the pin of the same name is used instead = Kung may wire sa pin na may parehong pangalan, iyon ang gagamitin · Pick one: = Pumili ng isa: · and N more = at N pa
- Sequence pins Then 0/1 = Tapos 0/1 · Holds = Laman · Loop Body = Loop body · Completed = Natapos · Selection = Pinili · Cases = Mga case · Default = Default · Is Valid/Is Not Valid (If Valid pins) = Valid/Hindi valid · Looping = Paulit-ulit · Exit = Labas · Enter = Pasok · Reset = Reset
- Timeline pins: I-play · I-play mula sa simula · Ihinto · Pabaligtad · Pabaligtad mula sa dulo · I-set ang bagong oras · Bagong oras · Update (kept) · Natapos · Pasulong · Oras
- Round (math) = I-round off · Round down/up = I-round pababa/pataas · Times (multiplier) = Multiplier · Personality influence = Impluwensya ng personalidad
- Details panel referenced as “Details”; My mode panel as “My mode” (check studio.json and align)
- (aligned to studio.json) Details panel = “Detalye” · My mode = “Mode ko” · + Add pin = “+ Magdagdag ng pin” · Data tables = “Mga data table” · Timelines = “Mga timeline” · Custom events = “Mga custom event”
- Limits group (studio.json limits.*, for whoever does them): group = “Mga limit”; command_rate = Paggamit ng Command ng player bawat segundo; top_players = Bilang ng pwesto sa Mga top player; nodes help quotes them that way
- limits trigger_volumes = Trigger volume nang sabay (as quoted in Spawn Trigger Volume help)
- Short-label senses fixed per node: Search by (Find Entities) = Ayon sa · rotation Pitch = Pitch vs sound Pitch = Pitch ng tunog · Dot/Cross (vector) = Dot product/Cross product vs radar Dot = Tuldok · trigger Volume = Trigger volume vs sound Volume = Volume · Arrays > For Each = “Mga array > Para sa bawat isa”

#### Game, Studio, editor
- Studio UI names as studio.json has them (for nodes.json references): Details panel = “Detalye” · + Add pin = “+ Magdagdag ng pin” · My mode panel = “Mode ko” (sections “Mga graph”, “Mga function”, “Mga variable”, “Mga custom event”, “Mga macro”, “Mga timeline”, “Mga data table”, “Mga struct”, “Mga enum”, “Mga map marker”, “Mga snippet”) · Outputs (inspector) = “Mga output” · Problems = “Mga problema” · Results = “Resulta”
- Multi gate pins "Out n" = "Labas n" (pins.outN); Macro In/Out (nodeName) = "{{name}}: Pasok" / "{{name}}: Labas"
- Quick check / Full check = Mabilis na check / Buong check · Test run = Test run (kept, like Playtest) · Make it mine = Gawing akin · Blank mode = Blangkong mode · server cost = Bigat sa server; Cost: (node help) = Bigat:
- In game: Simon Says = "Sabi ni Simon" (JB_SIMON_* start with it); crouch/stand/jump calls = Yuko!/Tayo!/Talon!; hide and seek = Taguan; shot for shot = Palitan ng tira; gun toss = Hagisan ng baril; Russian roulette kept; perks Matibay / Mabilis na kamay / Double tap / Quick revive / Magaan na paa
- In game: "%s started the match" pattern (SC_HOST subject) = "%s ang nagsimula ng match." (SC_HOST = "Ang host")
- Last Stand mode name = "Huling laban" everywhere (also Studio example name)
- Editor: dock panel tab names kept English (Content, Inspect, Outline, Textures, Gameplay, Budget, Checks, Compile, Project, History, Hints); menu bar names kept (File, Edit, Brush, View, Select, Map, Tools, Help), items translated ("File > I-save", "Help > Tour sa unang map", "Edit > Kopyahin ang properties", "View > Gumalaw gaya ng Blender"); tool names kept (Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure, Hint); shape names kept (Cylinder, Wedge...)
- Editor words: pick = piliin / napili; Hollow, Carve kept, Merge = Pagsamahin; seal (cordon) = takip (itim na takip / sky na takip); Mine (content) = “Akin”; teach bots = Turuan ang bot; check levels Problema / Warning / Paalala; across/down (texture) = pahalang/patayo; facing dirs pataas/pababa/pasilangan/pakanluran/pahilaga/patimog

#### Servers, community, moderation
- hidden server (bot training/test runs) = nakatagong server
- Couldn't write X = "Hindi ma-write ang X"; damaged = sira; missing = nawawala / kulang
- machine identity / fingerprint = identity ng machine / fingerprint; Browse = Mag-browse
- Security and health (panel) = Security at health; Repair or remove = Ayusin o alisin
- Keep running after I close Loner-Strike = Tuloy ang takbo kahit isara ko ang Loner-Strike
- start options kept English; tick rate kept; player slots = Player slots (label)
- "Hindi maabot ang X" for couldn't reach a host/list; "Hindi makakonekta sa X" for connect
- creation (community) = gawa / mga gawa; Must fix = Kailangang ayusin; Works with bots = Gumagana sa bot; Checked with bots = Na-check gamit ang bot; Made with Loner-Strike = Gawa sa Loner-Strike; Featured kept
- remix = i-remix / remix; publish = i-publish; unlist = Alisin sa listahan; list again = Ilista ulit
- Owner (role) = May-ari; VIP perks = perks ng VIP; reserved slot kept; abilities kept (noclip, god mode, double jump, grappling hook)
- Light / Everything included (backup) = Light / Kasama lahat; Backups & defaults = Backups at default; bot people = Bot people (tool name, never "mga tao ng bot")
- swear filter example uses "puta" catches "putangina"; Star it out = I-asterisk; Don't send it = Huwag ipadala
- away (AFK) players = AFK na player; Daily restart = Araw-araw na restart; Fast downloads = Fast download

#### App pages (coordinator)
- Sidebar: Maglaro, Mga bot, Patakaran, Effects, Add-ons, Rotation at extras, Mga player, Moderation, Stats, Mga admin, Welcome page, Maglaro kasama ang barkada (same as the page title), Maghanap ng server, Mga map, Mods, Skins at models, Mga sound, Kumuha pa, Mga server, Tools, Settings
- Who can join = Sino ang pwedeng sumali · Your server = Server mo · Join password = Password sa pagsali · Direct = Direkta · This network = Network na ito
- Match mode = Competitive mode · Match (5v5) = Competitive (5v5) · Last Stand = Huling laban
- AI Conversation = Usapang AI · AI & voice tab = “AI at boses” · bot voice commands = voice command sa bot · Always on = Laging naka-on · Push to talk kept
- Bot quota options quoted: “Nakapirmi”, “Punuin ang server”, “Bawat tao”
- My plugins = Mga plugin ko · My library = Library ko · Backups & defaults = Backups at default
- Tool names kept: Map editor, Map doctor, Map simulator, Map viewer, Nav fixer, Radar maker, Spray maker, Bot people, Replay; Textures & models = Textures at models; Demos = Mga demo
- Archetypes: Adik sa AWP (AWP whore), Batang comshop (LAN rat), Laging bukambibig ang GF (girlfriend guy), Grammar police, Feeling admin, Pikon (sore loser), Puyat (night owl); regulars = suki
- Fall height (replay): "nahulog mula sa taas na {{drop}}" / "Nahulog si X (taas na N unit)"
- Bot command example lines stay English; the note adds that bots understand English only for now
- Quick add: = “Mabilisang idagdag: <node title>” with titles from nodes.json

## Settled by the validation (2026-12-05)

- Plurals: every `_one` (app) and `_ONE` (game) is the same text as `_other`, worded for any
  count: "ang mga ito" (never "ito"/"sila" for things), "I-click ang isa", "Nahanap lahat ng
  texture ({{count}})", "{{count}} file na ito".
- Spelling: "pwede/pwedeng" and "pwesto" everywhere (app, Studio, game), never "puwede/puwesto".
- Version = bersyon (Mga bersyon, History ng bersyon, Windows na bersyon ng …).
- Health tab = Health; Security and health = Security at health; Game Mode Menu = Menu ng mode
  (no English left in app texts); Bot people stays the tool name everywhere.
- Busy Checking… = Tinitingnan…; the non-busy verb is spelled "chine-check" (never "Tsine-check");
  Importing… = Iniimport….
- Updates "going in" = ini-install / ina-update / ma-install (never ipinapasok/pumasok);
  a new version "goes in" = ipapalit sa susunod na pagpalit ng map.
- Chat commands: "I-type ang /cmd" (never "i-say"), in game lines too.
- Keep = itabi / i-save / mananatili / i-record (log); Itago = Hide only; "Mag-ingat ng" never.
- Multiplier labels: "Multiplier ng damage/bilis/HP …" (never "Beses ng …").
- "X's own" = "Sarili ng X" / "Sariling file ng game" / "Galing sa Half-Life" (never "Sariling sa").
- Name clash = "magkakapareho ng pangalan" (never "sumalungat").
- See-through parts = "see-through ang mga bakanteng parte" (never "malilinaw").
- Wired inputs = "mga node na pinanggagalingan ng wire nila" (never "nagpapakain").
- Size limits: "{{max}} ang pinakamalaki" (never "pinakamarami" for a size).
- Uptime: "tumatakbo nang {{m}} min" (server running, not "bukas").
- Sort options: "Mga na-download muna", "Mga naka-install muna".
- Warden = Simon (players tag, mods description, game).
- Rules page in sentences = patakaran; My plugins = “Mga plugin ko”; My mode sections “Mga custom
  event”, “Mga data table”, “Mga enum”, “Mga struct”, “Mga timeline”, “Mga variable”, “Mga map marker”.
- Add your own (assets) = Magdagdag ng sarili mo (quoted as “Tools › Magdagdag ng sarili mo”);
  Make your own… = Gumawa ng sarili mo….
- Example server name: "Hal. Friday night frags" (kept English as Pinoys name servers).
- Hacker levels: closet / rage (as GMS_GM_HACK_LEVEL_V: Closet|Halo|Rage).
- Mouse buttons inserted in "{{button}}-drag": middle / right.
- Peaceful bots kept English; Look at (button) = Tingnan; Take out = Alisin (sa game).
- Studio (helper pass): multiply = mina-multiply; In (value pin) = Input, Enter (flow) = Pasok;
  By = Tumulong (revive) / Umatake (knock-down); With (text replace) = Ipapalit; Release
  (spectate) = Pakawalan; Bounces = Ilang talbog; Weapon = "weapon" (Mga weapon); up to date =
  pinakabago; in-set / na-publish (never "Sinet" / "pinublish"); flat direction = pahalang;
  perpendicular = naka-90°; the app's own FGD = "ang sa Loner-Strike"; "Rotation (pitch, yaw,
  roll)" and zone names ("Hostage rescue zone", "VIP safety zone") kept English.

### Tools graduation batch (2026-12-06)
- Unsaved changes dialog: Mga hindi pa naka-save na pagbabago · Huwag i-save · Mag-quit / Mag-update / Mag-restart nang hindi nagse-save; recovery copy kept English; Recover / Discard / Untitled = I-recover / Itapon / Walang pamagat; autosave kept.
- Studio checks: bad or repeated id = sira o umuulit ang id; orphaned (pin) = naulila; plain punctuation = karaniwang bantas; letters, digits = letra, numero; up to N = hanggang N; at most N = hanggang N lang; per player/team = kada player/team; column / row / cell / track / field / weight kept English.
- `studio.check.what.*` = "Ang Function na", "Ang Macro na", "Ang Custom event na", "Ang struct na" (the sentence goes on with “{{name}}”: …); `gen.what.*` lowercase "isang model file (…)"; table cell rules start "dito ilalagay ang …".
- Compiler diag: error, warning, declaration, define/naka-define, deprecated, expression, constant, whole number, nesting, assignment, tag, const, public, forward, native kept English; stray = ligaw.
- Test run steps: progressive without "…" ("Nilo-load ang mode", "Nire-restart ang round"); run-time error kept; stock maps = stock map.

## 2.0 terms

(Career terms settled by the app-02 translator; append-only, one line each.)
- Career = Career (name, never inflected; helper noun around it: "ang Career na ito", "bagong Career", "sa Career")
- clan = clan · clan tag = tag ng clan · clan fund = pondo ng clan (short "pondo") · chip in = mag-ambag
- night = gabi ("ang gabing ito", "susunod na gabi") · match night = gabi ng match · rest night = gabing pahinga · off-night = gabi ng practice (counts for the clan; never pahinga)
- Play (night) = Maglaro · Play it = Laruin · Watch = Panoorin · Let bots play = Ipalaro sa mga bot (one exact label everywhere)
- hidden server = nakatagong server · forfeit = forfeit · no-show = no-show
- the table (standings) = standings · scrim / match / cup / playoffs / semifinal / final kept English · Weekend cup = Weekend cup
- Consequences = Bigat ng talo · Relaxed / Standard / Hardcore kept English (badges)
- Pace = Iskedyul · Your own pace = Sariling oras · Real time = Real time
- Rival skill = Galing ng kalaban · Gentle / Normal / Steep = Maluwag / Normal / Matindi
- Living world = Buhay na mundo · Focused / Lively / Full = Tutok / Masigla / Buo
- Locker room = Locker room (name, capital L) · Locker room memory = Alaala sa Locker room (one fixed label) · memories = mga alaala
- Tryouts / Transfers / roster / roster lock / ringer / bench / sub = kept English · Captain / Coach = Captain / Coach · caller / IGL kept
- morale / form = morale / form · nerve = tibay ng loob · tired = pagod · Played together = Magkasamang naglaro
- Graveyard = Libingan · memorial = alaala (In memory of = Sa alaala ng) · Hall of Fame kept · Legacy = Pamana
- Trophy cabinet = Trophy cabinet · Scoreboards (page) = Mga scoreboard · Gear = Gear · Away (page) = Absent · Make a player = Gumawa ng player
- transfer file (move to another computer) = transfer file
- IRC system line, topic change = "pinalitan ang topic: …" (keep the English's * if it has one)
- Career settings = Settings ng Career (quoted paths "Settings ng Career › …") · player-card points = puntos
- league = liga (in prose; "match ng liga", "report ng liga") · week = linggo ("Linggo {{week}}"; Sunday = Linggo) · The week (tab/title) = Ang linggo
- season names Spring / Summer / Fall / Winter kept English (league season labels: "Spring 2004")
- memorial (a dead clan's page) = memorial ("Buksan ang memorial nito"); "In memory of" heading = Sa alaala ng
- IRC away line = "{{name}} ay AFK: '…'" · gm_tactics phrases in sentences = "(sa English)" after the quoted phrase
- (app-01) IRC join = "{{name}} ay sumali" ("ay sumali sa clan") · "Now talking in #chan" = "Nasa #chan ka na ngayon" · topic shown on join ("Topic is '…'") = "Topic: '…'" (same quote marks as the English)
- (app-01) IRC nick change = "* {{name}} ay kilala na ngayon bilang {{new}}" (keep the English's *) · IRC quit/part = "{{name}} ay umalis" (with a reason: "{{name}} ay umalis ('…')")
- (app-01) Bot friends = Mga kaibigang bot (one: kaibigang bot; tag "Friend" = Kaibigan) · Make a friend = Gumawa ng kaibigan · bring / Always bring = isama / Laging isama · People page (where friends live) = page na “Bot people”
- (app-01) Memory (Bots tab) = Alaala · Bots remember you = Naaalala ka ng mga bot · What bots remember = Ano ang naaalala ng mga bot · Forget (one moment) = Ipalimot · Forget me = Kalimutan ako · Clear all = I-clear lahat · moment = sandali · nickname = palayaw
- (app-01) Talk vs type = Salita vs type (ends Salita / Type) · Bot voices = Boses ng bot · voice pack / voice model kept · pack lines = mga linya ng pack · Live lines = Mga live na linya · Mic spammers = Mga mic spammer · Soundboard kept · Men and women = Lalaki at babae
- (app-01) Plan trail = Trail ng plano · Understanding what you ask (order files) = Pag-intindi sa hinihingi mo (Small / Big kept English)
- (app-01) Tonight's five = Ang lima ngayong gabi · their five / your five = ang lima nila / ang lima mo · stats Aim, Reflexes, Teamwork, Utility, Aggression kept English, Nerve = Tibay ng loob · Morale kept · form Hot / Steady / Cold = Mainit / Steady / Malamig
- (app-01) Grudge (site label, rivals tag/word, HLTV reason) = Personalan (PERSONALAN in caps); never rematch
- (app-01) Weapon Studio / Class Studio / Skin Studio kept English like Game Mode Studio · Looks (player looks page) = Itsura
- (app-06) nav hubs as quoted in app-06 paths: Host = Mag-host · Create = Gumawa · Library = Library · Get maps & more = Kumuha ng map at iba pa (app-05 is the source; align there)
- (app-02) plan (tactics) = plano (label "Plano") · suggest / overrule (calls) = magmungkahi / pumatong sa call (button "Patungan: ito ang gawin") · caller = caller ("Ikaw ang caller")
- (app-02) sparring clan / Practice partner = sparring clan / Ka-practice (default name "Mga Ka-practice") · Scrim reputation = Reputasyon sa scrim (New / No-show / Flaky / Reliable / Everyone wants you = Bago / No-show / Pa-iba-iba / Maaasahan / Gusto kayo ng lahat)
- (app-02) Cheating claim = Akusasyon ng cheat · poaching = agawan ng player · Custom world kept · earned looks = mga nakuhang look ("Earned" mark = Nakuha) · Graveyard heading = Libingan
- (app-02) Career system lines starting "* " (co-op joins, votes) keep the "* " and full spelling: "* Sumali si {{name}} gamit ang co-op invite." · [league]/forum "Admin:" lines formal, full spelling
- (app-03) Quick play (page) = Quick play (kept, like Overview) · Match reviews (page) = Mga match review · coach review = review · Classic (mode in prose) = Klasiko
- (app-03) knockback (being pushed by hits) = knockback / tulak ("Natutulak ng tama") · recoil (gun kick) = recoil / sipa ng baril: never the same word
- (app-01) Reputation = Reputasyon (Shady / Unknown / Respected / Famous = Kahina-hinala / Hindi kilala / Nirerespeto / Sikat) · verdicts Cleared / Not proven / Guilty = Malinis / Hindi napatunayan / Guilty · rivalry scale Friendly / Rivals / Heated / Bad blood = Palakaibigan / Magkaribal / Mainit / May galit · Derby kept
- (app-01) Weekend cups = Mga weekend cup · Rest (button) = Magpahinga · worn out = pagod na pagod · Stay home (Worlds) = Manatili sa bahay · map veto / strike = map veto / i-strike · HLTV viewers = Mga nanonood sa HLTV
- (app-02 v1) "Earned" mark on looks/skins = Napanalunan (Skin Studio skins:earned in app-06; replaces the Nakuha mark above) · earned looks in prose stay "mga nakuhang look"
- (app-06) Tools groups: Studios = Mga Studio · Test & fix = I-test at ayusin · Map extras = Extras ng map · Watch = Manood · Customize = I-personalize · Tactics, Bot chat kept · Saved throws = Mga naka-save na throw · Playbook kept · Export for any server = I-export para sa kahit anong server · Send to servers… = Ipadala sa mga server…
- (app-06) Weapon Studio words: weapon = weapon (Mga weapon; "baril" only for guns/skins) · item / power-up kept · projectile kept · split / child = hati / anak · Part only = Parte lang · bounce = talbog · fuse kept · Lifetime = Tagal · power (bh.*) = power, names mostly English (Teleport, Knockback, Grapple, Lifesteal, Homing, Jetpack…) · logic graph kept; logic of X = Logic ng X · Spare ammo = Reserbang bala · Range tab = Abot · shots = tira · seconds unit = seg
- (app-06) Skin Studio: slots First person / Hawak / Nasa sahig / Player model · Tint / Hue kept, Color = Kulay · Take off (server) = Tanggalin · Send to my server… = Ipadala sa server ko… · Put in my game = Ilagay sa game ko
- (app-06) Overlay = Overlay · Overlay key = Key ng overlay · Color vision = Paningin sa kulay · Settings sections (jump) groups: Pangkalahatan / Game / Online / Data at help · Career notifications = Mga notification ng Career · Quiet hours = Tahimik na oras · Share (card) = I-share · Story / Caption kept
- (app-03) Class Studio words: class = class (Mga class) · ability / power / trigger / cooldown kept · ability menu kept · stock player = stock na player · Look (tab) = Itsura · Remix… = I-remix… · Pushed by hits = Natutulak ng tama
- (app-03) Bot chat page: line = linya · section = section · condition = kondisyon · flag = flag (mag-raise ng flag) · thread = thread · Loner-Strike's lines / your lines = Mga linya ng Loner-Strike / Mga linya mo · Jailbreak warden in section names = "Jailbreak, si Simon: …"
- (app-03) drill (Practice) = drill · Build a drill = Gumawa ng drill (align with app-05 practice) · Downloads & features = Downloads at features · Talk to the bots = Kausapin ang mga bot · form chips W / L / D and league table P W L +/- kept English
- (app-04) invalid solid = invalid solid (J.A.C.K. word, kept) · Triangulate = I-triangulate (menu "Edit › I-triangulate ang mga invalid solid"; done na-triangulate; busy Tina-triangulate…)
- (app-04) Terrain tool = Terrain · modes Gumawa / I-sculpt / Pintahan · sculpt tools Itaas / Ibaba / Patagin / Pakinisin / Noise / Malalakaran · Paint by slope = Pintahan ayon sa slope · Show too steep = Ipakita ang sobrang tarik · Make it all walkable = Gawing malalakaran lahat · Fill holes = Punuin ang butas · Engine limits kept · Create terrain = Gumawa ng terrain
- (app-04) Ramp tool / Surf ramp kept · Make ramp = Gawin ang ramp · Apply changes = Ilapat ang binago · Keep as brushes = Itabi bilang brush · Compile profiles = Mga compile profile (built-in Mabilis / Normal / Final) · Texture lights, Sky box, Decal (tool) kept · Path corners = Mga path corner · Background pictures = Mga background na larawan
- (app-04) Quick bot test = Mabilis na bot test · Timings kept · Weapon test kept, Time to kill / Win share kept · Test plans = I-test ang mga plano
- (app-04) Locker room effect chips: "{{who}} ay …" ("{{who}} ay mas natutuwa na sa iyo", "{{who}} ay tataas ang morale"); fx.someone = "Siya" so the ay-form reads with no name
- (app-04) IRC: /me action = "* {{name}} ay nagbibigay ng …" (third person, present) · mode change = "* {{name}} ay nag-set ng mode +m" · part from a channel = "* {{name}} ay umalis sa #chan ('…')" · quit with reason = "* {{name}} ay umalis ('Ping timeout')"
- (app-04) [league] admin bot lines: formal full sentences, capitalized, "inyong match", "Mangyaring sumagot…", "Binigyan ng warning ang inyong clan." · LAN café = comshop (owner = may-ari ng comshop) · abroad clan (Kuchen_DE) types simple German-flavored English ("hallo from germany"); the captain answers in Taglish
- (app-06 v1) Customize (Tools group) = I-customize (as career "I-customize ang site"; replaces I-personalize above) · Duplicate = I-duplicate (shipped toolsCommon/studio; never Doblehin) · update/skin/weapon "is in / goes in" = na-install / naidagdag / nailalagay (never pumasok/nakapasok)
- (app-05) nav: Jump to = Pumunta sa (button "Pumunta sa…") · Play / Community hubs = Maglaro / Komunidad · Quick play, Practice, Tactics, Bot chat kept · Effects (fun page) = Effects · Bot memory (page) = Alaala ng bot · Named bots = Mga named bot · Hobbies = Mga hobby
- (app-05) Practice: lineup = throw (Lineup library = Library ng throw; "I-practice ang throw na ito") · throw types Hagis nang nakatayo / nakayuko / Jump throw / Hagis habang tumatakbo · Stand / Throw / Lands = Tayuan / Hagis / Bagsak · Jump throw key = Key ng jump throw
- (app-05) test range: stock player = stock na player · spare ammo = reserbang bala · bounce = talbog · units = unit · Get shot = Magpabaril · note.did.* lowercase after the power name · Slow motion / Replay / First person / Side view kept
- (app-05) IRC netsplit = "* netsplit: ang kalahati ng channel ay umalis" · away with no nick = "* AFK: '…'" · topic with a name = "* pinalitan ni {{name}} ang topic: \"…\""
- (botchat-01) Jailbreak warden bot lines use the game's order names, lowercase: manatili sa selda · huwag gumalaw sa pwesto · sundan si simon · pumunta sa ring · unahan sa ring · boxing · sabi ni simon · red light green light · taguan · pumila (Line up) · last request; a prisoner's reply quoting what a human types keeps "simon says" in English (fil.ini doesn't map it)
- (botchat-01) Locker room bot lines: English {said} as "tanda ko pa: u {said}" / "{other} tanda ko: u {said}" / "(u {said})", never a bare "{other} u {said}."; English {ask} after a colon or in parentheses ("gagawin ko: {ask}"); {job} in parentheses ("trabaho ({job})"); jbw {site} is a number ("{site} preso na lang")
- (botchat-01) chat words: karaoke = videoke · net cafe = comshop · paper round = diyaryo · ramen = pancit canton · bot friends' banter avoids pre/pare/tol before {other}
- (game-01) mode groups (GM_GROUP_*, = common:modeGroups): Klasiko · Deathmatch · Iisang weapon · Mga zombie · Survival · Movement · Party · RPG · Iba pang mode · Death Race kept as a mode name
- (game-01) GMS values settled in game (app-05 quotes them as written): Men and women = Puro lalaki|Halos lalaki|May ilang babae|Kalahati-kalahati|Puro babae · Talk vs type = Laging type|Halos type|May konting salita|Parang pub|Halos salita|Laging salita · Bots use tactics = Hindi kailanman|Minsan|Palagi · Bots drive vehicles = Hindi kailanman|Minsan|Kapag kaya nila · seconds in values "N seg"; Never = Hindi kailanman; No limit = Walang limit; (classic ZE) = (klasikong ZE); (the game's) = (sa game)
- (game-01) more GMS values: Footsteps Wala|Nagtatago|Naghahanap|Lahat · Boosting Pwede|Bawal sa kakampi|Bawal sa lahat · doors/breakables Inalis|Nanatili · lighting Normal|Malamlam|Madilim · Wait for a person|Bots play anyway = Hintayin ang tao|Maglalaro pa rin ang bot · Drop in from the sky|On the ground = Drop in mula sa langit|Sa lupa · Ammo Kakaunti|Normal · Save XP Naka-save|Sa map na ito lang · BB unlocks Klasiko|Mas mabilis|Bukas lahat · ZP doors Iwan|Yung umiikot|Lahat
- (game-01) in-game Practice: lineup = throw ("Susunod na throw", "Nakaraang throw") · Real path = Totoong daan · Path preview / Flash check / Kill challenge / Metronome / Reflex window kept · Target drills = Mga target drill · Shooting aids = Tulong sa pagbaril · Range and room = Range at kwarto · "Die and it starts over" = "Kapag namatay ka, uulit mula sa simula." · PRAC_*EXEC* "%s on %s" (plan, side) = "%s bilang %s"
- (game-01) Jailbreak warden actions: Ikot! · Sayaw! · Talikod! · Tingin sa akin! · Taas kamay! · Tingin sa sahig! · Baba ang baril! · Line up order = Pumila · typed orders in JB_SAY_ORDERS: open the cells, freeze, Simon says (English, not in fil.ini) · sundan nyo ako, pila (fil.ini maps them)
- (game-01) custom weapons/classes in game: weapons menu = \yMga weapon · ability menu kept · Low gravity = Mababang gravity · class changer kept · Career > Clan > Mga scoreboard · trophy banners MGA KAMPEON / KAMPEON NG MUNDO · LIVE ON %d, LIVE! LIVE! LIVE!, Good luck, have fun, MATCH POINT, OVERTIME kept English
- (nodes-01) Weapon Studio event titles: Pumutok ang custom weapon · Ginamit ang alt fire · Tumama ang custom weapon · Sumabog ang projectile (On Projectile Land) · Dumampi ang projectile · Tumalbog ang projectile · Nag-reload ang custom weapon · Inilabas ang custom weapon · Nakapatay ang custom weapon · Ginamit ang item · Nabili ang custom weapon
- (nodes-01) custom weapon nodes: Kunin ang hawak na custom weapon · Hawak ang custom weapon? · May custom weapon ba? · Bawiin ang custom weapon · Buksan ang weapons menu · Bot Say = Bot: mag-chat
- (nodes-01) Class/power nodes: Napili ang class · Ginamit ang ability · I-set ang class · Kunin ang class · Pareho ang class? · Gamitin ang ability · I-reset ang cooldown ng ability · Buksan ang class menu · Ilapat ang power · Alisin ang mga power · May power ba? · power names as weapons:bh (Slow, Freeze, Sunog, Lason, Markahan (pulang glow), Knockback, Heal, Bilis, Shield, Damage boost, Invisible, Gravity, Double jump, Wall climb, Jetpack) · Strength = Lakas · By = Galing kay
- (nodes-01) Jailbreak/race/ZE/hint nodes: Naging Simon · Nagbigay ng utos · Naging rebelde · May nag-freekill · Nagsimula / Natapos ang last request · Bumukas ang selda · Kunin ang Simon · Rebelde ba? · Magbigay ng utos · Nagsimula ang karera · Nakadaan sa checkpoint ang racer · Natapos ang lap · Tumawid sa finish ang racer · Tapos na ang karera · Kunin ang pwesto sa karera · Napili ang unang zombie · Na-infect ang tao · ZE: may taong pumindot ng button · Bukas na ang escape · Nakaligtas ang tao · Natapos ang escape round · Zombie ba? · Pinakamalapit / Random na / Lahat ng hint spot
- (rust) fence (gamelimits, a Linux machine's write sandbox) = bakod ("ang bakod ng game") · "behavior" in Weapon Studio checks = power (as weapons:bh.*) · terrain Engine limits rows: Brush / Face / Plane / Clipnode (collision) / Leaf (visibility) / Marksurface
- (rust) Windows prompts (firewall "Allow", hl.exe "Properties" › "Compatibility" › "Run this program as an administrator") and Steam's "Verify integrity of game files" quoted in English (Steam has no Filipino UI; PH Windows is mostly English; unverified) · tray menu: Buksan ang Loner-Strike / Isara ang Loner-Strike
- (nodes-01 v2) Damage boost (power) = Damage power-up (the weapons:bh.power label; replaces Damage boost in the nodes-01 power list above)
- (lead 14:48, game-01 v1) "Yung umiikot" becomes "Mga umiikot" in the GMS values

- (top-up t7) Add existing / adopt servers: Remove from this computer only = “Alisin sa computer na ito lang” · Look for servers = Hanapin ang mga server · Look again = Hanapin ulit · attempt (career stop.try*) = Pagsubok {{try}} · call a plan (gm_tactics) = i-call / naka-call
