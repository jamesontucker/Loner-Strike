# Polish (pl) glossary

AMX Mod X code: `pl`. Readers: Polish CS 1.6 / CZ players (kafejki, old pubs and clan servers,
AMXX hosts). Write what they say in game and on forums (CS-Polska style), not textbook Polish:
lots of English loanwords, Polish grammar on top (boty, mapy, kampić, zbanować).

## Tone and typography

- Address the user as **ty** (informal, 2nd person singular), never Pan/Pani or Państwo.
- Avoid gendered past tense for the user ("zapisałeś/zapisałaś"): use impersonal forms
  (Zapisano, Nie udało się zapisać, Gotowe) or the present/future (Zapiszesz to w…).
  No other gendered forms for the user or for other people either: „Będziesz móc” (not „mógł”),
  „z czym połączone jest twoje konto” (not „jesteś połączony”), „Ty też możesz zdecydować” (not
  „sam”), „oboje” (not „obaj”), and no „(a)” hacks: use a noun or colon form („Decyzja: X”,
  „autor: X”, „pierwszy raz 3 dni temu”, „Wyciszono: X”, „Inne nicki: …”).
- Buttons and menu items: imperative singular (Zapisz, Anuluj, Graj, Usuń, Zainstaluj).
  Busy labels: noun + "…" (Zapisywanie…, Wczytywanie…, Instalowanie…). Where code adds "…" itself
  (match `busy.*`), don't.
- Quotes: „…” (inner ‚…’). Decimal comma (1,5 GB). Space before units (5 min, 12 MB).
  `common:listSep` ", ", `listLastSep` " i ", `sentenceSep` ". ".
- Sentence case for labels and headings (only the first word capitalized), as Polish UIs do.
- UI names inside sentences: a page, tab, button, option or section name never stands bare after
  a preposition or as a subject. Quote it („Zapisz” zapisuje…, wybierz „Każdy z adresem”) or put a
  noun in front that takes the case (na stronie Graj, w zakładce Twoje, w sekcji „Kto może
  dołączyć”, przyciskiem „Nowy plugin”, opcja „Usuń”). Menu paths in sentences are always quoted:
  w „Ustawienia > Kopie i domyślne”. A UI tab is „zakładka”, never „karta”.
- Inserted names ({{name}}, {{map}}, {{modeName}}, {{server}}): don't decline them and don't make
  pronouns or verbs agree with them. Add the noun (tryb {{modeName}}, na mapie {{map}}, do serwera
  {{server}}) or use the colon / parentheses form (Ukrywanie: {{name}}…, Zgłoszenie (%s)).
- Busy labels: Wczytywanie… (not Odczytywanie), Tworzenie… (not Robienie), Odpytywanie routera…
  (not „Pytanie…”, which reads as "a question"), Czekam na odpowiedź…
- "Lost track of X": „Nie wiadomo, jak idzie X.” / „Nie wiadomo, co z tym zadaniem.”; "Lost touch
  with the compiler": „Brak odpowiedzi od kompilatora.” "and N more": „i jeszcze N”.
- Loner-Strike as a subject is neuter („Loner-Strike jest otwarte”). {{game}} (Counter-Strike /
  Condition Zero) is masculine („jest otwarty”).
- Plurals (CLDR): `_one` 1 (1 bot), `_few` 2-4, 22-24… (2 boty), `_many` 0, 5-21, 25-31…
  (5 botów), `_other` fractions (1,5 bota, genitive singular). Always write all four. The few form
  is nominative plural: „2 gracze” (never „2 graczy”), unless a verb or preposition governs the
  genitive anyway („dla 2 graczy”, „Brakuje 2 plików”).
- A number with no plural key never gets a declined noun after it („{{units}} jednostek”,
  „{{damage}} obrażeń”): use the colon form („obrażenia: {{damage}}”, „wbudowane: {{n}}”) or a unit
  abbreviation that fits any number: jedn., jedn./s, s, min, d (days, not „dn.”), FPS, °.
- Ordinals: `_ordinal_other` only, "co {{count}}. falę" style (number + dot).
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver,
  AMX Mod X, ReGameDLL, GameBanana, Discord, map names, console commands, cvars, file names.
- Key names: Polish keyboards print the English labels (Ctrl, Shift, Alt, Delete, Enter, Esc,
  Tab); write "Spacja" for Space and "Strzałka w górę" etc. for arrows; mouse: "Lewy przycisk myszy".
- In game: ą ć ę ł ń ó ś ź ż are 2 bytes in UTF-8; chat lines stop at ~190 bytes (~150 letters).

## CS gameplay

| English | Polski | Notes |
|---|---|---|
| round | runda | "rundy", "5 rund" |
| match | mecz | Match mode = tryb meczowy / Mecz (5v5) |
| map | mapa | map names untranslated |
| mode / game mode | tryb / tryb gry | |
| bot | bot | boty, botów; "bot" never "komputer" |
| bot style | styl botów | |
| difficulty | poziom trudności | Easy Łatwy, Normal Normalny, Hard Trudny, Expert Ekspert |
| Terrorists / T | Terroryści / TT | short T/TT as players write it; app keeps T |
| Counter-Terrorists / CT | Antyterroryści / CT | |
| team | drużyna | side T/CT = strona |
| side | strona | "wybór strony" |
| bomb | bomba / paka | "paka" in casual lines, "bomba" in settings |
| plant | podłożyć (pakę) | |
| defuse | rozbroić | "defuse" kept in casual chat |
| bomb site | bombsite / plant | "plant A", "bombsite B" |
| hostage | zakładnik | |
| frag / kill | frag / zabójstwo | frag in scores, zabójstwo in sentences; "zabić" verb |
| death | śmierć | deaths = zgony |
| headshot | headshot / HS | "strzał w głowę" only in explanations |
| spawn / respawn | spawn / respawn | odrodzenie in plain sentences; spawn protection = ochrona na spawnie |
| buy / buy time | kupowanie / czas zakupów | buy menu = menu zakupów |
| money | kasa / pieniądze | kasa in casual, pieniądze in settings; $16,000 kept |
| freeze time | freezetime | "czas zamrożenia" in tooltips |
| round time / time limit | czas rundy / limit czasu | |
| friendly fire | friendly fire (FF) | players say FF |
| knife | nóż / kosa | knife round = runda nożowa; Knife arena = Arena noży |
| AWP | AWP / awka | AWP in lists |
| Scout | Scout / scout | Scoutz & Knivez kept |
| Deagle / Desert Eagle | Deagle | game shows Desert Eagle |
| HE grenade / flashbang / smoke | HE / flash / smoke | granat HE, granat oślepiający, granat dymny in lists |
| Kevlar | kamizelka (Kevlar) | Kevlar + helmet = kamizelka + hełm |
| primary weapons | bronie główne | |
| bunnyhop / bhop | bhop / bunny hop | "skacze bhopem" |
| camp | kampić / kampa | camper = kamper |
| rush | rush / rushować | "rush b" kept |
| eco | eco | eco round = runda eco |
| clutch | clutch | |
| spray (logo) | spray | spraying bullets = spray / sprayować |
| warmup | rozgrzewka | |
| half-time / overtime | połowa (zmiana stron) / dogrywka | |
| ready | gotowy | `/ready` kept |
| pause / tactical pause | pauza / pauza taktyczna | |
| scrim | scrim / sparing | |
| draw | remis | |
| scoreboard | tabela wyników | |
| spectate / spectators | obserwuj / widzowie (spec) | |
| ping | ping | |
| AFK | AFK | |
| lobby | lobby | the players on a server |
| regular (player) | stały bywalec | |
| teabagging | teabagging | |
| tilt | tilt / tiltuje | |
| hacker / cheater | cziter / hakier | aimbot, wallhack (WH), spinbot, triggerbot kept; closet = ukryty, rage = rage |
| God mode | God mode (nieśmiertelność) | |
| noclip | noclip | |
| callouts | callouty | |
| rock the vote / rtv | głosowanie na mapę (rtv) | rtm = głosowanie na tryb |
| nominate | nominuj | |
| map vote | głosowanie na mapę | |
| next map | następna mapa | |
| map restart | restart mapy | |
| zombie modes | tryby zombie | Zombie Plague kept |
| demo | demo | |

