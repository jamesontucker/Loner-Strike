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
  stay English in quotes (”Find Servers”, ”Options”, ”New Game”): CS 1.6 has no Finnish UI. OS labels use the Finnish OS wording (”Salli”, ”Järjestelmäasetukset > Verkko > Palomuuri”, ”Asetukset > Verkko ja Internet”, ”Resurssienhallinta”).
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
| kick / ban / mute | potkaista / bännätä, bänni / mykistää | one verb everywhere ("Potkaise", "potkaistaan", "potkiminen", noun "potkut"); never "kickata"; menu items: "Potkaise", "Bännää 1 tunniksi"; unban = poista bänni; vote kick / vote ban = Votekick / Voteban (the /votekick, /voteban commands) |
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
| Setup / set up | käyttöönotto / ottaa käyttöön, asentaa | "Run full setup" = Täysi käyttöönotto; not set up = ei (vielä) otettu käyttöön ("ei käytössä" means disabled) |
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
| learn / teach a map | opetella kartta / opettaa botit kartalle | buttons where the user makes the bots learn: "Opeta botit tälle kartalle", Re-learn = "Opeta uudelleen"; never "Opettele" (that tells the user to learn) |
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
| Prisoners / Guards (Jailbreak) | Vangit / Vartijat; warden = warden (wardenin, wardeniksi; "vanginvartija" is just a guard) |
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

## Settled while translating (servers, hosting, community, moderation)

