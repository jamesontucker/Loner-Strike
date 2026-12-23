# Glossary: French (fr)

AMX Mod X code `fr`. Readers are French-speaking CS 1.6 / CZ players: France first, then
Belgium, Switzerland, Québec, the Maghreb and francophone Africa (cybercafés where 1.6 never
died). They grew up on LAN parties, clan forums, TeamSpeak/Discord and French YouTube. French
CS players keep a lot of English as French nouns and verbs (la map, un round, un frag, un bot,
rusher, camper, kicker, le warmup, un headshot): write those, and don't force dictionary French
where nobody says it ("carte", "manche", "tir à la tête" read like a manual). Everything that
isn't CS slang is plain, standard French (France), the way Steam, Discord and Windows write it.

## Tone and typography

- **tu**, casual and direct, everywhere (app, phone panel, game, Studio help). French gaming
  apps, Discord, Steam communities and server plugins all say tu. Never "vous" for the user;
  "vous" only as a real plural addressing several players in game ("Accroupissez-vous !").
- **Buttons and menu items: infinitive** (Enregistrer, Annuler, Installer, Changer de map), as
  Steam/Windows in French. **Instructions in sentences: imperative tu** (Choisis une map,
  Appuie sur F3, Clique sur « Enregistrer »).
- **Busy labels** (shown next to a spinner, ending in "…"): a noun, never the infinitive and
  never first person: Enregistrement…, Chargement…, Installation…, Lecture…, Copie…,
  Importation…, Recherche…, Démarrage…, Connexion à {{name}}…, Vérification…, Compilation…,
  Suppression…, Mise à jour…. When no natural noun exists: "En cours…" / "{{name}} démarre…".
- **Done labels**: past participle, masculine singular by default (Enregistré, Copié,
  Installé); agree with the noun when the noun is shown (Map copiée, Sauvegarde créée).
- **Gender-neutral for the user and other players**: never "Connecté(e)", never "Tu es
  prêt/sûr/seul". Use impersonal or noun forms: "Connexion établie", "Prêt à jouer" only
  when said of a thing; "Personne d'autre ici", "Bienvenue !" (invariable), "Tu confirmes ?"
  instead of "Tu es sûr ?". Passive about a player: "le joueur" (generic masculine is the
  standard French generic for "player", like Steam FR; never "joueur·se").
- **Typography** (French rules, as Steam FR and Le Monde write them):
  - Non-breaking space U+00A0 before `:` `;` `!` `?` and inside « … » (`« map »`), between a
    number and its unit (`5 s`, `128 Mo`) and as the thousands separator (`16 000`). One kind
    of space everywhere (U+00A0, not the narrow U+202F: the app's Barlow font has no U+202F
    glyph). Never a space before `.` `,` `…` `)`.
  - Quotes « … » with U+00A0 inside, inner quotes “…”. UI names in sentences always quoted:
    Clique sur « Vérifier à nouveau ». Menu paths: « Paramètres > App » (`&gt;` in markup texts).
  - Decimal comma (`0,5 s`, `1,5x`) in prose and labels. Studio help that says what to TYPE
    into a number field keeps the dot as typed ("un nombre de 0.1 à 60").
  - Money stays as the game prints it (`$16,000`, `$800`).
  - Sentence case for titles, buttons and tabs (French never title-cases): « Paramètres du
    serveur », not « Paramètres Du Serveur ».
  - Ellipsis "…" (one character), as in English.
  - `common:listSep` = ", ", `listLastSep` = " et ", `sentenceSep` = ". ".
- **In game** (`loner_fr.txt`): same tu and « » quotes, but a plain space (not U+00A0) before
  `: ; ! ?`: lines are counted in bytes (é è à ç ê are 2 bytes each, U+00A0 is 2 too) and
  GoldSrc fonts don't guarantee U+00A0. Keep lines short; drop articles in menu items.
- **Inserted names** ({{name}} {{map}} {{game}} {{mode}}, %s) are never made to agree with:
  put a noun in front ("la map {{map}}", "le jeu {{game}}", "le mode {{mode}}") or use a
  colon ("Supprimé : {{name}}"). No elision before a placeholder ("de {{name}}", never
  "d'{{name}}": the name may start with a consonant).
- **Numbers without plural keys**: no noun that needs agreement after them: use a colon
  ("Bots : {{count}}") or a unit abbreviation.
- **Plurals** (CLDR): `_one` covers 0 and 1, `_other` the rest ("0 bot", "1 bot", "2 bots").
  `_many` (millions) is optional; we don't write it (falls back to `_other`). A `_one` text
  that would read "le 1 fichier" drops the number: "le seul fichier", "ce fichier".
  In game `_ONE` / `_OTHER` the same way.
- **Ordinals** (CLDR: one = 1, other): `_ordinal_one` "1re/1er", `_ordinal_other` "{{count}}e".
  "every 3rd wave" reads best as "toutes les {{count}} vagues" (`_ordinal_other`) and "à chaque
  vague" style for one ("chaque {{count}}re vague" only if the placeholder must stay).
  Race places in game: `RC_PLACE = %d` with « en position %s » (`%de` gave « 1e » for the winner; app: 1er, 2e).
- **Elision and contractions** are mandatory: l'app, d'abord, du serveur, au bot, des maps.
  "l'app" (feminine: "l'app est à jour"), "le PC" not used: say "l'ordinateur".
- Units: o / Ko / Mo / Go (octets), ms, s, min, h, j (days), Hz, kHz, fps (FPS).
- Key names on French (AZERTY) keyboards: Ctrl, Maj, Alt, AltGr, Suppr, Retour arrière
  (short: Retour arr.), Entrée, Échap, Espace, Tab, Inser, Début, Fin, Page préc., Page suiv.,
  Verr. Maj, Pause; Clic gauche / droit / molette (bouton du milieu), Bouton souris 4/5,
  Molette haut / bas, Pavé num. On a Mac the app shows ⌘ ⌥ ⇧ ⌃.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X,
Metamod(-P/-R), ReHLDS, ReGameDLL, Reunion, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB,
E-Bot, playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands
(`/rtv`, `/ready`, `nominate`, `/lr`), cvars, file names, key names inside `{{...}}`, MR12/MR15,
HLTV, RCON, UPnP, SteamID, FastDL, Quake announcer lines (First Blood, Headshot, Godlike),
CS radio lines ("Fire in the hole!"), Half-Life soundtrack names, bot command examples
(misc `botCommands.lines.*`: "go b", "rush a"; the bot parser reads English).

## Gameplay terms

