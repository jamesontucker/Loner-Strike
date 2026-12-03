# lv validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 512 findings, B: 124) and one of
the Studio node catalog (119). 755 findings in all. Many A and B rows name the same key (37
keys); where they did, the better wording won. Many rows also listed sibling keys to sweep;
those were done too.

- **Applied: 715** (as proposed, or with small wording changes so they fit the sweeps below).
- **Other reviewer's wording picked: 37** (below). Every one of those keys still got a fix.
- **Rejected as written: 3** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game CP_COMPASS_N | change the zone marker | Code, not text: gm_components.sma draws a hardcoded "Z" for the zone, which is also Latvian north | kept "Z"; listed under code issues |
| A settings backup.daily (+ dailyNote, noServers, nuke.away), A server "machine" pattern | "mašīna" → "dators" / "serveris" | The glossary settled machine = mašīna, and reviewer A's own summary left it alone | "Katru dienu veidot rezerves kopijas serveriem Linux mašīnās"; mašīna kept elsewhere |
| N world~weather.help (+ the "atdzimšana" in hide_hud / fov / score_tag labels) | respawna → atdzimšanas | Respawn now has one word everywhere (respawns / respawnot), see below | kept "pēc respawna"; labels "Atjaunot pēc nāves/respawna" |

## Picks between A and B (and small changes)

- tools killsPart: B's "kils / kili" (the map tools' kills stat), not A's "nogalinājums". The
  moderation stats tab keeps "Nogalinājumi" (A), as the rest of that tab does.
- match live: B's "LIVE" (as SC_LIVE in game and the glossary), not A's "Notiek"; nav
  strip.live the same.
- GMS_GM_NADETRAIL: B's "Granātu takas" (Trail = Taka), not A's "trajektorijas" / "trases".
- mapCopy lostTrackOfTheCopy: A's "Kopēšanas stāvoklis nav zināms"; B wanted "Zaudēta saikne"
  kept, but that reads as a dropped connection and every other "lost track" string moved off it.
- toolsCommon noNavYet: B's "Vēl bez nav faila"; A's "Nav faila vēl nav" still stutters.
- community includesNamedNeverClash: B's "Nosauktas tavā vārdā" (named for you = carry your
  name); A read it as "names were given automatically".
- serverExtras every20Minutes: B's Latvian line (the game shows EX_LONER_STRIKE_THIS_SERVER in
  the player's language), copied from loner_lv.txt; supporterVip.joinMessageExample likewise
  matches VP_A_LONER_STRIKE_SUPPORTER.
- GM_PACT_GOTO "Teleportēties pie spēlētāja" (A); SC_ALREADY_READY "Gatavība jau atzīmēta" (A);
  GC_MUTE_OVER "Apklusināšana beigusies" (A); CP_NOTHING_YOU_CAN_CARRY "Nav nekā, ko paņemt"
  (B, inventory limit, not weight); GM_NAV_BATCH "(atstāj, lai darbojas)" (B); GM_NAV_LEARNING
  mixes both.
- tools.navfix.editIsntOneNav: B's quoted „Nav failu labotājs”; navfix nothingRedo: A's "Nav ko
  atkārtot"; appApi.thatsTheModeBeingPlayed: B's "maini to tieši spēlē"; settings backup.toFile:
  A's "Izveidot rezerves kopiju failā"; GMS_GM_HB_AIM: "Cilvēcīga tēmēšana un sērijas" (B's
  noun, A's "sērijas"); hostage~is_following: "Vai seko" of A's two options.
- The rest of the 37: the clearer of two near-identical sentences.

## Patterns swept across all of lv (app, nodes.json, loner_lv.txt)

- **Respawn** has one word: respawns / respawnot / respawnoties (like spawns / spawnot);
  „atdzīvināt” stays only for the knockdown revive. About 40 strings (Players menu, Quick
  actions, game menus, GMS_* names, mods, rules, nodes Respawn / Respawn At Point and their
  quotes, respawn point component).
- **Bare "nav"** (reads "isn't"): "nav fails", "Trūkst botu nav faila", "Vēl bez nav faila",
  "Zona {{id}}" for nav areas, "Nav faila zonas…", and the tool always as „Nav failu labotājs”.
