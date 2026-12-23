# Glossary: Greek (el)

AMX Mod X code `gr` (file `loner_gr.txt`). Readers are Greek and Cypriot CS 1.6 / CZ players:
people who grew up in the internet cafés (καφέ / net café) of the 2000s, still play on Greek
public servers (ZM, JB, DR, surf, classic 5v5 mixes) and talk on Discord. They speak Greek
with a lot of English gaming words in Latin script: "το map", "τα bots", "έφαγα headshot",
"κάνε plant", "κάνει camp", "πήρε kick / ban", "ο admin", "ο server". Write that mix the way
they write it: Greek grammar and Greek articles around the English terms the community
really uses, and good everyday Greek for everything else. Never a word-for-word calque, never
katharevousa-style officialese, never Greeklish.

## Tone and typography

- **εσύ** (2nd person singular), informal and direct: "Επίλεξε ένα map", "Πάτα F3". Never
  the polite plural "εσείς". Plural address only when the text speaks to a team or the whole
  server (in-game announcements): "Σκύψτε!", "Πηγαίνετε".
- **Monotonic Greek**, correct τόνος on every word of two or more syllables (ά έ ή ί ό ύ ώ,
  ΐ ΰ with dialytika), no τόνος on capitals in ALL-CAPS text (ΠΡΟΣΟΧΗ, not ΠΡΟΣΟΧΉ); final
  sigma ς at the end of a word, σ elsewhere. Single-syllable words carry no τόνος except the
  disambiguating ή (or), πού / πώς (questions).
- **Question mark**: Greek ";" (written as the ASCII semicolon, which is canonically the same
  character as U+037E): "Να διαγραφεί το map;". Never "?" in Greek sentences. The Greek
  semicolon "·" (άνω τελεία) is avoided in UI: use a full stop or a comma instead.
- **Quotes** «…», inner quotes "…" (straight) or “…”. UI names inside a sentence are always
  quoted: Πάτα «Αποθήκευση». Menu paths: «Ρυθμίσεις > Εφαρμογή» (written `&gt;` inside markup
  texts).
- **Buttons, tabs and menu items**: a noun of action, as Greek Windows, macOS and Steam do
  (Αποθήκευση, Άκυρο, Κλείσιμο, Εγκατάσταση, Διαγραφή), or a short imperative where the noun
  would be stiff ("Παίξε", "Μπες" for Join in game lists, "Δοκίμασε ξανά"). **Instructions
  in sentences**: imperative singular (Επίλεξε, Γράψε, Άνοιξε, Πάτα, Κάνε κλικ).
- **Busy labels** (next to a spinner, ending in "…"): "Γίνεται αποθήκευση…", "Γίνεται
  εγκατάσταση…", "Φόρτωση…", "Ανάγνωση…", "Αντιγραφή…", "Σύνδεση στο {{name}}…". Use the
  "Γίνεται …" form whenever the bare noun is also the button's label, so the busy label
  never looks like the button.
- **Results / done labels**: "Αποθηκεύτηκε", "Αντιγράφηκε", "Εγκαταστάθηκε" (3rd person
  passive aorist, neutral), never a participle that agrees with a person.
- **"Couldn't X"**: "Δεν ήταν δυνατή η/το <noun> ({{reason}})." or "Δεν ήταν δυνατό να
  <verb>…"; short toasts: "Αποτυχία <noun>". Never first person ("Δεν μπόρεσα").
- **Gender-neutral for the user and other players**: Greek participles and adjectives are
  gendered, so avoid them for people: "Σίγουρα;" instead of "Είσαι σίγουρος;", "Καλώς ήρθες"
  (verb form, neutral), "Συνδέθηκες" (verb, neutral) instead of "Είσαι συνδεδεμένος",
  "Μόνο εσύ" / "χωρίς άλλους παίκτες" instead of "μόνος", "Νεκρός" → "Εκτός (νεκρό)" or a
  noun ("θάνατος"). Players are "παίκτες" (masculine generic is the normal Greek for a mixed
  group of players, like "ο παίκτης" in every Greek game): that's fine for third persons in
  the abstract, but never make a word agree with an inserted name.
- **Inserted names** ({{name}}, {{map}}, {{game}}, {{mode}}, %s): never decline them and
  never make an article or adjective agree with them. Put a noun in front: "το map {{map}}",
  "ο server {{name}}", "το παιχνίδι {{game}}", "το mode {{mode}}", "ο παίκτης {{name}}"
  (only when it really is a player), or a colon form: "Αφαιρέθηκε: {{name}}".