## The app

| English | Polski | Notes |
|---|---|---|
| Play (page / button) | Graj | |
| Rules (page) | Zasady | match settings |
| Fun / Fun & effects | Zabawa / Zabawa i efekty | |
| Add-ons | Dodatki | |
| Mods (page) / mod | Mody / mod | |
| plugin (AMXX) | plugin | pluginy |
| Get more | Pobierz więcej | |
| Community | Społeczność | |
| Moderation | Moderacja | |
| Players | Gracze | |
| Admins | Admini | |
| Servers / server | Serwery / serwer | |
| dedicated server | serwer dedykowany | |
| host / hosting | hostować / hostowanie | "gra, którą hostujesz" |
| machine (rented Linux) | maszyna | |
| setup / set it up | instalacja / skonfiguruj | Run full setup = Uruchom pełną instalację |
| Repair | Napraw | |
| settings | ustawienia | |
| preset | preset | presety |
| rotation | rotacja | Rotation & extras = Rotacja i dodatki |
| Tools | Narzędzia | |
| editor / map editor | edytor / edytor map | |
| Game Mode Studio / Studio | Studio trybów gry / Studio | translated 2026-12-03: w Studiu trybów gry, ze Studia trybów gry |
| Game Mode Menu | Menu trybów | F3 |
| Quick bar | Szybki pasek | |
| nav (file) | plik nav (.nav) | |
| learn a map | nauczyć boty mapy | button: Naucz boty tej mapy |
| waypoint | waypoint | |
| sprite | sprite | |
| skin / player model | skin / model gracza | |
| texture pack | paczka tekstur | |
| sound pack | paczka dźwięków | |
| pack (maps) | paczka | |
| round-end music | muzyka na koniec rundy | |
| track | utwór | |
| backup / restore | kopia zapasowa / przywróć | "kopia" alone when clear |
| defaults | domyślne | Restore defaults = Przywróć domyślne |
| kick / ban / mute | wyrzuć (kick) / zbanuj / wycisz | |
| slay / slap / freeze | zabij / uderz / zamroź | as in AMXX's Polish |
| role: Owner, Admin, Moderator, VIP | Właściciel, Admin, Moderator, VIP | |
| phone panel | panel na telefonie | |
| sign out (phones) | wyloguj | |
| update | aktualizacja / zaktualizuj | |
| personality | osobowość | |
| AI Conversation (was "Smarter chat") | Rozmowy z AI | plural, capitalized as a name: "Używaj Rozmów z AI"; longer: "rozmowy napędzane przez AI" |
| AI & voice (server tab) | AI i głos | |
| model (AI) | model | |
| AI agent | agent AI | |
| token | token | |
| port / router / firewall | port / router / zapora | |
| relay | przekaźnik (relay) | |
| invite | zaproszenie / zaproś | |
| player slots | sloty | |
| favorite | ulubiona (mapa) | |
| Save / Cancel / Close / Back | Zapisz / Anuluj / Zamknij / Wstecz | |
| Undo / Redo | Cofnij / Ponów | |
| Try again | Spróbuj ponownie | |
| Remove / Delete | Usuń / Skasuj | Usuń when files stay elsewhere is fine; Skasuj only where files are deleted and contrast matters |
| Install / Reinstall | Zainstaluj / Zainstaluj ponownie | |
| Show / Sort | Pokaż / Sortuj | |
| Search | Szukaj | |
| Copy | Kopiuj | |
| Loading… / Saving… / Working… | Wczytywanie… / Zapisywanie… / Pracuję… | |

## Mode names

Classic Klasyczny · Deathmatch · Free for all Każdy na każdego · Jailbreak · Surf · Racing Wyścigi ·
Fun Zabawa · Last Stand Ostatni bastion (in sentences „tryb Ostatni bastion”) · Battle Royale (Duos Duo,
Squads Squady) · Match (5v5) Mecz (5v5) · Knife arena Arena noży · Grenade War Wojna granatów · Pistols Only
Tylko pistolety · Deagle Only Tylko Deagle · AWP Only Tylko AWP · Hide and Seek Chowany · Kreedz (climb)
Kreedz (wspinaczka) · Gun Game (Teams/Solo) Gun Game (drużynowy/solo) · Quake sounds Dźwięki Quake ·
Roll the Dice Rzut kością · kept in English: Gun Game, Scoutz & Knivez, Zombie Plague (Advanced), Zombie
Escape, Deathrun, Base Builder, Paintball, SoccerJam, SuperHero, Warcraft 3, Kreedz, Nemesis, Survivor, Chameleon.

## Bot styles (games:botStyle)

Original Oryginalny · Newbie lobby Lobby nowicjuszy · Pub server Serwer publiczny ·
Mixed lobby Mieszane lobby · LAN party LAN party · Matchmaking Matchmaking ·
Old-timers Starzy wyjadacze · Veterans Weterani · Locked in Pełne skupienie · Gods Bogowie ·
Hackers Cziterzy

## Option labels quoted in notes (keep identical wherever they appear)

bot_quota_mode: Fixed Stała · Fill server Wypełnij serwer · Per human Na człowieka ·
bot_chatter: Minimal Minimalne · Radio Radio · None Brak · Remove Usuń ·
gm_moderotate: Players vote Głosują gracze · Next on the list Następny z listy · Random from the list
Losowy z listy · gm_mood: Toxic Toksyczne · Friendly Przyjazne · personality Plain Zwyczajna
(Mild Łagodna, Normal Normalna, Strong Mocna, Exaggerated Przesadzona) · "Bots can be rude" „Boty mogą
być niemiłe” · "Spawn protection" „Ochrona na spawnie” · gm_botchat_obey: Their own way „Po swojemu” ·
Mostly Przeważnie · Always Zawsze · gm_hack_level: Closet Ukryty · Mixed Mieszany · Rage Rage ·
Random (spawns) Losowy · "Welcome screen" „Ekran powitalny” · "Bots answer you" „Boty ci odpowiadają”

