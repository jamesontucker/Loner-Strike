# Glossary: Romanian (ro)

AMX Mod X code `ro`. Readers are Romanian (and Moldovan) CS 1.6 / CZ players: the generation
that grew up in internet cafés ("la net", "la sală"), the public servers that never died
(classic, zombie, deathrun, jailbreak, furien, respawn servers with VIP and ranks), clan
scrims, and the forums and Discords around them. They write Romanian with plenty of English
CS words kept and Romanian grammar on top: boți, rundă, frag, respawn, campează, dă rush,
banat, plantează bomba, mapa următoare. Write what they would write, not textbook Romanian
and not machine-translated software Romanian.

## Tone and typography

- **tu**, informal and direct ("Alege o hartă", "Ai salvat", "Poți să…"); never "dumneavoastră"
  and never 2nd person plural for one user. When the text speaks to all players in a server
  (in-game announcements, Jailbreak orders) use the plural imperative ("Ghemuiți-vă!",
  "Săriți!").
- Letters: **ș ț with comma below** (U+0219 ș, U+021B ț, U+0218 Ș, U+021A Ț), never cedilla
  ş ţ. Always full diacritics (ă â î ș ț), also in game: modern GoldSrc shows UTF-8. "â" inside
  words (România, când, pâine), "î" at the start/end and in compounds (înapoi, a urî, neîncetat).
- Buttons and menu items: imperative singular (Salvează, Anulează, Închide, Instalează,
  Joacă, Șterge). Tabs and section titles: nouns (Setări, Servere, Jucători).
- Busy labels: impersonal "Se …" with "…" (Se salvează…, Se instalează…, Se încarcă…,
  Se caută…, Se pornește…); short noun forms only where space is tiny (Încărcare…). Where the
  code adds "…" itself (match `busy.*`), don't add it.
- "Couldn't X": "Nu s-a putut X" (Nu s-a putut salva harta., Nu s-au putut copia fișierele.
  for a plural subject); reason stays at the end in parentheses as in English.
- Quotes: „…” (U+201E … U+201D), inner «…». Quote UI names inside a sentence: apasă pe
  „Salvează”, din „Setări > Aplicație”. A UI tab is "fila" ("în fila Jucători"), a page
  "pagina" ("pe pagina Joacă"), a button "butonul". Menu paths always quoted.
- Sentence case for labels, headings and buttons (only the first word capitalized), as
  Romanian UIs do. Mode names and feature names keep their own capitals.
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}, {{game}}, {{player}}): never
  add case endings or articles to them; put a noun before them that carries the grammar
  (harta {{map}}, modul {{modeName}}, serverul {{server}}, jucătorul {{name}}) or use the
  colon / parentheses form ("Se ascunde: {{name}}…"). {{game}} (Counter-Strike / Condition
  Zero) is treated as masculine/neuter ("jocul {{game}}" when grammar needs it).
- Loner-Strike as a subject: "aplicația" or "Loner-Strike" (neuter, verb in singular:
  "Loner-Strike pornește jocul").
- Gender of the user: Romanian past tense (perfect compus) doesn't change with gender (ai
  salvat), but adjectives do: avoid "ești conectat/sigur/gata?" forms that need a gender; use
  verbs or nouns ("Te-ai conectat", "Sigur vrei…?", "Totul e gata").
- Numbers: decimal comma (1,5 GB; 0,5 s), thousands with a dot or a narrow space in prose
  (16.000) but money stays as the game prints it ($16,000, $800). Space before units (5 min,
  12 MB, 30 FPS); "%" after the number without space as Romanian software writes it (50%).
- Separators: `common:listSep` ", ", `listLastSep` " și " (no comma before "și"),
  `sentenceSep` ". ".
- Times: "acum 5 min", "acum o oră", "chiar acum" (just now), "ieri".
- "Lost track of X" = "Nu mai știu ce se întâmplă cu X" / "Am pierdut legătura cu X";
  "Lost touch with the compiler" = "Compilatorul nu mai răspunde."; "and N more" = "și încă N".
- "Got it" = "Am înțeles"; "OK" stays OK.
- Key names: Romanian keyboards print the English labels: Ctrl, Shift, Alt, Delete (Del),
  Enter, Esc, Tab, Backspace, Page Up, Home, End; Space = "Spațiu"; arrows "Săgeată sus/jos/
  stânga/dreapta"; mouse buttons "Click stânga", "Click dreapta", "Click mijloc" / "Rotița".
  Drag = "trage" (tragere cu click dreapta = right-drag).

## Plurals (CLDR: one / few / other)

- `_one`: exactly 1 → "1 bot", "1 rundă", "1 fișier".
- `_few`: 0, 2-19 and anything ending in 01-19 (101, 119) → plural without "de": "2 boți",
  "0 runde", "19 fișiere".
