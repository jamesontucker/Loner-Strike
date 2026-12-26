# Georgian (ka) glossary

AMX Mod X code: `ka`. Readers: Georgian CS 1.6 players (the internet-club generation, local
private servers). Started 2026-12-05 (batch 2 prep); the first translator settles open terms
(marked "check") with what Georgian players actually write.

## Notes for translators

- **Address: შენ (informal)**, Loner-Strike talks like a teammate (like the Ukrainian ти and
  Spanish tú): "აირჩიე რუკა", "სცადე თავიდან". Not თქვენ, which reads like a bank.
- **Buttons, tabs, menu items: masdar (verbal noun) or short imperative** as Georgian software
  does: შენახვა, გაუქმება, წაშლა, გადატვირთვა, შეერთება. Busy labels: ინახება…, იტვირთება…
- Everyday Georgian; CS terms players say in English stay as loanwords in Georgian letters
  (ჰედშოტი, რაუნდი, რესპაუნი) or Latin where they're names (CT/T, AWP).
- **Typography**: Mkhedruli only; Georgian has no capital letters in running text (the app
  turns off small-caps labels for Georgian: Mtavruli would show). Punctuation as in English;
  quotes „…“. Latin digits.
- **Plurals**: Georgian uses the singular after numbers ("5 ბოტი", not "5 ბოტები"): `key_one`
  and `key_other` usually have the same noun form; write both.
- Case endings after placeholders: a `{{name}}` can't take -მა/-ს/-ის cleanly; rephrase
  ("მოთამაშე {{name}} გაგდებულია") rather than gluing endings to it.
- Names stay: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod X,
  ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names.
- **In game**: the client has no Georgian glyphs (notes/I18N-SCRIPTS.md), so Georgian players get
  the game in English. `loner_ka.txt` holds only the keys the app reads (`GMS_*` and the
  mode/add-on/preset texts). If a client check shows Georgian after all, ka goes back in game.

## CS gameplay

| English | ქართული | Notes |
|---|---|---|
| round | რაუნდი | |
| match | მატჩი | |
| map | რუკა | players also say მაპი (check) |
| mode / game mode | რეჟიმი / თამაშის რეჟიმი | |
| bot | ბოტი | |
| difficulty | სირთულე | Easy მარტივი, Normal ჩვეულებრივი, Hard რთული, Expert ექსპერტი |
| Terrorists / T | ტერორისტები / T | |
| Counter-Terrorists / CT | კონტრ-ტერორისტები / CT | |
| team / side | გუნდი / მხარე | |
| bomb / C4 | ბომბი / C4 | |
| plant / defuse | ბომბის დადება / განაღმვა | |
| bomb site | ბომბის წერტილი / A პლენტი (check) | |
| hostage | მძევალი | |
| kill / death | მკვლელობა (ქილი) / სიკვდილი | K/D kept |
| headshot | ჰედშოტი | |
| spawn / respawn | გაჩენა / რესპაუნი | |
| buy / buy menu | ყიდვა / ყიდვის მენიუ | |
| money | ფული | |
| freeze time | გაყინვის დრო | |
| friendly fire | მეგობრული ცეცხლი | |
| knife | დანა | knife round დანების რაუნდი |
| AWP / Deagle | AWP / დიგლი | |
| HE / flashbang / smoke | ყუმბარა / ფლეში / კვამლი | |
| Kevlar | ჯავშანი | |
| bunnyhop / camp / rush | ბანიჰოპი / კემპერობა / რაში | |
| eco / clutch | ეკო / კლაჩი | |
| spray (logo) | სპრეი | |
| warmup / overtime | გახურება / დამატებითი დრო | |
| scoreboard | ქულების ცხრილი | |
| spectate | ყურება / მაყურებელი | |
| ping / AFK | პინგი / AFK | |
| cheater | ჩიტერი | |
| rock the vote | რუკის კენჭისყრა (rtv) | |
| demo | დემო | |
| frag | ფრაგი | scoreboards: ფრაგები |
| assist | ასისტი | |
| scrim / clan war | ქლანვარი / მიქსი | community words |
| half-time / side switch | ტაიმი / მხარეების გაცვლა | |
| draw | ფრე | |
| captain | კაპიტანი | |
| bot style / personality | ბოტების სტილი / ხასიათი | |
| tilt | ტილტი | |
| nav / nav file | nav / nav ფაილი | kept |
| waypoint | ვეიპოინტი | |
| hint (bot hint) | მინიშნება | |
| spawn protection | დაცვა გაჩენისას | |
| buy time | ყიდვის დრო | |
| primary / secondary weapon | ძირითადი / მეორადი იარაღი | |
| grenade | ყუმბარა | HE: HE ყუმბარა |
| defuse kit | დეფუზის ნაკრები | |
| lurker / rusher / camper | ლარკერი / რაშერი / კემპერი | |
| teabag | თიბეგი | |
| clan tag | კლანის ტეგი | |
| pub server | პაბლიკი / საჯარო სერვერი | |
| lobby | ლობი | |
| wallhack / aimbot | ვოლჰაკი (WH) / აიმბოტი | |
| God mode / noclip | უკვდავება / noclip | grappling hook კაუჭი (not ჰუკი/კაკვი) |
| nominate | ნომინირება (შეთავაზება) | |
| vote | კენჭისყრა / ხმის მიცემა | |

## The app

| English | ქართული | Notes |
|---|---|---|
| Play | თამაში | |
| Settings | პარამეტრები | |
| server / dedicated server | სერვერი / გამოყოფილი სერვერი | |
| setup | დაყენება | Repair შეკეთება |
| preset | პრესეტი | |
| add-on / plugin / mod | დამატება / პლაგინი / მოდი | |
| Tools / map editor | ხელსაწყოები / რუკის რედაქტორი | |
| Game Mode Studio | თამაშის რეჟიმების სტუდია | |
| kick / ban / mute | გაგდება / დაბლოკვა (ბანი) / დადუმება | |
| update / backup / restore | განახლება / ბექაპი / აღდგენა | |
| AI Conversation | AI საუბარი | feature name (feature-names.md) |
| app | აპი | |
| game (your game) | თამაში (შენი თამაში) | |
| host / hosting | ჰოსტი / სერვერის გაშვება | „თამაშის ჰოსტინგი“ |
| machine (rented Linux) | მანქანა (სერვერი) | |
| player slot | სლოტი | |
| install / reinstall / remove | დაყენება / ხელახლა დაყენება / წაშლა | |
| Repair | შეკეთება | |
| build / compile | აწყობა / კომპილაცია | |
| Rules (page) | წესები | |
| Fun & effects | გართობა და ეფექტები | |
| admin / moderator / owner / VIP | ადმინი / მოდერატორი / მფლობელი / VIP | |
| role | როლი | |
| kick | გაგდება (კიკი) | button „გაგდება“ |
| ban / unban | ბანი / ბანის დადება / ბანის მოხსნა | never „დაბანვა“ (reads as washing) |
| mute / gag | დადუმება, დადუმებული / ჩატის დაბლოკვა (gag) | |
| slay / slap | მოკვლა (slay) / შლაპი (slap) | |
| freeze | გაყინვა | |
| spectator | მაყურებელი | |
| report | საჩივარი | |
| Moderation | მოდერაცია | |
| rotation (map) | რუკების როტაცია | |
| next map | შემდეგი რუკა | |
| map restart | რუკის რესტარტი | |
| Quick bar | სწრაფი პანელი | |
| Play (button) | თამაში | playback (replay, sounds) = „დაკვრა“ / „გაშვება“ |
| human / real player | ნამდვილი მოთამაშე | „ცოცხალი“ means alive |
| Get more | მეტი კონტენტი | page name |
| Community | საზოგადოება | |
| defaults | ნაგულისხმევი | |
| phone panel | ტელეფონის პანელი | |
| sign out (phones) | გათიშვა | not an account logout |
| skin / player model | სკინი / მოთამაშის მოდელი | |
| sound pack | ხმების პაკი | |
| favorite | რჩეული | |
| hidden | დამალული | |
| download / upload | ჩამოტვირთვა / ატვირთვა | |
| folder / file | საქაღალდე / ფაილი | |
| port / router / firewall / relay | პორტი / როუტერი / ფაირვოლი / რელე (relay) | |
| AI agent / model | AI აგენტი / მოდელი | |
| Shared control | საერთო მართვა | |
| helper | დამხმარე | |
| invite | მოწვევა | |
| Who can join | ვის შეუძლია შემოსვლა | |
| Join (server) | შესვლა | |
| Overview / Health (tabs) | მიმოხილვა / მდგომარეობა | |
| join password / RCON password | შესვლის პაროლი / RCON პაროლი | |
| start options | გაშვების პარამეტრები | |
| tick rate | თიქრეითი | |
| crash | ქრაში, გაითიშა („გაჩერდა (ქრაში)“) | |
| webhook | ვებჰუკი | |
| creation (community) | ნამუშევარი | |
| supporter | მხარდამჭერი | |
| backup / restore | ბექაპი / აღდგენა | one term everywhere, never სარეზერვო ასლი |

