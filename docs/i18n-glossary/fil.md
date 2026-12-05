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
| Health (tab) | Kalusugan | server/map Health tab only; HP of a player/creature is "HP" / "buhay" |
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
- **Pins**: Then "Tapos" · True/False "Oo"/"Hindi" · Each "Bawat isa" · Done "Tapos" · Result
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
| Add-ons / Presets / Kit / Beta | **Add-ons / Preset / kit / Beta** (kept) | |
| Badges | Mga badge | |
| Effects / Rotation / Overview / Mods / Skins | Effects / Rotation / Overview / Mods / Skins | |

Why kept: Filipino software and Filipino gamers keep English nouns for product, tool and panel
names; PH apps (GCash, Shopee, Facebook Filipino) and every PH gaming YouTube title write "Game
Mode", "Studio", "Tools", "Map viewer", "Replay", "Demo", "Preset", "Add-ons". The Filipino forms
("Tagatingin ng mapa", "Gawaan ng radar", "Muling pagpapalabas") read like a textbook and no
player says them. Filipino stays in everything around the name: verbs, linkers, sentences.

## Settled while translating (2026-12)
