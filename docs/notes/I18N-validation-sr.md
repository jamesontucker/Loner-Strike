# sr validation: what was applied

Inputs: two independent reviews of all Serbian text, app, Studio node catalog and `loner_sr.txt`
(A: 196 findings, B: 332). Many blocks are sweeps that name several keys, and about 90 keys were
flagged by both. Where both flagged a string, the better wording won, and some pairs were merged.
In all, about 930 keys changed (app, `studio/nodes.json`, game file), sweeps included.

- **A: 189 applied, 7 rejected as written.**
- **B: 312 applied, 20 rejected as written.**
- "Applied" covers findings taken as proposed, the better of A and B, merged, or reworded a little to
  fit the sweeps below. Every rejected key still got a fix unless its row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A friends tailscale.intro | „prijavi se na moju mrežu“ | Loses "shared with you" | B: „na mrežu koju delim sa tobom“ |
| A editor numbersNeverChange (+ keySet…) | Use „set tastera“ everywhere | „šema tastera“ reads more natural | B: „šema tastera“ in all six keys |
| A editor contentBrowser.used | „Korišćeno“ | It is the "Used by" heading, not a state | „Koristi se u“ |
| B editor contentBrowser.used | „Koriste ga“ | The asset can be any gender | „Koristi se u“ |
| A studio/nodes bots~avoid_stop | „Prekini izbegavanje botova“ | Reads as "stop avoiding the bots" | B: „Botovi prestaju da izbegavaju“ (matches „Botovi izbegavaju oblast“) |
| A studio/nodes bots~creature_enemies.title | „Botovi: napadaju stvorenja“ | Next to „Botovi: bez kupovine“ a noun fits better | B: „Botovi: borba sa stvorenjima“; pins „Bore se sa njima“ |
| A studio/nodes event~reloaded | „Igrač puni oružje“ | Present tense breaks the event headline pattern | „Oružje napunjeno“ |
| A community youRemixedThis | „Tvoj remiks od: …“ | Still the „od“ calque | „Tvoj remiks, original: {{remixedFrom}}“ |
| B community youRemixedThis | „Tvoj remiks: …“ | Drops what was remixed | (same as above) |
| B maps addedByYou | „Tvoj dodatak“ | „Dodatak“ is the glossary word for add-on | A: „Ručno dodata“ |
| B backup part.plugins | „Pluginovi koje sam dodaješ…“ | „sam“ is still masculine | „Pluginovi ručno dodati na stranici „Modovi““ |
| B community risk.question (+2) | „ne ostaje samo u svojoj igri“ | Vaguer than A | A: „ne utiče samo na svoju igru“ |
| B studio/nodes comp~on_meeting_end.help | „Izbačen je niko kad…“ | Keeps the "X is nobody" calque | A: „„Izbačen“ je prazan kad glasanjem niko nije izbačen“ |
| B studio tables.refused | „odbijeno: {{count}} ({{list}})“ | The list is what was refused | A: „odbijeno ({{count}}): {{list}}“ |
| B creatures serversOwn / typesOwn / creaturesOwn | „Serverovo / iz tipa / Iz stvorenja“ | Possessive „Serverovo“ is odd as an option | A: „Kao na serveru / kao u tipu / Kao kod stvorenja“ |
| B creatures wallsBulletsMeetMost | „igrač je visok 72 stojeći…“ | A's version is shorter and also correct | A |
| B server editor.checks.surfaces.hiddenVoid* | „(od toga ka praznini…)“ | Changes the meaning (all of them face the void) | A: participle agreeing per form (okrenuta / okrenute / okrenutih) |
| B people archetype.hostage_hero | „Heroj talaca“ | Still unclear what he does | A: „Spasilac talaca“ |
| B people archetype.headshot_guy | „Headshot lik“ | English noun stacking | „Lik za headshotove“ (matches „Lik za …“ archetypes) |
| B players killFeed.died | „smrt“ | Kill feed lines are present tense („ubija“) | „pogiba“ |
| B editor commands.texturesThatCantBeFound | „Teksture koje fale u magenti“ | Still reads "missing in magenta" | A: „Teksture koje nedostaju obojene magentom“ |
| B editor renderModes.breakablesPushables | „pokretno guranjem“ | Stiff | A: „Lomljivo, za guranje“ |
| B studio palette.category.cooldowns | „Cooldowni“ | Serbian plural of cooldown is „cooldownovi“ | A: „Cooldownovi“ |
| B admins donateLink… | „Ostavi prazno ako ga nemaš“ | You may have one and not want it shown | A: „ako ga ne želiš“ |
| B setup done.make | „u odeljcima „Alati“ i „Serveri““ | They are pages | A: „na stranicama „Alati“ i „Serveri““ |
| B moderation rolesCard.applicationsAlsoGoToThe | „Odluka uvek može biti i tvoja.“ | Weaker than A | A: „Odluka je uvek i na tebi.“ |
| B game GC_REPORT_BOT | „Botovi ne mogu da se prijavljuju.“ | Still reads as "can't sign up" | B's own alternative: „Bota ne možeš da prijaviš.“ |

