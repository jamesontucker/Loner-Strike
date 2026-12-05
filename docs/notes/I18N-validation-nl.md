# nl validation: what was applied

Inputs: two independent reviews of all Dutch text (A: 269 findings, B: 210 blocks, several of
them sweeps over many keys), covering the app, the Studio node catalog and loner_nl.txt. About
110 keys were named by both. Where they were, the better wording won, and some pairs were
merged.

- **A: applied 268, rejected 1.**
- **B: applied 206, rejected 4.**
- "Applied" covers findings taken as proposed, as the better of A/B, merged, or with small wording
  changes so they fit the sweeps below. Each rejected key still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A callouts count.areas (and the callouts "area" sweep), B callouts (sweep) | Switch callouts from "gebied" to "area" | Decision: nav area is "gebied" everywhere. navfix, viewer, tools and callouts already said it, and it reads natural to Dutch mappers | Kept callouts. doctor, health, panels and server swept from area to gebied (see below) |
| B studio/nodes "Kies er een:" → "Kies er één:" (140 rows) | Accents on the numeral | "Kies er een" is standard Dutch, and the accent is only needed where the numeral could be misread, which can't happen here | Kept |
| B studio/nodes comp~create ls_trap, comp~trap_fire, is_component | "Val" → "Valstrik" | Deathrun players and the game file call traps "vallen". The Studio should use the word players see | Kept "Val" |
| B moderation useBan.*, admins, sharing | One spelling, "gebannd" | Decision: Dutch spelling. The verb "bannen" is Dutch (bande, gebannen), and "gebannen" is also what Dutch gamers write | "gebannen" everywhere (see sweeps) |

Also partly kept: A admins doubleJumpRespawnNoclipAnd asked to sweep "Verstoppertje" out of the
game file too. The two admins lines now say "Hide and Seek" (the mode name, per the glossary). The
JB_ORDER_HIDE / JB_HIDE_* lines keep "Verstoppertje": they are the Jailbreak children's game, not
the mode.

## Picks between A and B (and small changes)

- Restarting…: A's "Bezig met herstarten…" (B: "Start opnieuw…"). This follows the glossary's busy-label rule.
- play field.asMode: A's "Standaard van de modus" (B: "Zoals in de modus").
- players busy.goTo: A's "Onderweg naar {{name}}…"; going is "Onderweg…".
- friends busy.start: "Delen wordt gestart…" (passive busy form) instead of either proposal.
- match settings.lengthNote / SC_GOING_LIVE(_OT) / SC_TIED: "wie het eerst N rondes wint". SC_TIED
  pays "iedereen $%d" (A), because "elk" could mean each round.
- LST_DROPPED: A's "%s is down!" (B: "ligt neer"). LST_LAST_STAND_HOLD_THE_2: A's wording with "USE
  ingedrukt" and "die down is".
- event~reloaded: A's "Herladen gestart". Event titles are a noun + participle.
- servers joinSettings.makeOne: "Genereren", the same as friends server.makeOne (it makes a password).
- moderation modTab.mutedPlayers: "Gemutete spelers" (B: "Spelers met een mute").
- info_target: "Richtpunt" in both the editor and the nodes. The editor reviewers proposed
  "Targetpunt", the node reviewers "Richtpunt". One word everywhere.
- community everyoneWhoseFilesUses: A's "staat in de credits". smartchat.linuxMissingLibs: A's
  "want deze bibliotheken ontbreken". foundAll*_one: B's shape as a full sentence.
- moderation invites: "ze" for "uitnodiging". theirDiscordDmsAreClosed names "de uitnodiging",
  because a bare "ze" there could mean the person.
- GMS_MP_INFINITE_GRENADES: "Onbeperkte granaten", the adjective form, like "Onbeperkte munitie".
- GMS_DR_BOT_TRAP_CHANCE: "Hoe gretig bots vallen activeren". The finding's "Hoe vaak de bot
  vallen zet" reads as "falls".

## Patterns swept across all of nl (app, nodes.json, loner_nl.txt)

- Loanword participles, now in the glossary: "gebannen" (was gebannd/gebanned/Gebande, about 24
  strings incl. the game file), "gemutet" / "gemutete speler" / 3rd person "mutet" (was "gemute",
  23 strings incl. 9 GC_MUTED_* lines), "geheald" (was "gehealed").
- Busy labels: every bare "Herstart…" (9) and "Start…" now uses "Bezig met …". Every "X laden…"
  (14) now uses "… wordt/worden geladen…". "Zoeken naar…", "Controleren of…", "Opslaan en
  uploaden…" and "Terug naar…" now use "Bezig met …". "Servers worden gevraagd" became
  "opgevraagd". "Bezig met gaan" became "Onderweg".
- Nav area: "area/areas", "Nav-area", "areanaam" and "areanummers" became "gebied/gebieden",
  "Navgebied", "gebiedsnaam" and "gebiedsnummers" in doctor, health, panels and server (≈40
  strings). Pronouns follow the new noun ("het", "dat gebied").
- Community page name: "de community" became "Community" (no article, capital) in about 40 strings
  where the English names the page. "de community" stays only where it means the people.
- macOS Applications: "is niet geïnstalleerd in Apps" became "staat niet in Programma's" (8).
- Chat commands: "zeg/zeggen /x" became "typ/typen /x" in admins, serverExtras and moderation (11).
- "kwam niet op" (server didn't come up) became "startte niet op" (3).
- "meedragen" (servers carrying content) became "op de server staan" (4).
- Hold/press USE in game: "Houd USE" became "Houd USE ingedrukt", and "druk USE" became "druk op USE"
  (11 lines). Down players: "ligt neer"/"gevallen" became "is down" (5 lines).
- Studio nodes: "Krat" became "Kist" (crate). "Niveau" became "Tier" for creatures (loot tier
  keeps "niveau"). "Genezingsitem" became "Heelitem", and "Drankje" became "Energydrank". "Snelle
  revive"/"Lichte voeten" became the HUD's "Quick revive"/"Lichtvoetig". "Inactief sinds" became
  "Tijd inactief". "Speler krijgt zo schade" became "Vóór schade aan speler" in every reference.
  "Trefnormaal" became "Treffernormaal". "Opnieuw proberen elke (seconden)" became "Interval tussen
  pogingen (seconden)" (7). "Upgradebank" became "Upgradetafel" (also in game). Shared short labels
  were fixed per key: Item→Element (array pins), Volume→Triggervolume (volume pins), Key→Toets
  (Tell Player To Bind), Pitch (rotate vector), and Open/Ingang on the Gate.
- Creature compounds: "wezens-" became "wezen-" in server.json (wezentype, wezenlijst, wezennaam,
  wezenbestand), matching the Creature Studio. Creature "soorten" became "types".
- Salty and objective: "zout/zoute" became "salty", and "op het doel"/"doelspeler" became "de
  objective"/"objectivespeler".
- Editor: English word order "Duwen/Draaien/Schalen/Schuiven/Extruderen {{x}}" became object +
  infinitive. "schuinen" (shear) became "scheeftrekken" (editor and server). Sticker names lost
  their hyphens ("Spettersticker").
- Hours ago: "{{n}} u geleden" became "{{n}} uur geleden" (4), because "u" reads as the pronoun.
- Mode catalog: spaced hyphen " - " became the en dash " – " (6).

`scripts/i18n-check.py nl`: no problems. `scripts/i18n-langcheck.py nl` lists only kept English
(radio lines, soundtrack names, mode names). The game file's GM_MODE_DESC_* and GMS_* lines changed,
so modeSettings.json and gameText.json were regenerated.