## Page and game labels

Health tab Stan · Overview Przegląd · Shared control Wspólne zarządzanie · Who can join Kto może dołączyć ·
Backups & defaults Kopie i domyślne · My library Moja biblioteka · Find servers Znajdź serwery (the
game's Find Servers window) · LAN tab LAN · New Game menu Nowa gra · Play with friends Graj ze
znajomymi · Skins & models Skiny i modele · Welcome page Strona powitalna · Menu paths:
„Ustawienia > Pomoc” style.

## Settled while translating (keep consistent)

Use on your phone Używaj na telefonie · Phone access Dostęp z telefonu · Run full setup Uruchom pełną
instalację · Copy diagnostics Kopiuj diagnostykę · Backup & restore Kopia i przywracanie · Restore a
backup Przywróć kopię · Light / Everything included Lekka / Wszystko w środku · Bot people ludzie-boty ·
Who can join options: Anyone with the address Każdy z adresem · Listed on Steam Na liście Steam ·
Direct Bezpośrednio · Player slots sloty · Kill all / Kick all Zabij wszystkie / Wyrzuć wszystkie ·
Peaceful bots Pokojowe boty · Respawn me Respawnij mnie · Learn this map Naucz boty tej mapy ·
Teach bots maps Naucz boty map · Re-learn Naucz ponownie · announcer spiker · invite opener
"Wbijaj do mojej gry w {{game}}." · busy labels with a name: "Usuwanie: {{name}}…" (colon form,
avoids declining names) · "{{where}}" (your game / server name) goes in parentheses: "Tryby gry i
dodatki ({{where}})". Sample server name: „Piątkowe fragowanie”. gl hf kept.

## Servers, sharing, moderation (settled)

New server Nowy serwer · A Linux server (VPS) Serwer Linux (VPS) · Set it up like Skonfiguruj jak ·
My game / Start fresh Moja gra / Od zera · This network Ta sieć · On the Loner-Strike server list
Na liście serwerów Loner-Strike · Public address Adres publiczny · Join password Hasło do serwera ·
Console password Hasło konsoli · Who finds it Kto go znajdzie · Security and health Bezpieczeństwo i stan ·
Back up servers Zrób kopię serwerów · Wipe and rebuild Wyczyść i zbuduj od nowa · Keep running after I
close Loner-Strike Działaj dalej po zamknięciu Loner-Strike · Update Valve's server files Zaktualizuj
pliki serwera Valve · Valve's server files pliki serwera Valve · bot brain mózg botów · tick rate tickrate ·
listed / unlisted na liście / poza listą · crash crash (crashe, crashy) · Setting up a Linux server
Stawianie serwera na Linuksie · Add a shared server Dodaj udostępniony serwer · Shared with you
Udostępnione tobie · Spectators & demos Widzowie i dema · Rotation & extras Rotacja i dodatki ·
Website, downloads & Discord Strona, pobieranie i Discord · Fast downloads Szybkie pobieranie ·
the service (web) usługa · mirror mirror · webhook webhook (URL webhooka) · Cloudflare UI names
(public hostname, Zero Trust, Networks, Tunnels, DNS only) kept in English · Main rotation Główna
rotacja · own list własna lista · Random order Losowa kolejność · fill-ins wstawki · Away & ping AFK i ping ·
Join messages Wiadomości o wejściu · Vote kick / Vote ban Votekick / Voteban · Daily restart Codzienny
restart · When it empties Gdy pustoszeje.
People who can run it Kto może nim zarządzać · helper pomocnik · access dostęp, Take away access Odbierz
dostęp · What people changed Co ludzie zmienili · activity log dziennik zmian · sharing port Port
udostępniania · share a list (bans/admins) dzielić listę „…” (list name in quotes, avoids declension) ·
claim / unclaim (server) przejąć / zwolnić · Loner-Strike roles Role Loner-Strike · supporter wspierający,
supporter VIP VIP dla wspierających · application (to moderate) zgłoszenie na moderatora · link (Steam to
Discord) połączyć konto · official server oficjalny serwer.
report zgłoszenie (handled załatwione) · chat log log czatu · swear filter filtr przekleństw · Star it out
Gwiazdki · Don't send it Nie wysyłaj · mute / unmute wycisz / zdejmij wyciszenie · unban odbanuj · for good
na zawsze · timed ban ban czasowy · Stats & ranks Statystyki i rangi · Acc. Cel. (celność) · kills (column)
Fragi · reserved slot zarezerwowany slot · VIP perks bonusy VIP · spawn gear sprzęt na spawnie · defuse kit
zestaw do rozbrajania · abilities umiejętności · Grappling hook Hak z liną · Double jump Podwójny skok ·
Save and teleport Zapis i teleport · Chat tag Tag na czacie · VIP & donations VIP i wsparcie · Donate link
Link do wsparcia · Player history Historia graczy · Admins & VIPs Admini i VIP-y.
Role names inside sentences: "{{name}} ma teraz rolę: {{role}}" / "Dać {{name}} rolę Admina?" (avoid
declining a placeholder). `{{thisComputer}}` (servers:here.*) is locative: „tym komputerze”.
Toasts with a name: "Restartowanie: {{name}}…" (same colon form as above).

## Backend messages and the map editor (server namespace, settled)

Couldn't <do X> ({{reason}}) Nie udało się <zrobić X> ({{reason}}) · Couldn't reach {{host}} Brak połączenia
z {{host}} · didn't start / come up nie uruchomił się / nie wstał · hidden server ukryty serwer · claim (roles)
przejęcie · install record rejestr instalacji · setup (the job) instalacja · catalog katalog · checksum suma
kontrolna · CrossOver bottle butelka CrossOver · Applications (Mac folder) Aplikacje · creature stwór (stwory) ·
remix remiks · package (community) paczka · screenshot screenshot · knowledge (map) wiedza (o mapie) · area (nav)
obszar · place name nazwa miejsca · nav fixer naprawiacz nava · hints wskazówki · design (spray) projekt ·
Sprite maker Kreator sprite'ów · recorder rejestrator · simulation symulacja · overview overview · node node.
Editor: brush brush (brushe, brushy) · face ściana · entity encja · classname classname · texture tekstura ·
WAD WAD (WAD-u) · prefab prefab · visgroup visgroupa · grid siatka · corner/vertex wierzchołek · shear pochylenie ·
extrude wyciągnąć · hollow wydrążyć · Line {{line}}: Wiersz {{line}}: · expected oczekiwano.
`{{what}}` nouns (caps.what.*, tools.editor.what.*) go in colon form ("Za duże: {{what}}", "{{what}}: wartość poza
zakresem") so any noun's gender fits.

## Map editor (editor namespace, settled)

pick / select zaznacz, what's picked zaznaczenie · frame (camera) pokaż · pane widok · dock / float przypnij /
odepnij · Content browser / drawer Przeglądarka / Szuflada zasobów (tab Zasoby), Mine Moje · Outline Struktura ·
Inspect Inspektor · Checks Kontrola · Budget Budżet · Compile Kompilacja / Kompiluj · Playtest Playtest ·
Publish Opublikuj / Publikacja · tour samouczek · key (entity) klucz · point entity encja punktowa · brush entity
brush-encja · world brushes brushe świata · set off / trigger odpalić (Sets off Odpala, Set off by Odpalana przez) ·
link połączenie (broken zerwane) · leak leak (linia leaka), gap szpara · cordon kordon, cordon box ramka, seal
zamknięcie · marquee box ramka (fully inside całe w środku, touching dotykane) · transform transformacja ·
roll / pitch / yaw kept · texture lock / scale lock blokada tekstur / skali · snap przyciąganie (Bez
przyciągania) · align wyrównaj · fit dopasuj · across / down poziom / pion · paint (texture) malować · pick up
(texture) pobierz · hollow wydrąż · carve wykrój · merge scal · tie to entity przypnij do encji · move to world
przenieś do świata · flip odbij · line up / spread out wyrównaj / rozłóż · component komponent · mode kit zestaw
trybu · marker znacznik · creature guard strażnik stworów · camera mark znacznik kamery · Tool bar: Zaznacz,
Przesuń, Obróć, Skaluj, Wierzchołki, Bryła (Box), Tnij (Clip), Encja, Tekstura, Miarka, Wskazówka (Hint) ·
Shapes: walec, klin, kolec, kula, łuk, stożek, torus · Render: Z teksturami, Płaskie, Siatka drutowa, Kolizje.

## Tools and Game Mode Studio (studio, tools, toolsCommon, panels, viewer; settled)

Tool names: Map editor Edytor map · Game Mode Studio Studio trybów gry · Creature Studio Studio stworów · Plugin Studio Studio pluginów (declined: w Studiu…, ze Studia…) · Map doctor Doktor
map · Map simulator Symulator map · Nav fixer Naprawiacz nava · Callouts Callouty · Radar maker Kreator radaru ·
Crosshair & config Celownik i config · Bot people Ludzie-boty · Spray maker Kreator sprayów · Map viewer Podgląd
map · Replay Powtórka · Demos Dema · Textures & models Tekstury i modele · Community Społeczność. Tool groups
(renamed in 1.2, the new ones not translated yet): Studios, Test & fix, Map extras, Watch, Customize, Udostępniaj (Share). Beta Beta · On the computer only Tylko na
komputerze · recording nagranie · bot thoughts / trace myśli botów / ślad · camera modes Orbita, Lot, Z góry ·
Look (viewer tab) Wygląd: Jak w grze / Jasny · units jedn. (jednostki gry) · hp HP.
Panels: Layers Warstwy · entity encja · heat map mapa cieplna · cover osłona · wallbangs wallbangi · corners rogi ·
angles they watch pilnowane kąty · hiding spot kryjówka · island wyspa · one-way link jednokierunkowe połączenie ·
trigger trigger (triggery) · Set off by Odpalana przez · Leads to Prowadzi do · Follow Śledź · Color by Koloruj wg ·
Part of Należy do · the world (killer/owner) świata / mapa.
Shared tool parts: History & restore Historia i przywracanie · version wersja · restore przywróć · Loner-Strike's
default domyślne Loner-Strike · focus mode tryb skupienia (button Skupienie) · Go to Idź do · spot miejsce ·
bookmark (view) zakładka · Keep this view Zapamiętaj ten widok · frame (sprite) klatka · frame (camera) pokaż ·
additive/glow poświata (addytywny) · map hints wskazówki mapy · hint kinds: Kampa, Pozycja snajperska, Punkt obrony,
Przycisk, Skok, Kucnięcie, Strefa do omijania, Preferowana trasa · waypoints waypointy · Quick add Szybkie dodanie ·
click klik (B + klik), Space Spacja, Arrows Strzałki, Scroll Kółko myszy · Got it Jasne · picture obrazek · Whole /
Fill / Stretch Całość / Wypełnij / Rozciągnij · sizes as "{{n}} KB". Dates in history use parentheses:
"Przywróć wersję ({{whenText}})" (avoids declining "Dzisiaj 14:30").
Studio: node node (node'a, node'y, node'ów, na nodzie) · pin pin · wire kabel · flow przepływ (flow pins piny
przepływu) · event zdarzenie · Custom Event własne zdarzenie (własne zdarzenia, własnego zdarzenia; node title „Własne zdarzenie”) · Event Graph kept (na Event Graphie), event
graph in prose graf zdarzeń · graph graf · canvas płótno · Function Funkcja · Pure Function Funkcja Pure · Macro
Makro · variable zmienna, local variable zmienna lokalna · struct struktura · enum enum (enumy) · array tablica ·
map (collection) mapa (category „Mapy (kolekcje)”), Map from Mapa z · data table tabela danych · Timeline oś czasu
(osie czasu, osi czasu; node title „Oś czasu”), track ścieżka, key klucz, tangent styczna, Loop Pętla, Tick Tick · map marker znacznik mapy · map kit
zestaw trybu dla map · Map advice Zalecenia dla map · game setting ustawienie gry · snippet snippet · My library Moja
biblioteka · Starter library Biblioteka startowa · My mode (panel) Mój tryb · Details Szczegóły · reroute point punkt
przekierowania · comment komentarz · minimap minimapa · Tidy up Uporządkuj · Promote to Variable Zamień na zmienną ·
Collapse to Function/Macro Zwiń do Funkcji/Makra · casting rzutowanie · Context Sensitive Zależne od kontekstu ·
Quick check / Full check Szybka kontrola / Pełna kontrola · Compile Kompiluj (Kompilacja) · Test run Test na botach
(toolbar Test) · Playtest Playtest · Install Zainstaluj · breakpoint breakpoint · debugger debugger · component
komponent · Make it mine Zrób własną kopię · Your modes Twoje tryby · Blank mode Pusty tryb · tour samouczek.
Node titles in studio.json's own strings use the Polish titles („Wywołaj {{name}}”, „Ustaw timer przez {{name}}”,
„Switch wg {{name}}”, canvas.start.*); the node catalog (studio/nodes.json): see „Studio node titles” below. Type names: Liczba, Tak/Nie, Tekst, Gracz, Encja, Drużyna, Wektor, Timer,
Model, Sprite, Dźwięk, Decal, Kolor, NPC, Stwór, Pocisk, Strefa triggera, Znacznik celu, Komponent, Pętla dźwięku.

## Community, Creature Studio, Spray maker, Bot people (settled)

Community: creation dzieło (dzieła) · publish opublikować, Publish (tab/step) Publikacja · package paczka · unlist /
list again zdejmij z listy / przywróć na listę · entry wpis · the Loner-Strike list lista Loner-Strike · Loner-Strike
team ekipa Loner-Strike · credits autorzy (Credits and permissions Autorzy i zgody), credit someone podać / wymienić
autora · permission zgoda · ported port z innej gry · cover card okładka · Try it Wypróbuj · Get / Get everything
Pobierz / Pobierz wszystko · Installed / Yours Zainstalowane / Twoje · badges odznaki: Works with bots Działa z botami,
Checked with bots Sprawdzone z botami, Featured Polecane, Made with Loner-Strike Zrobione w Loner-Strike, Must fix
Do poprawy, Worth a look Warte uwagi · bot nav nav dla botów · map knowledge wiedza o mapie · GameBanana UI words
(Technical, Tags, Custom Tag, Authors, Credits, Prefabs, Skins) kept in English · "by X" fragments: " · autor: X".
Creature Studio: type typ (built in wbudowany, template szablon) · wave fala · mix mieszanka · lineup zestaw fal ·
weight waga · boss boss · pack round runda ze stadem · tier tier (Tier 2) · enrage / enraged wściekłość / wściekły ·
aggression agresja · Hunt Poluj · Guard Pilnuj · Patrol Patroluj · Wander Wałęsaj się · Stand still Stój w miejscu ·
Keep away Trzymaj dystans · Flee Uciekaj · home range zasięg terenu · stand-in zastępczy model · tint barwa ·
spawner spawner fal · Apply to game Zastosuj w grze. Half-Life creature names and template names (headcrab, garg,
gonarch, vortigaunt, hound, snark, Zombie, Runner, Brute, Spitter, Turret...) kept in English.
Spray maker: design projekt · layer warstwa · sticker naklejka · canvas płótno · template szablon · lettering / words
napis · one color / full color jeden kolor / pełny kolor · opacity krycie · snap przyciąganie · read-only tylko do
odczytu (Keep it Chroń) · YOUR TAG TWÓJ TAG · Nice try / Noob / One tap kept.
Bot people: kind of people rodzaj ludzi · trait cecha (fixed stała, Random Losowo) · value wartość · weight waga ·
regular stały bywalec · Never together Nigdy razem · Fresh name Nowa nazwa · Rusher, Roamer, Lurker kept · Camper
Kamper · Knifer Nożownik · Nade thrower Granaciarz · tilty tiltujący · chill wyluzowany · salty wkurza się.

## Map tools, Plugin Studio, demos (navfix, playercfg, plugins, doctor, health, assets, callouts, overview, demos; settled)

Nav fixer: link (nav) połączenie, Link Połącz, Unlink Rozłącz · both ways / one way w obie strony / jednokierunkowe ·
drop (one-way) zeskok · reach check kontrola zasięgu · attributes: Kucanie, Skok, Precyzja, Bez skoku · Snap to floor
Przyciągnij do podłogi · Move it Przesuń · Name them Nazwij · Look at Pokaż · bot knowledge wiedza botów (fem.:
„zbuduj ją od nowa”), Rebuild bot knowledge Zbuduj wiedzę botów od nowa · Start over Zacznij od nowa · "{{button}}-drag"
→ "przeciąganie {{button}} przyciskiem" (middle/right = „środkowym”/„prawym”, instrumental).
Crosshair & config: crosshair celownik · Opens up rozszerza się · sensitivity czułość, zoomed sensitivity czułość w
zoomie · Raw mouse input Surowe wejście myszy · net graph net graph · rate / rate'y · quick switch quick switch ·
Take out (lines/plugin) Usuń / Usuń z gry · Put back Przywróć · preset names: Domyślne gry, Pro, Klasyk 2004; Szybkie
łącze, Normalne, Wolne albo daleko · key action fragments lowercase („idź do przodu”, „menu zakupów”).
Plugin Studio: My plugins Moje pluginy (locative „w Moich pluginach”) · compile kompiluj, compiler kompilator,
Compiler output Wynik kompilacji · errors / warnings błędy / ostrzeżenia · include file plik include · native / forward
/ stock natyw / forward / stock · Try it in my game Wypróbuj w mojej grze · Docs Dokumentacja · Guides Poradniki ·
Game log Log gry · read only tylko do odczytu · debug mode tryb debug.
Map doctor: check kontrola, passed zaliczone · safe fix bezpieczna poprawka, Fix all safe Napraw bezpieczne · download
list (.res) lista pobierania (.res) · overview overview (radar) everywhere in tools; Radar maker Kreator radaru ·
Needs a look Do sprawdzenia · checkerboard szachownica · stock maps oryginalne mapy gry.
Map simulator: simulation / run symulacja · bot-minute bot-minuta · deaths to the map zgony od mapy · fall upadek ·
stuck utknięcie · choke point wąskie gardło · stat counts without plural keys use colon form („boty: {{bots}}”).
Textures & models: decal decal · look (skin) wygląd · part część · bones kości · Props Propy · Weapons in hand / carried
/ on the ground Bronie w ręku / noszone / na ziemi · tiling kafelkowanie.
Callouts: Pick / Paint / Erase Zaznacz / Maluj / Gumka · brush (paint) pędzel · floor piętro · radio voice line kwestia
w radiu · Undo/Redo descriptions as nouns after a colon („Cofnij: nazwa Long dla 3 obszarów”).
Demos: Watch Obejrzyj · Cut short Urwane · Which demos Które dema · Recorded in game Nagrane w grze.

## In game (loner_pl.txt, settled)

On / Off Wł. / Wył. · Game Mode (chat tag) Tryb gry · Server (tag) Serwer · Match (tag) Mecz · bot navigation nawigacja
botów (nav in menus) · Quick actions Szybkie akcje · Player tools Narzędzia graczy · Admin tools Narzędzia admina ·
teams as sentence subjects Drużyna CT / Drużyna TT (singular verb: „Drużyna CT wygrywa”) · player events in present
tense („%s wchodzi na serwer”, „%s rozpoczyna mecz”, „%s głosuje”) · counts as „głosy: %d”, „fragi: %d”, „zostało: %d”.
Jailbreak: warden prowadzący · prisoner więzień · guard strażnik · rebel buntownik · freekill / freeday kept · last
request ostatnie życzenie · ring ring · day dzień · kill on sight do odstrzału · out (of a game) odpada · warning ostrzeżenie · Simon Says Szymon mówi · red light, green light czerwone światło, zielone światło · last to react ostatni odpada · hide and seek chowany · warday kept · special day dzień specjalny · duels: strzał za strzał, rzut pistoletem, bez lunety, dwa ognie (HE), rosyjska ruletka, wyścig · control room sterownia · vent wentylacja · restricted area strefa zakazana (reasons in present tense: „wchodzi do zbrojowni”). Last Stand / Battle Royale / components: wave fala (held odparta) ·
armory zbrojownia · shopkeeper sklepikarz · barricade barykada · down / out leży / poza (odpada) · revive podnieść ·
overrun baza pada · power-ups: Pełne uzupełnienie, Podwójna kasa, Zabijanie jednym strzałem, Nalot · turret działko ·
loot loot · crate skrzynka · zone strefa · supply drop zrzut zaopatrzenia · squad squad · extraction ewakuacja ·
meeting zebranie · upgrade bench stół ulepszeń · mystery box Mystery box · rarity Pospolity, Niepospolity, Rzadki,
Epicki, Legendarny (P N R E L) · perks Twardziel, Szybkie ręce, Double tap, Quick revive, Lekkie stopy · compass
N/NE/E... kept · USE kept · race place „%d.” („3. miejsce”).

## Studio node titles (studio/nodes.json)

Titles are translated and short (node header, add-node list). Part 1 = pinTypes + the first 221 nodes
(event~round_started … world~set_footsteps); parts 2-3 start at world~all_talk.

- **Events** (something happened): subject + participle, or past tense when no participle fits: „Runda
  rozpoczęta”, „Gracz zabity”, „Bomba podłożona”, „Punkt przejęty”, „Fala odparta”, „Perk kupiony”, „Gracz
  dołączył”, „Gracz wyszedł”, „Bomba wybuchła”, „Gracz wstał”, „Gracz się wykrwawił”, „Zrzut wylądował”.
- **Actions**: imperative singular, like buttons: „Daj broń”, „Ustaw HP”, „Zakończ rundę”, „Zespawnuj stwora”,
  „Zmień mapę”, „Teleportuj”. Set X = „Ustaw X” (world setters: „Ustaw czas rundy”, „Ustaw friendly fire”);
  Get X = „Odczytaj X” („Odczytaj zmienną”, „Odczytaj ustawienie”); Get Transform = „Pobierz transformację”.
- **Getters** „X Of” = „X gracza” („HP gracza”, „Drużyna gracza”, „Kasa gracza”, „Nick gracza”, „Punkty gracza”,
  „Zgony gracza”); plain values stay nouns („Czas rundy”, „Grawitacja”, „Liczba graczy”, „Kasa na start”).
- **Checks** Is/Has = „Czy …” („Czy żyje”, „Czy bot”, „Czy w drużynie”, „Czy ma perka”, „Czy leży”, „Czy
  freezetime”).
- **Flow**: Branch „Rozgałęzienie”, Delay „Opóźnienie”, Repeat „Powtarzaj”, Countdown „Odliczanie”, For Each
  Player „Dla każdego gracza”, For Each Entity „Dla każdej encji”, Compare „Porównaj”, Math „Działanie”, And / Or
  „I / Lub”, Not „Zaprzeczenie”, Function „Funkcja”, Call Function „Wywołaj Funkcję”, Pick Random Player „Losowy
  gracz”, Random Number „Losowa liczba”.
- In help text, node titles go in „…” with their Polish wording („użyj „Dla każdego gracza””); pin and setting
  names are written bare, capitalized as on the node (Potem, Kto, Tylko ci, Zostaw nóż), except where
  the bare name breaks the sentence: multi-word pins and pins right after a verb go in „…” or after
  „pin” („Uruchamia „Za każdym razem” raz…, a na koniec „Potem””, „Pin Wraca po przywraca…”).
- Setters are imperative even when English is a noun: „Ustaw rozmiar squadu”, „Ustaw trudność
  rundy”, „Ustaw limit żywych”, „Ustaw działka”; Restart Round „Zrestartuj rundę”, Respawn At Point
  „Respawnij w punkcie”, Kick „Wyrzuć z serwera” (not bare „Wyrzuć”, which is Drop Weapon), Reverse
  (array) „Odwróć”, Array Max/Min „Maks. / Min. z tablicy”.
- Titles of later nodes already named in part 1's help (use these): Is Valid „Czy prawidłowy”, For Each Creature
  „Dla każdego stwora”, Select „Wybór”, Arrays > For Each „Tablice > Dla każdego”, Players In Radius „Gracze w
  promieniu”, Entities In Radius „Encje w promieniu”, Find Entities „Znajdź encje”, Get Transform „Pobierz
  transformację”, Get Entity Transform „Pobierz transformację encji”, Player About To Be Hurt „Gracz zaraz
  oberwie”, Switch To Weapon „Przełącz na broń”, Remove Weapon „Zabierz broń”, Play Sound 2D „Odtwórz dźwięk 2D”,
  Kill Feed Line „Linia killfeedu” (category Messages „Wiadomości”), Make Color „Utwórz kolor”, Color (node)
  „Kolor”, Give Turret Kit „Daj zestaw działka”, Pickup Taken „Znajdźka zebrana”, Lobby Ended „Lobby
  zakończone”, Kill „Zabij”, Respawn „Respawnij”, Buy Perk „Kup perka”, Strip Weapons „Zabierz bronie”, Set Setting
  „Ustaw ustawienie”, Creature Killed „Stwór zabity”, Player Spawned „Gracz zespawnowany”.

| Pin / label | Polski |
|---|---|
| pin types Flow / Yes/No / Anything / Struct / Trigger Volume / Objective Marker | Przepływ / Tak/Nie / Cokolwiek / Struktura / Strefa triggera / Znacznik celu |
| Then / Each (loop body, Repeat tick) | Potem / Za każdym razem |
| True / False | Prawda / Fałsz |
| Break / Index / Done / Result / In / Value | Przerwij / Indeks / Gotowe / Wynik / Wejście / Wartość |
| Condition / Who / Only these / Found / None | Warunek / Kto / Tylko ci (entities: Tylko te) / Znaleziono / Brak |
| Spawned / Failed / Success / Moved / Failure reason | Zespawnowany / Nieudany / Sukces / Przesunięty / Powód porażki |
| At entity / At position / At / Local offset / Rotation offset | Przy encji / Na pozycji / Przy / Lokalne przesunięcie / Obrót dodatkowy |
| Face the way At entity faces | Obróć jak encja |
| If the spot is blocked (+ its 5 choices) | Gdy miejsce jest zajęte: Zawsze spawnuj, ignoruj kolizje · Spróbuj obok, ale zawsze spawnuj · Spróbuj obok, nie spawnuj, jeśli dalej zajęte · Nie spawnuj, gdy zajęte · Ponawiaj co N sekund, do M prób (Unreal names kept in parentheses in help) |
| Velocity / Speed / Scale / Gravity | Prędkość / Prędkość / Skala / Grawitacja |
| Health / Armor / Damage / Attacker / Victim / Killer | HP / Pancerz / Obrażenia / Atakujący / Ofiara / Zabójca |
| Hit Position / Direction / Hit zone / Normal | Miejsce trafienia / Kierunek / Strefa trafienia / Normalna |
| Name (player) / Name (entity) | Nick / Nazwa |
| unit in a pin/setting label: (seconds) (minutes) (units) (units/second) (degrees) | (s) (min) (jedn.) (jedn./s) (°) |
| By (who did it) / Lit by / Revived by / attacker on Knocked Down | Kto / Podpalający / Podnoszący / Sprawca |
| Alive (count of players / creatures) vs Alive (yes/no) | Żywi / Żywe vs Żyje |
| Open (action input or choice) vs Open (yes/no state) | Otwórz vs Otwarty |
| Follow (NPC / hostage walks along) vs Follow (marker, bot, attach) | Idź za vs Śledź |
| Clear (line of sight) / Dot (product) / Hit (aim line) / Hit World / Hit Zone / Up (direction) | Widać / Iloczyn / Trafiło / Trafił w świat / Strefa trafienia / W górę |
| knocked down / down / bleed out / get up / revive | powalony / leży / wykrwawić się / podnieść, wstać / podnoszenie |
| turret / turret kit / round table / tier / pack / boss | działko / zestaw działka / tabela rund / tier / stado / boss |
| interactable / prompt / pickup / loot / crate | obiekt interaktywny / podpowiedź / znajdźka / loot / skrzynka |
| perk / modifier / Times (multiplier) | perk (perka, perki) / modyfikator / Razy |
| speaker / line / reply / Picked / Timed out / Walked away | Mówiący / Kwestia / Odpowiedź / Wybrano / Czas minął / Odszedł |

Stock help phrases: „Uruchamia ten node.” (exec in), „Idzie dalej, gdy skończy.” (then), „Uruchamia się, gdy
odpowiedź brzmi tak/nie.”, „Zostaw puste, aby użyć ustawienia.”, „Wymaga kabla.”, „Opcjonalne.”, „Kabel w pinie
o tej samej nazwie ma pierwszeństwo.”, „Wybierz: a, b, c.”, „Liczba od 0 do 100.” (decimal comma: 0,1), „Wł.
albo wył.”, „Nazwa, pod jaką zna to mapa lub gra (litery, cyfry, _ . -).”, „Tekst: litery, cyfry, spacje i
zwykła interpunkcja.”, „Wybierane z elementów tego trybu.”, „Uruchamia się przy: X.” (Runs on X), „X: encja
(obiekt na mapie).” / „X: liczba.” / „X: gracz.” / „X: tak lub nie.” / „X: tekst.” / „X: pozycja lub kierunek
(X, Y, Z).”. Examples: „„T” wypisuje w konsoli serwera to, co zwraca.” / „Gdy runda się zaczyna, uruchamia się
„T”.” / „Gdy gracz się spawnuje, …” / „…, wynik „T” trafia do konsoli serwera.” / „…, uruchamia się „T”, a wynik
trafia do konsoli serwera.” (no „jego”: titles have any gender)

Part 2 (world~alltalk … vec~make), settled: getters „X Of” = „X gracza” („Pancerz gracza”, „Amunicja gracza”); lookups
„Gracz wg Steam ID / nicku / slotu”; bot nodes „Boty: faza / cel / oferta / tag…” and „Bot: idź do / śledź”; creature
orders „Stwór: idź do / atakuj / stój / wróć do AI / uciekaj do”; Blueprint flow: Sequence „Sekwencja”, Do Once „Zrób
raz”, Do N „Zrób N razy”, Gate „Bramka”, Flip Flop kept, For Loop „Pętla For” (with Break „z przerwaniem”), While Loop
„Pętla While”, For Each „Dla każdego”, Switch on Number/Text/Enum „Switch wg liczby / tekstu / enuma”, Retriggerable
Delay „Opóźnienie z restartem”, Set Timer by Function/Event „Ustaw timer przez Funkcję / zdarzenie”, Call Custom Event
„Wywołaj własne zdarzenie”, Fire Custom Event „Wyślij własne zdarzenie”, On Custom Event „Własne zdarzenie odebrane”, Function Entry
„Wejście Funkcji”, Return Node „Node zwrotu”, Call / Call Pure „Wywołaj / Wywołaj Pure”, Macro Entry/Exit „Wejście /
Wyjście Makra”, Print String „Wypisz tekst”, Equal „Równe”, Clamp „Ogranicz”, Lerp kept, Make Vector „Utwórz wektor”.
Casting nodes: help starts „Rzutowanie: …”; As Player / As Creature „Jako gracz / Jako stwór”. Objective Marker
„Znacznik celu”, Remove Marker „Usuń znacznik”, Spawn Prop „Zespawnuj prop”, View From „Widok z kamery”, Return View
„Przywróć widok”, Set Camera „Ustaw kamerę”, Make Downed „Ustaw jako powalonego”, Is Downed „Czy powalony”, Zone Stage
(getter) „Aktualny etap strefy”. Pins: Loop Body „Ciało pętli”, Completed „Zakończono”, First/Last „Pierwsza/Ostatnia”,
Selection „Wybór”, Default „Domyślnie”, Cases „Przypadki”, Holds „Przechowuje”, Is Valid / Is Not Valid „Prawidłowy /
Nieprawidłowy”, Personality influence „Wpływ osobowości”, Looping „Zapętlony”, Timeline pins Odtwórz, Odtwórz od
początku, Stop, Wstecz, Wstecz od końca, Ustaw nowy czas, Aktualizacja, Zakończony. Inputs that run a named pin:
„Uruchamia: X.” Part-3 title used in part 2: Play Sound at Location „Odtwórz dźwięk w punkcie”.

Part 3 (vec~break … asset~decal), settled: Break X „Rozbij X” (Make „Utwórz”), Break/Make Struct „Rozbij / Utwórz
strukturę”; map collection nodes „Mapa: dodaj / usuń / znajdź / klucze…”; array Item „Element” (part 2's For Each pin
says „Przedmiot”); Get Entity X „Pobierz X encji”, Get Entity Property „Odczytaj właściwość encji”; cooldown kept
(„Uruchom cooldown”, „Czy gotowe”); trigger volume „strefa triggera” (shape Box „Pudło”), Begin / End Overlap „Wejście w
strefę / Wyjście ze strefy”; On Tick „Co tick”; Player Command „Komenda gracza”; Reroute „Przekierowanie”; NPC orders
„NPC: idź do / idź ścieżką / stój”; hostage „Zakładnik: idź za / stój”; Bots Avoid Area „Boty: omijaj obszar”; sound
Volume / Pitch „Głośność / Wysokość tonu”; Casting „Jako NPC / pocisk / strefa triggera / znacznik celu / komponent”.
Limits setting names (limits.ts, English in the app) stay English in quotes („Top Players places” w Limits). Radio
lines translated, „Go go go!” kept; Half-Life soundtrack track names kept.

## Settled in the validation round (2026-12)

Terms: solid = z kolizją, Not solid = Bez kolizji (never „niepełne”, „twarde”, „niesolidny”) · revive =
podnieść / podniesienie (never „wskrzeszenie”) · unmute = zdejmij wyciszenie (never „odcisz”) · "by X" =
„ · autor: X” (never „od X”) · callouts = callouty (gen. calloutów) · creation = dzieło · Replay = Powtórka ·
Health in the Studio = HP · node = node (never „węzeł”) · overrun = „Baza padła” · Old-timer = Stary
wyjadacz · Show-off = Szpaner · Mystery box kept · VIP safety zone = strefa bezpieczeństwa VIP-a (ewakuacja
is Battle Royale extraction) · Dismiss = Zamknij · Note (lowest check level) = Info · Make owner / Make them
an Admin = Daj rolę Właściciela / Daj rolę Admina · Your name (a person) = Twój nick · Join password =
Hasło do serwera everywhere · stock maps = oryginalne mapy gry · macOS Allow = Pozwól · Stencil tag = Tag
spod szablonu · Arcade (spray template) kept · How blatant (cheaters) = Styl cziterów · Bots join = Drużyna
botów (Dowolna|TT|CT) · Auto X = Automatyczny/-a/-e X · the 2000s = lata dwutysięczne · drag with a mouse
button = przeciąganie lewym / prawym / środkowym (przyciskiem), never a bare „Prawym” · CP class line:
„Od następnego spawnu twoja klasa: %s.” (%s is a class name).

## Settled in the delta review (2026-12-02)

- "does more than its own game" (risk badges): «wykracza poza własną grę» (never «robi więcej niż jego
  własna gra»); "than its listing says": «niż podaje jego opis».
- Jailbreak: everything the warden calls to all prisoners is plural («wykonujcie», «kucnijcie»,
  «wstańcie», «skaczcie»); reasons stay present-tense verb phrases («robi to bez „Szymon mówi”»);
  HUD tally «(odpadło: %d)» in every form; BANG «BACH!». Red light, green light stays literal (the
  game says the lights, JB_RED / JB_GREEN).
- Marks (kit field): «Znacznik». node instrumental: «node'em» (like «node'ów»), never «nodem».
- Risk badges in node help: «Tryb społeczności z tym node'em ma oznaczenie „…”» (not «pokazuje»).
- A number from a value without plural keys never takes a declined noun: «maks. znaków: {{max}}»,
  «maks. jedn. …: {{max}}» (not «ponad {{max}} znaków»).