## Tone and typography (settled)

- **შენ, imperatives in sentences**: „აირჩიე რუკა“, „დააჭირე F3-ს“. Georgian has no gender, so
  the past-tense problems of other languages don't exist; still prefer impersonal log lines
  („სერვერი გაეშვა“, „რუკა შეიცვალა“).
- **Buttons / menu items / tabs: masdar** (შენახვა, გაუქმება, დახურვა, წაშლა, დამატება,
  გახსნა, გაშვება, გაჩერება, გადატვირთვა, ჩვენება, დამალვა, ძებნა, გამოყენება, დაყენება,
  გაგზავნა, იმპორტი, ექსპორტი, რედაქტირება, გადარქმევა, კოპირება, არჩევა, შეცვლა).
  Back „უკან“, OK „კარგი“, Try again „ხელახლა ცდა“, Undo „დაბრუნება“, Redo „გამეორება“, Reset
  „ჩამოყრა“, Refresh „განახლება“ (Update an app/server „განახლება“ too; when both sit together:
  Refresh „ხელახლა ჩატვირთვა“).
- **Busy labels**: present passive with „…“: ინახება…, იტვირთება…, მოწმდება…, ეშვება…,
  იშლება…, ითარგმნება…; with a name: „გაგდება: {{name}}…“, „ჩართვა: {{name}}…“.
- **Inserted names never take case endings**: „მოთამაშე {{name}} გაგდებულია“, „რუკა {{map}}
  ჩაიტვირთა“, „წაიშალა: {{name}}“. Postpositions after a placeholder are avoided by a noun in
  front („რუკაზე {{map}}“ → „რუკა: {{map}}“ or „{{map}} რუკაზე“ where the noun takes it).
- **UI names in sentences** in „…“, paths „პარამეტრები > აპი“ (`&gt;` in markup texts).
- **Plurals**: one/other, both with the singular noun: „{{count}} ბოტი“, „{{count}} სერვერი“.
  A verb agreeing with a counted subject stays singular in Georgian („5 ბოტი თამაშობს“).
- **Numbers without a plural key**: unit or colon form („ბოტები: {{n}}“).
- Units: წმ (seconds), წთ (minutes), სთ (hours), დღე, ms, KB, MB, GB, Hz, kHz (Latin as on
  Georgian systems). Decimal comma in prose („4,2 MB“).
- Quotes „…“, em dash — with spaces, ellipsis …, Latin digits, no Mtavruli capitals.
- Key names: Ctrl, Shift, Alt, Enter, Esc, Tab, Delete, Backspace stay as printed on Georgian
  keyboards (Latin); Space „Space“ (Georgian keyboards print nothing; players say „სფეისი“),
  mouse buttons „მაუსის მარცხენა / მარჯვენა / შუა ღილაკი“, wheel „ბორბალი“.

## Feature names (feature-names.md)

| English | ქართული |
|---|---|
| Game Mode Studio / Studio | თამაშის რეჟიმების სტუდია / სტუდია |
| Creature Studio / Plugin Studio | არსებების სტუდია / პლაგინების სტუდია |
| Game Mode Menu (in game) | რეჟიმების მენიუ |
| Tools | ხელსაწყოები |
| Map viewer / Radar maker / Spray maker / Nav fixer | რუკების მნახველი / რადარის შემქმნელი / სპრეის შემქმნელი / nav-ის შესწორება |
| Callouts / Crosshair & config | ქოლაუთები / კროსჰეირი და კონფიგი |
| Replay / Demos | რიპლეი / დემოები |
| Timeline / Custom Event / Event Graph | თაიმლაინი / საკუთარი მოვლენა / მოვლენების გრაფი |
| Community / Add-ons / Presets / Kit / Badges | საზოგადოება / დამატებები / პრესეტები / ნაკრები / ნიშნები |
| Map doctor / Map simulator | რუკის ექიმი / რუკის სიმულატორი |
| Bot people | ბოტების პერსონაჟები |
| Textures & models | ტექსტურები და მოდელები |

Nothing kept in Latin except brands, cvars, commands, file/map names and `nav`.

Mode names kept: Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3, Paintball,
Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez.
Translated: კლასიკა, ყველა ყველას წინააღმდეგ, (გუნდები) / (სოლო), მატჩი (5v5), დანების არენა,
მხოლოდ პისტოლეტები, მხოლოდ Deagle, მხოლოდ AWP, ყუმბარების ომი, დამალობანა, გართობა, რბოლა,
ბოლო ბრძოლა, დუეტები, რაზმები.

Bot styles: ორიგინალი, დამწყებთა ლობი, პაბლიკი, შერეული ლობი, LAN-წვეულება, მეჩმეიქინგი,
ძველი ბიჭები (Oldies), ვეტერანები, ფოკუსში (Locked in), ღმერთები, ჩიტერები (Hackers).
Difficulty: მარტივი / ჩვეულებრივი / რთული / ექსპერტი.

## Studio, Tools, editor

| English | ქართული | Notes |
|---|---|---|
| node / pin / wire | ნოდი / პინი / სადენი | |
| flow pin | ნაკადის პინი | |
| event / Custom Event | მოვლენა / საკუთარი მოვლენა | |
| function / pure / macro | ფუნქცია / სუფთა ფუნქცია / მაკროსი | |
| variable / local variable | ცვლადი / ლოკალური ცვლადი | |
| struct / enum / array / map (collection) | სტრუქტურა / ჩამონათვალი / მასივი / ლექსიკონი | „ლექსიკონი“ so it never reads as a game map |
| array item / game item | ელემენტი / ნივთი | |
| data table / snippet / library | მონაცემთა ცხრილი / სნიპეტი / ბიბლიოთეკა | |
| track / keyframe / tangent | ტრეკი / საკვანძო კადრი (key) / მხები | |
| reroute / comment / bookmark / minimap | გადამისამართების წერტილი / კომენტარი / სანიშნე / მინირუკა | |
| canvas | ტილო | |
| breakpoint / debugger | წყვეტის წერტილი / დებაგერი | |
| test run / playtest | სატესტო გაშვება / ფლეითესტი | |
| brush / entity / point entity | ბრაში / ენთითი / წერტილოვანი ენთითი | |
| face / edge / corner (vertex) | წახნაგი / წიბო / წვერო | |
| texture / grid / snap | ტექსტურა / ბადე / ბადეზე მიბმა | |
| leak / pointfile | ხვრელი (leak) / pointfile | |
| prefab / visgroup / WAD | პრეფაბი / visgroup / WAD | |
| cordon | კორდონი | |
| roll / pitch / yaw | გორება (roll) / დახრა (pitch) / მობრუნება (yaw) | sound pitch „ტონის სიმაღლე“ |
| unit(s) | ერთეული (ერთ.) | |
| precache | პრექეში | |
| Volume (sound) / volume (zone) | ხმის სიძლიერე / მოცულობა (ზონა) | ხმის სიმაღლე reads as pitch |
| Round (math) / round (CS) | დამრგვალება / რაუნდი | |
| creature / NPC | არსება / NPC | |
| wave / tier / spawner | ტალღა / ტირი / სპაუნერი | |
| knocked down / revive / respawn | წაქცეული / გაცოცხლება / რესპაუნი | revive ≠ respawn |
| capture point / safe zone | დასაკავებელი წერტილი / უსაფრთხო ზონა | |
| loot / supply drop / extraction | ლუტი / მომარაგების ყუთი / ევაკუაცია | |
| perk / ability / cooldown | პერკი / უნარი / ქულდაუნი | |
| projectile / hitgroup | ჭურვი / ჰიტჯგუფი | |
| heat map / layer / trace | სითბური რუკა / ფენა / ტრეისი | |
| sprite / frame | სპრაიტი / კადრი | |
| crosshair / sensitivity | კროსჰეირი / მგრძნობელობა (სენსა) | სამიზნე = a target |

