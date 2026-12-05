# Finnish (fi) glossary

Locale `fi`, AMX Mod X code `fi`. Written for Finnish CS 1.6 / CZ players: people who grew up on
LAN parties, Assembly and Finnish pub servers and talk on Discord in a mix of Finnish and English
loanwords with Finnish endings (botti, mappi, frägi, respawnata, kempata, rushata). Read this
before translating anything into Finnish, and add to it when you settle a new term.

## Tone

- **sinä, implied.** Loner-Strike talks like a teammate. Finnish leaves the pronoun out: the
  2nd-person verb or imperative carries it ("Tarkista, että tietokone on päällä", "Valitse
  kartta", "Yritä uudelleen"). Never "te"/"Te" (reads like a letter from Kela). Write "sinun"
  only where the possessive suffix alone is unclear; prefer "-si" ("peliisi", "palvelimesi").
- **Buttons, menu items, tabs: imperative singular**, as Finnish Windows, macOS and Steam do:
  "Tallenna", "Peruuta", "Sulje", "Käytä", "Käynnistä uudelleen", "Vaihda kartta". Tabs and
  headings are nouns ("Asetukset", "Palvelimet").
- **Busy labels** (ending in "…"): passive present: "Tallennetaan…", "Ladataan…",
  "Asennetaan…", "Lähetetään…", "Yhdistetään…", "Käynnistetään {{name}}…". Never the
  imperative ("Tallenna…" reads like a menu item).
- **Results**: passive participle: "Tallennettu.", "Poistettu: {{name}}", "Kopioitu.".
  "Couldn't X" = "X ei onnistunut" / "Ei voitu X:" / "…epäonnistui" ("Sovellukseen ei saatu
  yhteyttä.", "Tallennus epäonnistui ({{reason}})"). Never first person.
- **No gendered or personal adjectives for the user**: Finnish has no grammatical gender, but
  avoid "valmis?"-style questions aimed at a person where a state works better ("Valmiina",
  "Valmis-merkintä jo tehty").
- Gamers mix Finnish with English loanwords inflected the Finnish way. Use them where players
  really do (botti, frägi, respawn, kempata, rushata, headshot, clutch, eco, AWP); don't invent
  purist words nobody says, but keep the UI readable: "kartta" (not "mappi") and "palvelin"
  (not "serveri") in the app; slang forms only in chat-like and banter lines.
- **Quotes**: ”…” (both the same right quote, Finnish style), inner ’…’. Ellipsis "…". Dash
  " – " (en dash with spaces). Decimal comma ("44,1 kHz", "1,5 s"), thousands with a space
  ("16 000"); game money stays as the game prints it ("$16,000" only where English shows the
  in-game HUD value; otherwise "16 000 $"). Times "1.45" in prose, "1:45" where it's a timer.
- **Sentence case** for labels and headings ("Pelitila", "Botin vaikeustaso").
- `common:listSep` ", ", `listLastSep` " ja ", `sentenceSep` ". ".
- **UI names in sentences are quoted**: ”Asetukset”, välilehdellä ”Kunto”, paths as
  ”Asetukset > Sovellus > Kieli” (written `&gt;` inside markup texts). Game and OS menu labels
  stay English in quotes (”Find Servers”, ”Options”, ”Allow”): CS 1.6 has no Finnish UI.
- **Inserted names are never inflected**: no "{{map}}:lla", "{{name}}:n", "{{game}}issa". Put a
  noun in front that takes the case ("kartalla {{map}}", "palvelimelle {{name}}", "pelissä
  {{game}}", "tilassa {{mode}}", "pelaajalle {{player}}") or use a colon form ("Poistettu:
  {{name}}", "Bännätty viikoksi: {{player}}", "{{name}}: käynnistetään…"). Values passed in from
  English code (`{{who}}`, `{{kind}}`, `{{where}}`) go after a colon or in parentheses.
- **Numbers**: plural keys `_one` / `_other`; after a number Finnish uses the partitive
  singular: "1 botti", "5 bottia", "2 karttaa", "3 kierrosta", "10 sekuntia". A number in a
  string without a plural key goes after a colon ("Botit: {{count}}", "Alueita: {{count}}") or
  uses a unit abbreviation ("{{n}} s", "{{n}} min").
- **Ordinals**: `_ordinal_other` only, "{{count}}." ("joka {{count}}. aalto", "1. sija").
  In game RC_PLACE = "%d.".
- Descriptions are statements, not orders: a node or option help says what it does
  ("Antaa pelaajalle aseen."), not "Anna pelaajalle ase.".
- "Lost track of X" = "X:n tilaa ei enää tiedetä" → with a name: "Palvelimen {{name}} tilaa ei
  enää tiedetä." Never "Yhteys menetettiin" (reads as a dropped connection).

## Names (never translated)

Loner-Strike, Counter-Strike, CS 1.6, Condition Zero, CZ, Tour of Duty, Steam, CrossOver, Wine,
AMX Mod X, AMXX, Metamod, ReGameDLL, ReHLDS, GameBanana, Discord, GitHub, YaPB, PODBot, SyPB,
E-Bot, HLTV, RCON, UPnP, SteamID, playit.gg, Tailscale, ZeroTier, Hamachi, Radmin VPN, map
names (de_dust2), chat commands (/rtv, /menu), console commands, cvars, file names, F-keys
(F3), game menu labels, CS radio / announcer lines (Fire in the hole, Headshot, Godlike),
Half-Life soundtrack names, bot command examples (go b, rush a: the bot chat parser reads
English).

## CS gameplay

| English | Finnish | Notes |
|---|---|---|
| round | kierros | pl. kierrokset, part. "3 kierrosta"; "roundi" only in banter |
| match | ottelu | "matsi" in chat-like lines; running game = peli |
| game (running) | peli | "pelisi" |
| map | kartta | pl. kartat; "mappi" only in banter; with a name: "kartta {{map}}", "kartalla {{map}}" |
| map rotation / cycle | karttakierto | |
| next map | seuraava kartta | |
| mode, game mode | tila, pelitila | worldwide mode names stay (Deathmatch, Gun Game, Surf…) |
| bot / bots | botti / botit | part. "5 bottia", gen. pl. bottien |
| bot difficulty | bottien vaikeustaso | Easy/Normal/Hard/Expert = Helppo / Normaali / Vaikea / Asiantuntija |
| bot style | bottityyli | names below |
| player / human | pelaaja / ihminen (ihmispelaaja) | |
| team / teammate | joukkue / joukkuetoveri (tiimikaveri in chat) | |
| Terrorists / Counter-Terrorists | terroristit / vastaterroristit | short T / CT ("T:t", "CT:t") |
| spectator | katsoja | spectate = katsoa |
| bomb (C4) | pommi (C4) | |
| plant / defuse | asettaa pommi / purkaa pommi | "Pommi asetettu", "Pommi purettu"; planttaus / defusettaa only in banter; planter = pommin asettaja |
| bomb site | pommipaikka (A/B) | |
| defuse kit | purkusarja | |
| hostage / rescue | panttivanki / pelastaa | |
| frag / kill | frägi / tappo | "kills" stat = tapot; K/D stays |
| death | kuolema | pl. kuolemat |
| headshot | headshot | "hedari" in banter |
| assist | avustus | |
| knife / knife round | puukko / puukkokierros | Finnish CS players say puukko |
| grenade / HE / flash / smoke | kranaatti (kranu) / HE / flash / savu | flashbang = flash, "flashata" |
| spawn / respawn | spawni / respawn; spawnata / respawnata | spawn protection = spawnisuoja; respawn point = respawn-piste. Revive (Last Stand) = elvyttää, never respawn |
| buy / buy menu / buy time | ostaa / ostovalikko / ostoaika | |
| money / start money | rahat / aloitusrahat | |
| friendly fire | friendly fire (omien ampuminen) | |
| time limit / round time | aikaraja / kierroksen aika | |
| freeze time | jäädytysaika | buying time at round start |
| win / lose / draw | voitto / häviö / tasapeli | |
| score | tulos / pisteet | |
| clutch, eco, rush, camp | clutch (clutchata), eco, rushi (rushata), kempata (kemppaus, kemppari) | |
| warmup / overtime / half-time | lämmittely / jatkoaika / puoliaika | |
| scrim / captain / tactical pause | scrimi / kapteeni / taktinen tauko | |
| zombie / human | zombi / ihminen | |
| gravity | painovoima | |
| ping / lag | ping / lagi | |
| slots | paikat | "player slot" = pelaajapaikka |
| AWP, AK-47, M4A1, Deagle, Scout | unchanged | |
| bunnyhop | bunnyhop, bhop | |
| wallhack, aimbot, spinbot, triggerbot | unchanged | |
| crosshair | tähtäin | |
| HUD / radar / scoreboard | HUD / tutka / tulostaulu | |
| vote / rock the vote / nominate | äänestys / rock the vote (rtv) / nominoida | |
| kick / ban / mute | potkaista (kick) / bännätä, bänni / mykistää | menu items: "Potkaise", "Bännää 1 tunniksi"; unban = poista bänni |
| slay / slap / freeze | tappaa / läimäyttää / jäädyttää | |
| admin / moderator | admin (pl. adminit) / moderaattori | |
| regular (player) | vakiopelaaja | |
| lobby | lobby | |

## Game modes

Kept: Deathmatch, Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3, Paintball, Kreedz,
Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz & Knivez.
Translated: Classic ”Klassinen”, Free for all ”Kaikki vastaan kaikki”, Gun Game (Teams) / (Solo)
”Gun Game (joukkueet) / (yksin)”, Match (5v5) ”Ottelu (5v5)”, Knife Arena ”Puukkoareena”,
Pistols / Deagle / AWP Only ”Vain pistoolit / Deagle / AWP”, Grenade War ”Kranaattisota”, Hide
and Seek ”Piilosta”, Fun ”Hauskanpito”, Racing ”Kilpa-ajo”, Last Stand ”Viimeinen puolustus”,
Battle Royale: Duos / Squads ”Battle Royale: kaksin / ryhmät”, King of the Hill ”Kukkulan
kuningas”, One in the Chamber ”Yksi luoti”.

## App

| English | Finnish | Notes |
|---|---|---|
| app | sovellus | |
| computer | tietokone | |
| phone / phone panel | puhelin / puhelinpaneeli | |
| Play (page) | Pelaa | |
| Servers / server | Palvelimet / palvelin | dedicated server = dedikoitu palvelin; "serveri" only in banter |
| host / hosting | isännöidä / isännöinti; "a game you host" = isännöimäsi peli | hosting provider = palveluntarjoaja |
| Settings | Asetukset | |
| Setup / set up | käyttöönotto / ottaa käyttöön, asentaa | "Run full setup" = Täysi käyttöönotto |
| Rules (page) | Säännöt | |
| Bots | Botit | |
| Fun / Fun & effects | Hauskanpito / Hauskanpito ja efektit | |
| Get more | Hae lisää | |
| Moderation | Moderointi | |
| Stats | Tilastot | |
| Tools | Työkalut | |
| editor / map editor | editori / karttaeditori | |
| node / pin / wire (Studio) | solmu / liitin / johto | |
| graph / canvas | graafi / kangas | |
| entity / brush | entiteetti / brush (pl. brushit) | mappers say brush |
| plugin | plugin (pl. pluginit) | |
| add-on | lisäosa | |
| mod / mods | modi / modit | installed content |
| preset | esiasetus | |
| backup / back up / restore | varmuuskopio / varmuuskopioida / palauttaa | |
| install / uninstall / remove | asentaa / poistaa asennus / poistaa | |
| update | päivitys / päivittää | |
| download / upload | ladata / lähettää (ladata palvelimelle) | |
| folder / file | kansio / tiedosto | |
| log / console | loki / konsoli | |
| nav (bot navigation file) | nav-tiedosto | "botin nav-tiedosto"; nav area = alue |
| waypoint | reittipiste | other bot programs' path files |
| hint (bot) | vihje | |
| sprite / spray | sprite / spray | |
| skin / player model | skini / pelaajamalli | |
| friends / invite | kaverit / kutsua | |
| agent / AI | agentti / tekoäly | AI Conversation = Tekoälykeskustelu |
| report (player) | ilmoitus | |
| sound pack / texture pack | äänipaketti / tekstuuripaketti | |
| favorite / hidden | suosikit / piilotetut | |
| token / bridge / port | tunnus (token) / silta / portti | |
| bottle (CrossOver) | CrossOver-”pullo” | |
| machine (VPS) | kone ("koneella {{host}}") | |
| crash | kaatuminen | |
| webhook | webhook | |
| firewall | palomuuri | |
| tick rate | tickrate | |
| bot brain | bottiaivot | |
| learn / teach a map | opetella kartta / opettaa botit kartalle | |
| shared control | jaettu hallinta | |
| callouts | calloutit | |
| demo / demos | demo / demot | |

## UI verbs

| English | Finnish |
|---|---|
| Save / Saving… / Saved | Tallenna / Tallennetaan… / Tallennettu |
| Cancel / Close / Back / OK | Peruuta / Sulje / Takaisin / OK |
| Apply / Restart | Käytä / Käynnistä uudelleen |
| Remove / Delete / Add | Poista / Poista / Lisää (Remove from a list = Poista listalta) |
| Edit / Rename / Open | Muokkaa / Nimeä uudelleen / Avaa |
| Start / Stop | Käynnistä / Pysäytä |
| Undo / Redo | Kumoa / Tee uudelleen |
| Try again / Look again | Yritä uudelleen / Etsi uudelleen |
| Copy / Import / Export | Kopioi / Tuo / Vie |
| Enable / Disable; On / Off | Ota käyttöön / Poista käytöstä; Päällä / Pois |
| Loading… / Working… | Ladataan… / Käsitellään… |
| Search / Show all / More | Hae / Näytä kaikki / Lisää (menu "More" = Muuta) |
| Default / Restore defaults | Oletus / Palauta oletukset |
| Reset / Refresh | Nollaa / Päivitä |
| Unsaved changes / Discard | Tallentamattomia muutoksia / Hylkää |
| Details / Check again | Lisätiedot / Tarkista uudelleen |
| Lock / Unlock | Lukitse / Avaa lukitus |

## Units and keys

s / min / h / pv (days); KB/MB/GB kept as the app prints them (Finnish gamers read MB); kHz, ms,
FPS unchanged. Finnish keyboards print symbols on most modifier keys; the names used in Finnish
software: Ctrl, Vaihto (Shift), Alt, Delete, Askelpalautin (Backspace), Enter, Esc, Välilyönti
(Space), Tab, Insert, Home, End, Page Up, Page Down, Caps Lock, Pause; arrows = Ylös / Alas /
Vasemmalle / Oikealle (as keys: Nuoli ylös…); mouse = Hiiren vasen / oikea / keskipainike,
Hiiren painike 4/5; wheel = Rulla ylös / alas; keypad = Numeronäppäimistö. In a sentence write
the key the same way ("Ctrl+Z kumoaa", "paina Välilyöntiä").

## In game (loner_fi.txt)

ä and ö are 2 bytes in UTF-8; Finnish words are long, so keep chat lines short (target well under
190 bytes, toasts 128). On / Off = Päällä / Pois. Game Mode Menu = Pelitilavalikko.

## Bot style names (`games:botStyle.*`)

Alkuperäinen, Aloittelijalobby, Pubiserveri, Sekalobby, LAN-bileet, Matchmaking, Vanhat konkarit,
Veteraanit, Täysi keskittyminen, Jumalat, Hakkerit.

## Feature names (docs/i18n-glossary/feature-names.md)

| English | Finnish |
|---|---|
| Game Mode Studio / Studio | Pelitilastudio / Studio |
| Creature Studio / Plugin Studio | Olentostudio / Pluginstudio |
| Game Mode Menu (in game) | Pelitilavalikko |
| Tools | Työkalut |
| Map viewer / Radar maker / Spray maker / Nav fixer | Karttakatselin / Tutkakuvaeditori / Sprayeditori / Nav-korjain |
| Callouts / Crosshair & config / Replay | Calloutit / Tähtäin ja konffi / Uusinta |
| Demos (tool) | Demot |
| Timeline / Custom Event | Aikajana / Oma tapahtuma |
| Community / Add-ons / Presets / Kit / Badges | Yhteisö / Lisäosat / Esiasetukset / sarja / Merkit |
| Beta | Beta |
| Effects, Rotation, Overview, Mods, Skins | Efektit, Kierto, Yleiskatsaus, Modit, Skinit |

Kept English, and why: **Beta** (what Finnish software says), **demo** (Finnish players say
demo, demot), **Calloutit** (Finnish players say "callit"/"calloutit"; no native word in use),
**Matchmaking** (bot style: the word Finnish players use). "Konffi" is what Finnish players call
a config.

## Settled while translating

(add terms here as they're settled: English | Finnish)

| English | Finnish |
|---|---|
| Health (server tab) / Security and health | Kunto / Turvallisuus ja kunto |
| Welcome page / Find servers / Rotation & extras | Tervetulosivu / Etsi palvelimia / Kierto ja lisät |
| AI & voice (server tab) | Tekoäly ja ääni |
| written lines (bot chat) | valmiit repliikit |
| personality levels Plain / Mild / Normal / Strong / Exaggerated | Pelkistetty / Lievä / Normaali / Vahva / Liioiteltu |
| Kill all / Kick all | Tapa kaikki / Potkaise kaikki |
| Run full setup | Täysi käyttöönotto |
| Use on your phone / phone access / sign out (phones) | Puhelimella / puhelinkäyttö / kirjata ulos |
| Lost track of X | ”X:n tilaa ei enää tiedetä” (Poiston tilaa ei enää tiedetä.) |
| kinds of people / trait / weight / regular | ihmistyypit / ominaisuus / paino / vakiopelaaja |
| play styles rusher, roamer, lurker, camper, knifer, nade thrower | rushaaja, kiertelijä, lurkkaaja, kemppari, puukottaja, kranunheittäjä |
| salty / tilty / chill | suolainen / tilttaaja / rento |
| god mode / noclip / slay / slap / freeze / unfreeze | god mode / noclip / tappaa / läimäyttää / jäädyttää / sulattaa |
| Bring to me / Go to them | Tuo luokseni / Mene hänen luokseen |
| Owner / Admin / Moderator / VIP | Omistaja / Admin / Moderaattori / VIP |
| Prisoners / Guards (Jailbreak) | Vangit / Vartijat; warden = vanginvartija |
| player name in a case slot | "pelaaja {{name}}" / "pelaajalle {{name}}" or colon: "Potkaistu: {{name}}" |

### In-game option labels (GMS_*_V; app notes quote them)

| English | Finnish |
|---|---|
| Fixed / Fill server / Per human | Kiinteä / Täytä palvelin / Ihmistä kohden |
| Minimal / Radio (bot_chatter) | Vähäinen / Radio |
| None | Ei mitään |
| Remove (map weapons) | Poista |
| Players vote / Next on the list / Random from the list | Pelaajat äänestävät / Seuraava listalta / Satunnainen listalta |
| Friendly / Normal / Toxic | Ystävällinen / Normaali / Toksinen |
| Closet / Mixed / Rage | Piilo / Sekalainen / Rage |
| Rarely / Their own way / Mostly / Always | Harvoin / Omalla tavallaan / Useimmiten / Aina |
| Spawn protection | Spawnisuoja |
| Bots can be rude | Botit saavat olla töykeitä |
| Plain (personality) / Random (spawns) | Pelkistetty / Satunnainen |
| Welcome screen | Tervetuloruutu |