- **Inserted names, settled by review**: "Ban/Kick στον παίκτη %s", "από τον server «{{server}}»",
  "Θα μπεις στον server <b>{{server}}</b>", "του ίδιου του mode {{modeName}}" (never "τα δικά του
  {{modeName}}"); "όχι {{server}}" without a colon. Killer/victim lines: "%s σήκωσε: %s".
- **Lost track of X**: "Χάθηκε η επαφή με το X" / "Το X δεν παρακολουθείται πλέον".
- **Numbers**: decimal comma (0,5 s, 1,5x, 4,2 MB), thousands with a dot in prose (16.000);
  money as the game prints it ($16000, $800). Units: KB, MB, GB, ms, s (δευτ. in prose: "5
  δευτερόλεπτα" with a plural key, "5 s" without one), λεπ. for minutes (compact "λ"), ώρ.
  for hours (compact "ώ"), ημ. for days, Hz, kHz, fps, FPS. Times 1:45.
- **Numbers with no plural key**: no declined noun after them; use a unit or a colon form:
  "Bots: {{count}}", "Χρόνος: {{n}} s".
- **Plurals**: `_one` and `_other` ("1 bot" / "3 bots", "1 παίκτης" / "3 παίκτες"). A `_one`
  form that would read "το 1 αρχείο" drops the number: "το μοναδικό αρχείο", "ένα αρχείο".
- **Ordinals**: `_ordinal_other` only, written "{{count}}ο/η/ο" agreeing with the noun that
  follows: "κάθε {{count}}ο κύμα", "{{count}}η θέση". In game `RC_PLACE` = "%dη" (θέση).
- **Lists**: `common:listSep` = ", ", `listLastSep` = " και ", `sentenceSep` = ". ".
- **Case**: sentence case everywhere (titles, buttons, tabs); Greek never uses English
  title case. English loanwords stay lowercase inside sentences unless they're names or
  acronyms (το map, τα bots, ο admin, το HUD, το FPS).
- **Articles for English loanwords** (indeclinable; plural with -s where Greek gamers add it):
  το map / τα maps, το bot / τα bots, ο server / οι servers, το round / τα rounds, το mode
  / τα modes, το plugin / τα plugins, το mod / τα mods, ο admin / οι admins, το kick, το
  ban / τα bans, το frag / τα frags, το kill / τα kills, το headshot, το spawn, το respawn,
  το demo / τα demos, το spray, το nav, το config, το skin / τα skins, το add-on (when used),
  το HUD, το ping, το lag, το clutch, το eco, το rush, το camp. Verbs: "κάνω kick / ban /
  plant / defuse / camp / rush / respawn / spawn". Never transliterate into Greek letters
  (μαπ, σέρβερ, μποτ).
- **Key names**: Greek keyboards print the same English labels (Greek letters are only added
  on the letter keys), so Ctrl, Shift, Alt, Tab, Enter, Esc, Delete, Backspace, Insert, Home,
  End, Page Up, Page Down, Caps Lock, Pause stay. Space = "Space" (the bar has no label;
  Greek players say "space"). Arrows: Πάνω, Κάτω, Αριστερά, Δεξιά. Mouse: Αριστερό κλικ,
  Δεξί κλικ, Μεσαίο κλικ, Mouse 4, Mouse 5, Ροδέλα πάνω / κάτω, Enter αριθμητικού, Αριθμητικό
  {{key}}. Inside sentences: "το Ctrl+Z αναιρεί".
- **In game**: Greek letters take 2 bytes in UTF-8, so a chat line holds about 90 Greek
  letters, a toast about 60, a 512-byte menu page about half of what English fits. Be
  concise, prefer the short gaming word (kick, ban, respawn, admin) over a long Greek phrase.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Tour of Duty, Steam, CrossOver,
AMX Mod X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, YaPB, PODBot, playit.gg,
Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`,
`nominate`), cvars, file names, key names in `{{...}}`, MR12/MR15, HLTV, RCON, UPnP, SteamID,
Quake announcer lines (First blood, Headshot, Godlike), CS radio lines and Half-Life
soundtrack names (as the game says them), bot command examples (go b, rush a: the bots' chat
parser reads English).

## CS gameplay

| English | el | Notes |
|---|---|---|
| round | γύρος | UI and help; "το round" is fine in chat-like in-game lines. Greek CS:GO/CS2 say Γύρος, and so do Greek servers' HUD texts. Math "Round" = στρογγυλοποίηση |
| match | αγώνας / match | 5v5 mode and its pages: "match" (το match, "Match mode" = λειτουργία Match); generic "a match" = αγώνας |
| game (running session) | παιχνίδι | "start a game" = ξεκίνα ένα παιχνίδι; the program is also "το παιχνίδι" |
| map | map (το map, τα maps) | what Greek players say; map names never translated |
| game mode / mode | mode (το mode, τα modes) | "λειτουργία παιχνιδιού" reads like a manual; Greek servers say "mode" |
| bot | bot (το bot, τα bots) | |
| team | ομάδα | |
| Terrorist / T | Τρομοκράτες / T | official Greek game names |
| Counter-Terrorist / CT | Αντιτρομοκράτες / CT | |
| frag / kill | frag / kill | "τα kills" in scores and feeds; verb "σκοτώνω" |
| death | θάνατος | "Θάνατοι" in scoreboard columns |
| score | σκορ / πόντοι | scoreboard score = σκορ; points earned = πόντοι |
| spawn / respawn | spawn / respawn | button "Respawn"; "κάνει respawn" |
| revive | αναβίωση / σήκωμα (σηκώνω) | never "respawn"; downed teammate revive = "σήκωσε" / "αναβίωση" |
| bomb / C4 | βόμβα / C4 | |
| plant / defuse | plant / defuse | "κάνε plant", "έκανε defuse", "η βόμβα μπήκε (planted)", "η βόμβα απενεργοποιήθηκε" in neutral UI; defuse kit = κιτ defuse |
| bombsite | site (A / B) | "το site A" |
| hostage | όμηρος / όμηροι | rescue = σώζω / διάσωση |
| clutch, eco, rush, camp | clutch, eco, rush, camp | κάνω rush / camp; camper |
| knife | μαχαίρι | knife round = γύρος μαχαιριών |
| AWP, Scout, Deagle, AK, M4 | as the game shows | |
| HE / flashbang / smoke | χειροβομβίδα (HE) / flash / smoke | "nade" = χειροβομβίδα |
| headshot | headshot (HS) | |
| warmup | warmup | |
| freeze time | freeze time | |
| buy menu / buy time | μενού αγορών / χρόνος αγορών | |
| primaries / secondaries | κύρια όπλα / πιστόλια | |
| armor / kevlar / helmet | θωράκιση / kevlar / κράνος | |
| health / HP | ζωή / HP | a creature's or player's HP; the server Health tab is "Υγεία" |
| friendly fire | friendly fire | Greek servers keep it; "φίλια πυρά" only in long help if needed |
| bunnyhop | bhop / bunny hop | |
| spray (logo) / spray (bullets) | spray / spray (ψεκάζω → "κάνω spray") | |
| callouts | callouts | "δίνω callouts" |
| lurker / entry | lurker / entry | |
| tilt | tilt / "τιλτάρω" in chat lines only | UI: "εκνευρίζεται" |
| AFK, ping, lag, FPS | AFK, ping, lag, FPS | |
| scoreboard | πίνακας σκορ (TAB) | |
| half-time / overtime | ημίχρονο / παράταση | |
| tactical pause | τακτική παύση | |
| side | πλευρά | |
| draw | ισοπαλία | |
| captain | αρχηγός | |
| ready / not ready | ready / not ready in game ("Ready: 3/10"); app state labels "Έτοιμοι: 3" (count) or a verb form | commands `/ready` kept; never "έτοιμος" agreeing with one person |
| scrim / mix | scrim / mix | |
| pub server | δημόσιος server (pub) | |
| God mode / noclip | God mode / noclip | |
| wallhack, aimbot, spinbot, triggerbot | kept | |
| hacker / cheats | hacker / cheats (τα cheats) | |
| rock the vote / rtv | ψηφοφορία για αλλαγή map (rtv) | `rtv`, `rtm` as typed |
| nominate | πρόταση (nominate) | "πρότεινε ένα map" |
| kill feed | kill feed | |
| difficulty | δυσκολία | Εύκολο, Κανονικό, Δύσκολο, Expert (neuter, as Greek games show it) |
| personality | προσωπικότητα | |
| regular (player/bot) | θαμώνας / οι θαμώνες | the regulars of a server |
| player slot | θέση (slot) | "θέσεις παικτών" |
| spectator / spectate | θεατής / παρακολούθηση (spec) | |
| lobby | lobby | |
| nav / navigation mesh | nav / πλέγμα πλοήγησης (nav mesh) | "αρχείο .nav" |
| waypoint | waypoint | |
| HUD, crosshair, radar | HUD, στόχαστρο, ραντάρ | |

## Admin actions

| English | el | Notes |
|---|---|---|
| kick | kick (κάνω kick, "Kick") | what Greek admins say |
| ban / unban | ban / unban (κάνω ban, αφαιρώ το ban) | "Ban για 1 ώρα", "Μόνιμο ban" |
| mute / unmute | mute / unmute (σίγαση in long help) | gag = gag (`amx_gag`) |
| slay / slap | slay / slap | Greek admins use the AMXX words |
| freeze / unfreeze | πάγωμα / ξεπάγωμα | |
| roles | Ιδιοκτήτης, Admin, Moderator → "Συντονιστής", VIP | |
| vote kick / vote ban | ψηφοφορία για kick / ban | |
| report | αναφορά | "handled" = διευθετήθηκε |

## App terms

| English | el | Notes |
|---|---|---|
| app | εφαρμογή | |
| Play (page) / Play (button) | Παιχνίδι / Παίξε | in sentences: στο «Παιχνίδι» |
| Rotation & extras | Εναλλαγή και extra | map rotation = εναλλαγή maps |
| Play with friends | Με φίλους (sidebar), Παιχνίδι με φίλους (title) | |
| Overview (tab) | Επισκόπηση | |
| server / dedicated server | server / dedicated server (αποκλειστικός server) | "Servers" page = Servers |
| host / hosting | κάνω host / hosting | "a game you host" = ένα παιχνίδι που κάνεις host |
| run (a server runs) | τρέχει | "Τρέχει" badge |
| set up / setup | εγκατάσταση / στήσιμο | "Set it up" = Στήσ' το / Εγκατάσταση |
| Settings | Ρυθμίσεις | a setting = ρύθμιση |
| Studio | Στούντιο | indeclinable |
| Tools | Εργαλεία | |
| editor / map editor | επεξεργαστής / επεξεργαστής maps | |
| node / pin / wire | κόμβος / pin / καλώδιο | Studio |
| entity / brush | entity / brush | mappers' words, kept |
| plugin | plugin (το plugin, τα plugins) | |
| add-on | πρόσθετο | Add-ons = Πρόσθετα |
| mod | mod (το mod, τα mods) | installed content |
| preset | προρρύθμιση | Presets = Προρρυθμίσεις |
| backup / back up / restore | αντίγραφο ασφαλείας (backup) / παίρνω backup / επαναφορά | page "Backup & restore" = Backup και επαναφορά |
| install / reinstall / uninstall | εγκατάσταση / επανεγκατάσταση / απεγκατάσταση | |
| update | ενημέρωση | |
| download / upload | λήψη (κατέβασμα) / ανέβασμα | buttons: Λήψη / Ανέβασμα |
| folder / file | φάκελος / αρχείο | |
| log | log / αρχείο καταγραφής | "τα logs" in technical text |
| Get more | Βρες κι άλλα | sidebar page (downloads); quoted in sentences: στο «Βρες κι άλλα». "More" (tab/button) = Περισσότερα |
| Rules | Κανόνες | |
| Mods | Mods | |
| Fun & effects | Διασκέδαση και εφέ | |
| Moderation | Συντονισμός | |
| Stats | Στατιστικά | |
| Community | Κοινότητα | |
| favorite / hidden | αγαπημένο / κρυφό | |
| defaults / reset | προεπιλογές / επαναφορά | "Restore defaults" = Επαναφορά προεπιλογών; Refresh = Ανανέωση |
| phone / phone panel | κινητό / πάνελ κινητού | |
| sign out | αποσύνδεση | |
| token, QR code, port, router, firewall, relay | token, κωδικός QR, θύρα (port), router, firewall, relay | |
| CrossOver bottle | bottle του CrossOver | |
| Find servers | Εύρεση servers | |
| learn / teach (a map) | μαθαίνω / διδάσκω | Re-learn = Εκμάθηση ξανά |
| hint, sprite | hint, sprite | |
| build / compile | μεταγλώττιση (compile) | "didn't build" = απέτυχε η μεταγλώττιση |
| skin / model | skin / μοντέλο | |
| sound pack / track | πακέτο ήχων / κομμάτι | |
| screenshot | στιγμιότυπο (screenshot) | |
| on / off | ενεργό / ανενεργό; toggles Ναι / Όχι | turn on/off = ενεργοποίηση / απενεργοποίηση |
| join (a server) | μπαίνω (Μπες) / σύνδεση | "join a team" = μπαίνω σε ομάδα |
| machine | μηχάνημα | rented Linux server |
| AI agent | πράκτορας AI | |
| AI Conversation | Συνομιλία AI | |
| just now | μόλις τώρα | |
| Often / Sometimes / Rarely | Συχνά / Μερικές φορές / Σπάνια | |
| Welcome page / screen | Σελίδα καλωσορίσματος / Οθόνη καλωσορίσματος | |

## UI verbs

| English | el |
|---|---|
| Save / Saving… / Saved | Αποθήκευση / Γίνεται αποθήκευση… / Αποθηκεύτηκε |
| Cancel / OK | Άκυρο / OK |
| Close | Κλείσιμο |
| Back | Πίσω |
| Try again / Retry | Δοκίμασε ξανά / Ξανά |
| Delete / Remove / Clear | Διαγραφή / Αφαίρεση / Καθαρισμός |
| Start / Stop / Restart | Έναρξη / Διακοπή / Επανεκκίνηση |
| Open | Άνοιγμα |
| Add | Προσθήκη |
| Copy / Copied | Αντιγραφή / Αντιγράφηκε |
| Undo / Redo | Αναίρεση / Επανάληψη |
| Import / Export | Εισαγωγή / Εξαγωγή |
| Rename | Μετονομασία |
| Search | Αναζήτηση |
| Show / Hide | Εμφάνιση / Απόκρυψη |
| Switch | Αλλαγή |
| Pick / Choose | Επιλογή (button), Επίλεξε (sentence) |
| Got it | Εντάξει |
| Dismiss | Απόρριψη |
| Edit | Επεξεργασία |
| Browse (file picker) | Αναζήτηση… |

## Servers, sharing and moderation

| English | el | Notes |
|---|---|---|
| Join password / console password (RCON) | κωδικός εισόδου / κωδικός κονσόλας (RCON) | never mix |
| listed / unlisted | στη λίστα / εκτός λίστας | "Listed on Steam" = Στη λίστα του Steam |
| Who can join | Ποιος μπαίνει | tab |
| Shared control | Κοινός έλεγχος | |
| helper / owner | βοηθός / ιδιοκτήτης | |
| invite | πρόσκληση | |
| start options | επιλογές εκκίνησης | |
| tick rate | tick rate | |
| bot brain | εγκέφαλος των bots | |
| crash | crash (κράσαρε in chat-like text; UI: "κατέρρευσε" / "crash") | |
| fast downloads / mirror | γρήγορες λήψεις (FastDL) / mirror | |
| webhook / link / unlink | webhook / σύνδεση / αποσύνδεση | |
| Daily restart | Καθημερινή επανεκκίνηση | |
| chat log / swear filter | ιστορικό chat / φίλτρο βωμολοχιών | |
| claim / unclaim | διεκδίκηση / αποδέσμευση | |
| supporter | υποστηρικτής | VIP υποστηρικτή |
| reserved slot | δεσμευμένη θέση | |
| Grappling hook / Double jump | Γάντζος / Διπλό άλμα | |
| rank | rank / κατάταξη | "Στατιστικά και ranks" |
| activity log lines | 3rd-person aorist | "Ξεκίνησε τον server" |
| delay (HLTV) / broadcast | καθυστέρηση / μετάδοση | |
| Cloudflare / provider UI names | kept in English | Zero Trust, Tunnels, droplet, instance |

## Map editor and tools

| English | el | Notes |
|---|---|---|
| pick / selection | επιλέγω / επιλογή | |
| point entity / brush entity | point entity / brush entity | world brushes = brushes του κόσμου |
| key / value (entity) | key / τιμή | keyboard key = πλήκτρο |
| compile / playtest / publish | Μεταγλώττιση / Δοκιμή / Δημοσίευση | |
| leak / pointfile | leak / pointfile | |
| texture | υφή (texture) | "υφές" |
| vertex / face | κορυφή / έδρα (face) | |
| grid / snap | πλέγμα / κούμπωμα (snap) | |
| hollow / carve / merge | κούφωμα / χάραξη / συγχώνευση | |
| flip / rotate / scale | καθρέφτισμα / περιστροφή / κλιμάκωση | |
| roll / pitch / yaw | roll / pitch / yaw | rotation; sound pitch = τόνος |
| wireframe / textured / flat | συρμάτινο / με υφές / επίπεδο | |
| Top / Front / Side views | Πάνω / Μπροστά / Πλάι | |
| prefab, visgroup, WAD | kept | |
| Map editor / Map doctor / Map simulator / Map viewer | Επεξεργαστής maps / Γιατρός maps / Προσομοιωτής maps / Προβολή maps | |
| area (nav) / link | περιοχή / σύνδεση | |
| hiding spot / cover / heat map | κρυψώνα / κάλυψη / θερμικός χάρτης | |
| Orbit / Fly / Top-down | Τροχιά / Πτήση / Από πάνω | |
| units | μονάδες | |
| Zoom in / out | Μεγέθυνση / Σμίκρυνση | |

## Game Mode Studio

| English | el | Notes |
|---|---|---|
| node / pin / wire / flow | κόμβος / pin / καλώδιο / ροή | |
| canvas | καμβάς | |
| Event Graph | Event Graph (named graph) / γράφος συμβάντων | |
| Function / Pure Function / Macro | Συνάρτηση / Καθαρή συνάρτηση / Macro | |
| variable / struct / enum / array / map (collection) | μεταβλητή / struct / enum / array / map | "Map από {{key}} σε {{type}}" |
| event | συμβάν | |
| Timeline | Γραμμή χρόνου | |
| Custom Event | Προσαρμοσμένο συμβάν | |
| snippet / library | snippet / βιβλιοθήκη | |
| breakpoint / debugger | breakpoint / debugger | |
| Compile / Test run / Playtest | Μεταγλώττιση / Δοκιμαστική εκτέλεση / Δοκιμή | |
| Studio node titles | sentence case; events = noun phrase ("Έναρξη γύρου", "Τέλος γύρου", "Θάνατος παίκτη", "Spawn παίκτη"); actions = noun of action ("Ορισμός ζωής", "Λήψη μεταβλητής", "Δημιουργία πλάσματος"); getters = noun ("Ζωή παίκτη"); questions end with ";" and avoid gendered adjectives ("Ζει;", "Είναι bot;", "Έχει το perk;") | pin, node and choice names in help quoted «…» |
| Then / True / False | Μετά / Ναι / Όχι | |

## Community, creatures, spray, bot people

| English | el | Notes |
|---|---|---|
| creation / entry | δημιουργία / καταχώριση | |
| publish / unlist | δημοσίευση / απόσυρση από τη λίστα | |
| badge | σήμα | |
| creature / NPC | πλάσμα / NPC | HL names kept (headcrab...) |
| wave / boss | κύμα / boss | |
| design / layer / sticker | σχέδιο / στρώση / sticker | spray maker |
| trait / weight | χαρακτηριστικό / βάρος | |

## In game (loner_gr.txt)

| English | el | Notes |
|---|---|---|
| On / Off (values) | Ενεργό / Ανενεργό | Yes / No = Ναι / Όχι |
| seconds | `5 s`, `0,5 s` | |
| USE key | USE | "κράτα USE" |
| Jailbreak: prisoner / guard / warden / rebel | φυλακισμένος / φύλακας / Simon / επαναστάτης | freeday, freekill, LR (`/lr`), warday kept |
| wave / armory / turret / perk | κύμα / οπλοστάσιο / πυργίσκος (turret) / perk | |
| down / out | πεσμένος → "ΚΑΤΩ" / εκτός | revive = σήκωμα |
| loot / crate / squad / zone | loot / κιβώτιο / ομάδα (squad) / ζώνη | Solo, Duo, Squad |
| rarity | Κοινό, Ασυνήθιστο, Σπάνιο, Επικό, Θρυλικό | |
| compass | Β, ΒΑ, Α, ΝΑ, Ν, ΝΔ, Δ, ΒΔ | |
| race place | `%dη` | lap = γύρος (πίστας), checkpoint kept |

## Bot styles and modes

Mode names: worldwide names stay (Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf,
Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero,
Battle Royale, Scoutz & Knivez). Descriptive names are translated: Κλασικό (Classic), Free
for all (FFA, what Greek servers call it), Gun Game (Ομάδες) / Gun Game (Solo), Match (5v5),
Αρένα μαχαιριών, Μόνο πιστόλια, Μόνο Deagle, Μόνο AWP, Πόλεμος χειροβομβίδων, Διασκέδαση
(Fun), Αγώνες ταχύτητας (Racing), Τελευταία άμυνα (Last Stand), Κρυφτό (Hide and Seek),
Duos / Squads in Battle Royale.

## Feature names

Στούντιο modes (Game Mode Studio) · Στούντιο (short) · Στούντιο πλασμάτων · Στούντιο
plugins · Μενού modes (in game) · Εργαλεία · Προβολή maps · Δημιουργός ραντάρ · Δημιουργός
spray · Διόρθωση nav · **Callouts** (kept) · Στόχαστρο και config · **Replay** (kept) ·
**demo / demos** (kept) · Γραμμή χρόνου · Προσαρμοσμένο συμβάν · Κοινότητα · Πρόσθετα ·
Προρρυθμίσεις · κιτ · Σήματα.

Kept in English, and why: Greek CS players say "callouts", "replay" and "demo" (τα demos,
"δες το demo") in Latin script; the Greek alternatives (αναφορές θέσεων,
επανάληψη, επίδειξη) read like a manual or mean something else. "Mode",
"map", "bot", "server", "plugin" and "mod" stay Latin for the same reason. Everything else
is Greek.

## Setting option labels (game file GMS_*, quoted in rules notes)

Fixed = Σταθερό, Fill server = Γέμισμα server, Per human = Ανά άνθρωπο, Minimal = Ελάχιστο,
Radio = Radio, None = Κανένα, Remove = Αφαίρεση, Players vote = Ψηφίζουν οι παίκτες, Next on
the list = Επόμενο στη λίστα, Random from the list = Τυχαίο από τη λίστα, Toxic = Τοξικό,
Friendly = Φιλικό, Plain (personality) = Απλή, Closet / Mixed / Rage = Κρυφό / Μικτό / Rage,
Mostly = Σχεδόν πάντα, Always = Πάντα, Their own way = Με τον τρόπο τους, Random (spawns) =
Τυχαία, "Bots can be rude" = «Τα bots μπορεί να είναι αγενή», "Spawn protection" = «Προστασία
spawn», "Hackers" = «Hackers», "How blatant" = «Πόσο φανερά», "Welcome screen" = «Οθόνη
καλωσορίσματος», "Bots answer you" = «Τα bots σού απαντούν», "Every mode" = «Όλα τα modes»,
Bot chatter = Φωνές bots, Normal = Κανονικό.

## Bot styles

Αυθεντικό (Original), Lobby αρχαρίων, Pub server, Μικτό lobby, LAN party, Matchmaking,
Παλιοσειρά (Old-timers), Βετεράνοι, Συγκεντρωμένοι (Locked in), Θεοί (Gods), Hackers.
Bot people archetypes: Greek slang nicknames, CS slang kept (Lurker, Camper, Tryhard, Rager,
Rage quitter, Backseat gamer, Coach, Leetspeak, AWP whore); trait values are neuter
adjectives agreeing with "το bot" (Χαλαρό, Φλύαρο, Ψυχρό, Ζεστό).

## Terms settled while translating (merged from the helpers' notes, 2026-12-05)

- Game names: {{game}} is always Counter-Strike 1.6 or Condition Zero, which Greek treats as neuter brand names (το Counter-Strike, του Condition Zero); the article goes on the implied noun, the name itself is never declined. Servers, maps and modes get a noun in front: «ο server {{name}}», «το map {{map}}», «το mode {{mode}}»; people get a colon form («Admin πλέον: {{name}}»).
- face: έδρα in backend messages (server.json, common), kept as "face" in the map editor where it sits beside brush/entity/key.
- Bot style names identical in app and game file (GMS_GM_BOTSTYLE_V).

- component (gm_components) = component (το component, τα components)
- creature = πλάσμα; projectile = βλήμα; barricade = οδόφραγμα; crate = κιβώτιο; supply drop = εφόδια (ρίψη εφοδίων)
- extraction = διαφυγή; zone stage = στάδιο ζώνης; turret = πυργίσκος; tier = βαθμίδα
- timer = χρονόμετρο; vector = διάνυσμα; marker (map marker) = δείκτης; objective marker = δείκτης στόχου
- Trigger Volume = trigger volume; transform = transform; prop = prop
- knocked down / downed = κάτω / πεσμένος (avoid agreement: "περιμένει σήκωμα"); revive/get up = σήκωμα, σηκώνω
- flow pin "Then" = Μετά; "Goes on when it's done." = Συνεχίζει όταν τελειώσει.
- Runs when = Εκτελείται όταν; node help names nodes/pins in «…» with the Greek title
- Action titles: Ορισμός X / Λήψη X / Αφαίρεση X / Δημιουργία X; Give X = Δώσε X; event/action title collisions -> action as imperative (Τερμάτισε τον γύρο, Άνοιξε κιβώτιο, Ξεκίνα κύμα)
- Yes/No (type) = Ναι/Όχι; Anything = Οτιδήποτε; Flow = Ροή
- Runs X = Εκτελεί το «X»; Runs when ... = Εκτελείται όταν ...; Optional = Προαιρετικό; Needs a wire = Χρειάζεται καλώδιο
- Leave it empty to use the setting = Άφησέ το κενό για να ισχύει η ρύθμιση
- A wire into the pin of the same name is used instead = Αν συνδέσεις καλώδιο στο pin με το ίδιο όνομα, χρησιμοποιείται εκείνο
- Pick one: = Διάλεξε:; A number from X to Y = Αριθμός από X έως Y
- Casting = Casting (kept); handle = handle; index (array) = index; key (data table / map) = κλειδί; keys (entity key=value) = keys
- Details (panel) = «Λεπτομέρειες»; My mode = «Το mode μου»; Limits (settings group) = «Όρια» (setting names inside kept English: Player Command uses a second, Top Players places, Loop sounds at once, Trigger volumes at once)
- cooldown = cooldown; bind = bind (κάνω bind); semiclip = semiclip; tracer = tracer; decal = decal; prop = prop; sprite = sprite
- Timeline curve names (Linear, Constant, Ease In/Out, Custom, Auto tangents) kept English in node help
- radio / announcer lines kept English; "Announcer:" = «Εκφωνητής:»
- downed = πεσμένος (avoid agreement in labels: «Κάτω», «Περιμένει σήκωμα;»)
- overview (map overview) = το overview (feature: Δημιουργός ραντάρ); roof = στέγη; outline walls = Περίγραμμα τοίχων
- brush (Callouts paint tool) = πινέλο; paint / erase / pick = Βάψιμο / Σβήσιμο / Επιλογή; place (callout) = τοποθεσία; floor (story) = όροφος
- texture = υφή; skin = skin; look (model skin count) = εμφάνιση; bones = οστά; wireframe = Συρμάτινο; props = Props
- track (music) = κομμάτι; announcer = εκφωνητής; take (recording) = ηχογράφηση; sound pack = πακέτο ήχων; round-end music = μουσική τέλους γύρου
- coding agent / AI agent = πράκτορας AI (Claude Code etc. "coding agents" kept); bridge = γέφυρα; setup (agent config) = setup
- Replay "dead" tag = εκτός; "{{killer}} killed {{victim}}" = "{{killer}} σκότωσε: {{victim}}" (no article agreement)
- Show in {{FOLDER}} = "Εμφάνιση σε {{FOLDER}}", theFolder = φάκελο
- studio/nodes: all "X· y" joiners replaced by ". Y" (or ", " inside parentheses)
- Content browser = Εξερευνητής περιεχομένου; Content drawer = Συρτάρι περιεχομένου; Mine = Δικά μου; Downloaded = Ληφθέντα
- Budget (panel) = Όρια; Checks = Έλεγχοι (Πρόβλημα / Προειδοποίηση / Σημείωση)
- Inspect / Outline / History (panels) = Επιθεώρηση / Διάρθρωση / Ιστορικό
- compiler = μεταγλωττιστής (maps)
- set off / Sets off / Set off by = ενεργοποιώ / Ενεργοποιεί / Ενεργοποιείται από
- face = face (το face, τα faces), kept like brush/entity
- key (entity) = key (το key, τα keys)
- Frame (camera verb) = Πλαισίωση
- dock / float = πρόσδεση / αιώρηση
- Cordon = Cordon (kept); seal = σφράγισμα (σφράγισμα ουρανού / μαύρο σφράγισμα)
- component / marker = component / marker (kept); mode kit = κιτ mode(s)
- Tool names: Επιλογή, Μετακίνηση, Περιστροφή, Κλίμακα, Κορυφή, Κουτί, Κοπή, Entity, Υφή, Μέτρηση, Hint
- tie to entity / move to world = Δέσιμο σε entity / Μεταφορά στον κόσμο; Ungroup = Κατάργηση ομάδας
- texture lock / scale lock = κλείδωμα υφής / κλείδωμα κλίμακας; across / down = οριζόντια / κάθετα; Justify = Στοίχιση
- shear = shear (not στρέβλωση); extrude = εξώθηση; nudge = μικρή μετακίνηση
- pan / orbit / zoom = μετατόπιση / τροχιά / ζουμ; right-drag = δεξί σύρσιμο; scroll = ροδέλα
- remix = remix (το remix)
- Collision (render mode) = Σύγκρουση; Wireframe = Συρμάτινο
- on/off in menu toggles = ναι / όχι
- Starter prefabs = Αρχικά prefabs; Made by me = Δικά μου
- marker (map marker, kit marker) = δείκτης (δείκτης map, Δείκτες) — aligned with h1 nodes
- My mode = Το mode μου; My library = Η βιβλιοθήκη μου; Starter library = Αρχική βιβλιοθήκη
- Make it mine = Κάν' το δικό μου; Blank mode = Κενό mode; Example modes = Modes-παραδείγματα
- Quick check / Full check = Γρήγορος έλεγχος / Πλήρης έλεγχος; Test run = Δοκιμαστική εκτέλεση
- bookmark (canvas view) = σελιδοδείκτης; reroute point = σημείο εκτροπής; comment = σχόλιο
- Promote to (Local) Variable = Μετατροπή σε (τοπική) μεταβλητή; Collapse to Function = Σύμπτυξη σε Συνάρτηση
- Context Sensitive = Ανάλογα με το πλαίσιο; break (a wire/link) = αποσύνδεση
- data table = πίνακας δεδομένων; key column = στήλη κλειδιού; track (Timeline) = κανάλι; key (keyframe) = keyframe; tangent = εφαπτόμενη; interpolation = παρεμβολή
- Details (panel) = Λεπτομέρειες; Game settings (inspector) = Ρυθμίσεις mode; map advice = Συμβουλές για maps; map makers = mappers
- example mode names (Infection, Gun Game Lite, King of the Hill, One in the Chamber, Juggernaut, The Quest Giver, Rifle Reward) kept; Last Stand = Τελευταία άμυνα
- Bot people (tool) = Άτομα bots; Map simulator = Προσομοιωτής maps; Textures & models = Υφές και μοντέλα; tool groups (renamed in 1.2, the new ones not translated yet): Studios, Test & fix, Map extras, Watch, Customize, Share = Κοινή χρήση
- hint kinds: Σημείο camp, Σημείο sniper, Σημείο άμυνας, Κουμπί, Άλμα, Σκύψιμο, Ζώνη αποφυγής, Προτιμώμενη διαδρομή
- focus mode = λειτουργία εστίασης; History & restore = Ιστορικό και επαναφορά
- reach check = έλεγχος προσβασιμότητας; one way / both ways = μίας κατεύθυνσης / και προς τις δύο κατευθύνσεις; drop = πτώση
- bot knowledge = γνώση των bots; place (callout area name) = μέρος; beam / ledge = δοκάρι / προεξοχή; Precise = Ακρίβεια; Start over = Από την αρχή
- Game Mode Menu (in game) = Μενού modes
- warden = Simon ("Simon: name"); Simon Says = Ο Simon λέει; red light green light = Κόκκινο φως, πράσινο φως
- kill on sight = kill on sight / KOS (kept, JB slang)
- duels: shot for shot = Βολή για βολή; gun toss = Πέταγμα όπλου; dodgeball = Μήλα (HE); Russian roulette = Ρωσική ρουλέτα; race = Αγώνας δρόμου
- hide and seek (day) = Κρυφτό / Μέρα κρυφτού
- extraction = διαφυγή; meeting (vote-out) = σύσκεψη; mystery box = μυστήριο κουτί; upgrade bench = πάγκος αναβάθμισης
- perks: Αντοχή, Γρήγορα χέρια, Διπλή βολή, Γρήγορο σήκωμα, Ελαφριά πόδια (tags ΑΝΤ ΓΧ ΔΒ ΓΣ ΕΠ)
- power-ups: Πλήρης ανεφοδιασμός, Διπλά λεφτά, One-hit kills, Αεροπορική επιδρομή
- healing: Επίδεσμος, Φαρμακείο, Ενεργειακό ποτό; vest = γιλέκο
- shopkeeper = πωλητής; shop = μαγαζί; supply drop = ρίψη εφοδίων
- point (capture) = σημείο; contested = υπό αμφισβήτηση
- dead tag in player list = ", εκτός"
- RC_PLACE = %dη (θέση); race standings "%s: τερματισμός, 1η θέση"
- bot styles: see "Bot styles" above (Αυθεντικό … Συγκεντρωμένοι, Θεοί, Hackers)
- Couldn't X = Δεν ήταν δυνατή η/το <noun> (...); didn't compile = Απέτυχε η μεταγλώττιση
- hidden server = κρυφός server; bot brain = εγκέφαλος των bots; knowledge (map) = γνώση map
- face = έδρα; corner (vertex) = κορυφή; texture = υφή; shear = shear; cordon box kept
- caps.what.* ({{what}}) used as "Υπέρβαση μεγέθους ({{what}})" to avoid gender agreement
- creature tier = βαθμίδα; enraged = έξαλλο / έξαλλη κατάσταση; stand-in = αναπληρωματικό (μοντέλο); wave mix = μείγμα; weight = βάρος
- creature templates: Ζόμπι, Δρομέας, Θηρίο (Brute), Δολοφόνος (Assassin), Στρατιώτης, Μίνι πυργίσκος; HL names kept (Headcrab, Gonarch, Snark, Vortigaunt, Hound, Spitter)
- spray: design = σχέδιο, layer = στρώση, lettering = Γράμματα, words = Κείμενο, full color / one color = Όλα τα χρώματα / Ένα χρώμα, YOUR TAG = ΤΟ TAG ΣΟΥ
- Teach bots = Μάθε στα bots; Get more = «Βρες κι άλλα»; My plugins = «Τα plugins μου»; Plugin Studio = Στούντιο plugins
- Security and health panel = «Ασφάλεια και υγεία»; Overview > Maintenance = «Επισκόπηση › Συντήρηση»
- radio = Ραδιόφωνο; station = σταθμός; Quick actions = Γρήγορες ενέργειες
- Map simulator (health): bot-minute = bot-λεπτό; simulation = προσομοίωση; run = εκτέλεση; hurt area / crusher = ζώνη ζημιάς / συνθλίπτης; choke points = σημεία συμφόρησης; Worth a look = Αξίζει μια ματιά
- Map doctor: safe fix = ασφαλής διόρθωση; Fix all safe = Διόρθωση όλων των ασφαλών; download list (.res) = λίστα λήψεων (.res); Teach bots this map = Εκμάθηση του map στα bots; overview kept (overview (ραντάρ))
- admins: abilities = ικανότητες; VIP perks = προνόμια VIP; admin powers = δικαιώματα admin; spawn gear = εξοπλισμός spawn; donate link = σύνδεσμος δωρεών; for good = μόνιμα / μόνιμο ban; Unban kept
- moderation: report = αναφορά; handled = διευθετήθηκε; swear filter = φίλτρο βωμολοχιών; Star it out = Με αστεράκια; Don't send it = Να μη σταλεί; Acc. = Ακρ.; claim / unclaim = διεκδίκηση / αποδέσμευση; Loner-Strike roles = Ρόλοι Loner-Strike; applications = αιτήσεις; official server = επίσημος server
- settled by the validation round (2026-12): Duplicate = Διπλότυπο (one word everywhere, also
  "Διπλότυπο στη θέση του"; never Διπλασιασμός = doubling); Docs = Τεκμηρίωση, Guides = Οδηγοί;
  Latency (column) = Ping; shared with you = μοιρασμένος μαζί σου (not κοινόχρηστος μαζί σου);
  anyway = παρ' όλα αυτά; Website (server tab) = «Ιστότοπος, λήψεις και Discord»; install
  record = καταγραφή εγκατάστασης; My plugins after a preposition = στον φάκελο «Τα plugins μου»;
  rifle = rifle in settings and descriptions, τουφέκια for pictures; sniper rifles = τα sniper;
  zombie in prose = ζόμπι (type ids such as "zombie 10" stay); Expert stays Expert; Zoom = Ζουμ;
  Kill all = Σκότωσέ τα όλα; Heal me / Respawn me = Γέμισε τη ζωή μου / Κάνε μου respawn;
  editable source = επεξεργάσιμη πηγή; screenshot = στιγμιότυπο everywhere
- Studio nodes, settled per pin (short labels are not shared across nodes): sound Volume =
  Ένταση (Volume only for trigger volumes), rotation Pitch = Pitch (sound pitch = Τόνος); dot
  product = Εσωτερικό γινόμενο; array item = Στοιχείο; Do = Ενέργεια (Πράξη only for math
  operators); keyboard key = Πλήκτρο; Killer / Caller kept; count of living = Ζωντανοί / Ζωντανά;
  Done (yes/no) = Έγινε; push Strength = Δύναμη; beam = δέσμη (ακτίνα = radius); loot container
  = κιβώτιο loot; medkit = Φαρμακείο; picked up = μάζεμα (σήκωμα = revive); Hit (yes/no) =
  Χτύπησε κάτι, Hit (entity) = Τι χτύπησε; Lit by = Φωτιά από; Attack (fire) = Επίθεση (βολή)
- editor: Tops / Bottoms (line up) = Πάνω άκρες / Κάτω άκρες (κορυφή is the vertex); In / From
  (content details) = Φάκελος / Προέλευση

## Studio checks, compiler notes, recovery (2026-12)

- recovery copy / draft = αντίγραφο ανάκτησης / πρόχειρο; Recover / Discard = Ανάκτηση / Απόρριψη (busy «Γίνεται ανάκτηση…»)
- Quit guard: Έξοδος / Επανεκκίνηση / Ενημέρωση χωρίς αποθήκευση; Don't save = Χωρίς αποθήκευση
- Plugin Studio compiler notes: «ο compiler» (Latin, as plugins.json), include, tag, array, forward, native, public, const, deprecated kept; expression = έκφραση, statement = εντολή, indentation = εσοχή, declaration = δήλωση
- Studio checks: {{node}}, {{label}}, {{pin}} always in «…» with a neuter article in front («Το «X» χρειάζεται…»); inner quotes inside «…» are “…”; counts with no plural key in colon form («κόμβους: {{count}}»)
- run-time error = σφάλμα εκτέλεσης; stock maps = βασικά maps; orphaned = ορφανό; crashed = κράσαρε

## 2.0 terms

Settled 2026-12-22 for the 2.0 pass (from terms-2.0.md). Use these everywhere (tabs, sentences,
server.json, loner_gr.txt). Translators: add one line per newly settled term.

- Career → **Career** (name, Latin, never declined, neuter: «το Career», «στο Career», «Νέο Career»); where grammar needs a noun: «η λειτουργία Career», «Ρυθμίσεις Career»; Careers (list) → «Τα Career σου»
- Home / Week / Team / League / Web (career tabs) → **Αρχική / Εβδομάδα / Ομάδα / Πρωτάθλημα / Web**
- Locker room → **Αποδυτήρια** (page name, capitalised: «στα Αποδυτήρια»); Locker room memory → **«Μνήμη Αποδυτηρίων»** (one fixed label)
- Living world → **Ζωντανός κόσμος** (Focused / Lively / Full → Λιτός / Ζωηρός / Πλήρης); Custom world → **Δικός σου κόσμος**
- clan → **clan** (το clan, τα clans; never κλαμπ/συντεχνία); clan tag → **tag**; clan fund → **ταμείο του clan** (short «Ταμείο»), chip in → «βάζω λεφτά στο ταμείο»
- night → **βραδιά** (match night = βραδιά αγώνα; rest night = βραδιά ξεκούρασης; off-night = **βραδιά προπόνησης**, never ξεκούραση); week → εβδομάδα (match week = εβδομάδα αγώνα)
- Play it / Watch / Let bots play → **Παίξ' το / Δες το / Άσ' το στα bots** (one exact label each, also when quoted); Play (night start) → «Παίξε»; hidden server → κρυφός server
- Match simulation → **Προσομοίωση αγώνων** (Quick / Light / Balanced / Full → Γρήγορη / Ελαφριά / Ισορροπημένη / Πλήρης)
- Tryouts → **Δοκιμαστικά**; Transfers → **Μεταγραφές**; roster → **roster** (το roster); roster lock → κλείδωμα roster; ringer → **ringer** (για μία βραδιά); bench → **πάγκος** (ο παίκτης: «στον πάγκο»)
- Captain / Coach → **Αρχηγός / Προπονητής**; caller / IGL → **caller / IGL**; Entry, AWPer, Lurker, Support, Anchor kept
- Tonight's five / the five → **η πεντάδα** («Η αποψινή πεντάδα»), never a grenade lineup; a grenade lineup = **lineup** (μια ρίψη, «η ρίψη»)
- morale / form / nerve / tired → **ηθικό / φόρμα / ψυχραιμία / κούραση**; Played together (chemistry) → **Χημεία**; Scrim reputation → **Φήμη στα scrims**
- rival → **αντίζηλος**; Rival skill → **Επίπεδο αντιπάλων** (Gentle / Normal / Steep → Ήπιο / Κανονικό / Απότομο)
- Consequences → **Συνέπειες** (Relaxed / Standard / Hardcore → Χαλαρό / Κανονικό / Hardcore); Pace → **Ρυθμός** (Your own pace / Real time → Δικός σου ρυθμός / Πραγματικός χρόνος)
- playoffs / semifinal / final / table → **playoffs / ημιτελικός / τελικός / βαθμολογία**; cup → κύπελλο; Weekend cup → Κύπελλο Σαββατοκύριακου; Regional cups → Περιφερειακά κύπελλα; Open/Main/Premier/Invite kept
- Hall of Fame / Legacy / finale → **Hall of Fame / Κληρονομιά / φινάλε**; Trophy cabinet → **Τροπαιοθήκη**; Scoreboards → **Πίνακες σκορ**; Graveyard → **Νεκροταφείο**
- Gear → **Εξοπλισμός**; Away → **Απουσίες**; Make a player → **Φτιάξε παίκτη**; Co-op / officer → **Co-op / υπαρχηγός**
- Practice → **Προπόνηση**; Drills → Ασκήσεις; Dry run → **Πρόβα**; Practice match → **Αγώνας προπόνησης**; sparring clan → clan για sparring; Tactics → **Τακτικές**; plan → **πλάνο**; Playbook kept; Plan trail → **Ίχνος πλάνου**; Quick play → **Γρήγορο παιχνίδι**; Match reviews → **Αναλύσεις αγώνων**, the coach → ο προπονητής
- Overlay → **overlay** (το overlay); In-game menu → **Μενού στο παιχνίδι**; borderless window → παράθυρο χωρίς περίγραμμα; share card → κάρτα κοινοποίησης
- knockback (push) → **σπρώξιμο** / recoil (kick) → **ανάκρουση** (never the same word)
- IRC system lines, one format each (lowercase, full τόνοι; the code adds the author / "*"): topic change → «άλλαξε το topic: …» (bare "topic: …" → «topic: …»); nick change → «{{old}} άλλαξε nick σε {{new}}»; away → «{{name}} έβαλε away: «…»»; quit → «{{name}} έκανε quit («…»)»; part → «{{name}} βγήκε από το #κανάλι»; [league] admin lines formal (no slang, still εσύ/εσείς to a clan: «εσείς»)
- Bot voices → **Μικρόφωνο bots** («Φωνές bots» is already Bot chatter, GMS_BOT_CHATTER); Bots talk on the mic → «Τα bots μιλούν στο μικρόφωνο»; voice pack → **πακέτο φωνών**; voice model → **μοντέλο φωνής**; live lines → **ζωντανές ατάκες**; pack lines → ατάκες του πακέτου; Talk vs type → **«Μιλούν ή γράφουν»** (Talk / Type → Μιλούν / Γράφουν)
- Mic spammers → **Mic spammers** (kept); Soundboard → Soundboard; Men and women → **Άντρες και γυναίκες**; Memory (Bots tab) → **Μνήμη**; Bots remember you → «Τα bots σε θυμούνται»; Bot memory (page) → Μνήμη bots
- Bot friends → **Φίλοι bots**; Always bring → «Πάντα μαζί»; People page (Bot people) → «Άτομα bots»; Bot chat (tool) → **Chat bots**; Understanding what you ask (order files) → «Κατανόηση όσων ζητάς», tiers Small / Big kept English like misc:voiceChoice
- stats: Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → **Σημάδι / Αντανακλαστικά / Ψυχραιμία / Ομαδικότητα / Utility / Επιθετικότητα**
- Weapon Studio / Class Studio / Skin Studio → **Στούντιο όπλων / Στούντιο κλάσεων / Στούντιο skins** (pattern of Στούντιο πλασμάτων)
- Weapon Studio words (app-06): custom weapons → **custom όπλα**; base weapon → **όπλο βάσης** ("Works like" → «Λειτουργεί όπως», Automatic → «Αυτόματο»); weapon / item → όπλο / αντικείμενο; power / ability → **δύναμη / ικανότητα**; test range → πεδίο δοκιμών; projectile → βλήμα; split child → θραύσμα, Part only → «Μόνο ως κομμάτι»; clip / spare ammo → γεμιστήρας / εφεδρικές σφαίρες; reload → reload («Χρόνος reload»); spread → spread; pellets → σκάγια; draw (weapon) → τράβηγμα; logic graph → γράφος λογικής, Weapon logic → Λογική όπλου
- Fire / Alt fire (weapon triggers) → **Βολή / Alt fire** (Alt fire kept English); fire modes Semi / Auto / Burst / Pump / Bolt kept; Reload key → Πλήκτρο reload
- Weapon powers (bh.*): Teleport Τηλεμεταφορά · Knockback **Σπρώξιμο** · Self boost Ώθηση εαυτού · Pull Έλξη · Grapple Γάντζωμα · Let go Απελευθέρωση · Freeze Πάγωμα · Slow Επιβράδυνση · Burn Κάψιμο · Poison Δηλητήριο · Heal Θεραπεία · Lifesteal / Homing / Telefrag / Dash / Jetpack kept · Become a mine Γίνεται νάρκη · Detonate Πυροδότηση · Gravity Βαρύτητα · Shield Ασπίδα · Spawn a creature Spawn πλάσματος · Charge up Φόρτιση · Switch mode Αλλαγή λειτουργίας · Steal ammo Κλοπή σφαιρών · Mark Σημάδεμα · Launch projectiles Εκτόξευση βλημάτων · Invisible Αορατότητα · Damage power-up Power-up ζημιάς · Double jump Διπλό άλμα · Wall climb Σκαρφάλωμα σε τοίχο · Aura Αύρα · Scream Κραυγή
- Custom-weapon event node titles (for the nodes translator; distinct from shipped Weapon Fired = «Πυροβολισμός»): On Weapon Fire → **«Βολή όπλου»**, On Weapon Hit → **«Χτύπημα όπλου»**, On Projectile Land → **«Προσγείωση βλήματος»**; Set Class → «Ορισμός κλάσης»; Format Text = shipped «Μορφοποίηση κειμένου»
- Game option labels quoted in app-06 (for the game translator): GMS_LST_SHOP_SCALE "Shop prices" → **«Τιμές μαγαζιού»**; GMS_BOT_LS_PLANS "Bots use tactics" → **«Τα bots χρησιμοποιούν τακτικές»**; GMS_GMDM_GUNS = shipped «Μενού όπλων»
- Skin Studio: slots First person / In hands / On the ground / Player model → Πρώτο πρόσωπο / Στα χέρια / Στο έδαφος / Μοντέλο παίκτη; recolor modes Tint / Hue / Color → **Χρωματισμός / Απόχρωση / Χρώμα** (recolor = βάψιμο); sticker → sticker
- Tactics: group (of bots) → **group** (το group, τα groups; ομάδα stays the team); stop → στάση; spot (post-plant) → θέση; Saved throws → **Αποθηκευμένες ρίψεις**; Buy anyway → Force buy; Save (buy) → Save
- Tool groups: Studios / Test & fix / Map extras / Watch / Customize → Στούντιο / Δοκιμή και διόρθωση / Extra για maps / Παρακολούθηση / Εξατομίκευση; Export for any server → «Εξαγωγή για οποιονδήποτε server»; Chat commands (server) → Εντολές chat
- Share (button) → **Κοινοποίηση**; squad (your friends on a share card) → παρέα; poaching → κλέψιμο παικτών; rival trash talk → κράξιμο
- app-03 (career home/guide/help, chatlines, classes, coach, co-op, downloads): off-season → **νεκρή περίοδος**; transfer window → μεταγραφική περίοδος; league report → αναφορά πρωταθλήματος; Scout them / Scouting (step, tab) → **Scouting**; Get ready (button) → «Ετοιμάσου»; Next › (guide) → «Επόμενο ›»
- Bot chat page words: line → **ατάκα** (as shipped bots.json); section → ενότητα; condition → συνθήκη; flag → σημαία (σηκώνει τη σημαία); thread → συνέχεια; "it" (the bot) → neuter «το bot» forms; the other person ({other}) → «το άλλο άτομο» (never τον/την); turn off / on (a shipped line) → Κλείσιμο / Άνοιγμα (κλειστή ατάκα)
- Class Studio: class → **κλάση**; ability menu → μενού ικανοτήτων; stock / normal player → κανονικός παίκτης; effective health → πραγματική αντοχή; trigger → trigger; cooldown kept; "Pushed by hits" → «Σπρώξιμο από χτυπήματα»
- coach (Match reviews): review → **ανάλυση**; buys full / save / force / pistol → full / eco / force / πιστόλια; "traded / not traded" → με trade / χωρίς trade; half-time tags → Δουλεύει / Σας κοστίζει / Επόμενο ημίχρονο
- co-op: Clans you play in → **«Clans που παίζεις»**; Join a friend's clan → **«Μπες σε clan φίλου»**; {{host}}'s career → «Career φίλου: {{host}}»; league table heads P W L +/- → Αγ Ν Η +/-; Hall of Fame kept
- Downloads & features → **«Λήψεις και λειτουργίες»**; AI & voice (tab) → **«AI και φωνή»**; speech model → μοντέλο ομιλίας; order model → μοντέλο εντολών; Talk to the bots → **«Μίλα στα bots»**; written line → γραμμένη ατάκα; phrase matcher → αναγνώριση φράσεων; AI tiers Light / Full → Ελαφρύ / Πλήρες
- Practice drill → **άσκηση** (Build a drill → «Φτιάξε άσκηση»); Steam Deck: Game Mode → Λειτουργία παιχνιδιού (Game Mode), Edit Layout → «Επεξεργασία διάταξης» (Edit Layout)
- app-04 (editor, editorParity, getMore, health, insights): invalid solid → **μη έγκυρο solid** (τα μη έγκυρα solids); Triangulate → **Τριγωνοποίηση**; Terrain tool → **Έδαφος** (Create / Sculpt / Paint → Δημιουργία / Σμίλευση / Βάψιμο; Raise / Lower / Flatten / Smooth / Noise / Walkable → Ανύψωση / Χαμήλωμα / Ισοπέδωση / Εξομάλυνση / Θόρυβος / Βατό; paint brush → πινέλο; Falloff → Εξασθένηση; Resample → «Νέο πλέγμα»); Ramp tool → **Ράμπα** / ράμπα surf; Decal tool → Decal; texture lights → **Φώτα από υφές**; Sky box kept; compile profile → **προφίλ μεταγλώττισης**, switch → διακόπτης; path corners → γωνίες διαδρομής; Background pictures → Εικόνες φόντου
- Quick bot test → **Γρήγορο τεστ με bots**; Timings → **Χρόνοι**; hot spot → καυτό σημείο; stuck spot → σημείο κολλήματος; Weapon test → **Δοκιμή όπλου**; Test plans → Δοκιμή πλάνων; Time to kill → Χρόνος για kill; Win share → Ποσοστό νικών; Get maps & more → **«Βρες maps κι άλλα»** (as servers:tabs.getMore); Library (hub) → **Βιβλιοθήκη**
- lockerroom: rivalry / heat → **κόντρα** («η κόντρα ανάβει / κρυώνει»); fx.someone ("They") → «Το μέλος»; clan names in UI → «το clan {{vs}}»; IRC part with a reason → «{{name}} βγήκε από το #κανάλι («…»)»; literal "* [league] …" action lines formal like [{{league}}] ones; chat lines lowercase with τόνοι (as the lockerroom second half)
- app-01 (career league/rivals/cups): GRUDGE / Grudge → **ΒΕΝΤΕΤΑ / Βεντέτα** (rivalry stays κόντρα; Bad blood → Έχθρα); DERBY / Derby → **ΝΤΕΡΜΠΙ / Ντέρμπι**; division → **κατηγορία** («στην κατηγορία {{division}}»); cheating claim → κατηγορία για cheats (verdicts Αθώωση / Δεν αποδείχτηκε / Ενοχή); reputation → φήμη (Shady / Unknown / Respected / Famous → Ύποπτη / Άγνωστη / Σεβαστή / Διάσημη); Regional cups field → συμμετοχές; quarterfinal / third-place game → προημιτελικός / μικρός τελικός; strike (map veto) → διαγραφή; IRC join → «{{name}} μπήκε»
- app-02 (career middle): Swap… (five / roster) → **«Αλλαγή…»** (as coop:tonight.swap); Crest & tag → **«Έμβλημα και tag»**; derby → **ντέρμπι**; Grudge → **Βεντέτα** (rematch → ρεβάνς); round in UI → **γύρος** (chat keeps «round»); Careers page → «σελίδα Career», Back to Careers → «‹ Πίσω στα Career σου»; forms on fire / steady / a bit cold → φωτιά / σταθερή φόρμα / λίγο πεσμένη φόρμα; Earned (gear) → Κερδισμένο
- (lead 11:25) Get maps & more (the 2.0 nav page, formerly Get more) = «Βρες maps κι άλλα» everywhere it is named, quoted or in a path; the old «Βρες κι άλλα» stays only where the English still says plain Get more.
- app-05 (lockerroom 2nd half, looks, nav, people, practice, range, rules): Get maps (button/link) → **«Λήψη maps»** (shipped servers serverPage.getMaps); Overlay (nav button, Settings › Overlay) → **Overlay** / το overlay, πλήκτρο overlay; Bot memory (page) → «Μνήμη bots»; Looks → **Εμφάνιση** (Photo / Model / Voice → Φωτογραφία / Μοντέλο / Φωνή); Man / Woman → **«Άντρας» / «Γυναίκα»**; Named bots → **Επώνυμα bots** (named bot → επώνυμο bot); kind of person → τύπος ατόμου; regulars → θαμώνες; hobbies → χόμπι (hobby groups Άλλα παιχνίδια / Αθλήματα / Μουσική / Υπολογιστές και ίντερνετ / Τηλεόραση / Ζωή / Κάρτες και επιτραπέζια / Ύπαιθρος / Κατασκευές / Δουλειές / Περίεργα / Δικά σου); mic spam choices By personality / Never / Music / Sound clips → Ανάλογα με την προσωπικότητα / Ποτέ / Μουσική / Ηχητικά; overview (radar) → **ραντάρ** (overview); Practice words: rethrow → νέα ρίψη, path preview → προεπισκόπηση τροχιάς, flash check → έλεγχος flash, session → προπόνηση, sparring side → πλευρά για sparring, your book → «το Playbook σου», era demos → demos της εποχής, Review (practice tab) → Ανασκόπηση, off-night → βραδιά προπόνησης, jump throw kept; test range → πεδίο δοκιμών, stock player → κανονικός παίκτης, units → μονάδες, Hold fire → «Κράτα τη βολή»
- app-05 rules notes quote these game option labels (for the game translator, GMS_*_V, not yet in loner_gr.txt): GMS_BOT_LS_PLANS_V Never|Sometimes|Always → **Ποτέ|Μερικές φορές|Πάντα**; GMS_GM_BOTVOICE_TALK_V Always type|Mostly type|Some talk|Like a pub|Mostly talk|Always talk → **Πάντα γράφουν|Κυρίως γράφουν|Μιλούν λίγο|Σαν pub|Κυρίως μιλούν|Πάντα μιλούν**; GMS_GM_MICSPAM_BOTS_V Rare|Some|Lots → **Λίγα|Μερικά|Πολλά** (validator 2: answers "how many bots"); GMS_GM_MICSPAM_RATE_V Now and then|Often|Constantly → **Πού και πού|Συχνά|Συνέχεια**; GMS_BB_UNLOCKS_V Classic|Faster|Everything open → **Κλασικό|Πιο γρήγορα|Όλα ανοιχτά**; GMS_SH_SAVEXP_V Saved|This map only → **Αποθηκεύεται|Μόνο σε αυτό το map**; GMS_HNS_REMOVEDOORS_V Removed|Kept → **Αφαιρούνται|Μένουν**; GMS_LST_ALIVE_MAX_V Auto → **Αυτόματο**; GMS_BR_DROPIN_V Drop in from the sky|On the ground → **Πτώση από τον ουρανό|Στο έδαφος**; GMS_LS_AMMO_SCARCE_V Scarce|Normal → **Λίγες|Κανονικές** (GMS_LS_AMMO_SCARCE Ammo → Σφαίρες); GMS_DEATHRUN_LIFESYSTEM_V Off|Earned by kills|Kills and T wins → **Ανενεργό|Από kills|Kills και νίκες T**; GMS_GM_BOTBUILD_PER_BASE_V No limit → **Χωρίς όριο**; GMS_GM_HOSTAGE_AI_V Condition Zero|Classic 1.6 → **Condition Zero|Κλασικό 1.6**; GMS_GM_TRAIL Plan trail → «Ίχνος πλάνου»; GMS_ZP_KNOCKBACK Knockback → **«Knockback»** (as shipped GMS_GM_ZE_KNOCKBACK; prose says σπρώξιμο); quoted as-shipped: «Respawn», «Βήματα», «Οι 8 βασικές», «Classic 4»
- (lead 11:40) Careers list label = «Τα Career σου» (header.switch, menu.careers, rooms.newc.back, coop:back); Back to Careers = «‹ Πίσω στα Career σου»; Open tonight = «Η αποψινή βραδιά»; settings paths always «Ρυθμίσεις › …»; Kind of person = «Τύπος ατόμου» (as people:tabKinds «Τύποι ατόμων»).
- game-01 (in-game Practice, tactics, Career night, Weapon/Class Studio plugins): grenade lineup in game text → **lineup** (το lineup, τα lineups; never η πεντάδα), the throw itself → **ρίψη** (Saved throws «Αποθηκευμένες ρίψεις», rethrow «Νέα ρίψη» / «Ξαναρίξε την τελευταία»); throw styles Stand / Crouch / Run / Jump throw → Όρθια / Σκυφτά / Με τρέξιμο / Jump throw; your part (plan role) → **ο ρόλος σου**; PRAC_*EXEC* side → «…, πλευρά %s»; trail on the floor → **ίχνος**; route (prefire) → διαδρομή; bot spot / bomb spot → σημείο bot / σημείο βόμβας; Kill challenge → Πρόκληση kills; Target drills → Ασκήσεις με στόχους; materials after «Μέσα από» in accusative (ξύλο, μέταλλο, σχάρα, αεραγωγό, πλακάκι, γυαλί, υπολογιστή, χώμα, μπετό)
- game-01: mode groups (Game mode menu) Classic / Deathmatch / Weapon only / Zombies / Survival / Movement / Party / RPG / More modes → Κλασικά / Deathmatch / Μόνο ένα όπλο / Ζόμπι / Επιβίωση / Κίνηση / Πάρτι / RPG / Περισσότερα modes; Career in-game menu lines = career:overlay2.menuLines (Mode παιχνιδιού, Αλλαγή map, Bots: προσθήκη, kick…); LO3 lines kept English (LIVE ON %d, LIVE! LIVE! LIVE!, Good luck, have fun, MATCH POINT), OVERTIME → ΠΑΡΑΤΑΣΗ, CHAMPIONS / WORLD CHAMPIONS → ΠΡΩΤΑΘΛΗΤΕΣ / ΠΑΓΚΟΣΜΙΟΙ ΠΡΩΤΑΘΛΗΤΕΣ; Jailbreak typed orders in JB_SAY_ORDERS: open the cells, freeze, Simon says jump stay English (el.ini has no mapping), follow me / line up as el.ini phrases «ακολουθήστε με», «στη σειρά»; the warden's "go" stays English
- game-01: knockback → **Knockback** only in the game option labels (GMS_ZP_KNOCKBACK, GMS_GM_ZE_KNOCKBACK_DUCK «Knockback σε σκύψιμο», as shipped GMS_GM_ZE_KNOCKBACK); everywhere else (powers, prose) σπρώξιμο; recoil stays ανάκρουση
- nodes-01 (Studio node titles, new in 2.0): Bot Say «Bot: πες στο chat»; custom-weapon events «Βολή όπλου», «Alt fire όπλου», «Χτύπημα όπλου», «Προσγείωση βλήματος», «Άγγιγμα βλήματος», «Αναπήδηση βλήματος», «Reload όπλου», «Τράβηγμα όπλου», «Kill με όπλο», «Χρήση custom αντικειμένου», «Αγορά custom όπλου»; «Custom όπλο που κρατά», «Κρατά custom όπλο;», «Κουβαλά custom όπλο;», «Κατάσχεση custom όπλου» (≠ shipped «Αφαίρεση όπλου»), «Άνοιγμα μενού custom όπλων»; class: «Νέα κλάση παίκτη» (On Class Chosen), «Χρήση ικανότητας» (event) / «Χρησιμοποίησε ικανότητα» (Use Ability), «Ορισμός κλάσης», «Κλάση παίκτη», «Έχει την κλάση;», «Μηδενισμός cooldown ικανότητας», «Άνοιγμα μενού κλάσεων»; powers: «Εφαρμογή δύναμης», «Αφαίρεση δυνάμεων», «Έχει τη δύναμη;» (choices as weapons:bh.*: Damage boost → Power-up ζημιάς, Mark (red glow) → Σημάδεμα (κόκκινη λάμψη), All of them → Όλες); hints: «Κοντινότερο σημείο hint», «Τυχαίο σημείο hint», «Όλα τα σημεία hint» (hint spot → σημείο hint); jail: «Νέος Simon», «Νέα εντολή», «Επανάσταση φυλακισμένου», «Freekill», «Έναρξη / Τέλος last request», «Άνοιγμα κελιών», «Τρέχων Simon», «Είναι επαναστάτης;», «Δώσε εντολή»; race: race → **κούρσα**, racer → οδηγός, lap → γύρος πίστας («Έναρξη κούρσας», «Πέρασμα checkpoint», «Ολοκλήρωση γύρου πίστας», «Τερματισμός στην κούρσα», «Τέλος κούρσας», «Θέση στην κούρσα»); ZE: the escape → **το escape** (≠ extraction διαφυγή: «Άνοιγμα του escape», «Escape ανθρώπου», «Αποτέλεσμα Zombie Escape»), «Πρώτο ζόμπι», «Μόλυνση», «Κουμπί από άνθρωπο», «Είναι ζόμπι;»; pins: muzzle → κάννη, aim (direction) → στόχευση, surface normal → κάθετο, Strength (power) → Ένταση
- game-01 option labels and values (GMS_*, in loner_gr.txt order; app-05 rules notes quote these exactly): Men and women → «Άντρες και γυναίκες» (Μόνο άντρες|Κυρίως άντρες|Λίγες γυναίκες|Μισά μισά|Μόνο γυναίκες); Bots remember you → «Τα bots σε θυμούνται» (Ενεργό|Ανενεργό); Plan trail → «Ίχνος πλάνου» (Ανενεργό|Ενεργό); Talk vs type → «Μιλούν ή γράφουν» (Πάντα γράφουν|Κυρίως γράφουν|Μερικά μιλούν|Σαν pub|Κυρίως μιλούν|Πάντα μιλούν); Mic spammers → «Mic spammers» (Ανενεργό|Ενεργό); How many bots → «Πόσα bots» (Λίγα|Μερικά|Πολλά); How often they play → «Πόσο συχνά παίζουν» (Πού και πού|Συχνά|Συνέχεια); Music on the mic → «Μουσική στο μικρόφωνο» (Ενεργό|Ανενεργό); Sound spam → «Spam ήχων» (Ενεργό|Ανενεργό); Show what voice heard → «Εμφάνιση όσων ακούστηκαν» (Ανενεργό|Ενεργό); Bots use tactics → «Τα bots χρησιμοποιούν τακτικές» (Ποτέ|Μερικές φορές|Πάντα); Ultimates locked for → «Ultimates κλειδωμένες για» (Καθόλου|5 s|15 s|30 s); Shop while dead → «Αγορές μετά τον θάνατο» (Ναι|Όχι); Shop items where → «Πού αγοράζεις αντικείμενα» (Παντού|Μόνο στη ζώνη αγορών); Limit HE grenades → «Όριο για HE» (Ανενεργό|Μία HE ανά γύρο); Hider HE grenades → «HE για όσους κρύβονται» (Καμία|Μία|Δύο); Hider smoke grenades → «Smoke για όσους κρύβονται» (Καμία|Μία|Δύο); Silent footsteps → «Αθόρυβα βήματα» (Κανείς|Όσοι κρύβονται|Όσοι ψάχνουν|Όλοι); No landing slowdown → «Χωρίς επιβράδυνση στην προσγείωση» (Ανενεργό|Ενεργό); Boosting → «Boost» (Επιτρέπεται|Όχι σε συμπαίκτες|Σε κανέναν); Seekers' slash → «Slash για όσους ψάχνουν» (Μετά από 3 χαμένους γύρους|Μετά από 5 χαμένους γύρους|Ποτέ); Teams swap → «Αλλαγή ομάδων» (Όταν κερδίζουν όσοι ψάχνουν|Κάθε 3 γύρους|Κάθε 5 γύρους|Κάθε 10 γύρους); Map doors → «Πόρτες του map» (Αφαιρούνται|Μένουν); Glass and vents → «Τζάμια και αεραγωγοί» (Αφαιρούνται|Μένουν); Map lighting → «Φωτισμός map» (Κανονικός|Αμυδρός|Σκοτεινός); Main gun → «Κύριο όπλο» (Επιλογή από μενού|Με kills|Τυχαίο); Spawn protection → «Προστασία spawn» (Ανενεργή|3 s|5 s); Paint grenade → «Χειροβομβίδα μπογιάς» (Ναι|Όχι); Smoke grenade → «Smoke» (Ναι|Όχι); Vendetta → «Vendetta» (Ενεργό|Ανενεργό); Super Launcher → «Super Launcher» (Ενεργό|Ανενεργό); Sprint stamina → «Αντοχή στο σπριντ» (Μικρή|Κανονική|Μεγάλη); Checkpoints → «Checkpoints» (Επιτρέπονται|Ανενεργά (μόνο pro runs)); Pause during a run → «Παύση στη διάρκεια run» (Επιτρέπεται|Ανενεργή); Noclip while paused → «Noclip στην παύση» (Ενεργό|Ανενεργό); Hook speed → «Ταχύτητα γάντζου» (Αργή (κλασική)|Κανονική|Γρήγορη); Walk through climbers → «Περνάς μέσα από παίκτες» (Ενεργό|Ανενεργό); Menu on spawn → «Μενού στο spawn» (Ενεργό|Ανενεργό); Other weapons → «Άλλα όπλα» (Επιτρέπονται|Ανενεργά); Timer display → «Εμφάνιση χρονομέτρου» (Χρονόμετρο γύρου|HUD|Ανενεργό); GMS_DEATHRUN_LIFESYSTEM_V (Off|Earned by kills|Kills and T wins) → Ανενεργό|Από kills|Kills και νίκες T; Flying creatures → «Ιπτάμενα πλάσματα» (Ανενεργό|Κατά τον πίνακα κυμάτων|Νωρίτερα); Setup time → «Χρόνος προετοιμασίας» (30 s|45 s|60 s|90 s); Break between waves → «Διάλειμμα ανάμεσα στα κύματα» (10 s|20 s|30 s|45 s); Money per wave → «Λεφτά ανά κύμα» ($400|$800|$1500|$2500); Supply drops → «Ρίψεις εφοδίων» (Ανενεργό|Κάθε κύμα|Κάθε 2 κύματα|Κάθε 3 κύματα); Shop prices → «Τιμές μαγαζιού» (Μισές|Κανονικές|1,5x|Διπλές); Enemies at once → «Εχθροί ταυτόχρονα» (Αυτόματο|24|48|96); Bots-only stands → «Άμυνα μόνο με bots» (Περιμένουν άνθρωπο|Τα bots παίζουν μόνα τους); HE grenades carried → «HE που κουβαλάς» (1 (του παιχνιδιού)|3|5); Flashbangs carried → «Flash που κουβαλάς» (2 (του παιχνιδιού)|3|4); Smoke grenades carried → «Smoke που κουβαλάς» (1 (του παιχνιδιού)|2|3); First zone shrink → «Πρώτο κλείσιμο της ζώνης» (30 s|45 s|60 s|90 s); Supply drops → «Ρίψεις εφοδίων» (Καμία|1|3|5); Start → «Έναρξη» (Πτώση από τον ουρανό|Στο έδαφος); Ammo → «Σφαίρες» (Λίγες|Κανονικές); Death crates → «Κιβώτια νεκρών» (Ενεργό|Ανενεργό); Bots-only games → «Παιχνίδια μόνο με bots» (Περιμένουν άνθρωπο|Τα bots παίζουν μόνα τους); Squad lobby → «Lobby για squads» (Κανένα|15 s|30 s|60 s); Bleed-out time → «Χρόνος αιμορραγίας» (Χωρίς πέσιμο κάτω|30 s|45 s|60 s); Squad friendly fire → «Friendly fire στο squad» (Ανενεργό|Ενεργό); No fall damage for T → «Χωρίς ζημιά από πτώση για τον T» (Ενεργό|Ανενεργό); Kill command → «Εντολή kill» (Μπλοκαρισμένη|Επιτρέπεται); Walk through runners → «Περνάς μέσα από δρομείς» (Ενεργό|Ανενεργό); Prep time → «Χρόνος προετοιμασίας» (20 s|30 s|40 s|60 s); Blocks per builder → «Blocks ανά builder» (15|25|40|Χωρίς όριο); Bot builder damage → «Ζημιά bot builders» (1x|1,5x|2,5x|4x); Bots per base → «Bots ανά βάση» (Χωρίς όριο|2|3|4); Bots build bases → «Τα bots χτίζουν βάσεις» (Ενεργό|Ανενεργό); Bots split at → «Τα bots χωρίζονται από» (4 bots|6 bots|8 bots|Ποτέ); Bots use saved bases → «Τα bots χρησιμοποιούν αποθηκευμένες βάσεις» (Ενεργό|Ανενεργό); Guns & classes unlock → «Ξεκλείδωμα όπλων και κλάσεων» (Κλασικό|Πιο γρήγορα|Όλα ανοιχτά); Kick power → «Δύναμη σουτ» (Απαλό|Κανονικό|Δυνατό|Πολύ δυνατό); Loose ball resets after → «Η ελεύθερη μπάλα επιστρέφει μετά από» (15 s|30 s|60 s); Goal guard radius → «Ακτίνα προστασίας τέρματος» (Ανενεργή|Μικρή|Κανονική|Μεγάλη); Save XP → «Αποθήκευση XP» (Αποθηκεύεται|Μόνο σε αυτό το map); Top-level hero limit → «Όριο ηρώων ανώτατου επιπέδου» (Ανενεργό|1 στο ανώτατο επίπεδό σου|2 στο ανώτατο επίπεδό σου); Drop heroes alive → «Πέταγμα ηρώων εν ζωή» (Επιτρέπεται|Μόνο μετά τον θάνατο); Catch-up XP → «XP για να προλάβεις» (Μόνο χαμηλά επίπεδα|Ανενεργό); Objective XP → «XP στόχων» (Ανενεργό|8|16|32); Headshot XP bonus → «Μπόνους XP για headshot» (Κανένα|1,5x|2x); Bots' power key delay → «Καθυστέρηση πλήκτρου δύναμης bots» (1 s|3 s|6 s); Crates break on → «Τα κιβώτια σπάνε με» (Άγγιγμα (κιβώτια)|Άγγιγμα (ό,τι σπάει)|Μόνο σφαίρες); Respawn where you died → «Respawn εκεί που πέθανες» (Ανενεργό|Ενεργό); Slipstream → «Slipstream» (Ανενεργό|Ενεργό); Frost freeze time → «Διάρκεια παγώματος frost» (2 s|4 s|6 s); Frost hits thrower → «Το frost παγώνει και όποιον το ρίχνει» (Ναι|Όχι); GMS_GM_ZE_ZOMBIE_HEALTH_V (2500|5000|10000 (classic ZE)) → 2500|5000|10000 (κλασικό ZE); Zombie speed → «Ταχύτητα ζόμπι» (250 (όσο το μαχαίρι)|280|320 (κλασικό ZE)|350); Human speed bonus → «Μπόνους ταχύτητας ανθρώπων» (Κανένα|+10|+20 (κλασικό ZE)|+30); First zombies' health → «Ζωή πρώτων ζόμπι» (Διπλή από των ζόμπι|15000 (κλασικό ZE)|20000); First zombies held → «Κράτημα πρώτων ζόμπι» (Ανενεργό|3 s|5 s|10 s); Late joiners as zombies → «Όσοι μπαίνουν αργά γίνονται ζόμπι» (Ανενεργό|Ενεργό); Crouch knockback → «Knockback σε σκύψιμο» (Πλήρες|0,5x|0,25x); Zombie gravity → «Βαρύτητα ζόμπι» (Κανονική|0,8 (κλασικό ZE)); Human health → «Ζωή ανθρώπων» (100|200|300 (κλασικό ZE)); Humans can buy armor → «Οι άνθρωποι αγοράζουν θωράκιση» (Ανενεργό (κλασικό ZE)|Ενεργό); Healing items in slot 5 → «Αντικείμενα θεραπείας στο slot 5» (Ενεργό|Ανενεργό (μόνο F και μενού)); Bots drive vehicles → «Τα bots οδηγούν οχήματα» (Ποτέ|Μερικές φορές|Όποτε μπορούν); Punish team kills → «Τιμωρία για team kill» (Ανενεργό|Ενεργό); Kick idlers & TKers → «Kick σε AFK και TKers» (Ενεργό|Ανενεργό); Dead can watch → «Οι νεκροί βλέπουν» (Όλους|Την ομάδα τους|Την ομάδα τους, σε πρώτο πρόσωπο); All talk → «All talk» (Ανενεργό|Ενεργό); Flashlights → «Φακοί» (Ανενεργό|Ενεργό); Win limit → «Όριο νικών» (Κανένα|8 νίκες|16 νίκες); Vehicle fights → «Μάχες με οχήματα» (Ενεργό|Ανενεργό); Hostage AI → «AI ομήρων» (Condition Zero|Κλασικό 1.6); Armor → «Θωράκιση» (Καμία|Kevlar|Kevlar + κράνος); Free flashbang → «Δωρεάν flash» (Όχι|Ναι); Free smoke grenade → «Δωρεάν smoke» (Όχι|Ναι); Bots skip grenade level → «Τα bots προσπερνούν το επίπεδο χειροβομβίδας» (Όχι|Ναι); Late joiners start → «Όσοι μπαίνουν αργά ξεκινούν από» (Επίπεδο 1|Μέσο επίπεδο|Χαμηλότερο επίπεδο); New grenade after → «Νέα χειροβομβίδα μετά από» (Ανενεργό|3 s|5 s|10 s); Armor → «Θωράκιση» (Καμία|Kevlar + κράνος); AWP one shot → «AWP με μία σφαίρα» (Ενεργό|Ανενεργό); Triple bonus → «Τριπλό μπόνους» (Ανενεργό|Ενεργό); Suicide loses a level → «Η αυτοκτονία χάνει επίπεδο» (Ναι|Όχι); Games per map → «Παιχνίδια ανά map» (1|2|3); Knife level kills → «Kills για το επίπεδο μαχαιριού» (Ένα τρίτο|Τα μισά|Όλα); Grenade level kills → «Kills για το επίπεδο χειροβομβίδας» (Ένα τρίτο|Τα μισά|Όλα); Knockback → «Knockback» (Ανενεργό|Ενεργό); Zombie leap → «Άλμα ζόμπι» (Ανενεργό|Όλα τα ζόμπι|Πρώτο ζόμπι|Τελευταίο ζόμπι); Infection starts after → «Η μόλυνση ξεκινά μετά από» (5 s|10 s|15 s|20 s); Extra items → «Έξτρα αντικείμενα» (Ενεργό|Ανενεργό); Zombie classes → «Κλάσεις ζόμπι» (Ενεργό|Ανενεργό); Last human bonus HP → «Μπόνους HP τελευταίου ανθρώπου» (Κανένα|+100|+250|+500); Damage zombies take → «Ζημιά που δέχονται τα ζόμπι» (Μισή|75% (κανονική)|Πλήρης); Damage per ammo pack → «Ζημιά ανά ammo pack» (250|500|1000|Ανενεργό); Human unlimited ammo → «Άπειρες σφαίρες ανθρώπων» (Ανενεργό|Εφεδρικές σφαίρες|Χωρίς reload); Remove doors → «Αφαίρεση πορτών» (Μένουν|Οι περιστρεφόμενες|Όλες); Infection starts after → «Η μόλυνση ξεκινά μετά από» (10 s|15 s|20 s|30 s); Respawn delay → «Καθυστέρηση respawn» (2 s|3 s|5 s|10 s); First zombie health → «Ζωή πρώτου ζόμπι» (Κανονική|Διπλή|Τριπλή); Zombie leap → «Άλμα ζόμπι» (Ανενεργό|Όλα τα ζόμπι|Πρώτο ζόμπι|Τελευταίο ζόμπι); Ammo packs for a win → «Ammo packs για νίκη» (1|3|5|10); Damage per ammo pack → «Ζημιά ανά ammo pack» (250|500|1000); Weapon menu time → «Χρόνος μενού όπλων» (15 s|25 s|60 s); Zombie night vision → «Νυχτερινή όραση ζόμπι» (Αυτόματα ενεργή|Στον εξοπλισμό|Καθόλου); Human armor → «Θωράκιση ανθρώπων» (Καμία|100|200); Frost grenade freeze → «Πάγωμα χειροβομβίδας frost» (2 s|3 s|5 s); Top speed → «Μέγιστη ταχύτητα» (Κανονική|Surf (3500))
- botchat-01 (bot chat): Jailbreak warden lines use the game's order names, lowercase (ο simon λέει, μείνετε στα κελιά, πηγαίνετε στο ring, μποξ, κρυφτό, μπείτε στη σειρά, κόκκινο φως πράσινο φως; freeday, last request / lr, kos, rebel kept); the warden is «ο simon» as in loner_gr; «simon says» typed by a player stays English (el.ini doesn't map it); a noun before slots that take no endings («τη θέση {spot}», «πλάνο {plan}», «στο map {moment_map}»); {said} / {ask} / {job} / {moment_when} after a colon or in parentheses; bodyguard (for {other}) → «η φρουρά μου», «το άτομο» instead of ο/η
- rust-01 (server.json 2.0): gamelimits fence → **φράχτης (sandbox)**; home folder → φάκελος home; symlink → link; AI Conversation in sentences → «η Συνομιλία AI» (feminine); forfeit → μηδενισμός; league-file tier → **κατηγορία** (as leagueEditor); weapon behavior → **συμπεριφορά**; portal file (.prt) → αρχείο portals; "Match simulation Quick" → «Προσομοίωση αγώνων: Γρήγορη»; info_compile_parameters values («Map (BSP)», «Brushes (CSG)», «Normal») and Collision/Box/Custom stay English (entity form); Steam «Επαλήθευση ακεραιότητας αρχείων παιχνιδιού», Windows «Εκτέλεση αυτού του προγράμματος ως διαχειριστής» / «Ιδιότητες» / «Συμβατότητα», firewall «Να επιτρέπεται η πρόσβαση»
- (top-up) Add existing servers: nav Add one you already run → **Πρόσθεσε έναν που ήδη τρέχεις**; Remove from this computer only → **Αφαίρεση μόνο από αυτόν τον υπολογιστή**; start option (server) = επιλογή εκκίνησης
- (top-up v2 correction) nav Add one you already run → **Προσθήκη ενός που ήδη τρέχεις** (= shipped Servers button servers:servers.addOneYouAlreadyRun; quotes: «με την «Προσθήκη ενός που ήδη τρέχεις»»), not «Πρόσθεσε έναν…»; server state stopped = «σταμάτησε» (nav:serverState)
