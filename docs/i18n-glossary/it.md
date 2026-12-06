# Glossary: Italian (it)

AMX Mod X code `it`. Readers are Italian CS 1.6 / CZ players: the generation of LAN party,
internet point and clan forums (the old Italian 1.6 communities, TeamSpeak, now Discord and
YouTube), and today's pub, mix and Jailbreak/Zombie server players. Italian CS players keep a
lot of English and Italianize the verbs: "il round", "il bot", "la kill", "il frag", "lo spawn",
"respawnare", "camperare", "rushare", "kickare", "bannare", "defusare", "il warmup", "l'headshot".
Write what they say; don't force dictionary Italian where nobody uses it ("ripresa" for round,
"colpo alla testa" for headshot read like a manual). Everything that isn't CS slang is plain
standard Italian, the way Steam, Discord and Windows write it in Italian.

## Tone and typography

- **tu**, casual and direct, everywhere (app, phone panel, game, Studio help). Never "Lei" or
  "voi" for the user; "voi" only as a real plural addressing several players in game
  ("Abbassatevi!").
- **Buttons, menu items, tabs with an action: imperative tu**, as Windows, macOS and Steam in
  Italian do: Salva, Annulla, Chiudi, Installa, Elimina, Apri, Gioca. **Instructions in
  sentences: imperative tu** (Scegli una mappa, Premi F3, Fai clic su «Salva»).
- **Busy labels** (next to a spinner, ending in "…"): a noun, never first person: Salvataggio…,
  Caricamento…, Installazione…, Lettura…, Copia…, Importazione…, Ricerca…, Avvio…,
  Connessione a {{name}}…, Verifica…, Compilazione…, Eliminazione…, Aggiornamento…,
  Invio… When no natural noun exists: "In corso…" / "Avvio di {{name}}…".
- **Done labels**: past participle, masculine singular when no noun is shown (Salvato,
  Copiato, Installato, Annullato); agree with the noun when it's shown (Mappa copiata, Backup
  creato).
- **Gender-neutral for the user and other players**: never "Sei sicuro/pronto/solo/connesso",
  never "Benvenuto/a", never "o/a" or schwa. Use impersonal or noun forms: "Confermi?" instead of
  "Sei sicuro?", "Connessione stabilita", "Nessun altro qui", "Ti diamo il benvenuto" /
  "Benvenuti!" (plural, to a server) / "Ciao!", "Pronto" only when said of a thing (il server).
  Past tense with "avere" is invariable and always fine ("Hai salvato", "Hai lasciato il
  server"); avoid "essere" + participle about the user ("Sei entrato", "Ti sei unito" are
  gendered): write "Ora sei in {{name}}" or a noun ("Ingresso riuscito"). A generic player in
  rules text is "il giocatore" (standard generic masculine, as Steam IT).
- **Quotes: « … »** (caporali, no inner spaces), the Italian typographic standard (Treccani,
  Italian publishers, many Italian UIs); inner quotes "…". `common:quoted` = «{{text}}». UI names
  in sentences always quoted: Fai clic su «Controlla di nuovo». Menu paths: «Impostazioni > App»
  (`&gt;` in markup texts). In game the same « » (2 bytes each; fine).
- **Numbers**: decimal comma (`0,5 s`, `1,5x`), thousands with a dot (`16.000`). Money stays as
  the game prints it (`$16,000`, `$800`). Studio help that says what to TYPE into a number field
  keeps the dot as typed ("un numero da 0.1 a 60").
- **Units**: B / KB / MB / GB, ms, s, min, h, g (giorni: "3 g fa"), Hz, kHz, FPS. Space between
  number and unit (`5 s`, `128 MB`).
- **Sentence case** for titles, buttons and tabs (Italian never title-cases): «Impostazioni del
  server», not «Impostazioni Del Server».
- Ellipsis "…" (one character), as in English. No space before `: ; ! ?`.
- `common:listSep` = ", ", `listLastSep` = " e ", `sentenceSep` = ". ".
- **Elision and articulated prepositions** are mandatory: l'app, l'editor, dell'app, sull'area,
  nel server, dei bot, degli add-on, sulla mappa. Loanwords: "il server / i server", "il bot /
  i bot", "il round / i round", "il plugin / i plugin", "lo spawn", "lo slot", "lo spray",
  "lo script", "lo Studio", "l'headshot", "la kill / le kill", "la demo / le demo", "la mod / le
  mod" (Italian gamers say "la mod"), "la skin / le skin", "la texture / le texture", "la
  config". English nouns stay invariable in the plural (i bot, le skin, gli add-on).
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s) are never made to agree with
  and never get an elided article: put a noun in front ("la mappa {{map}}", "il gioco {{game}}",
  "la modalità {{mode}}", "il server {{name}}") or use a colon ("Eliminato: {{name}}"). Never
  "d'{{name}}" or "l'{{name}}": write "di {{name}}", or "del server {{name}}".