- Loner-Strike's defaults: «do domyślnego stanu Loner-Strike».
- demos: "the folder" in «Pokaż w {{FOLDER}}» is «folderze» (Mac shows «Finder»).

## Feature names (2026-12-03)

Table row (docs/i18n-glossary/feature-names.md), applied everywhere (app, server.json, Studio nodes, game file):
Game Mode Studio Studio trybów gry (w Studiu trybów gry, ze Studia trybów gry) · Studio Studio · Creature Studio
Studio stworów · Plugin Studio Studio pluginów · Game Mode Menu Menu trybów · Tools Narzędzia · Map viewer Podgląd
map · Radar maker Kreator radaru · Spray maker Kreator sprayów · Nav fixer Naprawiacz nava · Callouts Callouty ·
Crosshair & config Celownik i config · Replay Powtórka · Demo / Demos demo / dema (tool: Dema) · Timeline Oś czasu
(fem.: „Ta oś czasu”, „odtwarza ją”; panel „Osie czasu”) · Custom Event Własne zdarzenie (neuter; panel „Własne
zdarzenia”; in prose lower case „własne zdarzenie”) · Community Społeczność · Add-ons Dodatki · Presets presety ·
Kit zestaw · Badges Odznaki · Beta Beta.

Kept in English: **Beta** (Polish software and players say „beta”); **config** inside „Celownik i config” (players
say config, „cfg”); **Event Graph** (Unreal term, not in the table; prose: graf zdarzeń); CS slang used as Polish
nouns: tryhard, lurker, rusher, ninja, troll, AWP; cheat names (wallhack, aimbot, triggerbot, spinbot, no recoil,
no flash, no spread, backtrack); Radio line names (Go go go, Lock and load), Half-Life soundtrack titles, entity
names (Multi manager, env_sprite), Sin / Cos / Tan, Gun Game Lite (Gun Game is a known mode name).

