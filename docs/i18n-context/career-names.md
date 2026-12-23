# career-names

Career's world is a loving parody of the 2000s Counter-Strike scene. Its names (leagues, events,
cups, clans, player handles, sponsors, sites, IRC channels) **stay untranslated in every
language** (owner rule). They come from the app's code (`app/src-tauri/src/career/`) or sit in the
English catalogs (`career.json`, `lockerroom.json`), and the same name shows in the game, on the
scoreboard and in the app, so a translated copy would no longer match.

## How to handle them

- Copy the name exactly: same spelling, capitals, digits and odd casing (simpLicity, freeZe,
  wNw, Ethan007, junction zer0, Prototype_kr). Don't add or drop "The".
- **Latin letters always**, also in Cyrillic, Greek, Armenian, Georgian, Arabic, Hebrew, Persian,
  Hindi, Thai, Chinese, Japanese and Korean text. No transliteration (not «Асенсион», not 阿森神).
  In RTL text the name just sits in the sentence as a Latin run.
- **Descriptive words around a name are translated**: "the CXL, North America" → translate
  "North America" (and "the"), keep "CXL". "Rampage Gaming, the league's unbeaten side" →
  translate the description. "LAN cafe down the street" (no name) → translate.
- Grammar: inflect around the name, not inside it. Where your language must decline a name, add
  the ending the way your language does for foreign brand names (de: „gegen Rampage Gaming“; pl:
  „z Rampage Gaming“, no ending on a Latin-letter name; ru/uk: unchanged Latin name, the case on a
  helper word if needed: «клан Hiisi»).
- Most names reach the text through placeholders (`{{clan}}`, `{{vs}}`, `{{league}}`, `{{cup}}`,
  `{{worldLan}}`, `{{name}}`): nothing to do. The ones typed into catalog values are listed
  below with their keys.
- A league or tier name the player types in "A league of your own" is theirs; the editor's default
  names (`leagueEditor.newTier` "Tier {{n}}", `newClan` "New Clan {{n}}", `sparringName`
  "Practice Partners", `newPlayer` "player{{n}}") are UI defaults: translate those.

## Events and leagues

- The LAN: **World Cyber Gathering** (`terms.worldLan`); careers saved before 2.0: **World
  Finals** (`terms.worldLanOld`).
- Leagues (full / short): **CXL – Cyberstrike Amateur League / CXL** (North America; `rooms.newc.premadeLeague`,
  `leagueEditor.premade` "The CXL"), **Liga Latina de Clanes / LLC** (South America), **ClanHub
  EuroLeague / EuroLeague** (Western Europe), **Eastern Cyber League / ECL** (Eastern Europe), **PC
  Bang Pro League / PC Bang** (Asia), **NetWeb Gaming League / NetWeb** (Middle East and Africa),
  **CyberFragger League / CFL** (Oceania).
- Divisions: **Open, Main, Premier, Invite** (league names are built from them: CXL Open,
  EuroLeague Main, PC Bang Premier...). Keep them in English, also in `ladder.divisions.*` and
  `glossary.open.word`, so the tier word matches the league name next to it.
- Regional cups: the short name + **Cup** (CXL Cup, LLC Cup, EuroLeague Cup, ECL Cup, PC Bang
  Cup, NetWeb Cup, CFL Cup).
- Weekend cups: Go4Frags Cup, ClanHub OpenCup, QuackNet Sunday Cup, TeamFrag Ladder Cup, LANfare
  Weekend, CXL Weekend Ladder, DreamLAN Online Qualifier, ESWS Online Qualifier.