| English | fr | Notes |
|---|---|---|
| round | round (le round, les rounds) | what French players say; never "manche" |
| match | match (le match) | the 5v5 mode: « Match (5v5) » |
| game (a running session) | partie | "start a game" = lancer une partie; the program is « le jeu » |
| map | map (la map, les maps) | feminine, as French players say; never "carte"; names untranslated |
| game mode / mode | mode de jeu / mode | |
| mod (installed) | mod (le mod) | |
| bot / bots | bot / bots | |
| team / teammate | équipe / coéquipier (les coéquipiers) | "mate" only in chat |
| Terrorists / T | Terroristes / T | les T |
| Counter-Terrorists / CT | Antiterroristes / CT | les CT |
| frag / kill | frag / kill (un kill, les kills) | "tuer" as the verb; scoreboard "Kills" |
| death | mort | |
| headshot | headshot (HS) | |
| spawn / respawn | spawn / respawn (le spawn, le respawn); verbs apparaître / réapparaître | button « Réapparaître »; "spawner" ok in Studio for creatures |
| spawn protection | protection au spawn | |
| freeze time | freeze time | |
| buy menu / buy time | menu d'achat / temps d'achat | |
| money | argent | `$16,000` stays |
| bomb / bomb site | bombe (C4) / site (site A, site B) | "le site de la bombe" in long text |
| plant / defuse | poser / désamorcer | planter (player) "le poseur"; defuse kit = kit de désamorçage |
| hostage | otage | sauver les otages |
| knife | couteau | knife round = round au couteau |
| AWP, Scout, Deagle, AK, M4 | as the game shows | |
| HE grenade, flashbang, smoke | HE (grenade HE), flash, smoke (fumigène) | "nade" = grenade |
| friendly fire | tir allié | "FF" ok in compact spots |
| bunnyhop | bunny hop, bhop | |
| camp / camper | camper / campeur (players say "un campeur") | |
| rush | rush, rusher | |
| eco / clutch | éco / clutch (clutcher) | |
| spray (logo) / spray (bullets) | spray / sprayer | |
| warmup | warmup (le warmup) | French players say warmup; "échauffement" reads formal |
| half-time / overtime | mi-temps / prolongations | |
| tactical pause | pause tactique | |
| captain / side | capitaine / côté | |
| draw | égalité | |
| ready / not ready | prêt / pas prêt (of a team or "Statut : prêt") | commands kept |
| scrim / pick-up game | scrim / mix | |
| pub server | serveur public | |
| lobby | lobby | the players on a server |
| regular (player/bot) | habitué | |
| player slot | slot | |
| spectator / spectate | spectateur / regarder (spec) | |
| scoreboard | tableau des scores | |
| kill feed | kill feed | |
| crosshair | viseur | |
| radar / HUD / FPS / ping / lag / AFK | radar / HUD / FPS / ping / lag / AFK | |
| tilt | tilt, être tilt | |
| callouts | callouts | les callouts de Mirage |
| hold an angle | tenir un angle | |
| lurker | lurker | |
| trash talk / teabag | trash talk / teabag | |
| wallhack, aimbot, spinbot, triggerbot | wallhack (wh), aimbot, spinbot, triggerbot | |
| hacker / cheats | cheateur / cheats | French players say "cheateur"; bot style « Hackers » kept as a name |
| God mode / noclip | mode Dieu / noclip | |
| difficulty | difficulté | Facile, Normal, Difficile, Expert |
| personality | personnalité | Simple, Léger, Normal, Fort, Exagéré |
| vote / rock the vote | vote / Rock the Vote (rtv) | |
| nominate | nominer | |
| map rotation / next map / map change / map restart | rotation des maps / map suivante / changement de map / redémarrage de la map | |
| time limit | limite de temps | |
| knocked down / downed (revivable) | à terre | revive = relever; bleed out = se vider de son sang |
| fall (height) | chute, tomber | |
| race (WC3) | race (la race, as French WC3 says) | |
| say (chat command) | écrire /rtv dans le chat | |

## Admin actions

| English | fr | Notes |
|---|---|---|
| kick | kicker / kick (le kick) | |
| ban / unban | bannir / débannir; noun ban (le ban, les bans) | "ban de 1 h", "ban définitif" |
| mute / unmute / gag | rendre muet / rendre la parole; gag kept | « Muet » as a state |
| slay / slap | slay / slap ("tuer (slay)" in long text) | admins say slay/slap |
| freeze / unfreeze | geler / dégeler | |
| Bring to me / Go to them | Amener à moi / Aller vers lui | |
| roles | Propriétaire, Admin, Modérateur, VIP | in-game tags [OWNER] stay |

## App terms