Studio node titles: events as short statements („რაუნდი დაიწყო“, „მოთამაშე მოკლეს“), actions as
masdar („ჯანმრთელობის დაყენება“, „იარაღის მიცემა“, „ცვლადის დაყენება“), getters as nouns
(„მოთამაშის ჯანმრთელობა“), questions end with „?“ („ცოცხალია?“, „ბოტია?“). Pins: Then „შემდეგ“,
True/False „დიახ“/„არა“, Each „ყოველ ჯერზე“, Done „დასრულდა“, Result „შედეგი“, Value
„მნიშვნელობა“. Programming keywords stay (For, While, Switch, Lerp, sin/cos). Radio lines and
Half-Life track names stay English. Bot command examples (go b, rush a) stay English.


## Settled while translating (2026-12-05)

- **crouch / duck**: ჩაჯდომა (ჩამჯდარი) everywhere, never ჩაცუცქვა.
- **OS menus** (macOS has no Georgian; most Georgian Windows is English): quote them in English, „Settings > Network & internet“, „System Settings > Privacy & Security > Microphone“, Finder / Explorer.
- **The game's own menus** stay English as the client shows them: „Find Servers“, „LAN“, „New Game“, Options.
- **Bot style names**: ორიგინალი, დამწყებთა ლობი, პაბლიკი, შერეული ლობი, LAN-წვეულება, მეჩმეიქინგი, ძველი ბიჭები, ვეტერანები, ფოკუსში, ღმერთები, ჩიტერები.
- **Option labels quoted in the app** come from loner_ka.txt: „ფიქსირებული / სერვერის შევსება / ყოველ მოთამაშეზე“, „ბოტები შენს ჩატს პასუხობენ“, „ბოტები შეიძლება უხეშები იყვნენ“, „მისასალმებელი ეკრანი“, „როგორც აპში“, „ნებისმიერი“, „მოთამაშეები ირჩევენ / სიაში შემდეგი / სიიდან შემთხვევითი“, „დაცვა გაჩენისას“.
- **Map simulator falls**: ვარდნა, „ვარდნა N ერთეულამდე სიმაღლიდან“; deaths to the map „სიკვდილი რუკისგან“.
- **Ordinals**: Georgian writes მე-N („ყოველ მე-{{count}} ტალღას“), `_ordinal_other` only.
- Lost track of X: „X-ის პროცესთან კავშირი დაიკარგა“ (never „…პროცესს კავშირი დაეკარგა“).
- Push to talk: „დააჭირე და ილაპარაკე“; AI agents „AI აგენტები“, token ტოკენი.

### Studio nodes (from the nodes pass)

- Flow (pin type) | ნაკადი
- Trigger Volume | ტრიგერ-ზონა
- Objective Marker | მიზნის ნიშნული (map marker stays მარკერი)
- Sound Loop | ხმის ციკლი
- Attacker / Victim / Killer | თავდამსხმელი / მსხვერპლი / მკვლელი
- "(a thing in the map)" | (ობიექტი რუკაზე)
- "Runs this node." | უშვებს ამ ნოდს.
- "Goes on when it's done." | გრძელდება, როცა ეს დასრულდება.
- "Leave it empty to use the setting." | თუ ცარიელია, აიღება ნოდის პარამეტრიდან.
- "A wire into the pin of the same name is used instead." | თუ იმავე სახელის პინს სადენი აქვს მიერთებული, გამოიყენება მისი მნიშვნელობა.
- "Needs a wire." | საჭიროა სადენი.
- "X prints what it gives to the server console." | „X“ სერვერის კონსოლში ბეჭდავს ყველაფერს, რასაც გასცემს.
- "When a round starts, X runs." | როცა რაუნდი იწყება, ეშვება „X“.
- "X is read and printed to the server console." | იკითხება „X“ და იბეჭდება სერვერის კონსოლში.
- Runs when … (event help) | ეშვება, როცა …
- bot brain | ბოტების ტვინი
- draw (round) | ფრე
- checkpoint | საკონტროლო წერტილი
- meeting (vote) | კრება
- knocked down / get up / bleed out | წაქცეული / წამოყენება / სისხლისგან დაცლა
- downed (components) | დაცემული; Make Downed „მიწაზე დაგდება“
- healing item | სამკურნალო
- pickup | ბონუსი
- interactable | ინტერაქტიული ობიექტი
- Score (frags) | ქულა
- Not (logic node) | უარყოფა
- Gate / Multi Gate | კარიბჭე / მულტი-კარიბჭე
- Sequence | მიმდევრობა
- Clamp, Lerp, Sin/Cos/Tan, Atan2, For/While, Switch | kept English
- Map collection nodes | ლექსიკონი: …
- Is Overlapping / Begin/End Overlap | ტრიგერ-ზონის შიგნითაა? / გადაფარვის დაწყება / დასრულება
- input key (in~ nodes) | კლავიში (func_button = ღილაკი)
- Velocity (pin) / Speed | სიჩქარის ვექტორი / სიჩქარე
- pitch, yaw, roll (in Rotation labels) | დახრა, მობრუნება, გორება
- Spawned / Failed / Success / Moved / Failure reason | გაჩნდა / ვერ მოხერხდა / წარმატება / გადაადგილდა / წარუმატებლობის მიზეზი
- Spawn collision choices | ყოველთვის გააჩინე, შეჯახებების უგულებელყოფით · ახლოს მოძებნე ადგილი, მაგრამ ყოველთვის გააჩინე · …; თუ ისევ დაკავებულია, არ გააჩინო · თუ დაკავებულია, არ გააჩინო · სცადე ხელახლა ყოველ N წამში, მაქს. M-ჯერ
- At entity / At position / Local offset / Rotation offset | ენთითთან / პოზიციაზე / ლოკალური წანაცვლება / ბრუნვის წანაცვლება
- Casting: | ტიპის დაყვანა:
- Personality influence | ხასიათის გავლენა
- Each / Then / Break / Index / Found / None | ყოველ ჯერზე / შემდეგ / შეწყვეტა / ინდექსი / ნაპოვნია / ვერაფერი
- Who / Only these | ვინ / მხოლოდ ესენი
- handle (Component handle) | ჰენდლი
- Times (multiplier) | ჯერადობა
- pack (creatures) / boss | ხროვა / ბოსი
- Optional. | არასავალდებულო.
- Pay (kill reward) | ჯილდო / საფასური
- Effect Burst | ეფექტის ამოფრქვევა
- Status icons kept as Georgian words; radio line names English with "რადიო:" prefix
- Limits (settings group) | ლიმიტები; names used in node help: „მოთამაშის ბრძანების გამოყენება წამში“, „ადგილები „საუკეთესო მოთამაშეებში““, „ტრიგერ-ზონები ერთდროულად“, „ციკლური ხმები ერთდროულად“ (studio.json limits.* should match)
- Details (panel) / My mode | „დეტალები“ / „ჩემი რეჟიმი“ (used in node help)
- Arrays > For Each (palette path) | „მასივები > ყოველი ელემენტისთვის“
- Loop Body / Completed / Exit / Enter | ციკლის ტანი / დასრულდა / გასასვლელი / შესასვლელი
- Out 0 / Then 0 | გამოსავალი 0 / შემდეგ 0
- Is Valid / Is Not Valid (If Valid pins) | არსებობს / არ არსებობს
- Timeline pins Play / Play from Start / Stop / Reverse / Reverse from End / Set New Time / Update | გაშვება / გაშვება თავიდან / გაჩერება / უკუღმა / უკუღმა ბოლოდან / ახალი დროის დაყენება / განახლება
- Round (math) choices | დამრგვალება / დამრგვალება ქვემოთ / ზემოთ; Truncate ჩამოჭრა
- Dot / Cross product | სკალარული / ვექტორული ნამრავლი
- Volume (sound) / Pitch (sound) / Pitch (rotation) | ხმის სიძლიერე / ტონის სიმაღლე / დახრა (pitch)
- input key (in~ nodes) / Use button func_button | კლავიში / ღილაკი
- map marker / objective marker | მარკერი / მიზნის ნიშნული
- Announcer: (radio) | დიქტორი: (line stays English)
- Delta / Interval / Tolerance | დელტა / ინტერვალი / დასაშვები გადახრა