| English | Finnish |
|---|---|
| Loner-Strike inflected | Loner-Striken, Loner-Strikea, Loner-Strikesta, Loner-Strikella, Loner-Strikessa, Loner-Strikelta (back vowels, pronounced "straik"; never -ä/-stä/-llä) |
| Health (server tab) | Kunto (from coordinator) |
| Find servers | Etsi palvelimia |
| Welcome page | Tervetulosivu |
| Rotation & extras | Kierto ja lisät |
| Who can join (tab) | Kuka voi liittyä |
| unlisted | listaamaton / ei näy listalla |
| Wipe and rebuild | Tyhjennä ja rakenna uudelleen |
| Reinstall | Asenna uudelleen |
| Troubleshooting | Vianmääritys |
| start options | käynnistysasetukset |
| listen address | kuunteluosoite |
| join password | liittymissalasana |
| public address | julkinen osoite |
| Shared with you | Jaettu kanssasi |
| Take off my list | Poista listaltani |
| console password (RCON) | konsolin salasana |
| Security and health | Turvallisuus ja kunto |
| Repair or remove | Korjaa tai poista |
| Remove from Loner-Strike (list) / Delete | Poista Loner-Strikesta / Poista (palvelin) |
| password logins (SSH) | salasanakirjautumiset |
| machine's identity / fingerprint (SSH) | koneen tunniste / sormenjälki |
| Website, downloads & Discord (tab) | Verkkosivu, lataukset ja Discord |
| Direct (Who can join) | Suora |
| Shared control | Jaettu hallinta |
| What people changed | Mitä muut muuttivat |
| Crash-prone module | Kaatumisaltis moduuli |
| mirror (FastDL) | peilipalvelin |
| fast downloads | pikalataukset |
| webhook URL | webhook-URL |
| This network / Anyone with the address / Listed on Steam | Tämä verkko / Kuka tahansa, jolla on osoite / Listattu Steamissa (coordinator) |
| Spectators & demos (tab) | Katsojat ja demot |
| AI & voice (tab) | Tekoäly ja ääni |
| Community content | Yhteisön sisältö |
| Discord UI (Finnish) | Muokkaa kanavaa > Integraatiot > Webhookit > Kopioi webhookin URL-osoite |
| install record (setup) | asennuskirjanpito |
| unpack / unpacker | purkaa / purkuohjelma |
| supporter | tukija |
| Loner-Strike roles | Loner-Striken roolit |
| caps.* {{what}} | colon form "Liian suuri: {{what}} – enintään {{max}}"; caps.what.* nominative lowercase |
| claim / claim token | lunastus / lunastustunnus |
| sharing certificate | jakamisen varmenne |
| until removed (mute) | kunnes poistetaan |
| face (brush) / void / compiler | pinta / tyhjyys / kääntäjä |
| grid / snap | ruudukko / kohdistaa ruudukkoon |
| hollow / extrude / merge | onteloida / vetää ulos / yhdistää |
| buy zone | ostoalue |
| "Line {{line}}:" | "Rivi {{line}}:" |
| entity definition file (FGD) | entiteettien määrittelytiedosto |
| shear / corner (vertex) | vinouttaa / kulma |
| arch / ring / cone / spike / tube | kaari / rengas / kartio / piikki / putki |
| spectator password (HLTV) | katsojasalasana |
| delay (HLTV) | viive |
| manifest (FastDL) | luettelo |
| hidden server (bot training) | piilopalvelin |
| push-to-talk key | puhenäppäin (a key bind; "painike" is an on-screen button) |
| Phone access | Puhelinkäyttö |
| application (roles) / honor supporters | hakemus / kunnioittaa tukijoita |
| list service | listapalvelu |
| status service | tilapalvelu |
| catalog (setup) | luettelo |
| mode map kit | tilan karttasarja |
| Backups & defaults | Varmuuskopiot ja oletukset |
| announcer | kuuluttaja |
| template (server) | pohja |
| Match mode | Ottelutila |
| relay | välityspalvelu |
| no hyphen-glue on placeholders | "tiedostossa ({{format}})" |
| track (music) / pack | kappale / paketti |
| picker (file) | valitsin |
| creature | olento |
| screenshot | kuvakaappaus |
| editable source | muokattava lähde |
| remix | remiksi / remiksata |
| creation (community) | luomus |
| package (community) | paketti |
| credit | tekijämerkintä |
| cordon box | rajauslaatikko (cordon) |
| map leak | vuoto (kartta vuotaa) |
| GameBanana UI names (Technical, Tags, Custom Tag) | English in quotes |
| NPC files | NPC-tiedostot |
| Apply to game (creatures) | Käytä pelissä |
| map knowledge file | karttatietotiedosto |
| edicts / leaves / lightmap | edictit / lehdet / valokartta |
| Replay (tool) | Uusinta |
| component (ls_ entity) | komponentti |
| kit (mode map kit) | sarja (tilan karttasarja) |
| leak line / pointfile | vuotoviiva / pointfile |
| autosave | automaattitallennus |
| carve | kaivertaa |
| simulation / report (Health) | simulaatio / raportti |
| recorder | tallennin |
| hints | vihjeet |
| map knowledge | karttatieto |
| overview (radar picture) | tutkakuva |
| My plugins | Omat pluginit |
| Teach bots | Opeta botit |
| Studio panel names (from studio.json) | Tiedot, Oma tila, Muuttujat, Omat tapahtumat, Aikajanat, Datataulukot, Tietueet, Luettelot (enums), Karttamerkit |
| snippet | koodinpätkä |
| debugger | debuggeri |
| status page / visit counter | tilasivu / kävijälaskuri |
| tunnel token | tunnelin tunnus (token) |
| Sites that may show it | Sivustot, jotka saavat näyttää sen |
| badges: Works with bots / Checked with bots / Featured / Made with Loner-Strike | Toimii bottien kanssa / Testattu boteilla / Nostettu / Tehty Loner-Strikella |
| publish / unlist | julkaista / piilottaa listalta |
| bot simulation | bottisimulaatio |
| Must fix (status) | Korjattava |
| Installed / Yours (Community tabs) | Asennetut / Omat |
| list again | listaa uudelleen |
| overview (radar) | tutkakuva (overview) |
| by {{author}} fragments | " (tekijä: {{author}})"; " · by" = " · tekijä: {{author}}" |
| permission choices yes/askFirst/offerSameRights/no | Kyllä / Kysy ensin / Vain jos tarjoat samat oikeudet / Ei |
| helper / owner | auttaja / omistaja |
| take away access | poista pääsy |
| activity log (describe.*) | 3rd person past: "Käynnisti palvelimen" |
| Cloudflare UI (Hostname, Path, Service URL, published application) | English in quotes |
| gag | mykistää chatissa ja puheessa |
| swear filter | kirosanasuodatin |
| latency (column) | Viive |
| favorites | suosikit |
| main rotation / own list | pääkierto / oma lista |
| away players | poissaolevat pelaajat (AFK) |
| fill-ins (messages) | täytteet |
| immunity | immuniteetti |
| bot-minute | bottiminuutti |
| heat-map layer | taso |
| Map viewer | Karttakatselin |
| download list (.res) | latauslista (.res) |
| safe fix | turvallinen korjaus; Fix all safe = Korjaa kaikki turvalliset |
| bot knowledge | bottien karttatieto |
| Teach bots this map | Opeta botit tälle kartalle |
| Light / Everything included (backup) | Kevyt / Kaikki mukana |
| restore over | palauttaa päälle |
| app preferences | sovelluksen asetukset |
| regulars | vakiopelaajat |
| Owner (role) | Omistaja |
| VIP perks / spawn gear / reserved slot / chat tag | VIP-edut / spawnivarusteet / varattu paikka / chattitunniste |
| abilities: double jump, god mode, noclip, grappling hook | tuplahyppy, god mode, noclip, koukku |
| VIP & donations | VIP ja lahjoitukset |
| donate link | lahjoituslinkki |
| for good (ban) | pysyvästi |
| Player history | Pelaajahistoria |
| Star it out / Don't send it | Tähditä / Älä lähetä |
| Stats & ranks | Tilastot ja sijoitukset |
| K/D, HS, Acc. | K/D, HS, Tark. |
| handled (report) | käsitelty |
| claim / unclaim (server) | lunastaa / peruuttaa lunastus |
| official server | virallinen palvelin |
| supporter VIP | tukija-VIP |
| application / applicant | hakemus / hakija |