Studio examples: King of the Hill Król wzgórza · One in the Chamber Jedna w komorze · The Quest Giver
Zleceniodawca. Curves: Ease In / Ease Out / Ease In-Out = Łagodny start / Łagodny koniec / Łagodny start i koniec.

Built-in presets: Rywalizacja 5v5 · Arkadowy chaos · Pojedynek snajperów · Noże na Księżycu · Noc zombie · Sesja
surfa · Luźny trening.

Bot orders (misc botCommands.lines, what Polish players type in team chat): idziemy b, rush a, split a, wszyscy
mid, b powoli, fake b, cofamy się, pilnuj flanki, za mną, tradeuj mnie, chodź tu, czekaj tu, nvm · eco, force,
full buy, niech ktoś kupi mi awp, rzuć mi aka, daj pakę · flashnij mi, flash na long, smoke na mid, rzuć w nich
HE · dwóch long, awp mid, wszyscy na b, paka b, jeden short na strzała · plant b, plantuj tu, idź defuse, gdzie
paka · kasa?, jaka broń?, hp?, ile fragów?, masz kevlar?, ilu zostało?, gdzie oni są?, gdzie jesteś?, kto ma
awp?, mają eco? · skacz, kucaj, sprayuj ścianę.

Bot people archetypes: natural nicknames, sentence case (Dziwka od AWP, Gracz mixów — PUG = mix in Polish scene,
Mądrala z ławki for backseat gamer, Ragequiter, Przeciętny Kowalski, Stary wyjadacz, Nocny marek). Nationalities as
nouns (Polak, Szwed). Creature summary line uses the colon form „Typ: {{what}}, duża wytrzymałość, porusza się
szybko, …” so any noun's gender fits.