### Servers, moderation, community

- Join (server) | შესვლა (busy: „შესვლა: {{name}}…“)
- unlisted | სიაში არ ჩანს
- Wipe and rebuild | წაშლა და ხელახლა აწყობა
- bot brain | ბოტების ტვინი
- Valve's server files | Valve-ის სერვერის ფაილები
- console password | კონსოლის პაროლი (RCON)
- Listen address | მოსასმენი მისამართი
- Fast downloads | სწრაფი ჩამოტვირთვები
- mirror (fastdl) | სარკე
- Crash-prone module | ქრაშისკენ მიდრეკილი მოდული
- This network / Anyone with the address / Listed on Steam | ეს ქსელი / ყველა, ვისაც მისამართი აქვს / Steam-ის სიაში
- Website, downloads & Discord | ვებსაიტი, ჩამოტვირთვები და Discord
- Spectators & demos | მაყურებლები და დემოები
- Daily restart | ყოველდღიური რესტარტი
- Direct (Who can join option) | პირდაპირი
- Away (AFK) | AFK
- Vote kick / Vote ban | კენჭისყრით გაგდება / კენჭისყრით ბანი
- Swear filter | გინების ფილტრი
- What people changed | რა შეცვალეს
- Take away access | წვდომის ჩამორთმევა
- log lines | impersonal passive: „სერვერი გაეშვა“, „რუკა შეიცვალა:“
- mode as modifier | „{{mode}} რეჟიმის …“ (noun after placeholder takes the case)
- hidden server | დამალული სერვერი
- claim (server, Loner-Strike roles) | რეგისტრაცია / დარეგისტრირება; unclaim „რეგისტრაციის მოხსნა“
- regulars (people.ini / backup) | მუდმივები / მუდმივი მოთამაშეები
- kinds of people / trait / weight | პერსონაჟების ტიპები / თვისება / წონა
- Never together | არასოდეს ერთად
- creation / publish / package / remix | ნამუშევარი / გამოქვეყნება / პაკეტი / რემიქსი
- credits / permission | ავტორები (ავტორად მითითება) / ნებართვა
- Must fix / Worth a look | აუცილებლად გასასწორებელი / ღირს გადახედვა
- Works with bots / Checked with bots | მუშაობს ბოტებთან / შემოწმებულია ბოტებით
- Try it (community) | ცდა
- cover card | ყდის ბარათი
- supporter VIP | მხარდამჭერის VIP
- report (player complaint) | საჩივარი; Mark handled „განხილულად მონიშვნა“
- Star it out / Don't send it | ვარსკვლავებით დამალვა / არ გაგზავნა
- Couldn't X ({{reason}}) | „X ვერ მოხერხდა ({{reason}})“; with a path/name: „წაკითხვა ვერ მოხერხდა: {{path}} ({{reason}})“
- Line {{line}}: expected | „ხაზი {{line}}: მოსალოდნელი იყო …“
- Light / Everything included (backup) | მსუბუქი / ყველაფერი
- Restore over | თავზე გადაწერით აღდგენა

### Editor, Studio, Tools

- focus mode | ფოკუსის რეჟიმი
- Go to (spot) | გადასვლა
- Preview | გადახედვა
- Get / Set node (variable) | მიღება / დაყენება („მიღება: {{name}}“)
- Make / Break (struct) | შექმნა / დაშლა
- Collapse to Function / Macro | ფუნქციად / მაკროსად შეკუმშვა
- Promote to (Local) Variable | (ლოკალურ) ცვლადად ქცევა
- casting | ტიპის დაყვანა
- scope (variable) | ხედვის არე / მოქმედების არე
- key (data table / map) | გასაღები
- key / keyframe (timeline) | საკვანძო კადრი, short „კადრი“
- Make it mine | ჩემად ქცევა
- Test run (button) | ტესტი; in sentences „სატესტო გაშვება“
- Quick check / Full check | სწრაფი შემოწმება / სრული შემოწმება
- Trigger Volume / Objective Marker / Sound Loop | ტრიგერ-ზონა / მიზნის ნიშნული / ხმის ციკლი
- Handles (type group) | ჰენდლები
- Ease In / Out / In-Out | შენელებული დასაწყისი / დასასრული / დასაწყისი და დასასრული
- orphaned | ობოლი
- Map advice | რჩევა რუკისთვის
- map kit | რუკის ნაკრები
- map marker | რუკის მარკერი
- attachment (model) | მიმაგრების წერტილი
- bone | ძვალი
- avoid zone / preferred route / hold point / camp spot | ასარიდებელი ზონა / სასურველი მარშრუტი / დასაჭერი წერტილი / კემპის ადგილი
- On / Off (setting values) | ჩართული / გამორთული
- s / min (game settings values) | წმ / წთ ("5 წმ", "5 წმ-ში" for "after 5s")
- pick (editor select) | მონიშვნა / მონიშნული
- brush entity / world brush / point entity | ბრაშ-ენთითი / სამყაროს ბრაში / წერტილოვანი ენთითი
- carve / hollow / merge / clip | ამოკვეთა / გაღრუება / გაერთიანება / ჭრა
- Tie to entity / Move to world | ენთითზე მიბმა / სამყაროში დაბრუნება
- texture lock / scale lock | ტექსტურის ფიქსაცია / მასშტაბის ფიქსაცია
- Content browser / Content drawer / Mine | კონტენტის ბრაუზერი / კონტენტის უჯრა / ჩემი
- Inspect / Outline (dock tabs) | თვისებები / სტრუქტურა
- Top / Front / Side (views) | ზემოდან / წინიდან / გვერდიდან
- set off (trigger) | ამუშავება
- Budget | ბიუჯეტი
- seal (cordon) | ჩაკეტვა
- remix | რემიქსი
- dock / float (panels) | მიმაგრება / ჩამოხსნა
- frame (camera) | ხედში მოქცევა
- leak / leak line | ხვრელი / ხვრელის ხაზი
- key set (keyboard) | კლავიშების ნაკრები
- Leave them (unsaved) | არ შევინახოთ
- Textured / Flat / Wireframe / Collision | ტექსტურებით / ბრტყელი / კარკასული / შეჯახება
- tool bar: Select Move Rotate Scale Vertex Box Clip Entity Texture Measure Hint | მონიშვნა, გადაადგილება, ბრუნვა, მასშტაბი, წვეროები, ბლოკი, ჭრა, ენთითი, ტექსტურა, საზომი, მინიშნება
- shapes: cylinder wedge spike sphere arch cone torus | ცილინდრი, სოლი, წვეტი, სფერო, თაღი, კონუსი, ტორი

## Settled by the validation (2026-12-05)