- **Numbers without plural keys**: no noun that agrees after them; use a colon ("Bot:
  {{count}}") or a unit abbreviation.
- **Plurals** (CLDR): `_one` = exactly 1, `_other` the rest ("0 bot", "1 bot", "2 bot"; "1
  mappa", "0 mappe", "3 mappe"). `_many` (millions) is optional and not written (falls back
  to `_other`). A `_one` text that would read "il 1 file" drops the number: "l'unico file",
  "questo file". In game `_ONE` / `_OTHER` the same way.
- **Ordinals**: "3ª ondata", "3º round" with º/ª. "every 3rd wave" reads best as "ogni
  {{count}} ondate" (`_ordinal_*` all the same text). Race places in game: `%dº`.
- **Key names** on Italian keyboards (as Microsoft and Apple Italian name them): Ctrl, Cmd,
  Maiusc, Alt, Canc, Backspace, Invio, Esc, Spazio, Tab, Ins, Home, Fine, PagSu, PagGiù,
  Bloc Maiusc, Pausa, Su / Giù / Sinistra / Destra (arrows), Tasto sinistro / destro /
  centrale (mouse), Mouse 4 / 5, Rotella su / giù, Invio (tastierino), Tastierino {{key}}.
  Inside sentences: "Ctrl+Z annulla", "tieni premuto Maiusc", "premi Canc". On a Mac the app
  shows ⌘ ⌥ ⇧ ⌃.
- **In game** (`loner_it.txt`): same tu and « », lines counted in bytes (à è é ì ò ù are 2
  bytes each): keep them short, drop articles in menu items. Use ' as apostrophe (ASCII), never
  ’ (3 bytes). "È" at the start of a sentence is fine (2 bytes).

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X,
Metamod(-P/-R), ReHLDS, ReGameDLL, Reunion, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB,
E-Bot, playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands
(`/rtv`, `/ready`, `nominate`, `/lr`), cvars, file names, key names inside `{{...}}`, MR12/MR15,
HLTV, RCON, UPnP, SteamID, FastDL, Quake announcer lines (First Blood, Headshot, Godlike), CS
radio lines ("Fire in the hole!"), Half-Life soundtrack names, bot command examples (misc
`botCommands.lines.*`: "go b", "rush a"; the bot parser reads English).

## Gameplay terms

| English | it | Notes |
|---|---|---|
| round | round (m) | "il round", "i round"; never "ripresa/turno" in CS context |
| match / game (a session) | partita | "start a game" = avvia una partita; the program is "il gioco" |
| map | mappa / mappe | Italian players say "mappa"; map names never translated |
| game mode / mode | modalità di gioco / modalità | invariable: "la modalità", "le modalità" |
| bot / bots | bot / bot | invariable |
| bomb / plant / defuse | bomba (C4) / piazzare / disinnescare | chat and slang "defusare" is fine in game; UI says disinnescare; defuse kit = kit di disinnesco |
| bomb site | sito / bombsite (A, B) | "sito A", "bomb B" in chat |
| hostage / rescue | ostaggio / salvare | |
| team | squadra | "team" also heard; use squadra |
| Terrorist / T | Terrorista / T | official in-game name "Terroristi" |
| Counter-Terrorist / CT | Antiterrorista / CT | official in-game name "Antiterroristi" |
| frag / kill | frag (m) / kill (f) | "le kill" in scores and feeds; "uccidere" as verb; "fraggare" only in chat |
| death | morte | |
| score | punti / punteggio | "Punti" in tables |
| headshot | headshot (HS) (m) | "l'headshot" |
| spawn / respawn | spawn (lo spawn) / respawn | verb respawnare / spawnare; button "Respawn"; Revive = rianimare (never mixed with respawn) |
| freeze time | freeze time | |
| warmup | warmup | "il warmup"; Italian players say warmup |
| buy menu / buy | menu d'acquisto / comprare | buy time = tempo d'acquisto |
| knife / knife round | coltello / round a coltelli | "knifare" only in chat |
| primaries / pistols | armi primarie / pistole | |
| HE, flashbang, smoke | HE (granata), flash, smoke | "la flash", "la smoke" |
| AWP, Scout, Deagle, AK, M4 | AWP, Scout, Deagle, AK, M4 | as the game shows; "l'AWP" (m) |
| friendly fire | fuoco amico | |
| bunnyhop / bhop | bunny hop / bhop | |
| spray (logo) / spray (bullets) | spray / sprayare | "lo spray" |
| clutch, eco, rush, camp | clutch, eco, rush (rushare), camperare (camper) | |
| lurker, entry | lurker, entry | |
| callouts | callout | kept: "i callout" |
| tilt / teabag / trash talk | tilt (tiltare) / teabag / trash talk | |
| AFK, ping, lag | AFK, ping, lag | "il ping", "laggare" in chat |
| scoreboard | tabellone (TAB) | match score = punteggio |
| clan tag | tag del clan | |
| half-time / overtime / tactical pause | cambio lato / overtime / pausa tattica | |
| side | lato | |
| draw | pareggio | |
| ready / not ready | pronti / non pronti | commands `/ready` kept |
| scrim / pug, mix | scrim / mix | Italian CS says "mix" |
| pub server | server pubblico | |
| God mode / noclip | god mode / noclip | |
| wallhack, aimbot, spinbot, triggerbot | kept | |
| hacker / cheats | hacker / cheat | "i cheat" |
| rock the vote / rtv | voto cambio mappa (rtv) | keep `rtv`, `rtm` as typed |
| nominate | nominare | |
| demo | demo (f) | "la demo" |
| kill feed | kill feed | |
| difficulty | difficoltà | Facile, Normale, Difficile, Esperto |
| personality (intensity) | personalità | Semplice, Leggera, Normale, Forte, Esagerata |
| regulars (bots/players) | habitué | "gli habitué del server" |
| slot | slot (m) | "gli slot" |
| spectator / spectate | spettatore / guardare da spettatore | |
| lobby | lobby (f) | |

## Admin actions

| English | it | Notes |
|---|---|---|
| kick | kickare / kick (m) | what Italian admins say |
| ban / unban | bannare / ban (m) / sbannare | "i ban" |
| mute / unmute | silenziare (mutare in chat) / riattivare | Discord IT: Silenzia |
| gag | gag | amx_gag kept; "blocca chat e voce" |
| slay / slap | uccidi (slay) / schiaffeggia | |
| freeze / unfreeze | congela / scongela | |
| Bring to me / Go to them | Porta da me / Vai dal giocatore | never "da lui" (gendered); game: «Teletrasportami dal giocatore» |
| roles | Proprietario, Admin, Moderatore, VIP | |

## App terms

| English | it | Notes |
|---|---|---|
| app | app (f) | "l'app" |
| game (the program) | gioco | |
| computer | computer | "il computer su cui gira Loner-Strike" |
| phone | telefono | |
| server / dedicated server | server / server dedicato | |
| host / hosting | hostare / hosting | "una partita che hosti" |
| set up / setup | installare, configurare / installazione | "Set it up" = Installalo; "Run full setup" = Esegui l'installazione completa |
| install / update / download / upload | installare / aggiornare (aggiornamento) / scaricare (download) / caricare | |
| folder / file / log | cartella / file / log | |
| backup / back up / restore | backup (m) / fare il backup / ripristinare | |
| defaults | predefiniti | "Restore defaults" = Ripristina predefiniti |
| reset / refresh | reimpostare / ricaricare | never mixed; Update = Aggiorna |
| plugin | plugin (m) | |
| mod | mod (f) | "la mod" |
| add-on | add-on (m) | kept; "gli add-on" |
| preset | preset (m) | kept |
| editor | editor (m) | |
| nav | nav (m) / file .nav | "il nav" |
| learn / teach (a map) | imparare / insegnare | "insegnare la mappa ai bot"; Re-learn = Impara di nuovo |
| hint, waypoint, sprite | hint, waypoint, sprite | |
| build / compile | compilare | "non è stato compilato" |
| Repair | Ripara | |
| skin / player model / weapon skin | skin (f) / modello del giocatore / skin dell'arma | |
| sound pack / track | pacchetto di suoni / traccia | |
| pack (maps) | pack | |
| favorite / hidden | preferito / nascosto | |
| phone access | accesso dal telefono | |
| sign in / sign out | accedi / esci | |
| token, QR code, port, router, firewall, relay | token, codice QR, porta, router, firewall, relay | |
| CrossOver bottle | bottle di CrossOver | CrossOver's own term |
| LAN tab | scheda LAN | |
| next map / map restart | mappa successiva / riavvia la mappa | |
| My library | La mia libreria | |
| AI agent | agente IA | |
| AI Conversation | Conversazione IA | |
| AI & voice (tab) | IA e voce | |
| on / off (state) | attivo / disattivo | turn on/off = attivare / disattivare; menu toggles Sì / No |
| join (a server/game) / join a team | entrare / unirsi | busy «Connessione a {{name}}…» |
| invite | invito | "Crea un invito" |
| machine (rented Linux server) | macchina | |
| just now | poco fa | |
| Often / Sometimes / Rarely | Spesso / A volte / Raramente | |
| screenshot | screenshot (m) | |
| Browse (file picker) | Sfoglia | |

## Page names (identical everywhere)

| English | it |
|---|---|
| Play | Gioca |
| Bots | Bot |
| Rules | Regole |
| Fun & effects / Effects (sidebar) | Divertimento ed effetti / Effetti |
| Add-ons | Add-on |
| Rotation & extras | Rotazione ed extra |
| Players | Giocatori |
| Moderation | Moderazione |
| Stats | Statistiche |
| Admins | Admin |
| Welcome page / screen | Pagina di benvenuto / Schermata di benvenuto |
| Play with friends | Gioca con gli amici |
| Find servers | Trova server |
| Maps | Mappe |
| Mods | Mod |
| Skins & models | Skin e modelli |
| Sounds | Suoni |
| Get more | Scarica altro |
| Servers | Server |
| Tools | Strumenti |
| Settings | Impostazioni |
| Community | Community |
| Overview (server tab) | Panoramica |
| Health (server tab) | Stato |
| Who can join | Chi può entrare |

## UI verbs

| English | it |
|---|---|
| Save / Saving… / Saved | Salva / Salvataggio… / Salvato |
| Cancel / Close / Back / OK | Annulla / Chiudi / Indietro / OK |
| Try again / Retry | Riprova |
| Undo / Redo | Annulla / Ripeti |
| Add / Remove / Delete / Clear | Aggiungi / Rimuovi / Elimina / Cancella (Svuota for a list) |
| Install / Reinstall / Update | Installa / Reinstalla / Aggiorna |
| Start / Stop / Restart | Avvia / Arresta (Ferma for a recording or bots) / Riavvia |
| Open / Show / Hide | Apri / Mostra / Nascondi |
| Copy / Copied / Paste | Copia / Copiato / Incolla |
| Import / Export | Importa / Esporta |
| Rename / Edit | Rinomina / Modifica |
| Search / Look again / Check again | Cerca / Cerca di nuovo / Controlla di nuovo |
| Switch / Change | Passa a / Cambia |
| Pick / Choose | Scegli (seleziona in the editor) |
| Refresh / Reset / Restore | Ricarica / Reimposta / Ripristina |
| Got it / Done | Ho capito / Fatto |
| Dismiss | Ignora (toast: Chiudi) |
| Couldn't … | Impossibile … ({{reason}}). |
| Couldn't reach the app | Impossibile raggiungere l'app. |

## Setting option labels (game file GMS_*, quoted in rules notes)

Fixed = Fisso, Fill server = Riempi il server, Per human = Per umano, Normal / Minimal / Radio /
Off = Normale / Minimo / Radio / Disattivo, Friendly / Normal / Toxic = Amichevole / Normale /
Tossico, Closet / Mixed / Rage = Discreto / Misto / Rage, Plain / Mild / Normal / Strong /
Exaggerated = Semplice / Leggera / Normale / Forte / Esagerata, Rarely / Their own way / Mostly
/ Always = Raramente / A modo loro / Quasi sempre / Sempre, Players vote = Votano i giocatori,
Next on the list = Successiva in lista, Random from the list = Casuale dalla lista, "Bots can be
rude" = I bot possono essere scortesi, "Bots answer you" = I bot ti rispondono, "Spawn
protection" = Protezione allo spawn, "Welcome screen" = Schermata di benvenuto, None / Remove /
Random = Nessuno / Rimuovi / Casuale, "Every mode" = Tutte le modalità.

## Bot styles

Originale, Lobby di principianti (Newbie lobby), Server pubblico (Pub server), Lobby mista, LAN
party (kept: Italian LAN culture says "LAN party"), Matchmaking, Vecchia scuola (Old-timers),
Veterani, Concentrati (Locked in), Dèi (Gods), Hacker.

## Mode names

Kept (worldwide names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape, Surf,
Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle
Royale, Scoutz & Knivez. Translated: Classica (modalità), Tutti contro tutti (Free for all;
"FFA" also understood), Gun Game (Squadre) / Gun Game (Solo), Match (5v5) ("modalità Match":
Italians say "match"), Arena coltelli, Solo pistole, Solo Deagle, Solo AWP, Guerra di granate,
Divertimento (Fun), Corse (Racing), Ultima difesa (Last Stand), Nascondino (Hide and Seek),
Battle Royale: Duo / Squadre, Suoni Quake (announcer lines stay English).

## Feature names (feature-names.md row)

Studio delle modalità (Game Mode Studio; "lo Studio delle modalità") · Studio (short; "lo
Studio") · Studio delle creature · Studio dei plugin · Menu delle modalità (in game, F3) ·
Strumenti · Visualizzatore mappe · Creatore di radar · Creatore di spray · Correttore nav ·
**Callout** (kept) · Mirino e config · **Replay** (kept) · **demo** (Italian word, f) ·
**Timeline** (kept) · Evento personalizzato · **Community** (kept) · **Add-on** (kept) ·
**Preset** (kept) · **kit** (Italian word) · **Badge** (kept) · Beta.

Kept, and why: Italian CS players say "i callout" (or "le call"), "il replay", "la community",
"gli add-on", "i preset", "i badge" (Steam IT says "medaglie" for its own, but Italian
platforms and Discord say badge); "Timeline" is what Italian video-editing and Unreal users
say ("sequenza temporale" reads like a manual); demo, kit, beta are Italian words.

## Servers, sharing and moderation

| English | it | Notes |
|---|---|---|
| run (a server/program runs) | girare / essere in esecuzione | badge "Running" = In esecuzione; "keeps running" = resta attivo |
| run (a server, as a host) | gestire | "People who can run it" = Chi può gestirlo |
| Join (button) / joining | Entra / Connessione a {{name}}… | |
| Join password / console password (RCON) | password d'accesso / password della console | never mixed |
| listed / unlisted | in lista / fuori lista | "Listed on Steam" = Visibile su Steam |
| This network / Anyone with the address | Questa rete / Chiunque abbia l'indirizzo | |
| Spectators & demos | Spettatori e demo | |
| Website, downloads & Discord | Sito, download e Discord | |
| Shared control | Controllo condiviso | |
| helper / owner | aiutante / proprietario | |
| take away access | revocare l'accesso | |
| player slots | slot giocatori | |
| start options | opzioni di avvio | |
| tick rate | tick rate | |
| bot brain | cervello dei bot | |
| Wipe and rebuild | Cancella e ricostruisci | |
| Setting up (state) | Installazione in corso | |
| Can't reach (badge) | Irraggiungibile | |
| crash / crashes | crash (m) | "va in crash", "crasha" in chat |
| fast downloads / mirror | download veloci / mirror | |
| webhook / link / unlink | webhook / collegare / scollegare | |
| SSH key / fingerprint / passphrase | chiave SSH / impronta / passphrase | |
| provider (hosting) | provider | |
| Daily restart | Riavvio giornaliero | |
| vote kick / vote ban | voto kick / voto ban | |
| map vote / mode vote | voto mappa / voto modalità | |
| chat log / swear filter / star it out | log della chat / filtro parolacce / coprire con asterischi | |
| report (player) / report (Health, simulation) | segnalazione / report | handled = gestita |
| claim / unclaim (a server) | rivendicare / rilasciare | |
| application (to moderate) / applicant | candidatura / candidato | |
| supporter / supporter VIP | sostenitore / VIP sostenitore | |
| DM (Discord) | messaggio privato (DM) | |
| VIP perks / spawn gear | vantaggi VIP / equipaggiamento allo spawn | |
| reserved slot | slot riservato | |
| Grappling hook / Double jump | Rampino / Doppio salto | |
| Stats & ranks / rank | Statistiche e gradi / grado | K/D, HS kept |
| activity log lines | passato prossimo, 3rd person | "Ha avviato il server" |
| delay (HLTV) / broadcast | ritardo / trasmissione | |
| Cloudflare / provider UI names | kept in English | Zero Trust, Tunnels, security list, droplet |

## Map editor (editor)

| English | it | Notes |
|---|---|---|
| pick / what's picked | selezionare / la selezione | |
| brush / face / entity | brush (m) / faccia / entità | "i brush"; classname, key kept |
| point entity / brush entity / world brushes | entità puntiforme / entità brush / brush del mondo | |
| key / value (entity) | chiave / valore | keyboard key = tasto |
| set off / triggers | attivare | "what triggers what" = cosa attiva cosa |
| compile / playtest / publish | Compila / Prova in gioco / Pubblica | nouns: compilazione, prova |
| leak / pointfile | leak / pointfile | "la mappa ha un leak" |
| vertex / grid / texture | vertice / griglia / texture (f) | |
| shear / extrude / hollow / carve / merge | inclina / estrudi / svuota / scava / unisci | |
| prefab, visgroup, WAD | prefab, visgroup, WAD | |
| Budget / Checks / Inspect / Outline / History | Limiti / Controlli / Ispettore / Struttura / Cronologia | levels Problema / Avviso / Nota |
| Content browser | Browser dei contenuti | |
| frame (camera) | inquadra | |
| pane / dock / float | riquadro / aggancia / sgancia | |
| view names Top / Front / Side | Alto / Fronte / Lato | |
| tools Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure | Seleziona, Sposta, Ruota, Scala, Vertici, Box, Taglio, Entità, Texture, Misura | |
| flip / turn / snap | specchia / ruota / aggancia (alla griglia) | snap on/off = Aggancio sì / no |
| roll / pitch / yaw | roll / pitch / yaw | kept |
| wireframe / textured / flat | wireframe / con texture / piatto | |
| mouse / right-drag / scroll | mouse / trascina col destro / rotella | |
| bookmark (view) | segnalibro | |

## Tools (tools, toolsCommon, panels, viewer, navfix, doctor, health...)

| English | it | Notes |
|---|---|---|
| Map editor / Map doctor / Map simulator | Editor di mappe / Dottore mappe / Simulatore mappe | |
| Bot people | Personalità dei bot | |
| Textures & models | Texture e modelli | |
| recording (Replay) | registrazione | |
| bot thoughts / trace | pensieri dei bot / traccia | |
| History & restore / version | Cronologia e ripristino / versione | |
| focus mode | modalità focus | Focus = Focus |
| hint kinds | Punto camper, Punto cecchino, Punto di difesa, Pulsante, Salto, Accovacciati, Zona da evitare, Percorso preferito | "hint" kept |
| layers / heat map / hiding spot / cover | livelli / mappa di calore / nascondiglio / copertura | |
| area (nav) / link / one-way / drop | area / collegamento / senso unico / caduta | |
| Orbit / Fly / Top-down (camera) | Orbita / Volo / Dall'alto | |
| units (game units) | unità | |
| floor | pavimento (ground) / piano (story) | |
| check passed | superato | "3 problemi · 2 avvisi · 10 superati" |
| Fix all safe | Correggi quelli sicuri | |
| get stuck / fights | bloccarsi / scontri | |
| crosshair / sensitivity / duck | mirino / sensibilità / abbassarsi (accovacciarsi) | |
| net graph / rate / quick switch | net graph / rate / quick switch | |
| native, forward, stock | kept | |
| decal / props | decal / prop | |
| brush (Callouts paint tool) | pennello | not the editor brush |
| Zoom in / out | Ingrandisci / Riduci | |

## Game Mode Studio (studio, studio/nodes)

| English | it | Notes |
|---|---|---|
| node / pin / wire / flow | nodo / pin / filo / flusso | |
| canvas | area di lavoro | |
| graph / Event Graph | grafo / Event Graph (named graph) | |
| Function / Pure Function / Macro | Funzione / Funzione pura / Macro | |
| variable / local variable / struct / enum / array / map (collection) | variabile / variabile locale / struct / enum / array / map | "Map da {{key}} a {{type}}" |
| data table / Timeline / track / key (keyframe) | tabella dati / Timeline / traccia / chiave | |
| snippet / library / Starter library | snippet / libreria / Libreria iniziale | |
| reroute point / comment | punto di deviazione / commento | |
| breakpoint / debugger | breakpoint / debugger | |
| Quick check / Full check | Controllo rapido / Controllo completo | |
| Compile / Test run / Playtest / Install | Compila / Prova / Prova in gioco / Installa | |
| Make it mine | Rendilo mio | |
| map marker / map kit | marcatore della mappa / kit di mappe | |
| mode setting | opzione della modalità | |
| Promote to Variable / Collapse to Function | Promuovi a variabile / Comprimi in Funzione | |
| Context Sensitive | Sensibile al contesto | |
| map makers | mapper | |

Studio node titles: sentence case, short. Events: noun + participle ("Round iniziato", "Giocatore
ucciso", "Bomba piazzata"). Actions: imperative ("Imposta vita", "Ottieni variabile", "Dai arma",
"Crea creatura", "Rimuovi", "Cerca"). Getters: a noun ("Vita del giocatore", "Squadra del
giocatore"). Questions end with "?" ("È vivo?", "È un bot?"). Blueprint nodes: Branch "Branch
(se)", Sequence "Sequenza", Do Once "Esegui una volta", Gate "Cancello", Flip Flop "Flip Flop",
For Loop "Ciclo For", While Loop "Ciclo While", For Each "Per ogni", Select "Seleziona", Clamp
"Limita", Lerp "Interpola (lerp)", Append "Concatena". Pins: Then "Poi", True / False "Vero" /
"Falso" (Yes/No type "Sì/No"), Each "A ogni giro", Index "Indice", Done "Fatto", Result
"Risultato", Value "Valore". Traps: math Round "Arrotonda" (never "Round"); sound Pitch
"Tonalità", angle Pitch "Pitch"; Volume (sound) "Volume" vs trigger volume "volume trigger";
Dot "Prodotto scalare", Cross "Prodotto vettoriale"; array Item "Elemento" vs game item
"oggetto"; Clear (array) "Svuota" vs weather "Sereno"; Times (multiplier) "Moltiplicatore".
Stock help: "Runs this node." "Esegue questo nodo." · "Goes on when it's done." "Prosegue quando
ha finito." · "Optional." "Facoltativo." · "Needs a wire." "Richiede un filo." · node and pin
names in help quoted « … ».

## Creatures, community, spray, bot people

| English | it | Notes |
|---|---|---|
| creature / NPC | creatura / NPC | |
| wave / every 3rd wave | ondata / ogni 3 ondate | |
| boss / pack round | boss / round del branco | |
| tier / enraged | livello / infuriato | |
| aggression / hunt / guard / patrol / wander / flee | aggressività / caccia / sorveglia / pattuglia / vaga / fuggi | |
| knocked down (kd~) / downed (revive components) | a terra / abbattuto | Get Up = Rialza; Revive = rianimare |
| velocity / speed | vettore velocità / velocità | kept apart in node names |
| pickup / mystery box / supply drop | pickup / scatola misteriosa / rifornimento | |
| perk / turret | perk / torretta | |
| creation / entry | creazione / voce | |
| publish / unlist | pubblica / togli dalla lista | |
| Must fix / Worth a look | Da correggere / Da guardare | |
| credits / permission / ported | crediti / permesso / portato | |
| design / layer / sticker | design / livello / adesivo | spray maker |
| Half-Life creature names | kept | headcrab, houndeye, gonarch, snark, vortigaunt |

## In game (loner_it.txt)

| English | it | Notes |
|---|---|---|
| On / Off | Attivo / Disattivo | Yes / No = Sì / No |
| seconds | `5 s`, `0,5 s` | |
| USE key | USA | key letters E, F kept |
| ultimate / cooldown (WC3) | ultimate / cooldown | race names kept |
| Jailbreak: prisoner / guard / warden / rebel | prigioniero / guardia / capo (warden; "il capo delle guardie") / ribelle | freeday, freekill, LR kept; last request = ultimo desiderio (LR) |
| Simon Says / red light green light / hide and seek | Simon dice / Un, due, tre, stella! / nascondino | |
| dodgeball / Russian roulette | palla avvelenata (HE) / roulette russa | |
| wave / armory / barricade / power-up | ondata / armeria / barricata / power-up | |
| down / out (LST, BR) | a terra / eliminato | |
| loot / crate / squad / zone | loot (lootare) / cassa / squadra / zona | in game BR/components squads stay "squadra" (as Italian BR games say); only the Studio palette and node names use "squad" to keep them apart from team nodes |
| rarity | Comune, Non comune, Raro, Epico, Leggendario | |
| compass | N, NE, E, SE, S, SO, O, NO | |
| race place / lap | `%dº` / giro | checkpoint kept |
| bot chatter / bot chat | voci dei bot / chat dei bot | |
| muted (player) | «La tua chat è silenziata» | avoids muto/muta |

## Settled while translating

### Studio nodes (settled while translating studio/nodes)

| English | it | Notes |
|---|---|---|
| Runs when … (event/flow help) | Si attiva quando … | "Runs this node." = Esegue questo nodo. |
| Leave it empty to use the setting. | Lascialo vuoto per usare il valore impostato nel nodo. | |
| A wire into the pin of the same name is used instead. | Se un filo entra nel pin con lo stesso nome, si usa quello. | |
| Pick one: a, b (and N more) | Scegli tra: a, b (e altre N opzioni). | |
| an entity (a thing in the map) | un'entità (qualcosa nella mappa) | "oggetto" kept for game items |
| examples: When a round starts, X runs. | All'inizio di un round viene eseguito il nodo «X». | "il nodo «X»" avoids agreeing with the title |
| X prints what it gives to the server console. | Il nodo «X» mostra nella console del server ciò che restituisce. | |
| squad (BR, components) | squad (f) | "la squad / le squad"; team stays squadra (Imposta squad vs Imposta squadra) |
| Each (loop pin) / Loop Body / Completed / Break | A ogni giro / Corpo del ciclo / Completato / Interrompi | |
| Then 0 / Out 0 (Sequence, Multi Gate) | Poi 0 / Uscita 0 | |
| Success / Failed / Spawned / Moved / Failure reason | Riuscito / Fallito / Creato / Spostato / Motivo del fallimento | |
| At entity / At position / Local offset / Rotation offset | Sull'entità / Nella posizione / Offset locale / Offset di rotazione | |
| Spawn X (node titles) | Crea X | Crea creatura, Crea NPC, Crea proiettile, Crea entità |
| Find X (node titles) | Cerca X | Cerca entità, Cerca componente, Cerca marcatore, Cerca righe |
| Velocity (pin) | Vettore velocità | Speed = Velocità |
| Hue | Tinta | sound Pitch = Tonalità, angle Pitch = Pitch |
| Item (array) / Items | Elemento / Elementi | game item = Oggetto |
| Map (collection pin) / map nodes | Map / "Map: aggiungi" | game map = Mappa |
| Volume (trigger volume pin) | Volume trigger | sound volume = Volume |
| knocked down / bleed out / Get Up | a terra / dissanguarsi / Rialza | kd~ nodes |
| downed / revive | abbattuto / rianimare | components' downed players |
| Casting: … Success / Failed | Casting: … «Riuscito» / «Fallito» | "Casting" kept |
| Personality influence | Influenza della personalità | |
| tag (Bots) | etichetta | |
| layer of the map (Bots) | livello della mappa | |
| handle (entity handle) | handle | "un handle Creatura" |
| Strength (push, drunk, avoid) | Intensità | |
| radio lines / announcer | kept English; "Announcer:" = "Annunciatore:" | |
| Half-Life soundtrack track names | kept English | |
| render mode / Glow / Additive... | Render mode kept, mode names kept in English after "Render mode:" | |

Node titles named in other texts (studio, toolsCommon, server) use the title in nodes.json:
Delay «Attendi», Find Marker «Cerca marcatore», Aim Point «Punto mirato», Break X «Scomponi X»,
Make X «Crea X», Get Row / Get Cell «Ottieni riga / cella», Set Timer by Function / Event
«Imposta timer per Funzione / evento».

### Editor, Studio and tools (settled while translating)

| English | it | Notes |
|---|---|---|
| Budget (editor panel/tab) | Limiti | |
| Outline / Inspect / Compile (editor dock tabs) | Struttura / Ispettore / Compilazione | button stays «Compila» |
| Content browser / Content drawer / Mine | Browser dei contenuti / Cassetto dei contenuti / Miei | |
| cordon / seal | Cordon (kept) / chiusura (a cielo / nera) | |
| nudge | spostare di poco / di un passo di griglia | |
| texture lock / scale lock | blocco texture / blocco scala | |
| corner (brush vertex) | vertice | edge = spigolo, face = faccia |
| point entity / brush entity | entità puntiforme / entità brush | |
| teach bots the map | insegnare la mappa ai bot | busy «Apprendimento della mappa da parte dei bot…» |
| Test run (Studio) | Prova | Playtest = Prova in gioco |
| Delay (node, in prose) | «Attendi» | the node title in nodes.json |
| Make / Break (struct nodes) | Crea / Scomponi | Get Row «Ottieni riga», Get Cell «Ottieni cella», Find Marker «Trova marcatore», Set Timer by {{name}} «Imposta timer per {{name}}» |
| Macro Entry/Exit pins | Ingresso / Uscita | Then N «Poi N», Out N «Uscita N» |
| Switch on {{name}} | Switch su {{name}} | |
| My mode (Studio panel) | La mia modalità | |
| map advice / map marker | consigli per la mappa / marcatore della mappa | |
| example mode names | Infection, Gun Game Lite, Juggernaut kept; Re della collina, Un colpo in canna, Il committente, Fucile in premio | |
| creature template names | kept English (Runner, Brute, Spitter, Assassin, Soldier, Turret...) | match type ids in waves.ini |
| creature summary | «Creatura {{what}} …» with feminine adjectives (infetta, aliena, selvatica, meccanica) | avoids gender clashes |
| home range / stand-in | raggio d'azione / sostituto (modello sostitutivo) | |
| wave spawner / weapon spawner | spawner di ondate / spawner di armi | as the nodes and Community say |
| reach check (nav) | controllo di raggiungibilità | |
| beam / ledge (nav) | trave / sporgenza | |
| sticker / canvas (spray) | adesivo / area di disegno | |
| full color / one color (spray) | A colori / Un colore | |
| focus mode | modalità focus | |
| hint kinds count: duck | punto accovacciato | |

### App pages (settled while translating)

| English | it | Notes |
|---|---|---|
| Lost track of … | Non è più possibile seguire … | "Non è più possibile seguire la rimozione." |
| toast with a name | colon form: «Rimosso: {{name}}», «Ban eseguito: {{name}}» | never a participle agreeing with a player |
| banned (badge) / is banned | Ban attivo / Ban attivo per {{player}} | avoids bannato/a |
| muted (player) | silenziamento: «Silenziamento di {{name}} per 1 ora» | avoids silenziato/a |
| dead (Replay tag) / died (kill feed) | senza vita / muore | present tense, neutral; in game and server consoles "KO" |
| frozen (player tag) | freeze | |
| You're set (setup done) | Tutto pronto | |
| alone (tagline) | in solitaria | "da solo" is gendered |
| Are you sure? | Confermi? | |
| regulars' name list | Nomi degli habitué | |
| AWP whore (archetype) | Drogato di AWP | authentic slang, not sanitized |
| show-off / salty / tilty | sbruffone / rosicone / va in tilt | not "sborone" (regional, vulgar root) |
| newbie | niubbo | |
| report (Health, simulation) / report (player) | report / segnalazione | |
| Map simulator / Map doctor | Simulatore mappe / Dottore mappe | |
| Shared control / helpers | Controllo condiviso / aiutanti | |
| claim / unclaim | rivendicare / rilasciare | |
| bot command examples (misc botCommands.lines) | English | parser reads English |

### Servers, backend messages and in game (settled while translating)

| English | it | Notes |
|---|---|---|
| dead (tag after a name, console marker) | KO | ", KO" in GM_PLAYERS_TAG_DEAD, consoleLine.dead: avoids morto/morta |
| X is ready / not ready (match) | %s ha dato il ready / ha tolto il ready | gender-neutral |
| joined / left (chat) | %s entra nel server / lascia il server | present tense, neutral |
| You're muted | La tua chat è silenziata | |
| You need to be alive | devi essere in vita | |
| kill on sight (JB) | da abbattere a vista | KOS kept in HUD |
| JB reasons (JB_WHY_*) | "ha tardato a saltare", "ha messo piede in armeria", "nascondiglio scoperto" | avere/noun forms, neutral |
| Simon Says / red light green light | Simon dice / Un, due, tre, stella! (VERDE / ROSSO) | calls in voi: Abbassatevi!, Saltate! |
| gate (LST) | varco / Varchi | "Varco N" |
| perks | Robustezza (ROB), Mani rapide (MR), Double tap (DT), Rianimazione rapida (RR), Passo leggero (PL) | |
| vest / helmet | giubbotto / elmetto | |
| power-ups | Rifornimento completo, Paga doppia, One-shot, Attacco aereo | |
| winner (BR) | Vittoria: %s | avoids Vincitore |
| caps.what.* | words WITH article (la demo, il file, l'immagine) | sentences "Impossibile aprire {{what}}." |
| tools.editor.what.* | bare noun | sentence "Valore fuori intervallo: {{what}}." |
| hidden server | server nascosto | |
| map knowledge | conoscenza della mappa | |
| claim (roles) | rivendicazione | |
| Security and health (panel) | Sicurezza e stato | |
| My game / Start fresh (new server) | Il mio gioco / Parti da zero | |
| Listed on Steam | Visibile su Steam | |
| On the Loner-Strike server list | Nella lista server di Loner-Strike | |
| fill-ins (chat tokens) | Variabili | |
| activity log lines | Ha avviato il server… | cmdWords: "Ha cambiato la mappa in", "Ha detto a tutti:" |

### Settled by the validation (2026-12)

| English | it | Notes |
|---|---|---|
| Play {{mode}} | Gioca a {{mode}} | "giocare a" + mode; a preset is "usato", never "giocato"; Play {{name}} (Community) = «Gioca: {{name}}» |
| every few minutes / seconds | ogni qualche minuto / secondo | never "ogni pochi" |
| X is backed up | Viene fatto il backup di… / Loner-Strike fa il backup di… | never "Di tutto ciò che… c'è un backup" |
| Doing X does Y (infinitive or gerund subject) | Se fai X, Y | "Se lo avvii qui, si sposta qui", "Se rimuovi qualcosa tornano i file originali" |
| Off / Stopped (status next to a switch) | Disattivata / Spenta / Interrotta (participle agreeing with the feature) | never the imperative "Disattiva" / "Ferma"; in game setting values the same: «Disattivata» after feminine labels |
| God mode off / Noclip off (button) | Disattiva god mode / Disattiva noclip | button shown while it's on |
| Following (camera toggle on) | Stai seguendo | |
| Changing the map to {{map}}… | Passaggio alla mappa {{map}}… | |
| Hiding… / Showing… (maps) | In corso… · Rimozione di {{name}} dagli elenchi… / Ripristino di {{name}} negli elenchi… | never "Occultamento" |
| Redoing… | Ripetizione… | "Ripristino…" is Restore |
| Joining… | Connessione… | |
| place (callout area) | zona | never "posto/luogo" |
| pub (server) | server pubblico | "pub" alone is a bar in Italian |
| spray (verb) | mettere lo spray / usare lo spray | never "spruzzare" |
| snipers (weapon class) / auto shotgun | sniper / shotgun automatico | "cecchini" are people; "a pompa" is pump-action |
| on a roll | sei on fire | |
| Kill on sight (JB rules line) | KOS: … | chat line kept short |
| Walk away (NPC talk) | Vai via | not "Vattene" |
| frozen (player tag) | freeze | kept; "congelato" is gendered |
| placeholder "Like …" | Es. … | |
| Back to normal on death / at a new round | Ripristina alla morte / Ripristina a ogni nuovo round | "(o torna alla normalità)" |
| Viewer (pin: the one player who sees an icon/blip) | Chi vede | "Solo chi vede"; Spettatore is only the CS spectator |
| Not (logic node) | NOT (negazione) | |
| Beam / Beam Between Entities / Beam Ring | Fascio di luce / Fascio tra entità / Anello di luce | "Raggio" is the Radius pin |
| Keys (entity key=value field) | Chiavi | "key" stays only inside the literal key=value |
| Max Players / Max heroes | Giocatori max / Max eroi | never "Giocatori massimi" |
| On ground (feet on the floor) | Tocca terra | "A terra" is knocked down |
| Start closed (Do Once, Gate) / Open (Gate input) | Chiuso all'inizio / Apri | |
| Fall (Detach toggle) | Caduta | |
| Reloaded / Dropped (events) | Ricarica iniziata / Arma gettata | |
| X: the type set in Holds (pin help) | X: un valore del tipo impostato in «Contiene» | |
| «Pin» is nobody / no team | «Pin» resta vuoto | |
| perks (app = game) | Robustezza, Mani rapide, Double tap, Rianimazione rapida, Passo leggero | |
| Darkest (lights) | Molto buia | |
| Stairs (editor copies dialog) | Gradini | "Scala" is the Scale tool |
| Leave them (unsaved changes) | Non salvare | dialog: «Aprire {{other}} senza salvarle?» |
| credit (attribution) | citare nei crediti / i crediti | never "accreditare" |
| clear permission (button) | Rimuovi il permesso | |
| hits for N / shoots for N | infligge N danni / spara infliggendo N danni | |
| archetypes | Flanker furtivo, Re dei clutch, Animale da LAN, Crocerossino, humor Demenziale | |

| wire X into Y (Studio checks) | collega X a Y / «collegato» | |
| interactable | oggetto interattivo | |
| bad or repeated id | id non valido o ripetuto | |
| Studio checks: node titles | in «» when multi-word («Attesa riavviabile», «Bot: offerta») | |
| recovery copy / draft / Recover / Discard | copia di recupero / bozza / Recupera / Scarta | toolsCommon:drafts; kept = "…sono state conservate modifiche non salvate: {{name}}" |
| unsaved changes (quit dialog) | modifiche non salvate; quitGuard.where.* carry the preposition («nell'editor di mappe») | |
| run-time error / crashed | errore in esecuzione / è andato in crash | |
| stock maps | mappe di base | |
| AMXX compiler diag: array / tag / deprecated | array / tag / deprecato | |