## Settled while translating (editor, Studio, tools, creatures, spray)

| English | Finnish |
|---|---|
| Content browser / Content drawer | sisältöselain / sisältölaatikko |
| Inspect (panel) / Outline / Checks / Compile / Budget / Hints | Tarkastelu / Rakenne / Tarkistukset / Käännös / Budjetti / Vihjeet (in prose: tarkastelupaneeli) |
| compile / compiler / compile (noun) | kääntää / kääntäjä / käännös |
| playtest | Testipelaa (button), testipeli (noun) |
| publish / remix | julkaista / remiksata, remiksi |
| pick / what's picked | valita / valinta |
| frame (camera) | kohdistaa ("Kohdista") |
| pane / dock / float | ruutu / telakoida / irrottaa (kelluva) |
| leak / leak line / pointfile | vuoto / vuotoviiva / pointfile |
| cordon / seal | rajaus / sulku (taivassulku, musta sulku) |
| precache | esilataus (esiladatut mallit) |
| prefab / visgroup | prefab (pl. prefabit) / näkyvyysryhmä |
| face / texture lock / scale lock | pinta / tekstuurilukko / skaalalukko |
| key / value (entity) | avain / arvo (keyboard key = näppäin) |
| point entity / brush entity / world brush | pisteentiteetti / brush-entiteetti / maailman brush |
| set off / sets off / set off by | laukaista / Laukaisee / Laukaisijat |
| hollow / carve / merge / tie to entity / clip | Tee ontoksi / Kaiverra / Yhdistä / Sido entiteettiin / Leikkaus |
| roll / pitch / yaw | kallistus / nousukulma / suuntakulma |
| grid / snap | ruudukko / kohdistus (kohdista ruudukkoon) |
| component / mode kit / marker | komponentti / tilasarja / merkki |
| Mine (content) | Omat |
| key set | näppäinsarja |
| canvas / wire / pin / flow (flow pins) | kangas / johto / liitin / suoritusvirta (suoritusliittimet) |
| Event Graph | tapahtumagraafi (title case: Tapahtumagraafi) |
| Function / Pure Function / Macro | funktio / puhdas funktio / makro |
| variable / local variable | muuttuja / paikallinen muuttuja; per player/team = pelaajakohtainen / joukkuekohtainen |
| struct / enum / array / map (collection) | tietue / luettelo / taulukko / sanakirja |
| data table / snippet / library / My library | datataulukko / pätkä / kirjasto / Oma kirjasto |
| Timeline / track / key(frame) / lane | aikajana / raita / avainkehys / kaista |
| reroute point / comment / bookmark / minimap | ohjauspiste / kommentti / kirjanmerkki / minikartta |
| Promote to Variable / Collapse to Function | Muuta muuttujaksi / Tiivistä funktioksi |
| breakpoint / debugger | keskeytyskohta / debuggeri |
| casting | tyyppimuunnos |
| Quick check / Full check / Test run | Pikatarkistus / Täysi tarkistus / Testiajo |
| Details / My mode / Your modes / Make it mine | Tiedot / Oma tila / Omat tilasi / Tee omaksi |
| map marker / map advice / mode kit | karttamerkki / karttasuositukset / tilasarja |
| server cost | palvelimen kuormitus |
| focus mode | keskittymistila |
| History & restore | Historia ja palautus |
| hint kinds | Kemppauspaikka, Tarkka-ampujan paikka, Pitopiste, Nappi, Hyppy, Kyykky, Vältettävä alue, Ensisijainen reitti |
| reach check / bot knowledge | saavutettavuustarkistus / bottien karttatuntemus |
| one way / both ways / drop | yksisuuntainen / molempiin suuntiin / pudotus |
| creature type / template / tier / enrage | olentotyyppi / pohja / taso / raivo |
| wave / mix / lineup / weight | aalto / sekoitus / aaltolista / paino |
| stand-in / tint / home range | sijaismalli / sävy / kotialue |
| spray design / layer / sticker / lettering | suunnitelma / taso / tarra / teksti; YOUR TAG = OMA TÄGI |
| Example modes | Kivääripalkinto (Rifle Reward), Kukkulan kuningas, Yksi luoti, Tehtävänantaja; Infection, Juggernaut, Gun Game Lite kept |