- **Hacks** (section) ჰაკები; the person ჩიტერი, cheating ჩიტერობა. Never ჩიტები (reads "birds").
- **cover** (to hide behind) საფარი, never ფარი (= shield). **solid** (not see-through) გაუმჭვირვალე; collision solid stays მყარი.
- **crosshair** კროსჰეირი. **FPS** stays FPS („FPS-ის ჩვენება“).
- **backup** ბექაპი everywhere (UI path „პარამეტრები > ბექაპი და აღდგენა“).
- **the basics** (mods/setup) ძირითადი ნაკრები / ძირითადი რეჟიმები, never საფუძველი.
- **objective** (bomb, hostages) დავალება, never მიზანი (= aim/target). **human** on a team: ადამიანი.
- **keyboard key** კლავიში; mouse and on-screen buttons ღილაკი. **click** დააწკაპე … -ზე / კლიკი.
- **Advanced** გაფართოებული; **Passed** (checks) წარმატებული, never გავიდა; **Undone** გაუქმდა / Undoing უქმდება…; **Live** ლაივ (ლაივ სტატუსი), ცოცხალი only for alive; **live details** (MOTD) მიმდინარე მონაცემები.
- **missing** (files, maps players lack) ნაკლული / „რომლებიც აკლიათ“, never დაკლებული/დაკარგული.
- **None** by context: არცერთი (count), ულიმიტო (time limit); never არა. Toggles ჩართული / გამორთული, no dotted abbreviations. Game menus Yes = კი (app bool types keep დიახ/არა).
- **Busy labels**: present or masdar, never future passive: სახელი იცვლება…, იღება…, გადატანა…, სიიდან იღება… (Forgetting), სწორდება… (Repairing), იტვირთება: {{name}}… (Getting).
- **Passive reports**: „X: წაკითხვა ვერ მოხერხდა“, „არ შენახულა“, „არ გამოყენებულა“, never active „ვერ წაიკითხა / არ შეინახა / არ გამოიყენა“. "They're kicked" = „სერვერიდან გავარდება“, never subjectless გააგდებს.
- **Confirm questions** in the we-form: წავშალოთ?, დავაბრუნოთ?, გადავტვირთოთ?, დავადოთ?, დავუშვათ?.
- **Placeholders with a helper noun**: „{{team}} გუნდის“, „{{map}} რუკის“; Latin game names take a hyphen ending: „{{game}}-ისთვის“. No double genitive („Loner-Strike-ის ვერსია“, not „-ისის“).
- **plain letters** ლათინური ასოები. **recent list** ბოლოს გახსნილების სია. **Featured / Picked** გამორჩეული (რჩეული = favorites). **Kind** ტიპი.
- **In-game sample text** stays English: chat message examples, swear-filter words (fuck / fucking), join and supporter lines, sample server names, „[Server]“. The MOTD starter page (HTML) may be Georgian.
- **iOS menus** quoted in English (Share, Add to Home Screen); Windows dialog buttons too (Cancel).
- **Pub slang keeps its edge**: AWP-ის ბოზი, რეიჯქვითერი, ჭკუის მასწავლებელი (backseat gamer), ადმინობაზე მეოცნებე (wannabe), წაგებას ვერ იტანს (sore loser), პონტაობენ (show off).
- **Temper** ტემპერამენტი (ხასიათი = personality); **Quiet** წყნარი. Personality scale უბრალო / რბილი / ჩვეულებრივი / ძლიერი / გაზვიადებული.
- **competitive** კომპეტიტივი / ტურნირის (never საკონკურსო). **died** მოკვდა (never დაიღუპა). **compiler** კომპილერი.
- **Storage** (disk) დისკის ადგილი (მეხსიერება = RAM). **Follow** (camera) მიყოლა / მიჰყვება. **Unfreeze** გაყინვის მოხსნა.
- **Studio**: input pin შესასვლელი; reload გადატენვა (not გადატენა); Drop in ჩამოშვება; finish off მიკვლა; hold position ადგილზე დგომა; keyframe საკვანძო კადრი; play a timeline/animation გაშვება (not დაკვრა/უკრავს); Hit Position მოხვედრის პოზიცია; Strip Weapons განიარაღება; Vest ჯავშანჟილეტი; Rank (leaderboard) ადგილი.
- **Editor/tools**: space character ჰარი; one way / both ways ცალმხრივი / ორმხრივი; beam კოჭი; health (creatures) ჯანმრთელობა, damage დაზიანება; shear ძვრა; flip არეკვლა; nudge ოდნავ გაწევა; pan გაწევა; Tops / Bottoms ზედა / ქვედა კიდეები; One tap ვანთაპი; machine (creature) მექანიზმი; magenta checker ვარდისფერ-შავი ჭადრაკი.


## Settled in the graduation batch (2026-12)

- **Unsaved changes / Don't save / Quit without saving**: შეუნახავი ცვლილებები / არ შეინახო / გასვლა შენახვის გარეშე; quitGuard „გაქვს შეუნახავი ცვლილებები: {{what}}.“ (list after a colon).
- **recovery copy / Recover / Discard / Untitled**: აღდგენის ასლი / აღდგენა / გაუქმება / უსათაურო; drafts banner „…შენარჩუნდა: {{name}} ({{when}}).“
- **compiler diagnostics**: კომპილერი; include ფაილი, გამოცხადება (declaration), ტეგი, მოძველებული (deprecated), forward გამოცხადება; „მოსალოდნელი იყო „{{expected}}““ (no ending on the quoted token).
- **pure Function / orphaned pin**: სუფთა ფუნქცია / ობოლი.
- **plain punctuation**: უბრალო პუნქტუაცია („30-მდე ასო, ციფრი, ჰარი ან უბრალო პუნქტუაცია“).
- **{{what}} in studio.check** (The Function…): bare noun ფუნქცია / მაკროსი / სტრუქტურა / საკუთარი მოვლენა; sentence „{{what}} „{{name}}“: …“.
- **gen.what plurals**: modelsAndSprites / sounds are plural nouns used in parentheses („{{count}} ფაილს ({{what}})“).
- **Waves**: „მე-{{from}} ტალღა“, ranges „ტალღები {{from}}–{{to}}“; lines „ხაზი {{line}}“, rows „მწკრივი {{row}}“.
- **Hyphen endings**: fine after numbers and key names („{{max}}-მდე“, „{{times}}-ჯერ“, „{{mod}}-ით“); never after names/quoted text: put a helper noun before it („ცვლადში „{{name}}““).


## 2.0 terms