## Picks between A and B (and small changes)

- Busy labels: „Slanje upita ruteru…“ / „Slanje upita…“ (merged A's verbal noun and B's „upit“).
- Pickups in Studio: A's „bonus“ („Ispusti bonus“, „Bonus pokupljen“); the entity-class list keeps
  „predmeti za podizanje“ for map item pickups.
- Creature/NPC action titles: A's imperatives, with „Zadrži stvorenje u mestu“ for Hold (A: „Zaustavi
  stvorenje“, which reads as stop moving). Every example and help text that quotes a renamed title was
  updated with it.
- Jailbreak warden reasons: A's „na svoj zahtev“ for claimed, and the two siblings moved to nouns too
  („nasumičan izbor“, „preuzeta uloga“) so none is gendered.
- Studio "Test run": A's „Test“ across all 15 keys plus the three debug node help lines.
- misc welcome.starter.greeting: A's „Zdravo, {player}!“ + B's „mod {mode}“.
- admins playerHistory.joined: B's „prvi dolazak“.
- Signed-out/Settings mentions: „na stranici „Podešavanja““ (B asked for quotes, the noun carries the case).
- Units: A/B „jed.“ adopted, plus „px“ for pixel slides and „×“ for rates.

## Patterns swept across all of sr (app, nodes.json, loner_sr.txt)

- Gendered user and player wording: every „si + participle“, „sam“ (yourself), „siguran“, „Dobrodošao“,
  „da bi + participle“ and first-person „Dodao sam“ found by regex across all files, about 75 keys
  (the A/B lists plus `servers:serverDetails.savedRestartItToUse`, `maintenance.stopTo*`,
  `securityPanel.turnOffSshPasswordLogins`, `admins:abilities.sayRespawnWhileDead`,
  `game:CP_PK_QUICK_REVIVE_D`, `studio/nodes:npc~choose.help`). Left as is: generic
  „igrač … je ušao/poginuo“ in Studio help, which describes the masculine noun „igrač“.
- Bare inserted names: about 60 strings now have „mapa / mod / server / igra / tip / kreacija / fajl“ in
  front or a colon form, in the app and the game file.
- „za bez“ (5), „A do Š“ (3), „game server“ (9), „Loner-Strike podrazumevano“ (17), „sopstveno od“ /
  „remiks od“ / „od“ possessives (14), „igrinih“ (5), „Bajnduj“ (5), „oficijelni“ (6), „Hedšot“,
  „Flešbeng“, „Dimna bomba“, „kuldaun“ and „Pikap“ across every node key (not only the deduplicated ones).
- Menu paths „A“, „B“ → „A > B“ (17 strings), plus unquoted paths in editor, server, moderation,
  creatures and node help now quoted.
- Numbers with no plural key: „%d sekundi“ → „%d s“ in 17 game lines; „jedinica / piksela / puta“ after a
  placeholder → „jed. / px / ד in 15 app strings. Constant maxima („{{max}} mapa“) kept.
- Studio shared short labels fixed per key, not per English string: Volume (12), Pitch (3), Item/Items (10),
  Times (14, incl. dmg~scale, vec~scale, creature~set_speed), Forward, Viewer, Cross, Score, Stop.