## Studio node titles (studio/nodes.json)

- Events: subject + past tense (intransitive) or passive participle (transitive): Kierros alkoi, Pelaaja tapettu, Pommi asetettu, Pelaaja spawnasi, Pelaaja sai vahinkoa
- Actions: imperative first: Anna ase, Lopeta kierros, Vaihda kartta; Set X = Aseta X; Get X = Hae X; Set Setting = Muuta asetusta / Get Setting = Hae asetus
- Getters "X Of" = Pelaajan X (Pelaajan terveys / joukkue / nimi / rahat / pisteet)
- Checks Is/Has = Onko … (Onko elossa, Onko botti, Onko kelvollinen, Onko perkki)
- Help stock: "Suorittaa tämän solmun." / "Jatkaa, kun valmis." / "Suoritetaan, kun vastaus on kyllä/ei." / "X: luku / kyllä tai ei / teksti / pelaaja / entiteetti (kartan objekti) / sijainti tai suunta (X, Y, Z)." / "Tarvitsee johdon." / "Valinnainen." / "Jätä tyhjäksi, niin käytetään asetusta." / "Jos samannimiseen liittimeen tulee johto, käytetään sitä." / "Valitse: a, b." / "Luku väliltä 0–100." (negatives: -100…100) / "Päällä tai pois."
- Examples: "Kun kierros alkaa, solmu ”X” suoritetaan." / "…solmun ”X” arvo luetaan ja tulostetaan palvelimen konsoliin." / "Solmu ”X” tulostaa antamansa arvot palvelimen konsoliin." / "…suoritetaan ja sen tulos tulostetaan."
- Node names in help: ”Title”, with "solmu/solmulla/solmun" in front for cases.