- Career | Career (never inflected; helper noun before it: „Career რეჟიმი“, „ახალი Career“, „შენი Career“); Careers (list) „ყველა Career“
- Home / Week / The week (tabs) | მთავარი / კვირა / კვირის ხედი
- Locker room | გასახდელი (the clan's IRC); Locker room memory „გასახდელის მეხსიერება“ (one fixed form)
- Team / League / Web / Clan (career tabs) | გუნდი / ლიგა / ვები / კლანი
- Career settings | Career პარამეტრები
- Living world | ცოცხალი სამყარო; presets Focused / Lively / Full „ფოკუსირებული / აქტიური / სრული“; Custom world „საკუთარი სამყარო“
- clan / clan tag / clan fund | კლანი / კლანის ტეგი / კლანის სალარო (chip in „ფულის ჩაგდება“)
- night (career unit) | საღამო: match night „მატჩის საღამო“, rest night „დასვენების საღამო“, off-night (practice that counts) „სავარჯიშო საღამო“, tryout night „შერჩევის საღამო“; free day „თავისუფალი დღე“
- scrim | ქლანვარი (glossary); match (league) მატჩი; cup თასი
- Play / Play it / Watch / Let bots play | თამაში / თამაში / ყურება / ბოტებმა ითამაშონ (one exact label everywhere)
- hidden server | დამალული სერვერი
- Match simulation | მატჩების სიმულაცია: სწრაფი / მსუბუქი / დაბალანსებული / სრული
- Tryouts (page) | შერჩევა („შერჩევაზე“ = at tryouts; candidate კანდიდატი)
- Transfers | ტრანსფერები; roster შემადგენლობა; roster lock „შემადგენლობის ჩაკეტვა“
- ringer | შემცვლელი (one-night stand-in); bench / sixth player „სათადარიგო“
- the five / Tonight's five | ხუთეული / დღევანდელი ხუთეული (the team's five, never a grenade lineup)
- Captain / Coach | კაპიტანი / მწვრთნელი; caller „ქოლერი“, IGL „IGL (თამაშის ლიდერი)“
- positions Entry / AWPer / Lurker / Support / Anchor | ენთრი / AWPer / ლარკერი / საპორტი / ანკორი
- stats Aim / Reflexes / Nerve / Teamwork / Utility / Aggression | აიმი / რეაქცია / ნერვები / გუნდურობა / ყუმბარები / აგრესია
- morale / form / nerve / tired | მორალი / ფორმა / ნერვები / დაღლილი
- Played together | ერთად ნათამაშები; Scrim reputation „ქლანვარების რეპუტაცია“
- rival / Rival skill | მეტოქე / მეტოქეების დონე: რბილი / ჩვეულებრივი / რთული
- Consequences | წაგების ფასი: მსუბუქი / სტანდარტული / ჰარდკორი
- Pace | ტემპი: შენი ტემპი / რეალური დრო
- Open / Main / Premier / Invite | kept English (division names)
- playoffs / semifinal / final / table | პლეიოფი / ნახევარფინალი / ფინალი / ცხრილი; promotion / relegation „დაწინაურება / ჩამოქვეითება“
- Weekend cup / Regional cups | შაბათ-კვირის თასი / რეგიონული თასები
- Hall of Fame / Legacy / finale | დიდების დარბაზი / მემკვიდრეობა / ფინალური სეზონი
- Trophy cabinet / Scoreboards | თასების კარადა / ქულების ცხრილები
- Gear / Away | აღჭურვილობა / არყოფნა
- Make a player | მოთამაშის შექმნა
- Co-op / officer | კოოპი / ოფიცერი
- Practice / Drills / Dry run | ვარჯიში / სავარჯიშოები / რეპეტიცია
- Practice match / sparring clan | სავარჯიშო მატჩი / სპარინგ-კლანი
- grenade lineup / Saved throws / Jump throw key | ტყორცნა (a throw, never the team's five) / შენახული ტყორცნები / ნახტომით ტყორცნის კლავიში
- Tactics / plan / Playbook / Plan trail | ტაქტიკა / გეგმა / პლეიბუქი / გეგმის კვალი
- Quick play | სწრაფი თამაში
- Match reviews / the coach (reviewer) | მატჩების მიმოხილვები / მწვრთნელი
- Weapon / Class / Skin Studio | იარაღის სტუდია / კლასების სტუდია / სკინების სტუდია
- Bot voices / voice pack / Talk vs type / Mic spammers | ბოტების ხმები / ხმოვანი პაკი / ლაპარაკი თუ წერა / მიკის სპამერები
- Men and women | კაცები და ქალები
- Memory / Bots remember you | მეხსიერება / ბოტებს ახსოვხარ; forget / forget me / clear all „დავიწყება / დამივიწყოს / ყველაფრის წაშლა“
- Bot friends | მეგობარი ბოტები (one friend „მეგობარი“); bring „მოყვანა“, Always bring „ყოველთვის მოყვანა“
- looks (Photo, Model, Voice) | გარეგნობა (ფოტო, მოდელი, ხმა)
- AI & voice (server tab) | „AI და ხმა“ (as shipped)
- Overlay / In-game menu | ოვერლეი / თამაშის შიდა მენიუ
- knockback / recoil | უკუგდება / უკუცემა (different words)
- IRC system lines, exact formats (replaces the line above; full letters, leading "*" only where English has it): nick change „* {{name}} ახლა ცნობილია როგორც {{name}}|bench“; quit „* {{name}} გავიდა (Ping timeout)“; part „* {{name}} გავიდა არხიდან #findclan (…)“; topic change „თემა შეიცვალა: „…““; away „{{name}} გასულია“ / „* გასულია: …“
- [league] admin lines | formal Georgian, full letters, თქვენ only when addressing a whole clan
- IRC join / channel lines | join „Sable შემოვიდა“ / „{{name}} კლანს შემოუერთდა“; „ახლა საუბრობ არხზე #{{chan}}“; topic shown „თემა: „…““; channel names never take endings: „არხზე #findclan“
- Grudge / Derby (tag, label, HLTV reason) | შურისძიება / დერბი (Grudge never „რევანში“; rematch = რევანში)
- sign (a candidate) / Recruit / Scouting | აყვანა / აყვანა / დაზვერვა; scouting report „დაზვერვის ანგარიში“
- forfeit / no-show | ტექნიკური წაგება / „არ გამოცხადდნენ“
- wild card / reputation / crowd (HLTV) | უაილდ-ქარდი / რეპუტაცია / მაყურებელი
- Career settings › Storage (path) | „Career პარამეტრები › დისკის ადგილი“ (app-01 guess, match the real label)
- one career (when a case ending is needed) / Your careers | „Career თამაში“ (Career itself never inflects) / „შენი Career თამაშები“
- league editor tier / Practice partner | დონე („დონე {{tier}}“, „დონეზე: {{tier}}“) / სავარჯიშო პარტნიორი
- off-season | „სეზონებს შორის შესვენება“
- World code / World seed | სამყაროს კოდი / სამყაროს სიდი
- Graveyard / memorial / In memory of | სასაფლაო / მემორიალი / ხსოვნად
- earned looks / earned skins (badge "Earned") | მოპოვებული გარეგნობები / მოპოვებული სკინები (ნიშანი „მოპოვებული“)
- engraved gun / MVP trim / clutch decal | ამოტვიფრული იარაღი / MVP მორთულობა / კლაჩის სტიკერი
- poaching (a player) | გადაბირება
- pickup game (#pickup) / PUG | პაგი / PUG
- Highlights / Milestones | საუკეთესო მომენტები / ეტაპები
- scoreboard screenshot | ქულების ცხრილის სქრინშოტი (saved there: „გვერდზე „ქულების ცხრილები““; quoted labels keep the base form, helper noun before)
- cheating claim / League admins | ჩიტერობის ბრალდება / ლიგის ადმინები
- Game feel in matches | მატჩების შეგრძნება
- crash / froze (night stops) | ქრაშით გაითიშა / გაიყინა; "counted as leaving" „დატოვებად ჩაითვალა“
- Past seasons / This season | წარსული სეზონები / ეს სეზონი
- Career settings › Storage (path, correction by app-01 validator 1) | „Career პარამეტრები › დისკის ადგილი“ (= career:menu.storage „ადგილი დისკზე“; replaces the „დისკის ადგილი“ guess above). Career helper nouns: the mode „Career რეჟიმი“, one save/run „Career თამაში“ („ამ Career თამაშის წაშლა“), never Career-ის/-ში
- Bot chat (tool) / line / section / condition / flag / thread (t_*) | ბოტების ჩატი / ხაზი / სექცია / პირობა / დროშა / საუბარი; "It" = the bot (impersonal verb), "a person" ადამიანი, "someone" ვიღაც
- Jailbreak roles (chat sections, classes) | ზედამხედველი (warden) / მცველი / პატიმარი / მეამბოხე / ფრიდეი / ბოლო სურვილი (LR) / ფრიქილი; „Simon says“ stays English; games: დამალობანა, დაჭერობანა (tag), „წითელი შუქი, მწვანე შუქი“
- power (Class/Weapon Studio, what an ability does) / ability / trigger | ძალა / უნარი / ტრიგერი; stock player „ჩვეულებრივი მოთამაშე“; ability menu „უნარების მენიუ“
- Build a drill (practice:modes.build.name, as app-05 settles it) / drill | „სავარჯიშოს შექმნა“ / სავარჯიშო
- Set Class (studio node, app-03 guess) | „კლასის დაყენება“
- Downloads & features (page) / threads / graphics card | ჩამოტვირთვები და ფუნქციები / ნაკადი / ვიდეობარათი; Light / Full „მსუბუქი / სრული“ (as bots:smartChat), Base / Small / Big English
- creature drops / resistances | ნადავლი / მდგრადობა
- Loner-Strike menu (F3) / Quick menu (F4) | Loner-Strike-ის მენიუ / სწრაფი მენიუ; Steam Deck UI names (Game Mode, Edit Layout, Radial Menu…) stay English (Steam has no Georgian)
- Get maps & more / Create (nav, app-03 guess until app-05 settles) | „რუკები და მეტი“ / „შექმნა“
- Career settings › Storage (lead 15:11, final): „Career პარამეტრები › დისკის ადგილი“ = shipped settings:storage.title and career:menu.storage; the „ადგილი დისკზე“ correction above was wrong
- invalid solid / valid brushes / Triangulate (editor, app-04) | არავალიდური სოლიდი / ვალიდური ბრაშები / ტრიანგულაცია („არავალიდური სოლიდების ტრიანგულაცია“, busy „ტრიანგულირდება…“)
- Terrain tool (app-04; rust terrain words follow these) | რელიეფი; Create / Sculpt / Paint „შექმნა / ძერწვა / შეღებვა“; Raise / Lower / Flatten / Smooth / Noise / Walkable „აწევა / დაწევა / გასწორება / მოგლუვება / ხორკლები / სავალი“; sculpt/paint brush „ფუნჯი“ (map brush stays ბრაში); Radius / Strength / Falloff „რადიუსი / ძალა / კიდის სირბილე“; cell „უჯრა“, bottom „ძირი“, Resample „ბადის შეცვლა“, heightmap „სიმაღლეების რუკა“, By slope „დახრილობით“
- Surf ramp tool (app-04) | სერფის რამპა / რამპა; Path ტრაექტორია, Bank° გადახრა°, Flat top „ბრტყელი თხემი“, End caps „დაბოლოებები“, joint შეერთება
- sky box / decal / texture lights / path corner / compile profile / switch (editorParity) | სქაიბოქსი / დეკალი / ტექსტურის სინათლეები / ტრაექტორიის წერტილი / კომპილაციის პროფილი / პარამეტრი; func_detail „დეტალი“ (Make detail „დეტალად ქცევა“)
- Quick bot test / Timings (insights) | „ბოტებით სწრაფი ტესტი“ / „ტაიმინგები“; Mode balance (tool) „რეჟიმის ბალანსი“
- Weapon test (Map simulator) / Time to kill / Win share | იარაღის ტესტი / მოკვლის დრო / მოგების წილი
- Host (nav hub, quoted in editor next.hostTitle, app-04 guess until app-05 settles) | „ჰოსტინგი“ („ჰოსტინგი › ახალი სერვერი“)
- IRC mode line (app-04) | „* {{name}} აყენებს რეჟიმს +m“; away with reason „* {{name}} გასულია (…)“
- nav hubs (app-05, settled) | „რუკები და მეტი“ (Get maps & more) / „შექმნა“ (Create) / „ჰოსტინგი“ (Host) / „ბიბლიოთეკა“ (My library hub) / „საზოგადოება“ (Community); Jump to „გადასვლა…“; Playtest „ფლეითესტი“; Effects (fun section) „ეფექტები“
- IRC sets topic / sets away (app-05) | „* {{name}} ცვლის თემას: „…““ / „* {{name}} გასულია: …“
- Named bots / named bot / hobbies (people, app-05) | სახელიანი ბოტები / სახელიანი ბოტი / ჰობები; Mic spam (per bot) „მიკის სპამი“, By personality „ხასიათის მიხედვით“; BotProfile.db fields (Skill, ReactionTime, Aggression, Teamwork, Default) stay English
- radar / overview key (app-05) | რადარი (Make radar „რადარის შექმნა“) / ოვერვიუს კლავიში
- Practice words (app-05) | lineup library „ტყორცნების ბიბლიოთეკა“; Rethrow „ხელახლა სროლა“; Path preview „ტრაექტორია“; Flash check „ფლეშის შემოწმება“; prefire / retake / execute „პრეფაიერი / რითეიქი / ექსეკუტი“; Era demos „ეპოქის დემოები“; off-night „სავარჯიშო საღამო“ (Count as an off-night „სავარჯიშო საღამოდ ჩათვლა“); landed „ზუსტად დაეცა“
- Test range (app-05) | სასროლი პოლიგონი; spread „გაფანტვა“; bounce „ასხლეტა“; blast „აფეთქება“; health „სიცოცხლე“; stock player „სტანდარტული მოთამაშე“; ammo packs (ZP) „ტყვია-წამლის პაკები“
- stock player (range, correction to the app-05 line above) | „ჩვეულებრივი მოთამაშე“ as settled earlier, not „სტანდარტული“
- custom weapon (Weapon Studio) / stock weapon (game-01, nodes-01) | საკუთარი იარაღი / სტანდარტული იარაღი; alt fire (right button) „მეორადი სროლა“ (weapons:trg.secondary, range:alt should match)
- Studio wpn~ node titles (nodes-01; app-06 studio:inspector.weaponLogicNote quotes them) | family prefix „საკუთარი იარაღი: …“: On Weapon Fire „…: ისროლეს“, On Alt Fire „…: მეორადი სროლა“, On Weapon Hit „…: მოხვდა“, On Projectile Land „…: ჭურვი ამოქმედდა“, On Projectile Touch „…: ჭურვი შეეხო“, On Projectile Bounce „…: ჭურვი აისხლიტა“, On Weapon Reload „…: გადატენვა დაიწყო“, On Weapon Equip „…: ხელში აიღეს“, On Weapon Kill „…: მოკლა“, On Custom Weapon Bought „…: იყიდეს“, Get Held Custom Weapon „…: რა უჭირავს“, Is Holding „…: უჭირავს?“, Has „…: აქვს?“, Take „…: წართმევა“, Open Weapons Menu „…: მენიუს გახსნა“; On Item Used „იარაღის სტუდიის ნივთი გამოიყენეს“
- Class/power node titles (nodes-01) | On Class Chosen „კლასი მიენიჭა“, On Ability Used „უნარი გამოიყენეს“, Set Class „კლასის დაყენება“, Get Class „მოთამაშის კლასი“, Class Is „ამ კლასისაა?“, Use Ability „უნარის გამოყენება“, Reset Ability Cooldown „უნარის ქულდაუნის მოხსნა“, Open Class Menu „კლასების მენიუს გახსნა“, Apply Power „ძალის მინიჭება“, Clear Powers „ძალების მოხსნა“, Has Power „აქვს ძალა?“; power Strength „სიძლიერე“
- power names (nodes-01; weapons:bh.* and classes should match) | Slow შენელება, Freeze გაყინვა, Burn დამწვრობა, Poison შხამი, Mark (red glow) „მონიშვნა (წითელი ნათება)“, Knockback უკუგდება, Heal მოშუშება, Speed სიჩქარე, Shield ფარი, Damage boost „დაზიანების გაძლიერება“, Invisible უხილავობა, Gravity გრავიტაცია, Double jump „ორმაგი ნახტომი“, Wall climb „კედელზე ცოცვა“, Jetpack ჯეტპაკი
- hint kinds (nodes-01, = toolsCommon) | კემპის ადგილი / სნაიპერის ადგილი / დასაჭერი წერტილი / ღილაკი / ბაზის ადგილი (Base spot, toolsCommon:baseSpot) / ხტომა / ჩაჯდომა / ასარიდებელი ზონა; hint spot „მინიშნების წერტილი“
- Jailbreak/Race/ZE node titles (nodes-01) | ზედამხედველი დაინიშნა, ბრძანება გაიცა, პატიმარი მეამბოხე გახდა, ფრიქილი მოხდა, ბოლო სურვილი დაიწყო/დასრულდა, საკნები გაიღო, მოქმედი ზედამხედველი, მეამბოხეა?, ბრძანების გაცემა; რბოლა დაიწყო/დასრულდა, მრბოლელმა საკონტროლო წერტილი გაიარა / წრე დაასრულა / ფინიში გადაკვეთა, ადგილი რბოლაში; პირველი ზომბი აირჩიეს, ადამიანი დაინფიცირდა, ადამიანმა რუკის ღილაკს დააჭირა, გაქცევის გზა გაიხსნა, ადამიანი გაიქცა, გაქცევის რაუნდის შედეგი, ზომბია?; Bot Say „ბოტი: ჩატში თქმა“. Studio order choices are menu picks, translated (Simon Says stays); typed orders stay English
- Death Race (mode) / death crates | „Death Race“ (name kept); Death Race crates that kill „სასიკვდილო ყუთები“; BR/Last Stand crate with a dead player's gear (GMS_LS_DEATH_CRATES) „მკვდრების ყუთები“; Tour of Duty kept English
- GMS labels/values the app quotes (game-01, for app-05 rules:notes) | Talk vs type „ლაპარაკი თუ წერა“: სულ წერენ|უმეტესად წერენ|ცოტას ლაპარაკობენ|როგორც პაბლიკზე|უმეტესად ლაპარაკობენ|სულ ლაპარაკობენ; Mic spammers „მიკის სპამერები“, How many bots „რამდენი ბოტი“: ცოტა|რამდენიმე|ბევრი, How often they play „რამდენად ხშირად უკრავენ“: დროდადრო|ხშირად|სულ, Music on the mic „მუსიკა მიკში“, Sound spam „ხმების სპამი“; Show what voice heard „ჩანს, რა გაიგეს ბოტებმა“; Bots use tactics „ბოტები ტაქტიკას იყენებენ“: არასდროს|ზოგჯერ|ყოველთვის; Men and women: ყველა კაცი|უმეტესად კაცები|რამდენიმე ქალი|ნახევარ-ნახევარი|ყველა ქალი; Shop prices „მაღაზიის ფასები“: ნახევარი|ჩვეულებრივი|1,5x|ორმაგი; Enemies at once „მტრები ერთდროულად“: ავტომატური|24|48|96; Extra lives (Deathrun): გამორთული|ქილებით|ქილებით და T-ს მოგებებით; Ammo „ტყვიები“: მწირი|ჩვეულებრივი; Start „სტარტი“: ციდან ჩამოხტომა|მიწაზე; Bots-only stands/games „დაცვა / თამაშები მხოლოდ ბოტებით“: ადამიანს ელოდებიან|ბოტები მაინც თამაშობენ; Humans can buy armor: გამორთული (კლასიკური ZE)|ჩართული; All talk „საერთო ხმოვანი ჩატი (alltalk)“; Hostage AI „მძევლების AI“: Condition Zero|კლასიკური 1.6; full lists: work/ka/game-01.out.1.json
- CORRECTION to the game-01/nodes-01 lines above (match app-05/app-06 outs) | alt fire „ალტერნატიული სროლა“ (= range:alt), not „მეორადი სროლა“; wpn~ event titles follow app-06 weaponLogicNote's „-ისას“ form: On Weapon Fire „იარაღის გასროლისას“, On Alt Fire „ალტერნატიული სროლისას“, On Weapon Hit „იარაღის მოხვედრისას“, On Projectile Land „ჭურვის დაცემისას“, On Projectile Touch „ჭურვის შეხებისას“, On Projectile Bounce „ჭურვის ასხლეტისას“, On Weapon Reload „იარაღის გადატენვისას“, On Weapon Equip „იარაღის ხელში აღებისას“, On Weapon Kill „იარაღით მოკვლისას“, On Item Used „ნივთის გამოყენებისას“, On Custom Weapon Bought „საკუთარი იარაღის ყიდვისას“ (non-event wpn~ nodes keep „საკუთარი იარაღი: …“); Mic spammers How many bots: იშვიათად|ზოგი|ბევრი, How often: დროდადრო|ხშირად|გაუჩერებლად; Deathrun extra lives: გამორთული|ქილებით|ქილებით და T-ის მოგებებით
- Skin Studio words (app-06) | recolor modes Tint / Hue / Color „შეფერილობა / ტონი / ფერი“ (recolor „გადაღებვა“); sticker სტიკერი, Mirror „არეკვლა“; slots First person / In hands / On the ground / Player model „პირველი პირი / ხელში / მიწაზე / მოთამაშის მოდელი“; Put in my game „თამაშში ჩასმა“, Take out „ამოღება“, Send to my server „ჩემს სერვერზე გაგზავნა…“; see-through parts „გამჭვირვალე ნაწილები“; dithering „დიზერინგი“
- Share cards (app-06) | card ბარათი, caption წარწერა, Story „სთორი“, Wide / Square „განიერი / კვადრატი“, Whole page „მთელი გვერდი“; Discord menu names (Edit Channel, Integrations, Webhooks, Copy Webhook URL) English
- Chat commands (serverExtras, app-06) | „ჩატის ბრძანებები“; Your words „შენი სიტყვები“; Accessibility / Color vision (settings) „წვდომადობა / ფერთა აღქმა“; Overlay key „ოვერლეის კლავიში“
- Tactics (app-06) | group / stop / spot „ჯგუფი / გაჩერება / ადგილი“; site „პლენტი“; Saved throws „შენახული ტყორცნები“; template plan names (templates.*.name) and tactics:newPlan stay English (plan names are typed in chat, the game can't draw Georgian); group default names (groups.*) app-only, in Georgian script (რაში, ენთრი, მიდი…); roles ენთრი ფრაგერი / ბომბის მატარებელი / როტატორი / ქოლერი
- Weapon Studio (app-06) | logic graph „ლოგიკის გრაფი“, Weapon logic „იარაღის ლოგიკა“, button „თამაშის რეჟიმების სტუდიაში რედაქტირება“ (weapons:logic.open; logic.graphName stays English „{{name}} logic“, it becomes a plugin title); base „საბაზო იარაღი“, Automatic „ავტომატურად“; recoil უკუცემა, spread გაფანტვა, pellets საფანტი, clip მჭიდი, spare ammo „სათადარიგო ტყვიები“; projectile split / child „დაყოფა / შვილობილი“, Part only „მხოლოდ ნაწილი“; power-up „ბონუსი“; Export for any server „ექსპორტი ნებისმიერი სერვერისთვის“; default names translated („ჩემი იარაღი“, „ჩემი {{name}}“, lead ruling)
- Game Mode Studio Translations panel (app-06) | „თარგმანები“, Translate… „თარგმნა…“
- transfer file (Hardcore Career) / Export | გადატანის ფაილი / ექსპორტი (as career:header/fate in app-01); era „ეპოქა“; Live lines (bot voice) „ლაივ ფრაზები“ (= setup:choose.live)
- fence (gamelimits, rust) | სენდბოქსი (= shipped servers:security.sandbox); home folder „მთავარი საქაღალდე“
- model sequence (Weapon/Class Studio, rust) / prefab library / portal file (.prt) | სექვენსი / პრეფაბების ბიბლიოთეკა / პორტალების ფაილი; soundboard „საუნდბორდი“ (= bots:micspam.board)

- (top-up) Add existing servers: nav Add one you already run → **არსებული სერვერის დამატება**; Remove from this computer only → **მხოლოდ ამ კომპიუტერიდან წაშლა**; Look for servers → **სერვერების ძებნა**
- (career forum) Forum everyday threads: LF clan „ვეძებ კლანს“; forum ringer (not on the roster, from a higher division) „გარედან მოყვანილი (მოთამაშე)“ (the Career stand-in stays შემცვლელი); forfeit win „ტექნიკური მოგება“, forfeit loss „ტექნიკური წაგება“; no-show „არ გამოცხადდა“ / „გამოუცხადებლობა“; reschedule „გადატანა“; map pool „მეპ-პული“; playoffs „პლეი-ოფი“; draw „ფრე“; trash talk „ტრეშ-თოქი“
- Nav area (the bots' walkable areas, callouts naming areas, the nav fixer) → **არე** everywhere (gen. არის, pl. არეები; 2026-12-24: ზონა in nav lines replaced); ზონა stays for map zones (buy zone ყიდვის ზონა, restricted აკრძალული ზონები, hurt zones)