| English | fr | Notes |
|---|---|---|
| app | app (l'app, feminine) | |
| game (the program) | jeu | |
| computer | ordinateur | "the computer running Loner-Strike" = l'ordinateur où tourne Loner-Strike |
| phone / phone panel | téléphone / panneau téléphone | |
| server / dedicated server | serveur / serveur dédié | |
| host / hosting | héberger / hébergement | "a game you host" = une partie que tu héberges |
| run (a server/program runs) | tourner | « En cours » badge; "keeps running" = continue de tourner |
| run (a command) | exécuter | |
| machine (rented) | machine | |
| set up / setup | installer / installation; configurer | "Run full setup" = Lancer l'installation complète |
| Repair | Réparer | |
| build / compile | compiler | "didn't build" = la compilation a échoué |
| plugin | plugin (le plugin) | |
| add-on | add-on (l'add-on, les add-ons) | kept: what French gamers say |
| preset | préréglage | kept French: Steam/Windows FR |
| Settings / setting | Paramètres / paramètre, option | a mode's settings = les paramètres du mode |
| defaults / reset | valeurs par défaut / réinitialiser | "Restore defaults" = Rétablir les valeurs par défaut |
| backup / back up / restore | sauvegarde / sauvegarder / restaurer | |
| update | mise à jour / mettre à jour | |
| download / upload | télécharger / envoyer (mettre en ligne) | |
| install / uninstall | installer / désinstaller | |
| folder / file | dossier / fichier | |
| log | journal (log) | "game log" = journal du jeu; logs in tech context "logs" |
| console | console | |
| token, QR code, port, router, firewall, relay | jeton, QR code, port, routeur, pare-feu, relais | |
| CrossOver bottle | bouteille CrossOver (bottle) | CrossOver FR says "bouteille" |
| favorite / hidden | favori / masqué | |
| built in | intégré | |
| card (tile) | carte (UI tile) | never confuse with map |
| pack | pack | map pack = pack de maps |
| skin / player model | skin / modèle de joueur | |
| sound pack / track | pack de sons / piste | |
| screenshot | capture d'écran | |
| sign out | se déconnecter | |
| AI agent | agent IA | |
| AI Conversation | Conversation IA | longer: conversation par IA |
| AI & voice (tab) | IA et voix | |
| on / off (state) | activé / désactivé | toggles: Oui / Non in menus |
| join (a server) | rejoindre | busy « Connexion à {{name}}… » |
| invite | invitation | |
| just now | à l'instant | |
| Often / Sometimes / Rarely | Souvent / Parfois / Rarement | |

## Page names (identical everywhere)

| English | fr |
|---|---|
| Play | Jouer |
| Bots | Bots |
| Rules | Règles |
| Fun / Fun & effects | Fun / Fun et effets |
| Add-ons | Add-ons |
| Rotation & extras | Rotation et extras |
| Players | Joueurs |
| Moderation | Modération |
| Stats | Stats |
| Admins | Admins |
| Welcome page / screen | Page d'accueil / Écran d'accueil |
| Play with friends | Jouer entre amis |
| Find servers | Trouver des serveurs |
| Maps | Maps |
| Mods | Mods |
| Skins & models | Skins et modèles |
| Sounds | Sons |
| Get more | Obtenir plus |
| Servers | Serveurs |
| Tools | Outils |
| Settings | Paramètres |
| Community | Communauté |
| Overview (server tab) | Vue d'ensemble |
| Health (server tab) | État |
| Who can join | Qui peut rejoindre |

## UI verbs

| English | fr |
|---|---|
| Save / Saving… / Saved | Enregistrer / Enregistrement… / Enregistré |
| Cancel / Close / Back / OK | Annuler / Fermer / Retour / OK |
| Try again / Retry | Réessayer |
| Undo / Redo | Annuler / Rétablir |
| Add / Remove / Delete / Clear | Ajouter / Retirer / Supprimer / Effacer (Vider for a list) |
| Install / Reinstall / Update | Installer / Réinstaller / Mettre à jour |
| Start / Stop / Restart | Démarrer (Lancer a game) / Arrêter / Redémarrer |
| Open / Show / Hide | Ouvrir / Afficher / Masquer |
| Copy / Copied / Paste | Copier / Copié / Coller |
| Import / Export | Importer / Exporter |
| Rename / Edit | Renommer / Modifier |
| Search / Look again / Check again | Rechercher / Chercher à nouveau / Vérifier à nouveau |
| Switch / Change | Changer / Basculer |
| Pick / Choose / Browse | Choisir / Parcourir |
| Refresh / Reset | Actualiser / Réinitialiser (never mixed) |
| Got it / Done | Compris / Terminé |
| Dismiss | Ignorer (toast: Fermer) |
| Couldn't … | Impossible de … ({{reason}}). |
| Couldn't reach the app | Impossible de joindre l'app. |

## Setting option labels (game file GMS_*, quoted in rules notes)

Fixed = Fixe, Fill server = Remplir le serveur, Per human = Par humain, Normal / Minimal /
Radio / Off = Normal / Minimal / Radio / Désactivé, Friendly / Normal / Toxic = Sympa /
Normal / Toxique, Closet / Mixed / Rage = Discret / Mixte / Rage, Plain / Mild / Normal /
Strong / Exaggerated = Simple / Léger / Normal / Fort / Exagéré, Rarely / Their own way /
Mostly / Always = Rarement / À leur façon / Presque toujours / Toujours, Players vote = Les
joueurs votent, Next on the list = Suivant dans la liste (le mode), Random from the list = Au hasard
dans la liste, "Bots can be rude" = Bots grossiers autorisés, "Bots answer you" = Les bots te
répondent, "Spawn protection" = Protection au spawn, "Welcome screen" = Écran d'accueil,
None / Remove / Random = Aucun / Retirer / Aléatoire, "Every mode" = Tous les modes.

## Bot styles

Original, Lobby de débutants (Newbie lobby), Serveur public (Pub server), Lobby mixte, LAN
party (kept: French LAN culture says "LAN"), Matchmaking, Vieille école (Old-timers),
Vétérans, Concentrés (Locked in), Dieux (Gods), Hackers.

## Mode names

Kept (worldwide names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie Escape, Surf,
Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero,
Battle Royale, Scoutz & Knivez. Translated: Classique, Chacun pour soi (Free for all; "FFA"
also understood), Gun Game (Équipes) / Gun Game (Solo), Match (5v5) ("mode Match"), Arène au
couteau, Pistolets uniquement, Deagle uniquement, AWP uniquement, Guerre de grenades, Fun,
Course (Racing), Dernier rempart (Last Stand), Cache-cache (Hide and Seek), Battle Royale :
Duos / Escouades, Sons Quake (announcer lines stay English).

## Feature names (feature-names.md row)

Studio de modes (Game Mode Studio; "le Studio de modes") · Studio (short) · Studio de
créatures · Studio de plugins · Menu des modes (in game, F3) · Outils · Visionneuse de maps ·
Créateur de radar · Créateur de sprays · Réparateur de nav · **Callouts** (kept) · Viseur et
config · **Replay** (kept) · **démo / démos** (French word) · **Timeline** (kept) ·
Événement personnalisé · Communauté · **Add-ons** (kept) · Préréglages · **kit** (French word)
· Badges (French word) · Bêta.

Kept, and why: French CS players say "les callouts", "le replay", "un add-on"; "Timeline" is
what French Unreal/video-editing users say ("chronologie" reads like a history book); démo,
kit, badge, bêta are French words.

## Servers, sharing and moderation

| English | fr | Notes |
|---|---|---|
| Join (button) | Rejoindre | busy « Connexion… » |
| join password / console password (RCON) | mot de passe pour rejoindre / mot de passe console (RCON) | never mixed |
| listed / unlisted | listé / non listé | "Listed on Steam" = Listé sur Steam |
| This network / Anyone with the address | Ce réseau / Toute personne ayant l'adresse | |
| Shared control | Contrôle partagé | |
| helper / owner | assistant / propriétaire | |
| take away access | retirer l'accès | |
| player slots | slots joueurs | |
| start options | options de lancement | |
| tick rate | tickrate | |
| bot brain | cerveau des bots | |
| Valve's server files | les fichiers serveur de Valve | |
| Wipe and rebuild | Effacer et reconstruire | |
| Can't reach (badge) | Injoignable | |
| crash | crash (le crash), planter | "a crashé" in chat-like text; UI: « a planté » |
| fast downloads / mirror | téléchargements rapides (FastDL) / miroir | |
| webhook / link / unlink | webhook / lier / délier | |
| SSH key / fingerprint / passphrase | clé SSH / empreinte / phrase secrète | |
| provider | hébergeur (fournisseur) | |
| Daily restart | Redémarrage quotidien | |
| vote kick / vote ban | vote kick / vote ban | |
| chat log / swear filter / star it out | journal du chat / filtre à insultes / masquer par des étoiles | |
| report / handled | signalement / traité | /report kept |
| claim / unclaim (a server) | revendiquer / libérer | |
| application / applicant | candidature / candidat | |
| supporter | supporter (le supporter) | VIP supporter |
| DM (Discord) | MP | French Discord says MP |
| VIP perks / spawn gear | avantages VIP / équipement au spawn | |
| reserved slot | slot réservé | |
| Grappling hook / Double jump | Grappin / Double saut | Noclip kept |
| Stats & ranks / rank | Stats et rangs / rang | K/D, HS kept; Acc. = Préc. |
| tag (chat) | tag | |
| activity log lines | 3rd person passé composé | "Started the server" = A démarré le serveur |
| delay (HLTV) / broadcast | délai / diffusion | |
| Cloudflare / provider UI names | kept in English | Zero Trust, Tunnels, droplet |

## Backend messages (server.json)

| English | fr | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | Impossible de X ({{reason}}). | reason stays at the end |
| Couldn't reach {{host}} | Impossible de joindre {{host}} | |
| hidden server | serveur caché | |
| install record | registre d'installation | |
| put back (files) | remettre en place | |
| creature / NPC | créature / PNJ | French gamers say PNJ |
| graph (Studio) | graphe | |
| source (editable) | source (code source) | |
| brush / face / entity | brush (le brush) / face / entité | mappers say brush |
| texture / WAD / prefab / visgroup | texture / WAD / prefab / visgroup | |
| overview (radar image) | overview | |
| place name (nav) | nom de lieu | BombsiteA kept |
| map knowledge | connaissance de la map | |
| report (Health/simulation) | rapport | player reports = signalement |

## Map editor (editor)

| English | fr | Notes |
|---|---|---|
| pick / what's picked | sélectionner / la sélection | "Pick something first" = Sélectionne d'abord quelque chose |
| world brush / brush entity / point entity | brush du monde / entité brush / entité ponctuelle | |
| key / value (entity) | clé / valeur | keyboard key = touche; key set = jeu de touches |
| set off / sets off / set off by | déclencher / Déclenche / Déclenché par | |
| compile / playtest / publish | Compiler / Tester en jeu / Publier | |
| leak / pointfile | leak (fuite) / pointfile | |
| Budget (limits panel) / Checks | Limites / Vérifications | levels: Problème / Avertissement / Note |
| Inspect / Outline / History | Inspecteur / Structure / Historique | |
| Content browser / drawer / Mine | Navigateur de contenu / Tiroir de contenu / Les miens | |
| cordon / seal | cordon / scellement | |
| frame (camera) | cadrer | |
| pane / dock / float | vue / ancrer / détacher | |
| Top / Front / Side | Dessus / Face / Côté | |
| tools Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure, Hint | Sélection, Déplacer, Pivoter, Redimensionner, Sommet, Bloc, Découpe, Entité, Texture, Mesurer, Indice | |
| hollow / carve / merge | évider / creuser / fusionner | |
| tie to entity / move to world | lier à une entité / renvoyer au monde | |
| flip / rotate / snap | retourner / tourner / aimanter (snap) | "Aimanter à la grille" |
| grid / unit | grille / unité | |
| texture lock / scale lock | verrouillage de texture / d'échelle | |
| roll / pitch / yaw | roulis / tangage / lacet in help; labels Roll / Pitch / Yaw kept in compact fields | |
| wireframe / textured / flat | filaire / texturé / plat | |
| right-drag / scroll | glisser clic droit / molette | |
| Transform | transformation | |

## Tools (tools, toolsCommon, panels, viewer, navfix, doctor, health...)

| English | fr | Notes |
|---|---|---|
| Map editor / Map doctor / Map simulator / Map viewer | Éditeur de maps / Docteur de maps / Simulateur de maps / Visionneuse de maps | |
| Nav fixer / Radar maker / Spray maker | Réparateur de nav / Créateur de radar / Créateur de sprays | |
| Bot people / Crosshair & config / Textures & models | Personnalités des bots / Viseur et config / Textures et modèles | |
| recording (Replay) / bot thoughts / trace | enregistrement / pensées des bots / trace | |
| History & restore / version | Historique et restauration / version | |
| focus mode | mode focus | |
| spot / Go to / bookmark | endroit / Aller à / favori (signet) | |
| hint (bot marks) | indice (hint) | kinds: Spot de camp, Spot de sniper, Point de tenue, Bouton, Saut, S'accroupir, Zone à éviter, Route préférée |
| area (nav) / link / one-way | zone / lien (connexion) / sens unique | |
| island (nav) | îlot | |
| layers / heat map / hiding spot / cover | calques / carte de chaleur / cachette / couverture | |
| Orbit / Fly / Top-down | Orbite / Vol libre / Vue de dessus | |
| check passed | réussi(e) | « 3 problèmes · 2 avertissements · 10 réussis » |
| get stuck | se bloquer / bloqué | |
| sensitivity / duck | sensibilité / s'accroupir | |
| net graph / rate / quick switch | net_graph / rate / quick switch | |
| native, forward, stock | kept | |
| decal / props | decal / props | |
| brush (paint tool) | pinceau | not the map brush |
| Zoom in / out | Zoom avant / Zoom arrière | |

## Game Mode Studio (studio, studio/nodes)

| English | fr | Notes |
|---|---|---|
| node / pin / wire / flow | nœud / pin (le pin) / câble / flux | |
| canvas | canevas | |
| Event Graph | Event Graph (kept, the named graph) / graphe d'événements | |
| event / Custom Event | événement / Événement personnalisé | |
| Function / Pure Function / Macro | Fonction / Fonction pure / Macro | |
| variable / local variable / struct / enum / array / map (collection) | variable / variable locale / struct / enum / tableau (array) / map (collection) | "Map de {{key}} vers {{type}}" |
| data table / Timeline / track / key (keyframe) | table de données / Timeline / piste / clé | |
| snippet / library / Starter library | snippet / bibliothèque / Bibliothèque de départ | |
| My mode / Make it mine | Mon mode / En faire le mien | |
| reroute point / comment | point de reroutage / commentaire | |
| breakpoint / debugger | point d'arrêt / débogueur | |
| Quick check / Full check | Vérification rapide / Vérification complète | |
| Test run / Playtest / Install | Essai / Tester en jeu / Installer | |
| Promote to Variable / Collapse to Function | Promouvoir en variable / Réduire en fonction | |
| map maker | mappeur | |
| component / mode kit / marker | composant / kit de mode / marqueur | |

### Node titles (studio/nodes.json)

Sentence case, short. Events: noun + participle ("Round commencé", "Round terminé",
"Joueur tué", "Joueur apparu", "Joueur connecté/déconnecté", "Joueur blessé", "Bombe posée /
désamorcée", "Bombe explosée"). Actions: infinitive ("Définir la vie", "Obtenir la variable",
"Donner une arme", "Faire apparaître une créature", "Retirer", "Chercher"). Getters: a noun
("Vie du joueur", "Équipe du joueur"). Questions end with " ?" ("Est en vie ?", "Est un bot ?").
Blueprint nodes: Branch "Branche", Sequence "Séquence", Do Once "Faire une fois", Gate "Porte",
Flip Flop "Bascule", For Loop "Boucle For", While Loop "Boucle While", For Each "Pour chaque",
Select "Sélectionner", Clamp "Borner", Lerp "Interpoler (lerp)", Append "Concaténer". Pins:
Then "Ensuite", True / False "Vrai" / "Faux" (Yes/No type "Oui/Non"), Each "À chaque fois",
Index "Index", Done "Terminé", Result "Résultat", Value "Valeur". Math Round "Arrondir" (never
"Round"); sound Pitch "Hauteur", angle Pitch "Pitch"; Volume (sound) "Volume" vs trigger
volume "volume de déclenchement"; Dot (product) "Produit scalaire", Cross "Produit
vectoriel"; array Item "Élément" vs game item "objet". Stock help: "Runs this node." "Exécute
ce nœud." · "Goes on when it's done." "Continue une fois terminé." · "Optional." "Facultatif."
· "Needs a wire." "Nécessite un câble." · pin and node names in help quoted « … ».

## In game (loner_fr.txt)

| English | fr | Notes |
|---|---|---|
| On / Off | Activé / Désactivé | Yes / No = Oui / Non |
| seconds | `5 s`, `0,5 s` | |
| USE key | UTILISER | key letters E, F kept |
| ultimate / cooldown (WC3) | ultime / cooldown | race names kept |
| Jailbreak: prisoner / guard / warden / rebel | prisonnier / gardien / chef (warden: "le chef", French JB servers) / rebelle | freeday, freekill, LR kept; last request = dernière volonté (LR) |
| Simon Says / red light green light | Jacques a dit / 1, 2, 3, soleil | the French names of these games |
| wave / armory / barricade / power-up | vague / armurerie / barricade / power-up | |
| down / out (LST, BR) | à terre / éliminé | |
| loot / crate / squad / zone | loot (looter) / caisse / escouade / zone | |
| perk / turret | perk / tourelle | |
| rarity | Commun, Peu commun, Rare, Épique, Légendaire | |
| compass | N, NE, E, SE, S, SO, O, NO | |
| race place / lap | `%de` / tour | checkpoint kept |
| bot chatter / bot chat | voix des bots / chat des bots | |

## Settled while translating (2026-12-05)

| English | fr | Notes |
|---|---|---|
| teach bots a map / learn a map | apprendre la map aux bots / apprendre la map | busy « Apprentissage de la map aux bots… »; Re-learn = Réapprendre |
| Playtest / Test run | Tester en jeu (noun: test en jeu) / Essai | |
| Budget / Outline / Inspect / Compile (editor dock tabs) | Limites / Structure / Inspecteur / Compilation | button stays « Compiler » |
| bookmark (view) | favori | |
| nudge / box select | décaler / sélection par cadre | |
| Delay / Retriggerable Delay (Studio) | Délai / Délai redéclenchable | |
| Gate (Studio) / Door component | Porte / Porte minutée | |
| knocked down (kd~) / downed (revive components) | à terre / au sol | Get Up = Remettre debout; Revive = relever |
| Break X / Make X (Blueprint) | Décomposer X / Créer X | |
| velocity / speed | vélocité / vitesse | kept apart in node names |
| tier (creatures, waves) | niveau | « Niveau 2 » |
| pickup / mystery box / supply drop | bonus / boîte mystère / largage | |
| wave spawner / round table | générateur de vagues / table des rounds | |
| stand-in model / home range | modèle de remplacement / rayon d'action | |
| Half-Life creature names | kept | headcrab, houndeye, gonarch, snark, vortigaunt |
| Bot people (tool) / kinds of people | Personnalités des bots / types de personnalités | |
| regulars (bots) | habitués | |
| hacker (cheating bot, in prose) | cheateur; the bot style name stays « Hackers » | |
| How blatant (setting) | Discrétion: Discret / Mixte / Rage | |
| Bots answer your chat | Les bots te répondent | |
| report (Health, simulation) / report (player) | rapport / signalement | |
| DM / gl hf | MP / gl hf | |
| Backups & defaults (page) | Sauvegardes et valeurs par défaut | |
| On the Loner-Strike server list | Dans la liste des serveurs Loner-Strike | |
| Who can join / Listed on Steam / Anyone with the address | Qui peut rejoindre / Listé sur Steam / Toute personne ayant l'adresse | |
| Fast downloads | Téléchargements rapides | |
| Security and health (panel) | Sécurité et état | |
| player kill feed "died" | meurt | present tense, gender-neutral |
| Live / gl hf in game (SC_LIVE) | LIVE / Bonne chance, amusez-vous bien | |
| bot command examples, radio and announcer lines | English | bot parser reads English |
| kill on sight (Jailbreak) | à abattre | HUD « À abattre : %s » |
| Simon Says / red light green light | Jacques a dit / 1, 2, 3, soleil | calls FEU ROUGE / FEU VERT |
| duels: shot for shot / gun toss / dodgeball | tir pour tir / lancer d'arme / balle aux prisonniers (HE) | |
| muted (player, in game) | « Ton chat est coupé » / « Ton micro est coupé » | avoids muet/muette |
| perks (LST/BR) | Costaud, Mains rapides, Double tap, Relève rapide, Pieds légers | |
| one-hit kills / double pay / airstrike | one-shots / paie double / frappe aérienne | |
| meeting / voted out | réunion / exclu | |
| name inserted in a toast | colon form « Enregistré : {{name}} » | no agreement with names |
| fill-ins (chat message tokens) | variables | |
| package (Publish zip, Community) | paquet (Créer le paquet, Paquets, Création du paquet…) | never « package » |
| knockback (ZE/ZP) | knockback | « recul » is weapon recoil |
| Live (match status) | Live | « En direct » is TV wording |
| busy label of Remove / Delete | Retrait… / Suppression… | busy label follows its button verb |
| mute (app) / Until removed | mute (« {{name}} est mute ») / Jusqu'à levée | |
| timed ban / permanent ban | ban temporaire / ban définitif | |
| Make admin | Nommer admin | not « Passer admin » |
| slay (admin verb in a list) | slayer | |
| cover card (Community) / listing | image de couverture / fiche | |
| Bot support (Community) | prise en charge des bots | « support » is a false friend |
| Any (filter value) | Peu importe | |
| Add to Community / Browse Community | Ajouter à la Communauté / Parcourir la Communauté | quoted as « Ajouter à la Communauté » |
| Loner-Strike's own servers | serveurs officiels de Loner-Strike | not « propres à » |
| Chat to everyone / team chat | chat général / chat d'équipe | |
| tilty (people trait) | tilté | |
| Keep it safe (server) | sécuriser / sécurisé | not « garder sûr » |
| internet (in prose) | internet, lowercase | « Internet » only for a tab/UI name |
| spectating (the user) | en spec, en mode spectateur | never « tu es spectateur » |
| 3D view movement keys | Z Q S D, A/E (haut/bas) | the views read physical key positions (AZERTY) |
| percent in game | `%d %%`, `+50 %` | plain space, like : ; ! ? |
| "{{x}} recorded / left / so far" | colon or noun form: « Écoulé : {{time}} », « Encore environ {{duration}} » | no agreement with an inserted duration |
| pan (camera) / fly camera | déplacer la vue / caméra libre | |
| Amount (Studio pins) | Quantité | « Montant » only for money |
| map layer / Times (node) / frame (limits) | étage / Nombre de fois / image | |
| strafe left / right (buttons) | Pas à gauche / Pas à droite | |
| safe zone | zone de sécurité | Studio and game (CP_SAFE_ZONE_M) |
| Wedge (editor shape) | Cale | |
| Pick Random / Find (nodes) | Choisir… au hasard / Chercher… | |
| Hammer mouse-look key | W | physical KeyZ on AZERTY |
| date in a sentence ({{whenText}}) | parentheses: « la version ({{whenText}}) » | whenText can be « Aujourd'hui à 14:05 » |
| wire X into Y (Studio checks) | brancher X sur Y / « branché » | as nodes.json pins (« Le joueur branché ») |
| interactable | objet interactif | |
| bad or repeated id | id invalide ou en double | |
| Studio checks: node titles | quoted « … » when multi-word (« Délai redéclenchable », « Bots : offre ») | |
| recovery copy / draft / Recover / Discard | copie de récupération / brouillon / Récupérer / Jeter | toolsCommon:drafts |
| unsaved changes (quit dialog) | modifications non enregistrées; quitGuard.where.* carry the preposition (« dans l'éditeur de maps ») | |
| run-time error / crashed | erreur d'exécution / a crashé | |
| stock maps | maps de base | |
| AMXX compiler diag: array / tag / deprecated | tableau / tag / obsolète | |

## 2.0 terms

Settled 2026-12-21 for the 2.0 pass (from terms-2.0.md). Use these words everywhere: sidebar,
tabs, sentences, server.json, Studio nodes, loner_fr.txt. Same tu, typography and gender rules as above.

- Career → **Career** (name, never « carrière »; feminine: « ta Career », « une nouvelle Career »); « le mode Career » where a noun is needed
- Careers (list) → **Careers** (« Tes Careers »)
- New career → **Nouvelle Career**
- Home (career tab) → **Accueil**
- The week / Week → **La semaine / Semaine**
- Locker room → **Vestiaire** (le vestiaire: the clan's IRC chat, the team's own room)
- Team (tab) → **Équipe**
- League → **Ligue**
- Web (in-app browser) → **Web**
- Career settings → **Paramètres de la Career**
- Living world → **Monde vivant**; presets Focused / Lively / Full → Concentré / Animé / Complet
- Custom world → **Monde personnalisé**
- clan → **clan** (le clan; never club/guilde)
- clan tag → **tag de clan** (shipped)
- clan fund → **caisse du clan**
- night → **soirée** (one evening's game; never « nuit »): soirée de match, soirée scrim, soirée de cup
- match night → **soirée de match**
- scrim → **scrim** (le scrim, les scrims; glossary)
- rest night / free day → **soirée libre / jour libre**
- Play it / Watch / Let bots play → **Jouer / Regarder / Laisser jouer les bots**
- hidden server → **serveur caché** (glossary)
- Match simulation → **Simulation des matchs**; Quick / Light / Balanced / Full → Rapide / Légère / Équilibrée / Complète
- Tryouts (page) → **Recrutement** (a candidate is « en test », what French clans said)
- Transfers → **Transferts**
- roster lock → **gel du roster** (French esport word)
- ringer → **merc** (le merc, les mercs; « mercenaire » in long prose; what French clans said)
- bench → **banc** (« sur le banc »; the player: le remplaçant)
- Captain / Coach (role) → **Capitaine / Coach**
- caller / in-game leader (IGL) → **caller / IGL** (« leader in-game » once in long help)
- Entry, AWPer, Lurker, Support, Anchor → **kept English** (l'entry, l'AWPer, le lurker, le support, l'anchor)
- morale / form / nerve → **moral / forme / sang-froid**; on fire / steady / a bit cold → en feu / régulier / un peu froid
- Played together (chemistry) → **Saisons ensemble** (concept: automatismes)
- Scrim reputation → **Réputation en scrim**
- rival / Rival skill → **rival / Niveau des rivaux**; Gentle / Normal / Steep → Doux / Normal / Relevé
- Consequences → **Conséquences**; Relaxed / Standard / Hardcore → Détendu / Standard / Hardcore
- Pace → **Rythme**; Your own pace / Real time → À ton rythme / Temps réel
- Open, Main, Premier, Invite → **kept** (division names)
- playoffs / semifinal / final / table → **playoffs / demi-finale / finale / classement**
- Weekend cup / Regional cups → **Cup du week-end / Cups régionales** (la cup: what the French scene said)
- World Cyber Gathering → **kept**
- Hall of Fame / Legacy / finale → **Hall of Fame / Héritage / Dernier chapitre** (« finale » is the final match)
- Trophy cabinet / Scoreboards → **Vitrine à trophées / Tableaux des scores**
- Gear (era hardware from the fund) → **Matos** (« équipement » is in-game gear)
- Away → **Absents** (a person: absent)
- Make a player → **Créer un joueur**
- Co-op / officer → **Coop / co-leader** (French clan word for a friend with admin rights)
- Practice → **Entraînement**
- Drills → **Exercices**
- Dry run → **Répétition à blanc**
- Practice match / sparring clan → **Match d'entraînement / clan d'entraînement**
- Lineup library / Jump throw key → **Bibliothèque de lineups / Touche de jumpthrow**
- Tactics (tool) → **Tactiques**
- plan / Playbook / Saved throws → **plan / Playbook / Lancers enregistrés**
- Plan trail → **Tracé du plan**
- Quick play → **Partie rapide**
- Match reviews / the coach → **Analyses de match / le coach**; a review → une analyse
- Quick bot test → **Test rapide des bots**
- test range → **stand de tir**
- Weapon Studio / Class Studio / Skin Studio → **Studio d'armes / Studio de classes / Studio de skins** (like Studio de créatures)
- Weapons & items → **Armes et objets**
- base weapon → **arme de base**
- class → **classe**
- power / ability → **pouvoir / capacité** (a capacité fires up to 4 pouvoirs)
- sticker / recolor → **sticker / recolorer** (noun: recoloration)
- Mode balance / Bot people / Bot chat → **Équilibrage des modes / Personnalités des bots / Chat des bots**
- AI Conversation → **Conversation IA** (glossary; never Chatty bots / Smarter chat)
- Bot voices → **Bots au micro** (« Voix des bots » is already bot chatter, the radio-style callouts)
- voice pack / pack lines / live lines → **pack de voix / répliques du pack / répliques en direct**
- Talk vs type → **Parler ou écrire**
- Mic spammers → **Spammeurs de micro**
- Men and women → **Hommes et femmes**
- Memory / Bots remember you → **Mémoire / Les bots se souviennent de toi**
- Bot friends → **Bots amis**
- looks (Photo, Model, Voice) → **Apparence (Photo, Modèle, Voix)**
- AI & voice (server tab) → **IA et voix** (glossary)
- Overlay / overlay key → **Overlay / touche de l'overlay** (l'overlay, masculine)
- In-game menu → **Menu en jeu**
- Phone page / Use on your phone → **Page téléphone / Utiliser sur ton téléphone**
- borderless window → **fenêtre sans bordure**
- Share / share card → **Partager / carte de partage**
- Steam Deck controls → **Commandes Steam Deck**
- Get maps & more (sidebar) → **Maps et plus** (« Obtenir plus » kept for the old page name)
- Create / Host / Library (hub sections) → **Créer / Héberger / Bibliothèque**; My library → Ma bibliothèque
- Scouting (tab) / scouting report → **Repérage / rapport de repérage**; Recruit → **Recruter** (sign a player = recruter)
- player card stats Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → **Visée / Réflexes / Sang-froid / Jeu d'équipe / Utilitaires / Agressivité**; Position → **Poste**; Numbers (card) → **Stats**
- sits out → **sur la touche**; starter → **titulaire**; worn out / tired → **à bout / fatigue**
- HLTV crowd / viewers → **public / spectateurs**; reputation words Shady / Unknown / Respected / Famous → Louche / Inconnu / Respecté / Célèbre
- cheating claim → **accusation de cheat**; verdicts Cleared / Not proven / Guilty → **Blanchi / Non prouvé / Coupable**
- rivalry tags DERBY / GRUDGE, Heated / Bad blood → **DERBY / REVANCHE, Tendue / Haine**
- Spray pool (bots) → **Sprays des bots**; Soundboard → **soundboard** (kept); voice model → **modèle vocal**
- Bot friends' Bring / Always bring → **Inviter / Toujours inviter**
- forfeit / no-show → **forfait / absence** (« Absences dans cette Career : 3 »)
- match week / off-season → **semaine de match / intersaison**
- chip in (to the fund) → **cotiser**; prize money → primes; signing fee → prime de signature
- overrule (a call) → **passer outre** (« Tu l'as contredit » for "you overruled him"); suggest → proposer
- trade (a kill) → **trader** (« s'est fait trader »)
- poaching / poach → **débauchage / débaucher**
- PUG / pickup games → **PUG / mix** (« Mix sur #pickup »)
- tier (league editor) → **division**
- Custom world badge CUSTOM / "marked Custom" → **PERSO / marquée « Perso »**
- jerseys / crest / patch → **maillots / blason / écusson**; Crest & tag → Blason et tag
- decal / MVP trim / engraved gun → **sticker / liseré MVP / arme gravée**
- milestone / highlights → **palier / temps forts**
- Game feel in matches → **Ambiance en match**
- invalid solid / Triangulate (editor) → **solide invalide / Trianguler** (busy « Triangulation… »)
- Terrain tool: Raise / Lower / Flatten / Smooth / Noise / Walkable → **Élever / Abaisser / Aplanir / Adoucir / Bruit / Praticable**; heightmap kept; cell → case
- surf ramp / Ramp tool → **rampe de surf / outil Rampe**; Bank → Inclinaison; end caps → embouts
- decal, sky box → **kept** (le decal, la sky box); texture lights → **textures lumineuses**; compile profile / switches → **profil de compilation / options**
- Timings (insights panel) → **Temps de trajet**; stuck spots → endroits bloquants; hot spot → point chaud
- weapon test / Time to kill / Win share → **Test d'arme / Temps pour tuer / Part de victoires**; stock weapon → arme de base
- dispute (league, Locker room) → **réclamation**; IRC client lines: « * X a quitté (…) », « * X s'appelle maintenant Y », « * topic changé : "…" »
- Lineup / Tonight's five (Career) → **Composition / le cinq de ce soir** (chat: la compo; « lineups » stays for grenade lineups)
- Scout them / scouting → **Repérage / repérer**
- Get ready (night steps) → **Se préparer**
- ready check (co-op) → **ready check** (le ready check); statuses Prêt / Pas dispo ce soir
- off-night (co-op practice logged by a friend) → **soirée perso**
- rival curve → **courbe des rivaux**
- transfer window → **mercato**
- tired (glance count) → **à plat** (invariable, gender-neutral); mood → **humeur**; Knows it (plan) → **Maîtrise**
- a person (bot chat sections, vs bot) → **un humain**; flag (bot chat condition marker) → **flag**
- Downloads & features → **Téléchargements et fonctionnalités**; speech model / order model → **modèle vocal / modèle d'ordres**
- Mode groups Weapon only / Party → **Une seule arme / Délires**
- Bot chat slots that arrive in English ({said}, {ask} in botchat-locker): frame them apart (« {other} sur irc: {said} », « ok {other}, {ask}, je le fais ce soir »); French lines leave {moment_when} out (it would type "yesterday")
- Jailbreak bot chat (warden games): Simon says → **jacques a dit**; red light green light → **1 2 3 soleil**; hide and seek → cache cache; kos / freekill / freeday / lr kept as French JB servers type them
- Game Mode Menu groups (GM_GROUP_*) → Classique / Deathmatch / Une seule arme / Zombies / Survie / Mouvement / Délires / RPG / Autres modes; Death Race kept (mode name); Practice mode → **Entraînement**
- F3 Loner-Strike menu (GM_LS_*), as the app's overlay2.menuLines: Ordres, Timeout, Bots (verrouillés), Map (verrouillée), orders Suivez-moi / Tenez ici / Allez B / Save / Drop-moi une AWP, Quitter
- GMS options (2.0): Hommes et femmes = Que des hommes / Surtout des hommes / Quelques femmes / Moitié-moitié / Que des femmes; Parler ou écrire = Écrivent toujours / Écrivent surtout / Parlent un peu / Comme sur un serveur public / Parlent surtout / Parlent toujours
- GMS options: Spammeurs de micro, Combien de bots = Rares / Quelques-uns / Beaucoup, Fréquence du spam = De temps en temps / Souvent / Sans arrêt, Musique au micro, Spam de sons, Afficher ce qui a été entendu, Bots utilisent des tactiques = Jamais / Parfois / Toujours, Tracé du plan
- GMS on/off words: Activé / Désactivé (agree with a feminine/plural label: Désactivée, Activés…); "(classic ZE)" = (ZE classique); "(the game's)" = (comme le jeu); "a person" = un humain (Attendre un humain / Les bots jouent quand même)
- GMS HNS: cacheurs / chercheurs; Boost = Autorisé / Pas sur les coéquipiers / Sur personne; Slash des chercheurs; doors/breakables Retirées / Gardées
- GMS misc: Largages (supply drops), Caisses des morts (BR death crates; Death Race's are caisses piégées), Temps à terre = Pas de mise à terre / … (bleed-out), Puissance des frappes (SoccerJam kick, never « kick »), Aspiration (slipstream), frost = grenade frost, Alltalk, Bonus triple kill, Bond des zombies (leap)
- Practice in game: exercice (drill), lineup (la lineup), jumpthrow, Test des flashs, Stand de tir, tracé (trail), « Ton rôle » for "your part" (never « ta partie »), « Tu meurs » for "You died"/"Died" (gender-neutral)
- custom weapon (in game) → **arme perso**; class ability HUD: capacités, prêt / épuisé; Scrapbook (in game) → Tableaux des scores; lo3 "LIVE ON %d" kept; MATCH POINT → BALLE DE MATCH
- Graveyard / memorial / In memory of (Hardcore) → **Cimetière / mémorial / À la mémoire de**; badges Was Hardcore / Was Real time / Fell → Ex-Hardcore / Ex-Temps réel / Tombé
- take over a clan (Career start) → **reprendre un clan**; world seed / world code → graine du monde / code du monde; carry-overs → héritage (« Nouvelle Career avec héritage »)
- the league report (Quick sim) → **le rapport de la ligue**; stop "counted as leaving" → compté comme abandon
- gear items: PSU → alim; spare parts box → caisse de pièces détachées; Gear shop → Boutique de matos; engraved gun / MVP trim / clutch decal → Arme gravée / Liseré MVP / Sticker de clutch
- call (verb, the caller) → **caller** (« {{name}} calle », « Qui calle », « C'est toi qui calles »); scrim rep levels New / No-show / Flaky / Reliable → Nouveau / Absent / Pas fiable / Fiable
- Locker room memory (Career settings) → **Mémoire du vestiaire**; tryout night → **soirée de recrutement** (the game itself: « au test »)
- bot friend tag "Friend" → **Bot ami**; "X is your friend now" → « X fait maintenant partie de tes bots amis » (no gendered « ami/amie » on a bot)
- Rivalry heat HOT / WARM / COLD / FRIENDLY → **BRÛLANTE / TIÈDE / FROIDE / AMICALE**; rivalry scale Friendly / Rivals → **Amicale / Rivaux**
- Career moods −5…5 → En a fini avec toi / Colère noire / Rancune / Agacement / Froideur / Neutre / Ça va / Bonne humeur / Fidèle / Mourrait pour toi / La famille (nouns, gender-neutral)
- buy types in round results → **full buy / save / force buy** (kept); "world finals" in clan chat → « les mondiaux »
- a clan name as subject takes a singular verb (« {{clan}} gagne la {{cup}} »); counts without plural keys use « Label : {{n}} » or « N fois sur M rounds »
- Understanding what you ask (order model files) → **Comprendre ce que tu demandes**
- gamelimits "fence" (Linux sandbox for the app's commands) → **bac à sable du jeu**
- {{worldLan}} in a sentence → **la LAN {{worldLan}}** (noun in front, the name never agrees)
- approach (try to sign another clan's player, once a week) → **tentative de débauchage**; scrapbook card → tableau des scores
- tactics "stop" (a point in a group's route) → **étape**; saved throw → lancer enregistré
- custom weapon (app/server.json) → **arme personnalisée** (in game: arme perso); stock weapon / base → arme de base
- backend {{s}} (English verb "s") and {{that}} ("that/those"): kept as « usage{{s}} : {{users}} » and « ({{that}}) » (tools.classes.removeUsed*, share.stillUsed)
- tray "Next: …" → **Prochain match : {{when}} vs {{vs}} ({{map}})**; "No match night on the clock" → Aucune soirée de match programmée
- Studio node titles (2.0), Weapon Studio events: Tir d'arme perso / Tir secondaire d'arme perso / Impact d'arme perso / Projectile déclenché / Contact de projectile / Rebond de projectile / Rechargement d'arme perso / Arme perso sortie / Kill à l'arme perso / Objet perso utilisé / Arme perso achetée (titles say « arme perso », help says « arme personnalisée (Studio d'armes) »)
- Studio node titles (2.0), Weapon Studio: Arme perso en main / Tient l'arme perso ? / A l'arme perso ? / Retirer l'arme perso / Ouvrir le menu des armes; Bot Say → **Bot : dire**
- Studio node titles (2.0), classes and powers: Classe choisie / Capacité utilisée / Définir la classe / Classe du joueur / Est de la classe ? / Utiliser une capacité / Réinitialiser le cooldown de capacité / Ouvrir le menu des classes / Appliquer un pouvoir / Retirer les pouvoirs / A le pouvoir ?
- Power names (Studio, Class Studio): Ralentissement, Gel, Brûlure, Poison, Marque (lueur rouge), Knockback, Soin, Vitesse, Bouclier, Bonus de dégâts, Invisible, Gravité, Double saut, Escalade des murs, Jetpack; Strength = Force, By = Par
- Studio node titles (2.0), hints: Spot d'indice le plus proche / Spot d'indice au hasard / Tous les spots d'indice; hint kind Base spot → Spot de base
- Studio node titles (2.0), Jailbreak: Chef désigné / Ordre donné / Prisonnier à abattre / Freekill commis / Début de dernière volonté / Fin de dernière volonté / Cellules ouvertes / Chef actuel / Est à abattre ? / Donner un ordre (order choices as loner_fr.txt JB_ORDER_*)
- Studio node titles (2.0), Race and ZE: Course lancée / Checkpoint franchi / Tour terminé / Ligne d'arrivée franchie / Course terminée / Position dans la course; Premier zombie choisi / Joueur infecté / Bouton pressé par un humain / Évasion ouverte / Évasion réussie / Fin du round d'évasion / Est un zombie ?
- bot chat line (Chat des bots page) → **réplique** (shipped: « répliques de botchat.ini »); section → section; sections where "it" is the bot: present tense, no subject (« Meurt », « Se fait knifer », « On lui demande son arme »), no « il est … » adjectives
- Jailbreak warden sections (chatlines jbw_*) → « Chef Jailbreak : … »; "Do something crazy" → « Fais un truc de ouf »
- speech model (Talk to the bots, STT) → **modèle de parole** (shipped bots.json); live lines voice model → **modèle vocal** (des répliques en direct); Talk to the bots → **Parler aux bots** (shipped)
- AI Conversation tiers Light / Full → **Léger / Complet** (shipped bots.json); model sizes Base / Small / Big → Base / Petit / Grand
- Set Class (Studio node) → **Définir la classe**; Remix… (button) → Remixer…; stock player (Class Studio) → joueur de base; Pushed by hits → Poussée des impacts; Knockback taken → Knockback subi
- Build a drill (Practice) → **Créer un exercice**
- co-op Clans you play in / Join a friend's clan → **Clans où tu joues / Rejoindre le clan d'un ami**
- coach's map (coachnotes) → **schéma du coach** (never « carte » for a map); league table heads P / W / L → J / V / D; form chips W / L / D → V / D / N
- terrain / surf ramp piece → **morceau**; Falloff (sculpt brush) → **Atténuation**; Resample → **Rééchantillonner**; Background pictures (editor) → **Images de fond**; portals (VIS, .prt) → **portails**
- Quick bot test effects: Stuck spots → **Endroits bloquants**; Test plans (Health) → **Tester les plans**; plan given up → abandonné
- Locker room era words: frag movie → **une frag movie**; broadband/DSL → **ADSL**, dial-up → **56k**; "ok grandpa" (to anyone, gender-neutral) → **ok l'ancêtre**
- Jump to (search, nav) → **Aller à** (button « Aller à… »)
- Skin Studio recolor modes Tint / Hue / Color → **Coloration / Teinte / Couleur** (states Colorée / Teinte N° / Recolorée); model slots First person / In hands / On the ground → Première personne / En main / Au sol
- Shop prices (lst_shop_scale) → **Prix de la boutique**; LST shop → armurerie (glossary)
- Weapon Studio stats: spread → **dispersion**, pellets → plombs, clip / spare ammo → chargeur / munitions de réserve, rate → coups par minute, fuse → détonateur, split / children / Part only → division / fragments / Fragment uniquement; fire modes Semi-auto / Auto / Rafale / Pompe / Verrou; triggers Tir / Tir secondaire
- Tactics templates and roles: CS slang kept (Rush, Exec, Split, Default, Fake, Stack, Anti-éco, Rush éco; AWPer, Entry fragger, Lurker, Anchor, Rotator, Caller); Bomb carrier → Porteur de bombe; Playbook kept
- Share cards: sizes Wide / Square / Story / Whole page → Large / Carré / Story / Page entière; caption → légende; squad → escouade
- Export for any server → **Exporter pour n'importe quel serveur**; Chat commands (server tab) → **Commandes du chat**
- Career notifications: quiet hours → heures calmes; tray → zone de notification; menu bar (Mac) → barre des menus
- Memory bot chat {moment_detail} ("1v3" or empty): write it right after « clutch » (« le clutch {moment_detail} », « mon idole du clutch {moment_detail} ») so an empty value still reads; a remembered person → « la légende », « l'as du cut » (no « le mec »)
- Mode setting On/Off values: agreeing forms (Activée, Désactivées) are fine; a rules note that quotes one must match the label exactly.
- World finals LAN: « la LAN {{worldLan}} » (de la LAN…, à la LAN…), never « le/du/au {{worldLan}} ».
- Named bots (people tab) → **Bots nommés**; hobbies / a hobby → **Passions / passion** (shipped people.json)
- Get maps (button) → **Obtenir des maps** (sidebar Get maps & more → Maps et plus)
- overview, where 2.0 English says "radar" → **radar** (« radar (overview) » when English adds it; the in-game key stays « la touche d'overview »)
- IRC away line (Locker room) → « * {{name}} se met en away : … »; topic → « * {{name}} change le topic : "…" »
- Practice: Review tab → **Analyse**; Rethrow → **Relancer**; Path preview → **Aperçu de trajectoire**
- Mic spam (Looks section) → **Spam micro**; sound clips → **extraits sonores**; By personality → **Selon la personnalité**
- Builders / trap terrorist / runners (BB, Deathrun notes) → **constructeurs / terroriste des pièges / coureurs**
- (top-up) Add existing / adopt servers: Add one you already run = « Ajouter un serveur que tu fais déjà tourner » (shipped label, also nav); Remove from this computer only = « Retirer de cet ordinateur seulement »; Look for servers = « Chercher les serveurs »; Where it runs = « Où il tourne »