| English | Finnish |
|---|---|
| Flow (pin type) | Suoritusvirta |
| Yes/No / Number / Text / Vector / Anything | Kyllä/Ei / Luku / Teksti / Vektori / Mikä tahansa |
| Enum / Struct / Timer / Variable | Luettelo / Tietue / Ajastin / Muuttuja |
| Creature / Projectile / Trigger Volume / Objective Marker / Sound Loop | Olento / Ammus / Laukaisualue / Tavoitemerkki / Äänisilmukka |
| True / False | Tosi / Epätosi |
| Then / Each / Break / Index / Done | Sitten / Joka kerta / Keskeytä / Indeksi / Valmis |
| Who / Only these / Found / None | Ketkä / Vain nämä / Löytyi / Ei mitään |
| Spawned / Failed / Success / Moved / Failure reason | Spawnattu / Epäonnistui / Onnistui / Siirretty / Epäonnistumisen syy |
| At entity / At position / Local offset / Rotation (pitch, yaw, roll) / Rotation offset | Entiteetin kohdalla / Sijainnissa / Paikallinen siirtymä / Kierto (nyökkäys, kääntö, kallistus) / Kierron siirtymä |
| Face the way At entity faces | Katso kuin entiteetti |
| If the spot is blocked | Jos paikka on tukossa |
| Velocity / Speed / Scale | Nopeus / Nopeus / Mittakaava |
| Health / Armor / Damage / Attacker / Victim / Killer | Terveys / Panssari / Vahinko / Hyökkääjä / Uhri / Tappaja |
| Hit Position / Hit zone / Hitgroup / Normal (vector) | Osumakohta / Osuma-alue / Osumaryhmä / Normaali |
| On Hit / On Expired | Osuessa / Vanhentuessa |
| Times (multiplier) | Kerroin |
| Branch / Compare / Math / And / Or / Not | Haarautuminen / Vertaa / Laskutoimitus / Ja / Tai / Ei (Not) |
| Delay / Repeat / Countdown | Viive / Toista / Lähtölaskenta |
| For Each Player / Entity / (Arrays) For Each | Jokaiselle pelaajalle / entiteetille / Jokaiselle |
| Function / Call Function | Funktio / Kutsu funktiota |
| Arrays (palette) / Messages | Taulukot / Viestit |
| Get Transform / Set Transform / Transform | Hae muunnos / Aseta muunnos / Muunnos |
| knocked down / bleed out / get up / revive | kaadettu / vuotaa kuiviin / nousta ylös / elvyttää |
| perk / turret / kit / pickup / prop / interactable | perkki / tykkitorni / sarja / poimittava / propsi / käytettävä objekti |
| tier / rarity / pack / boss / Defenders / squad | taso / harvinaisuus / lauma / bossi / Puolustajat / ryhmä |
| Speaker / Line / Reply N / Timed out / Walked away / Picked | Puhuja / Repliikki / Vastaus N / Aika loppui / Lähti pois / Valittu |
| Everyone / Draw | Kaikki / Tasapeli |
| handle | kahva |
| magazine / spare | lipas / varalla |
| God Mode / No Clip | God mode / Noclip (as in the admin menus) |
| Kill Feed Line | Tappolistan rivi |
| Play Sound 2D / Play Sound at Location | Toista ääni 2D / Toista ääni paikassa |
| Steam ID | SteamID |
| downed (Make Downed, waits for revive) | tajuton (Tee tajuttomaksi, Onko tajuton) — distinct from knocked down = kaadettu |
| casting / As X | tyyppimuunnos (cast) / Muunna X:ksi (Muunna pelaajaksi, olennoksi, NPC:ksi) |
| Is Valid / If Valid | Onko kelvollinen / Jos kelvollinen (On kelvollinen / Ei kelvollinen) |
| Sequence / Do Once / Do N / Gate / Flip Flop / Multi Gate | Sekvenssi / Suorita kerran / Suorita N kertaa / Portti / Flip Flop / Moniportti |
| For Loop / with Break / While Loop / Loop Body / Completed | For-silmukka / For-silmukka keskeytyksellä / While-silmukka / Silmukan runko / Valmis |
| Switch on Number / Text / Enum; Selection / Default / Cases | Haaraudu luvun / tekstin / luettelon mukaan; Valinta / Oletus / Tapaukset |
| Function Entry / Return Node / Call / Call Pure / Macro Entry / Exit | Funktion alku / Paluusolmu / Kutsu / Kutsu Pure / Makron alku / loppu |
| Custom Event / Call Custom Event / Set Timer by Function / by Event | Oma tapahtuma / Kutsu omaa tapahtumaa / Aseta ajastin funktiolla / tapahtumalla |
| Fire Custom Event / On Custom Event (AMX plugins) | Laukaise oma tapahtuma / Oma tapahtuma vastaanotettu |
| Retriggerable Delay / On Tick / Reroute | Uudelleenlaukaistava viive / Joka tikillä / Uudelleenreititys |
| array / item / Holds | taulukko / alkio / Sisältää |
| Map (collection) | sanakirja (Sanakirja: lisää / poista / tyhjennä / etsi / sisältää; Sanakirjan pituus / avaimet / arvot) |
| Make / Break Struct, Vector, Color, Transform; Set Field | Luo / Pura tietue, vektori, väri, muunnos; Aseta kenttä |
| Get Row / Get Cell / Find Rows / For Each Row | Hae rivi / Hae solu / Etsi rivit / Jokaiselle riville |
| Timeline pins Play / Play from Start / Reverse / Update / Finished | Toista / Toista alusta / Takaperin / Päivitys / Päättyi |
| curves Linear / Constant / Ease In / Out / In-Out / Custom | Lineaarinen / Vakio / Hidas alku / Hidas loppu / Hidas alku ja loppu / Mukautettu |
| Round (math) / Round down / up / Truncate / Clamp | Pyöristä / Pyöristä alas / ylös / Katkaise / Rajaa välille |
| Dot / Cross Product | Pistetulo / Ristitulo |
| pitch (sound) / volume (sound) / falloff | sävelkorkeus / äänenvoimakkuus / vaimeneminen (”Kuuluvuus”) |
| Trigger Volume events Begin / End Overlap / Is Overlapping | Alueelle tultiin / Alueelta poistuttiin / Onko laukaisualueella; pin Volume = Laukaisualue (zone = Alue) |
| cooldown / ability / Is Ready | jäähtymisaika (palette Jäähtymisajat; "jäähdytys" is cooling something) / kyky / Onko valmis |
| Player Command / Tell Player To Bind | Pelaajan konsolikomento / Neuvo pelaajaa bindaamaan |
| Bots: X / Bot X / Creature X / NPC X | Botit: … / Botti: … / Olento: … / NPC: … (lowercase verb after colon) |
| Personality influence / Tag / Goal / Offer | Luonteen vaikutus / tunniste / tavoite / tarjous |
| attachment (model) / bone | kiinnityspiste / luu |
| Attach To / Detach | Kiinnitä / Irrota |
| Set Velocity (player) / Set Speed | Aseta nopeusvektori / Aseta nopeus |
| render mode / effect | renderöintitila / efekti |
| Map Range | Muunna väli |
| Radio lines, soundtrack names | English; "Announcer:" = "Kuuluttaja:" |