- `_other`: 20 and up (except the few endings) → plural **with "de"**: "20 de boți",
  "100 de runde", "25 de fișiere". Always write all three.
- When the sentence doesn't show the number, `_few` and `_other` are the same text
  ("Șterge boții selectați").
- A number with no plural keys of its own never gets a noun that needs "de" or not: use the
  colon form ("unități: {{units}}", "daune: {{damage}}") or a unit abbreviation (s, min, h,
  u. (unități), FPS, px, °).
- Ordinals: `_ordinal_other` only. Romanian ordinals agree with the noun: masculine/neuter
  "al {{count}}-lea", feminine "a {{count}}-a"; for "every 3rd wave" use the noun form that
  fits all numbers: "la fiecare {{count}} valuri" if the meaning holds, or "valul nr.
  {{count}}". Avoid "1-lea": write the noun form instead.

## CS gameplay

| English | ro | Notes |
|---|---|---|
| round | rundă / runde | "5 runde", "20 de runde"; "runda următoare" |
| match | meci | Match (5v5) = Meci (5v5), "modul Meci" |
| game (session) | joc / meci | "start a game" = pornește un joc; the program = jocul |
| map | hartă / hărți | UI, editor, settings, in-game messages ("Harta următoare: %s", like AMX Mod X's own Romanian). "mapă/mape" is what players type in chat: used only in bot chat/orders and casual chat-style lines |
| next map / map vote / map restart | harta următoare / vot pentru hartă / restart la hartă | |
| game mode / mode | mod de joc / mod (moduri) | "modul Zombie Plague" |
| bot / bots | bot / boți (boții, boților) | "20 de boți"; never "roboți" |
| bot style / difficulty | stilul boților / dificultate | Ușor, Normal, Greu, Expert |
| team / side | echipă / parte | "schimbă partea" (switch sides) |
| Terrorists / T | Teroriști / T | players say "tero" in chat |
| Counter-Terrorists / CT | Antiteroriști / CT | "CT" in short labels |
| bomb / C4 | bombă / C4 | "plantează bomba", "bomba a fost plantată" |
| plant / defuse | a planta / a dezamorsa | "defuse" kept in casual chat; defuse kit = kit de dezamorsare |
| bomb site | bombsite (A/B) / zona A | "pe A", "plant B" in chat |
| hostage / rescue | ostatic / a salva | |
| frag / kill | frag / kill | scores and feeds: "fraguri" / "kill-uri" (both used by RO players; "kill-uri" in stats, "fraguri" in frag limit); verb "a omorî" ("te-a omorât") |
| death / deaths | moarte / morți | K/D kept |
| headshot | headshot (HS) | "HS-uri" |
| spawn / respawn | spawn / respawn | "dă respawn", "la spawn"; spawn protection = protecție la spawn; "reapare" in plain sentences |
| freeze time | freeze time | |
| buy menu / buy time | meniul de cumpărare / timp de cumpărare | |
| money | bani | $16,000 kept |
| knife | cuțit | knife round = rundă de cuțite; Knife arena = Arena de cuțite |
| primaries | arme principale | |
| HE grenade, flashbang, smoke | grenadă HE, flash, smoke | "grenade" in general; "aruncă un flash" |
| AWP, Scout, Deagle, AK, M4 | AWP, Scout, Deagle, AK, M4 | weapon names as the game shows |
| Kevlar / helmet | vestă (kevlar) / cască | |
| friendly fire | friendly fire (FF) | "foc prietenesc" only in explanations |
| bunnyhop | bhop / bunny hop | |
| clutch, eco, rush, camp | clutch, eco, rush ("dă rush"), a campa ("campează", camper) | |
| lurker / entry | lurker / entry | |
| spray (logo) / spray (bullets) | spray / a spraya | |
| callouts | callout-uri | "dă call-uri" in chat |
| tilt | tilt / tiltat | |
| teabag, trash talk | teabag, trash talk | |
| AFK, ping, lag, FPS | AFK, ping, lag, FPS | |
| scoreboard | tabela de scor (TAB) | |
| warmup | warmup | what RO players say; "încălzire" only in explanations |
| half-time / overtime | pauză (schimbare de parte) / prelungiri | |
| tactical pause | pauză tactică | |
| ready / not ready | gata / nu e gata | `/ready` kept |
| scrim / mix | scrim / mix | |
| draw | egal | |
| pub server | server public | |
| God mode / noclip | God mode / noclip | |
| wallhack, aimbot, spinbot, triggerbot | wallhack (WH), aimbot, spinbot, triggerbot | |
| hacker / cheats | hacker / cheaturi ("cheater") | |
| rock the vote / rtv | vot de schimbare a hărții (rtv) | `rtv`, `rtm` kept as typed |
| nominate | a nominaliza | |
| demo | demo / demo-uri | |
| kill feed | kill feed | |
| spectator / spectate | spectator / a fi spectator ("spec") | |
| lobby | lobby | the players on a server |
| regular (player/bot) | obișnuit | "obișnuiții serverului" |
| player slot | slot | sloturi |

## Admin actions

| English | ro | Notes |
|---|---|---|
| kick | kick ("a da kick", "i-a dat kick") | noun "kick" |
| ban / unban | ban / a bana ("banat"), unban ("a scoate banul") | "ban permanent" = for good |
| mute / gag | mute / gag ("a da mute", "fără voce/chat") | amx_gag kept |
| slay / slap | slay / slap ("îl omoară", "o palmă") | as AMXX's Romanian lines |
| freeze / unfreeze | îngheață / dezgheață | |
| roles | Proprietar, Admin, Moderator, VIP | |

## App terms

| English | ro | Notes |
|---|---|---|
| app | aplicația | |
| Play (page/button) | Joacă | |
| server / dedicated server | server / server dedicat | servere, serverul |
| host / hosting | a hosta / hosting | "un joc pe care îl hostezi" |
| machine (rented Linux) | mașină / server închiriat | "mașina" |
| set up / setup | a instala / instalare | Run full setup = Rulează instalarea completă |
| Repair | Repară | |
| Mods (page) / mod | Moduri / mod | game modes + add-ons |
| Add-ons | Addon-uri | kept: RO AMXX players say addon / addon-uri |
| Rules (page) | Reguli | |
| Fun & effects | Distracție și efecte; sidebar "Distracție" | |
| Settings | Setări | a setting = o setare |
| preset | presetare / presetări | Presets = Presetări |
| Moderation | Moderare | |
| Players / Admins | Jucători / Admini | |
| Stats & ranks | Statistici și rankuri | rank = rank (RO servers say rank) |
| Get more | Descarcă mai mult | |
| Community | Comunitate | |
| plugin | plugin / pluginuri | |
| build / compile | a compila | "didn't build" = nu s-a compilat |
| nav | nav / fișier .nav | "nav-ul" |
| learn / teach (a map) | a învăța | "Învață boții harta" |
| hint, waypoint, sprite | hint, waypoint, sprite | |
| skin / player model | skin / model de jucător | |
| sound pack / track | pachet de sunete / melodie | |
| pack (maps) | pachet | |
| favorite / hidden | favorit / ascuns | |
| backup / restore | backup / a restaura | "Backup și restaurare"; "copie de rezervă" in plain sentences |
| defaults / reset | implicite / a reseta | Restore defaults = Revino la implicite |
| update / download / upload | actualizare / descărcare / încărcare | "Actualizează", "Descarcă", "Încarcă" |
| file / folder / log | fișier / folder / log | "logul jocului" |
| phone panel | panoul de pe telefon | |
| sign out | deconectează | |
| token, QR code, port, router, firewall, relay | token, cod QR, port, router, firewall, relay | |
| CrossOver bottle | bottle CrossOver | CrossOver's own term |
| invite | invitație | |
| on / off (state) | pornit / oprit | turn on/off = pornește/oprește; in setting values Activat/Dezactivat |
| join (a game) | a intra | join a team = a intra în echipă |
| AI agent / AI Conversation | agent AI / Conversație AI | "AI Conversation" = "Conversație AI" (the name), "conversații cu AI" in prose |
| AI & voice (tab) | AI și voce | |
| the computer running Loner-Strike | calculatorul pe care rulează Loner-Strike | |
| Often / Sometimes / Rarely | Des / Uneori / Rar | |
| just now | chiar acum | |

## UI verbs

| English | ro |
|---|---|
| Save / Saving… | Salvează / Se salvează… |
| Cancel / Close / Back | Anulează / Închide / Înapoi |
| Try again / Retry | Încearcă din nou |
| Delete / Remove / Clear | Șterge / Elimină / Golește |
| Install / Reinstall | Instalează / Reinstalează |
| Start / Stop / Restart | Pornește / Oprește / Repornește |
| Open / Add / Edit | Deschide / Adaugă / Editează |
| Copy / Copied | Copiază / Copiat |
| Undo / Redo | Anulează / Refă (Undo button in a toast: Anulează) |
| Import / Export | Importă / Exportă |
| Rename / Search / Show / Hide | Redenumește / Caută / Arată / Ascunde |
| Pick / Choose | Alege |
| Browse (file picker) | Răsfoiește |

## Feature names (feature-names.md row)

Studio de moduri (Game Mode Studio; "Studioul de moduri", "în Studioul de moduri") ·
Studio (short; "Studioul") · Studio de creaturi · Studio de pluginuri · Meniul de moduri (in
game, F3) · Instrumente · Vizualizator de hărți · Creator de radar · Creator de spray-uri ·
Reparator nav · Callout-uri · Crosshair și config · Replay · demo / demo-uri (tool: Demo-uri) ·
Cronologie (Timeline) · Eveniment personalizat · Comunitate · Addon-uri · Presetări · kit ·
Insigne · Beta.

Kept in English, and why:
- **Callout-uri, Replay, demo, kit, Beta, Crosshair, config, Addon-uri**: what Romanian CS
  players say and write ("callout-urile de pe dust2", "un replay", "demo-ul", "configul",
  "addon-urile de pe server"); English loans take a hyphen before Romanian endings
  (demo-uri, callout-uri, addon-uri, kill-uri, spray-uri).

## Mode names

Kept (worldwide names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape, Surf,
Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle
Royale, Scoutz & Knivez, Roll the Dice, Nemesis, Survivor. Translated: Clasic, Toți contra
toți (Free for all; "FFA" in chat), Gun Game (echipe) / Gun Game (solo), Meci (5v5), Arena de
cuțite, Doar pistoale, Doar Deagle, Doar AWP, Războiul grenadelor, Distracție, Curse (Racing),
Ultima rezistență (Last Stand), De-a v-ați ascunselea (Hide and Seek), Kreedz (escaladă),
Battle Royale: Duo / Echipe de 4 (Squads; "Squad" = echipă), Sunete Quake.

## Bot styles

Original, Lobby de începători (Newbie lobby), Server public (Pub server), Lobby mixt, LAN
party ("ca la net"), Matchmaking, Old school (Old-timers), Veterani, Concentrați (Locked in),
Zei (Gods), Hackeri.

## Servers, sharing and moderation

| English | ro | Notes |
|---|---|---|
| run (server runs) | a rula / pornit | "Running" badge = Pornit; "keeps running" = rămâne pornit |
| Join (button) / joining | Intră / Se intră pe {{name}}… | "intră pe server" |
| Join password / console password (RCON) | parolă de intrare / parolă RCON (de consolă) | never mix them |
| listed / unlisted | listat / nelistat | |
| Overview / Who can join / Health (tabs) | Prezentare / Cine poate intra / Stare | Health = Stare (server/map health tab only); HP is "viață" |
| Rotation & extras | Rotație și extra | |
| Spectators & demos | Spectatori și demo-uri | |
| Shared control / helper / owner | Control comun / ajutor / proprietar | |
| take away access | a retrage accesul | |
| start options | opțiuni de pornire | |
| tick rate | tickrate | |
| bot brain | creierul boților | |
| crash | crash / a crăpa ("a dat crash") | |
| fast downloads / mirror | descărcări rapide (FastDL) / mirror | |
| report / handled | raport (reclamație) / rezolvat | player reports = reclamații |
| vote kick / vote ban | votekick / voteban | |
| chat log / swear filter | log de chat / filtru de înjurături | |
| supporter | susținător | supporter VIP = VIP de susținător |
| reserved slot | slot rezervat | |
| activity log lines | 3rd person perfect compus | "A pornit serverul" |
| provider / Cloudflare UI names | furnizor / kept in English | |

## Tools, editor, Studio

| English | ro | Notes |
|---|---|---|
| Map editor / Map doctor / Map simulator | Editor de hărți / Doctor de hărți / Simulator de hărți | |
| brush / face / entity / point entity | brush / față / entitate / entitate punct | brush-uri; classname, key kept |
| key / value (entity) | cheie / valoare | keyboard key = tastă |
| vertex / grid / texture | vertex (vârf) / grilă / textură | |
| compile / playtest / publish | Compilează / Testează / Publică | |
| leak / pointfile | leak / pointfile | |
| prefab, visgroup, WAD | prefab, visgroup, WAD | |
| snap to grid | aliniere la grilă | |
| node / pin / wire / flow | nod / pin (pini) / fir / flux | |
| canvas / graph | canvas / graf | |
| variable / function / macro / struct / enum / array | variabilă / funcție / macro / struct / enum / array | |
| snippet / library | snippet / bibliotecă | |
| breakpoint / debugger | breakpoint / debugger | |
| area (nav) / link | zonă / legătură | |
| creature / wave / boss | creatură / val / boss | "la fiecare 3 valuri" |
| simulation | simulare | |
| spray maker words: layer, sticker, template | strat, sticker, șablon | |
| recording (Replay) | înregistrare | |
| hint kinds | Punct de campat, Punct de sniper, Punct de apărare, Buton, Săritură, Ghemuire, Zonă de evitat, Rută preferată | |
| Orbit / Fly / Top-down | Orbită / Zbor / De sus | |
| units (game units) | unități | |

## In game (loner_ro.txt)

- ă â î ș ț are 2 bytes in UTF-8: chat lines stop at ~190 bytes, toasts 128, a menu page 512.
  Be short.
- On / Off (setting values) = Activat / Dezactivat; Yes / No = Da / Nu.
- seconds in values `5 s`, `0,5 s`; `1,5x`.
- USE key = USE ("ține apăsat USE"); key letters E, F, B kept.
- Jailbreak: deținuți, gardieni, Simon (warden: what RO JB servers say), rebel, freeday,
  freekill, LR / ultima dorință (`/lr` kept), duel names translated plainly.
- Battle Royale: loot ("a lua loot"), ladă, zonă sigură, airdrop / pachet de provizii.
- rarity: Comun, Neobișnuit, Rar, Epic, Legendar. Compass: N, NE, E, SE, S, SV, V, NV.
- bot chatter (voice) / bot chat (text) = vocile boților / chatul boților.

## Studio node titles (studio/nodes.json)

Titles are translated, short, sentence case (HUD, NPC, C4, AMX, cvar names, classnames and
key=value keys stay). In help text a node, pin, setting or choice is named in „…” exactly as
its translation: „Pentru fiecare jucător”, „Apoi”, „Da”. A node title used in another node's
help is looked up in nodes.json (`lstr.py ro get studio/nodes nodes.<id>.title`) so they match.

- **Events**: noun + participle: Round Started „Rundă începută”, Round Ended „Rundă
  terminată”, Player Killed „Jucător omorât”, Player Spawned „Jucător spawnat”, Player
  Joined/Left „Jucător conectat/deconectat”, Player Hurt „Jucător rănit”, Bomb Planted/Defused
  „Bombă plantată/dezamorsată”, Bomb Exploded „Bombă explodată”, Wave Started „Val început”,
  Creature Killed „Creatură omorâtă”, Team Changed „Echipă schimbată”, Map Started „Hartă
  pornită”, New Round „Rundă nouă”, Chat Command „Comandă de chat”.
- **Actions**: imperative singular + object (like buttons): Set X „Setează X”, Get X „Ia X”
  (Ia variabila, Ia setarea), Give X „Dă X”, Spawn/Create/Make X „Creează X”, Remove X
  „Elimină X”, Find X „Caută X”, Start/Stop „Pornește/Oprește”, Open/Close „Deschide/Închide”,
  Add To Variable „Adună la variabilă”, Call Function „Apelează funcția”, Drop Weapon „Aruncă
  arma”, Strip Weapons „Ia armele”, Respawn „Respawn”, Kill „Omoară”, Freeze „Îngheață”,
  Teleport „Teleportează”, Play Sound „Redă sunet”, Show Message „Arată mesaj”, Delay
  „Așteaptă”, Repeat „Repetă”, Countdown „Numărătoare inversă”.
- **Getters**: a noun: Health Of „Viața jucătorului”, Team Of „Echipa jucătorului”, Name Of
  „Numele jucătorului”, Money Of „Banii jucătorului”, Score Of „Scorul jucătorului”. World
  settings: the setting's name (Gravitație, Frecare, Viteză maximă, Timp de rundă, Freeze
  time, Timp de cumpărare, Friendly fire, Bani la start, Timer C4).
- **Questions** end in „?”: Is Team „E din echipă?”, Is Alive „E în viață?”, Is Bot „E bot?”,
  Has Perk „Are perkul?”, Is Valid „E valid” (shipped without „?”).
- **Blueprint nodes**: Branch „Ramificare”, Compare „Compară”, And / Or „ȘI / SAU”, Not „NU”,
  Math „Matematică”, Random Number „Număr aleatoriu”, For Each Player/Entity „Pentru fiecare
  jucător/entitate”, Sequence „Secvență”, Do Once „O singură dată”, Do N „De N ori”, Gate
  „Poartă”, Flip Flop „Flip Flop”, For Loop „Buclă For”, While Loop „Buclă While”, Switch on X
  „Switch după X”, Print String „Afișează text”, Clamp „Limitează”, Lerp „Interpolează
  (lerp)”, Make X „Creează X”, Break X „Desparte X”.
- **Pins**: Then „Apoi” · True / False „Da” / „Nu” (type Yes/No „Da/Nu”) · Each „La fiecare” ·
  Break „Oprește” · Index „Index” · Done „Gata” · Found „Găsit” · None „Niciunul” · Result
  „Rezultat” · Value „Valoare” · Condition „Condiție” · Who „Cine” · Attacker „Atacator” ·
  Victim „Victimă” · Killer „Ucigaș” · Owner „Proprietar” · Loop Body „Corpul buclei” ·
  Completed „Terminat” · Default „Implicit” · Item „Element”.
- **Pin types**: Flux, Jucător, Entitate, Echipă, Număr, Da/Nu, Text, Vector, Timer, Enum,
  Struct, Orice, Model, Sprite, Sunet, Decal, Culoare, NPC, Creatură, Proiectil, Componentă,
  Variabilă.
- **Stock help phrases**: "Runs this node." „Rulează acest nod.” · "Goes on when it's done."
  „Continuă când termină.” · "Runs when the answer is yes/no." „Rulează când răspunsul e
  da/nu.” · "Optional." „Opțional.” · "Needs a wire." „Are nevoie de un fir.” · "On or off."
  „Pornit sau oprit.” · "A number from 0.1 to 60." „Un număr de la 0.1 la 60.” (numbers as
  typed in the Studio keep the decimal point) · "Pick one: a, b." „Alege una: a, b.” · "A wire
  into the pin of the same name is used instead." „Dacă pinul cu același nume are un fir, se
  folosește acela.” · "Leave it empty to use the setting." „Lasă gol ca să folosești setarea.”
- **Mode words**: role „rol” · perk „perk” · pickup „pickup” · supply drop „airdrop” · spawner
  „spawner” · turret „turetă” · knocked down „doborât”, downed „căzut” (components' revive) ·
  bleed out „a sângera până moare” → „moare din sângerare” · mystery box „cutia misterioasă” ·
  tier „nivel” · cooldown „cooldown” · trigger volume „volum trigger” · squad „echipă”.

## Settled while translating (2026-12-04)

- Badges: Must fix „De reparat”, Worth a look „Merită o privire”, Works with bots „Merge cu
  boți”, Checked with bots „Verificat cu boți”, Featured „Recomandat”, Made with Loner-Strike
  „Făcut cu Loner-Strike”.
- Community: Try it „Încearcă”, Get „Ia-l”, Browse (tab) „Răsfoiește”, Installed „Instalate”,
  Yours „Ale tale”, unlist „Scoate din listă”, cover card „copertă”, credits „credite”,
  permission „permisiune”, remix „remix”.
- Moderation: report „reclamație”, claim / unclaim „revendică / renunță la revendicare”,
  application „candidatură”, applicant „candidat”, Star it out „Ascunde cu steluțe”, Acc.
  „Prec.”.
- Sharing: People who can run it „Cine îl poate administra”, helper „ajutor” (pl. „ajutoarele”).
- Settings section Backups & defaults „Backup și implicite”; Bot people „Personajele boților”;
  spawn gear „echipament la spawn”; VIP perks „avantaje VIP”; for good „permanent”.
- Tools: Map doctor „Doctor de hărți”, Map simulator „Simulator de hărți”, Fix all safe „Repară
  tot ce e sigur”, Teach bots this map „Învață boții harta asta”, My plugins „Pluginurile mele”,
  template „șablon”.
- Sidebar „Efecte” (section.fun); page title Fun & effects „Distracție și efecte”.
- Join (button) „Intră”; Running (badge) „Pornit”; Can't reach „Nu răspunde”; console password
  „parolă RCON (de consolă)”; Who finds it „Cine îl găsește”; visibility This network / Anyone
  with the address / Listed on Steam „Rețeaua asta / Oricine are adresa / Listat pe Steam”;
  machine „mașină”; hidden server „server ascuns”; install record „registru de instalare”;
  claim token „token de revendicare”; the basics „baza”.
- `caps.what.*` / `tools.editor.what.*` nouns are inserted in parentheses: „Prea mare
  ({{what}}) — maximul e {{max}}.”

## Settled in the other namespaces (2026-12-04)

- Editor panels: Content „Conținut”, Inspect „Inspector”, Outline „Structură”, Budget
  „Limite”, Checks „Verificări” (levels Problemă / Avertisment / Notă), History „Istoric”;
  Content browser / drawer „Browser / Sertar de conținut”, Mine „Ale mele”. Views Top / Front /
  Side „De sus / Față / Lateral”. Tools Selecție, Mutare, Rotire, Scalare, Vertex, Cutie,
  Tăiere, Entitate, Textură, Măsurare, Hint. hollow / carve / merge „golește / sculptează /
  unește”, tie to entity „leagă de entitate”, move to world „mută în world”, shear / extrude /
  flip „înclină / extrudează / oglindește”, texture lock „blocare textură”, set off / set off by
  „activează / Activată de”, mode kit „kit de mod”, marker „marcaj”, cordon kept, seal
  „sigilare”, keys sheet „fițuica de taste”, inline on / off toggles „da / nu”.
- Tool cards: Editor de hărți, Doctor de hărți, Simulator de hărți, Reparator nav, Callout-uri,
  Creator de radar, Crosshair și config, Personajele boților, Creator de spray-uri,
  Vizualizator de hărți, Replay, Demo-uri, Texturi și modele, Comunitate. Groups (renamed in 1.2, the new ones not translated yet):
  Studios, Test & fix, Map extras, Watch, Customize, Partajează (Share).
- Nav fixer: area „zonă”, link „legătură” / „Leagă”, both ways / one way / drop „în ambele
  sensuri / într-un sens / cădere”, reach check „verificarea de acces”, hiding spot „ascunziș”,
  bot knowledge „cunoștințele boților”, crouch / jump / precise / no jump „Ghemuire / Săritură /
  Precis / Fără săritură”, snap to floor „Lipește de podea”, mouse buttons in hints „click
  mijloc / click dreapta”.
- In game: warden „Simon”, prisoners / guards „deținuți / gardieni”, KOS kept, armory
  „armurărie”, „Simon spune”, „Roșu, verde”; Last Stand shopkeeper „Negustor”, downed „căzut”,
  revive „a ridica”, airstrike „Atac aerian”, double pay „Plată dublă”; turret „turetă”, upgrade
  bench „Banc de upgrade”; perks Rezistent, Mâini rapide, Double tap, Quick revive, Pas ușor;
  menu breadcrumb `\yMeniul de moduri \d> …`; Match mode tag „Meci”.
- Setting option labels (rules notes and GMS_*_V must match): Fix, Umple serverul, Per om,
  Minim, Radio, Niciunul, Elimină, Votează jucătorii, Următorul din listă, Aleatoriu din listă,
  Toxic, Prietenos, Simplă, „Boții pot fi nesimțiți”, „Protecție la spawn”, De obicei, Mereu,
  Cum vor ei, Discret / Mixt / Rage, Aleatoriu, „Toate modurile”, „Boții îți răspund”, „Ecran
  de bun venit”.
- Hosting / demos: Copy to my game „Copiază în jocul meu”, spectator password „parolă de
  spectator”, delay „întârziere”, broadcast „transmisie”, heat map „heat map”, cover
  „acoperire”, units without a plural key „u.”.
- Creatures: wave „val” („fiecare al {{count}}-lea val”), pack „haită”, tier „nivel”, enraged
  „înfuriat”, stand-in „înlocuitor”; the generated summary uses feminine noun phrases so the
  adjectives agree.
- Bot orders and bot chat are typed without diacritics, the way players type: „hai b”, „rush
  a”, „toti mid”, „fa-mi trade”, „da-mi un ak”, „planteaza pe b”, „cine are awp?”.
- Bot people archetypes: Romanian pub nicknames („Gigel”, „Curvă de AWP”, „Oftică”, „Antrenor
  de pe canapea”, „Puști 1337”, „Șobolan de LAN”); CS slang kept (Lurker, Camper, Tryhard,
  Rager, Rage quitter, Coach, Leetspeak).
- Studio nodes: single-bot nodes „Bot: mergi la / stai pe loc / urmărește”, Bot Free „Eliberează
  botul”; group nodes „Boți: …” with plural imperatives („Boți: evitați zona”, „Boți: nu
  cumpărați”) or a noun („Boți: obiectiv”, „Boți: fază”); Creature X „Creatura: mergi la /
  atacă / stai pe loc”; NPC X „NPC: mergi la / oprește-te”; casts „Ca jucător / Ca creatură”
  („Casting:” kept in help); example lines „Când începe o rundă, rulează „X”.”, „„X” afișează
  în consola serverului ce dă.”; Personality influence help: „Influența personalității: 0 –
  ascultă exact; 50 – ca de obicei; 100 – decid personalitatea și skillul fiecărui bot …”.
  Timeline „Cronologie” (Tick, Update kept), On Tick „La fiecare tick”, Handle „Referință”,
  damage „daune”, Pitch (sound) „Ton”, announcer „Crainic”.
- Studio (studio.json): Playtest „Test în joc” (button „Testează în joc”), Test run „Rulare de
  test”, Quick / Full check „Verificare rapidă / completă”, Make it mine „Fă-l al meu”, My mode
  „Modul meu”, Details „Detalii”, Event Graph kept, Promote to Variable „Transformă în
  variabilă”, Collapse to Function „Restrânge într-o funcție”, Context Sensitive „După context”,
  reroute „Redirecționare”, map marker „marcaj de hartă”, map makers „maperi”, collections
  Structuri / Enumuri / Arrayuri / Mapuri, data table „tabel de date”, track „pistă”; spawn pins
  At entity / At position „La entitate / La poziție”, Local offset „Decalaj local”; knocked down
  „doborât”, Knock Down „Doboară”, Get Up „Ridică”.

## Settled by the validation review (2026-12-04)

- world: as a killer or level geometry „harta” („Omorât de hartă”, pin „Hartă”, „pereții și
  podelele hărții”); world / local space „global / local” („În spațiul global”, „Poziție
  globală”, „Decalaj local”); the paused game in the Studio debugger „jocul”; worldspawn stays
  „world / worldul”; network "world" (cl_updaterate) „starea jocului”. Never „lume”, never
  „worldul” for space.
- Studio short labels get the sense of their node, not one shared word: Round „Rundă” (pin) vs
  „Rotunjește” (math); Item(s) „Obiect(e)” for game items, „Element” for arrays; Open „Deschis”
  for yes/no state pins, „Deschide” for doors and gates; Clear „Senin” (weather), „Liberă”
  (line of sight), „Golește” (arrays); Normal „Normal” for choices, „Normală” for surface normals;
  Cross „Cruce” (HUD icon); Defuser icon „Kit de dezamorsare”; Dot product „Scalar”.
- Break: a loop break „Oprește”; a wire „Desfă” („Desfă firul”, „Desfă-l”); Break Struct
  „Desparte structul”.
- Make / making: „Creează / Se creează” (plugins, packages, invites, copies), „Generează / Se
  generează” (codes, passwords, download lists). „Fă-l admin / VIP / proprietar” stays.
- Busy labels that read wrong as reflexives are out: Killing „Se dă slay…”, Forgetting (a game
  or folder) „Se scoate din listă…”, Asking „Se trimite întrebarea…” / router „Se verifică
  routerul…”, Getting (a download) „Se descarcă…”, Looking inside „Se verifică conținutul…”.
- "counts" = „se pune la socoteală” / „se aplică” (changes) / „se numără” (each bottle); never a
  bare „contează” or „se pun”. "left out" = „nu sunt incluse” / „excluse”, not „lăsate afară”.
- Limits with no plural key: colon form („Mesaje: maximum {{max}}.”, „Hărți în rotație: maximum
  {{max}}.”); days „zile” (no „z”); byte „octet / octeți”; seconds in game chat „%d s”.
- Talking (key groups, bot section) „Voce și chat”; Buying „Cumpărare”; Watching (count)
  „Spectatori”; Spectate (button) „Treci spectator”; Props „Obiecte decor”; Weight (bot people)
  „Pondere”; Warmth „Amabilitate”; Talk (trait) „Cât vorbește”; Objective player „Joacă pe
  obiectiv”; breakable „obiect care se sparge”; Entry (Community) „Listare”; Bot rating „Rating
  cu boți”; bot map knowledge „cunoștințele boților despre hartă”; honor supporters „recunoaște”;
  map marker „marcaj de hartă” everywhere (no „marker”); Add a shared server „Adaugă un server
  partajat”; Find servers „Caută servere”; not listening (network) „nu acceptă conexiuni”.
- Voice examples stay in English: speech recognition is English only.
- "You're asked before…" = „Aplicația te întreabă înainte de orice acțiune care…” (no „Ești
  întrebat”).
- Jailbreak "out" „a pierdut”; kill feed "out" „e eliminat”; vote to keep „Rămânem pe %s”.

## Studio checks, compiler diagnostics, quit guard, drafts (2026-12-06)

- Unsaved changes „Modificări nesalvate”; Don't save „Nu salva”; Quit / Update / Restart without saving „Ieși /
  Actualizează / Repornește fără să salvezi”; quitGuard.where.* are bare nouns after „în” („editorul de hărți”,
  „Studioul de moduri”, „altă pagină”).
- Drafts: recovery copy „copie de recuperare”, drafts „ciorne”, Recover / Discard „Recuperează / Renunță”,
  Untitled „Fără titlu”; autosave „salvare automată”.
- Compiler: deprecated „învechit”, include „includeul / #include-ul”, tag „tag”, run-time error „eroare la rulare”,
  crashed „a crăpat”, stock maps „hărți originale”, weight (wave mix) „pondere”, interactable „interactiv”.
- Counts with a variable number and a noun: colon or parenthesis form so „de” is never wrong („Lungimea maximă a
  numelui: {{max}}.”, „multe noduri ({{count}})”, „foarte des ({{times}} pe secundă)”).
- Studio {{what}} words: „Funcția”, „Macroul”, „Evenimentul personalizat”, „Structul” (sentence start).