- **_zero plurals** all worded like `_other` (11 sets still in the genitive: ban times, days
  left, bots/players count, bytes, colors, kills, table rows). Note: the brief for this round
  said genitive; both validators and the glossary say nominative ("10 rindas netika
  importētas" agrees, "10 rindu … importētas" doesn't), so nominative it is.
- **Gendered forms to the user**: pats / paša / pašam, esi publicējis / pievienojis /
  spēlējis, gatavs, drošs, pārliecināts, dzīvam / dzīvs, miris, Sveiks (about 45 strings).
- **Unquoted UI names** quoted (about 70 strings), with quotes outside link tags.
- Undeclinable values: "karti {{map}}", "serverim/serverī {{name}}", "režīma {{mode}}",
  "mašīnā {{host}}"; bans "Nobanot uz X: {{player}}? Ja spēlētājs ir spēlē, viņu uzreiz
  izmetīs." (14 keys); "uz {{name}}" for "on" → "serverī {{name}}".
- Numbers in strings without plural keys → "Noun: {{n}}" (about 20).
- Calques: lost track, live, "comes with" (iekļauts), "in a click" (ar vienu klikšķi), "nes"
  for servers, "priekš", "pārdēvēt uz", "uz kartes / audekla" for motion, "Atstāt" for
  discard, "atslēgt" for unlock, "salauzts" for broken links, "tiešsaistē" while dragging.
- Terms: turret = sargtornis, Projectile = Šāviņš, Trigger volume = Trigera zona, Sound loop
  = Skaņas cilpa, Plugin / Creature Studio and Replay in Latvian, callouts = kolauti, aim =
  tēmēšana, night vision = nakts redze, resupply = apgāde, grappling hook = āķis, warden =
  uzraugs, crash = avārija, back up = rezerves kopija, Quake skaņas.
- Studio nodes: 31 titles reshaped (conversions with →, actions with an infinitive, events
  with a participle, Player Command „Spēlētāja konsoles komanda”, Is Overlapping „Ir trigera
  zonā”) and every „…” reference to them updated; pin labels (Reizinātājs, Darbība, Atvērts,
  Dzīvie, Kam, Ilgums, Kam redzams, Min., No/Uz min./maks., ordinals) with their help prefixes;
  `limits.*` names quoted in Latvian.

## Glossary (docs/i18n-glossary/lv.md)

Respawn row rewritten (respawns / respawnot, revive only atdzīvināt), nav row, the plurals
section (zero = other, numbers without plural keys), Player Command and Is Overlapping titles,
and a new "Settled by validation" section with all the rules above.

## Checks

`i18n-check.py lv`: no PROBLEM lines, 100% (app, nodes, game). `i18n-langcheck.py lv`: 52 hits,
53 before (no new ones). `i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check` pass.
modeSettings.json was regenerated from loner_lv.txt (only lv's file changed).

## Code issues (not fixed here)

- gm_components.sma (~line 8301) draws the zone as a hardcoded "Z" in the compass strip; in
  Latvian Z is north (Z, ZA, ZR). Handled separately.
- Counts without plural keys in English ("{{files}} files", "{{left}} characters left",
  "{{nodes}} nodes", "{{brushes}} brushes", "{{on}} tracks", "{{fps}} frames", "{{n}}/{{max}}
  players", "%d players" in SC_WARMUP / EX_VOTE_*_NEEDS, "%d perks"): Latvian needs
  zero/one/other, so these use "Noun: {{n}}" for now. Plural keys would read better.
- editor inspectClip.copied / pasted put another key's text into {{what}}, so the participle
  can't agree with it; worked around with "Nokopēts: {{what}}".

## Delta review (480 keys added or reworded after the main round)

Inputs: A (10 findings) and B (10); 5 keys overlapped. **Applied: 14 of 15 unique keys**,
rejected 1.

- compilePanel.usesAllCores_one: neither as written (A's „visus kodolus ({{count}})” is plural for 1,
  B's „visu 1 kodolu” reads oddly); now „Izmanto savu {{count}} kodolu”, right for 1, 21, 31.
- JB_SIMON_START „dariet” (both); JB_RULES_2 B's „Šaut uz vietas, ja ieslodzītais:”; JB_SPECIAL_LATE
  B's „var sākt tikai pirms kameru atvēršanas”; JB_HIDE_SEEK, JB_TOSS_WIN (both); JB_RR_TURN „gaili”,
  JB_RACE_GO „AIZIET!”, node amx_command.risk „atļautie” (A); JB_DUEL_HE „Tautas bumba (HE)”,
  JB_REACT_CROUCH, studio juggernaut blurb without „pats” (B).
- demos: A's „Rādīt {{name}} {{FOLDER}}” would read „Rādīt … Finder” on a Mac, so show / showAlt
  are „Rādīt {{name}} ({{FOLDER}})” / „Rādīt ({{FOLDER}})” with theFolder „mape”.
- Rejected: B editor flatHandles.size „velc”: shortcut hints in the editor use the infinitive
  („{{key}}+vilkt malas vai virsmas vidu, lai to sadalītu”, „Alt+vilkt – riņķot”); kept consistent.
- Cross-language: risk.question / trust.settingsRisky.note and community modeMoreOwnGame →
  „ietekmē ne tikai savu spēli” (was a calque). kits.marks is „Marķieris” already.

Patterns swept: `_one` forms equal to `_other` (only usesAllCores was wrong; the rest are
„Label: {{count}}” forms), singular/plural mix in JB lines (only SIMON_START; JB_WARN and zone
lines speak to one player), verbless „Kas pēdējais” (none left), „vien.” (none left), user-aimed
„pats” (none left; the rest refer to the machine or router), dodgeball glossary row updated.

Code issue seen: Demos.tsx computes FOLDER with tx() at module load, so the folder word doesn't
follow a language change until reload.