## Studio checks, plugin diagnostics, quit dialog (2026-12-06)

Unsaved changes Niezapisane zmiany · quitGuard.where.* carry their preposition („w edytorze map”, „w Studiu
pluginów”, „na innej stronie”) so `text` is „Masz niezapisane zmiany {{what}}.” · Don't save Nie zapisuj ·
Quit / Update / Restart without saving Wyjdź / Aktualizuj / Restartuj bez zapisu · recovery copy kopia ratunkowa ·
draft szkic · Recover / Discard Przywróć / Odrzuć · Untitled Bez nazwy · bad or repeated id błędne albo
powtórzone id · orphaned osierocone · plain punctuation zwykła interpunkcja · Run-time error Błąd w trakcie
działania · crashed scrashował się · Problems list: `{{node}}` mid-sentence in „…” or after „node'a”, at the start
„{{node}}: …”; `{{label}}` (pin/setting) in colon form „{{label}}: potrzebna liczba.” · `studio.check.what.*`
are nominative nouns (Funkcja, Makro, Struktura, Własne zdarzenie) used as „{{what}} „X”: …”.
Pawn diagnostics: array tablica · include file plik include · declaration deklaracja · expression wyrażenie ·
statement instrukcja · tag tag · const const · deprecated przestarzałe · indentation wcięcie · forward / native
forward / natyw · public function funkcja public · nesting zagnieżdżenie · brace klamra.