## Consistency sweep (coordinator)

- Flow (pins, palette, prose) = suoritusvirta; flow pins = suoritusliittimet ("Kulku" retired).
- Mode map kit = tilan karttasarja (kit = sarja everywhere); a component *pack* (`<map>.<pack>.ini`) = karttapaketti.
- Fast downloads = pikalataukset; helpers (Shared control) = auttajat; bot map knowledge = (bottien) karttatiedot.
- Jailbreak: warden = warden, guard = vartija, prisoner = vanki, rebel = kapinallinen, last request = viimeinen toive (LR), kill on sight = tapetaan nähtäessä (KOS), freeday / freekill / warday kept; Simon Says = Kapteeni käskee (the Finnish children's game; every JB_SIMON_* starts with it), red light, green light = Punainen valo, vihreä valo, dodgeball = polttopallo (HE), hide and seek day = piilosillapäivä; ring = kehä, armory = asevarasto, control room = valvomo, vent = tuuletusaukko.
- In game: Game Mode Menu = Pelitilavalikko, chat tag `GM_PREFIX` = Pelitila, Last Stand = Viimeinen puolustus, down/out = maassa / poissa (pelistä) ("ulkona" = outdoors), overrun = murtauduttu läpi, armory = asevarasto, shopkeeper = kauppias, perk = perk (pl. perkit), mystery box = mysteerilaatikko, turret = tykki (sentry turret = vartiotykki), compass P KO I KA E LO L LU, rarities Tavallinen, Epätavallinen, Harvinainen, Eeppinen, Legendaarinen (tags T ET H EP L), race place `RC_PLACE` = "%d.", squads = ryhmät, extraction = evakuointi, zone = alue.
- Bot command examples stay English (bots parse English); the app says so in `misc:botCommands.note`.

## Settled by the validation (2026-12)

| English | Finnish |
|---|---|
| Bot people (tool, backup area) | Bottihahmot ("bottien ihmiset" reads as the bots' humans) |
| miss (shot, attack) | ampua ohi / mennä ohi; 0 never misses = 0 osuu aina (never "ohittaa") |
| take damage | saada vahinkoa (never "ottaa vahinkoa") |
| connect (no object) | muodostaa yhteyden / liittyä ("yhdistää" needs an object) |
| hook (code) | hook, hookata (pl. hookit); "koukuttaa" = to get someone addicted |
| finish off (downed player) | lopettaa (not "viimeistellä") |
| loot (BR crates, bot phase) | lootata / Lootaus |
| Equal (any type) / Not equal | Sama / eri; numeric compare = yhtä suuri / erisuuri |
| Studio shared short labels | per node: Volume on sound nodes = Äänenvoimakkuus (Laukaisualue only on vol~*), Pitch on rotation = Nyökkäys, Map on map~* = Sanakirja, Item on arrays = Alkio, Key to bind = Näppäin, sort Order = Järjestys, Voice channel = Puhe, Clear Timer = Peru ajastin, By (downed) = Kaataja / Nostaja |
| Hit (pin) | Osuman saanut pelaaja / entiteetti; yes/no = Osui ("osuttu" is ungrammatical) |
| flow (Studio) | suoritusvirta everywhere ("kulku" retired) |
| Function outputs | lähdöt ("tulosteet" = printouts) |
| tour (guided) | opastus ("kierros" is a CS round) |
| Paste special | Liitä määräten |
| Switch on (node) | Haaraudu: {{name}} |
| Ease In / Out / In-Out | Hidas alku / Hidas loppu / Hidas alku ja loppu |
| data table | datataulukko (taulukko = array) |
| body (model body group) | malliosa (not "ruumis") |
| prop | propsi (pl. propsit) |
| Apply to game / Applied | Käytä pelissä / Otettu käyttöön |
| spray design | suunnitelma, also in server errors ("malli" = 3D model) |
| kit (map kit) | karttasarja, also in server errors ("paketti" = package) |
| Feed (players page) | Tapahtumat |
| Worth a look | Kannattaa katsoa |
| Restart map (button) | Käynnistä kartta uudelleen |
| bot voice commands (misc voice.*) | äänikomennot (bare "ääni" = sound) |
| mute kinds Chat / Voice | Chatti / Puhe |
| AWPer / objective player / temper / closet (hacker) | awppari / objektiivipelaaja / pinna / piilo |
| bind (a key) | bindata ("Bindaa näppäin komentoon +hook") |
| wallbang | wallbang (pl. wallbangit) |
| hold (mouse/key) | pohjassa ("Alt (pohjassa)", "Katso hiiren oikea pohjassa") |
| money in app prose | 16 000 $ (HUD-style "$16,000" only where the game prints it) |
| "first to 16" | ensimmäisenä 16 kierrosvoittoon yltänyt voittaa |
| empty search result without a typed object | "Ei osumia." / "Hakua vastaavia X ei löytynyt." |
| "under {{max}} characters" | alle {{max}} merkin pituisena (genitive after alle) |

## Checks, plugin diagnostics, drafts (settled 2026-12, tools graduation)

| English | Finnish |
|---|---|
| unsaved changes / Don't save / Quit without saving | tallentamattomia muutoksia / Älä tallenna / Lopeta tallentamatta (quit guard: `{{what}}` after a colon) |
| recovery copy / draft / Recover / Discard | palautuskopio / luonnos / Palauta / Hylkää |
| hidden server / stock map | piilopalvelin / vakiokartta (test run steps are passive: ”Ladataan tilaa”) |
| run-time error | ajonaikainen virhe |
| tag (Pawn) / deprecated / forward / native / public | tagi (tagattu arvo) / vanhentunut / forward / native / public |
| orphaned (pin) | orpo |
| interactable | vuorovaikutteinen kohde |
| `{{node}}`, `{{label}}` in checks | in ”…”, never inflected: ”{{node}}” tarvitsee…, liittimeen ”{{label}}”, Solmulla ”{{node}}” |
| `check.what.*` | bare nominative (Funktio, Makro, Tietue, Oma tapahtuma) before ”{{name}}”: |