- Older saves (before 2.0's names; still shown for them): Dial Tone League, Corner Cafe League,
  Night Bus League, Stairwell League, Seat 14 League, Rooftop League, High Ping League; cups Sunday
  Frag Cup, PingKing Weekend Cup, Nightshift Open, Headshot Hut Cup, LowFPS Invitational, Double
  Door Cup, Caffeine Clash, Respawn Weekend Open.

## Clans

- Story clans: **Ascension** [aSc] (yours), **Rampage Gaming** [rmp] (the rival), **Hiisi** [hii]
  (the sparring clan).
- The CXL: Velocity Gaming, Absolute Zero, Lethal Injection, Syndicate, Kinetic, Outlaws.
- Regional Open clans: Tormenta, Os Brabos, Guerreiros, Los Lobos, Relâmpago, Caçadores, Bala
  Perdida; Team Insanity, aXiom, Les Furieux, Squadra Rossa, dynamiX, Nordic Wolves, eXcellence;
  Arsenal, Delirium, Legion, Zenith, Dynamo, Kometa, Red Star; Phantom, Storm, Red Dragon, Ronin,
  Eclipse, Thunder, Black Tiger; Sahara Storm, Saqr, Lions of Cairo, Anatolia, Desert Eagles,
  Springbok Gaming, Jozi Kings; Outback, Southern Lights, Riptide, Kiwi Strike, Bushfire, Redback,
  Taipan.
- The regions' best (pro-scene parodies): simpLicity, Team 4D, Evil Masterminds, United 6, Pirates
  in Pyjamas, SX Esports, ratsports, Frantic, Vortex.pro, Hexagram, freeZe, h3k, Feito no Rio,
  g4x, Los Tranquilos, Curious Aim, WeMade WOLF, Prototype_kr, wNw, Packer Gaming, Desperado
  Gaming, Dark Corridor, Nile Delay, Braai Squad, Drop Bears, Kiwi Flick, Sequel Gaming, junction
  zer0.
- Generated clans: an adjective + a noun from fixed English lists (Midnight, Static, Broken, Lucky,
  Rusty, Neon, Velvet, Atomic... + Fridges, Ravens, Bandits, Toasters, Sockets, Couches, Mice,
  Antennas...): "Rusty Toasters". Names too; they arrive through placeholders.
- Older saves: Basement Heroes, Night Shift, Sauna Rush, Frostbyte Five, Kebab Shop Kings, Gato
  Preto, Polar Night, Seoul Static, Kvass, Overtime Kings, Pizza Roll Union, Maple Lag, Late Fee,
  Tea Break Tactics, Last Bus Home, Kein Ping, Fika Break, Cup Noodle Five, Seventh Floor, Generator
  Gang, Power Cut, 300 Ping Club and the rest of the old region lists (all through placeholders).
- Clan tags ([aSc], [rmp], `{{tag}}`) are names too.

## Player handles

- Story players: Vex, Sable, Mara, Jace, Ethan007 (Ascension); Riot, Brock, Kevin, Talon, Jinx
  (Rampage Gaming); kiuas, loyly, sisu, vihta, tonttu (Hiisi, Finnish words, lowercase); Zane,
  Hawk, Benji, Milo, Ozzy, Kelvin, Blitz, Arlo, Nix, Dune, Dex, Graves, Shiv, Hank, Kestrel, Dutch,
  Vaughn, Lex, Wraith, Marlow, Kai, Ash, Silas, Quinn, Bram, Reno, scythe, Rowan, Shade, Boone.
- "Kevin" is also a running joke ("Every clan has a Kevin", "no kevin" in `practice2.topic`):
  keep the name, translate the joke around it.
- Pro parodies at the LAN: tr1pod, fRaD, Stormy, sunburn, Wardrobe, Lambo, KFlat, mythod,
  Dominoz, Volcanic, shaPuma, pinkpanther, LoRi, In_Embers, Stevensong, CatMaN, hanez, PaTyoJoE,
  kmood, DeRose, SpawnZ, wally, RobbiN, zeta, outs, Potty, fisher, elemoNt, aww, HeatOff, goro,
  Wizzard, PopsT, neon, RoaminR, fl0rist, dns, cOrn, Arky, Tentpeg, TeX, F1SH, gruuve, Snoozy,
  Sully, TaS, LUp, Lourd, NERO, kubek, XomBa, brrr, Flatbread, Zenitron, exe, yeAst, anv1l,
  AdreNalin, Nurtle, Polaar, fax, cugo, KOKO, brunin, nuk, Lancer, jimbo, gAuLeZ, alishe, mazon,
  Frog, PasteK, M0cktel, mesitas, chapeau, BaBa, clapper, frenemy, loky, mel, Heeyo, duo, termy,
  bale, Muffy, Jingle, sakulo, alecs, milk, tKo, BBQ, Qu3enZ, bassulki, Kozy, foreva, VamoosE,
  racoon, pence, incaN, Detrona, chill, xylo, Rumel, vanza, hodj, Messy, sunrizE, Apocalypso,
  puppyjoN, sOdA, fizz, Currandus, dav1nci, Skeez, Doggity.
- Handle pools (generated players, tryout candidates): region lists (Ryder, Dusk, Mav... Tatu,
  Pedro, Leco... Jens, Lasse, Kalle... Kuba, Sasha, Dima... Jun, Hyuk, Wei, Kenji... Thabo, Emre,
  Omar... Bazza, Davo, Tama...), tryouts (Riggs, Cobalt, Pike, Hopper, Exo, Frey...), leetspeak
  (z4p, M0rtar, f1zz, Br33ze...). Always through placeholders.
- In the Locker room: Ivan (the café owner), Ringo (a stock CZ bot), LonerBot (the IRC bot).

## Sponsors, sites, networks, channels

- Sponsors: Pixel Corner LAN Cafe, Byte Barn Hardware, (The) Corner Cafe (`moreSite.sponsor.*`,
  `moreSite.b88.*` in caps, `moreLeague.hltv.sponsors.*`, `morePeople.cab.sponsors.*`); in-game
  banners: Frag Shack LAN Cafe, Pingless Headsets, Overclock Hardware, Lonernet LAN Arena.
  Generic sponsor descriptions ("a headset brand", "LAN CAFE", "HEADSET SHOP") are translated.
- Regional local sponsors: a clan's local sponsor (the crowd's offer below Main, the comeback after
  a division's sponsor pulls out) is a made-up small business from the clan's country, written in
  that country's language (Netzwerk Café Kiel, PC방 별빛, 星光网吧, Lan House do Zé ...: app code
  `career/rep.rs` `local_names`, not in the locale files). They reach your text as `{{sponsor}}`
  (`news.comebackLocal`) or `{{who}}` and stay exactly as written, any script: don't translate,
  transliterate or decline them; build the sentence so a name of any gender and length fits
  (Greek "Ο χορηγός {{sponsor}}", not an article that guesses).
- Ad on the news site: PINGKING HOSTING (`browser.fwAd`; the rest of the ad line translates).
- Sites and networks: fragwire.net (the scene's news site), Lonernet / irc.lonernet / LONERNET IRC
  (the IRC network, `locker.network`, `moreSite.spons.irc`).
- IRC channels: #clan, #findclan, #find-a-scrim, #findringer, #pickup, #league, #knitting.

## Real names that also stay

HLTV, Ventrilo / Vent, TeamSpeak, IRC, Steam, WON, Xfire, MySpace (Top 8), YouTube, WCG (the real
World Cyber Games, mentioned as history in `lockerroom.json`), Counter-Strike: Source, Condition
Zero, Quake (sounds), Excel, LibreOffice Calc, Google Sheets, map names (de_dust2), MR12/MR15, lo3.
