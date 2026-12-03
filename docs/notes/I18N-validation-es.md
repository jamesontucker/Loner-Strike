# es validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 149 findings, B: 301) and one of
the Studio node catalog (44). That makes 494 findings. A and B flagged the same key 94 times;
where they did, the better wording was used. In all, 698 strings changed across 50 files
(app, nodes.json, loner_es.txt), counting the sweeps below.

- **Applied: 488.** These were used as proposed, as the better of A and B, or with small
  wording changes so they fit the sweeps and the glossary.
- **Rejected as written: 6** (below). Unless the row says "kept", each of those keys still got
  a fix.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game CP_KEEPER_GMAN_4 | "Despierta y... huele las cenizas." | That's a different G-Man line ("Wake up and smell the ashes"); the English here is "Rise and... shine." | kept "Arriba y... a brillar." |
| B modeSettings zp_sniper_chance.options.0 / A's GMS_ZP_SNIPER_CHANCE_V | "Frecuentes" / "Frecuentes\|A veces\|Raras" | Breaks the same Often/Sometimes/Rarely set used by wc3_bot_buy_item and gm_zp_specials | "A menudo\|A veces\|Rara vez" |
| A health.worthLook | "Vale revisar" (glossary) | Doesn't read naturally. The same badge said "Vale la pena mirar" in doctor/health and "Vale revisar" in community | "Vale la pena revisar" in all three, and in the glossary |
| B panels.locksAll | "Requiere (todas)" | It's the name of an entity kind (multisource) in a list of kinds, so it should be a noun | "Requisitos (todos)" |
| B editor faceSheet.lieFlatAlongThisFace | "Proyectarla plana sobre esta cara" | Still a calque; Hammer users know "alinear a la cara" | "Alinearla con esta cara (ideal para pendientes)"; inspectParts "Cara: alineada con la cara" |
| nodes event~player_hurt.cost (+2) | "Mantén liviano…" | "liviano" is one of the glossary's avoided regional words | "Mantén ligero lo que sigue" |

## Picks between A and B (and small changes)

- Game: GM_AUTODIFF_* use A's "Dificultad de los bots: %s." (no "los bots son Difícil"
  agreement). GM_BOMB_OFF uses B's "Ya no se puede plantar la bomba." SC_GOING_LIVE(_OT) use
  B's "¡Arranca en serio!". LST_DROPPED uses B's "¡Cayó un power-up: %s!" (%s is the
  power-up). CP_THIS_GAME_IS_SOLO uses A's "individual, sin escuadrones".
- GMS (Rules page names): "Bots hacen payasadas en el spawn" (B; A's "tonterías" is
  fine too, "hacer el tonto" is Spain). "Cooldown de la ultimate" (A; feminine as in "la
  ulti"). "Más Chameleon" (the WC3FT race name, as rules info already says).
- "Side by side": A's "Uno al lado del otro" and B's "En paralelo". Every instance
  (overview, navfix, editor panes, toolsCommon) now says "en paralelo".
- "Put back to Loner-Strike's default": B's "Devolver" in backup, plugins and toolsCommon,
  one verb for all of them. A's "Restablecer" stays for plain "reset".
- Graphics card: navfix and tools say "tarjeta gráfica" (A). lonerStrikeCouldntStart uses
  B's "drivers de video".
- match off.text: A and B merged ("Cambia a este modo…; todos juegan el calentamiento…").
- creatures: B's "lugar de origen" (matches runsHome). namedSmallLettersDigits uses A's
  "Se guardó como". weaponsCarried uses A's "Armas en el jugador".
- spray.flipUpsideDown: "Espejar verticalmente" (A and B), next to "Espejar
  horizontalmente". The glossary's flip is "espejar".
- Play Sound radio lines: "Radio: ¡Vamos, vamos, vamos!" (as Play Radio has it) and
  "Radio: ¡A cargar las armas!" for Lock and load.
- nodes "To" pins: every one is now "Destino", including fx~beam's label, which said "Hasta".

## Patterns swept across all of es (app, nodes.json, loner_es.txt)

- Quotes: all “…” and «…» (109 strings, common.quoted included) are now straight "…", which
  was already the glossary's choice and used in about 990 strings.
- Regional words → neutral: bare "recién" (justNow ×7, uptime), "de a poco / de a uno",
  "a la noche", "afuera / adentro" (37 strings), "prender" a light, "pararse / parado",
  "seguido" for often, "igual" for anyway (about 25 strings: "de todos modos" / "aun
  así"), "apenas" for as soon as, "cada tanto", "andando", "grilla", "dar vuelta", "chico",
  "cuelgue", "esperar por", "manijas", "hacer el tonto", "armar", "la gráfica" and "una
  Mac" ("en Mac").
- Glossary drift: "bajas" → kills (feminine everywhere: "las kills"); "Prisioneros / jefe" →
  presos / el Simon (Jailbreak); "Anunciador" → Locutor; "Puntaje" → Puntos (app and node
  titles "Puntos del equipo", "Mostrar puntos del equipo"); creature "Salud" → "Vida"
  (the server Health tab stays "Salud"); "Integrado" → Incluido; "callouts" → calls;
  "atascado" → trabado; "Cadencia de tiro" → "de disparo"; map editor "elige" →
  "selecciona" for selections (19 messages) and entity "key" → "clave" (9);
  "recortar" → "tallar" (carve); "partida" → "juego" where the program is meant (admins,
  moderation, serverExtras).
- Grammar around inserted values: dangling "la" (modeSettings.info*, SC_ADMIN_PAUSED), "los"
  for criaturas, `_one` forms with plural pronouns (hiddenTidy, removeHandled,
  putFilesBack, playingAsk*), "%s comprado" → "Compraste: %s", "Duelo (%s): contra",
  infinitive subjects ("Para votar ban se necesitan…"), and the missing "por" in
  GC_MUTED_*_MINS.
- Studio nodes: the three highs (math Round "Redondear", Round End Rules Either "Ambos
  casos" with its two help texts, and status icon Defuser "Kit de desactivación" with its
  help, which had reused Bomb Defused's player pin). Pin help prefixes now match their
  renamed labels ("Vivos:", "Remitente:", "Se llamó:", "Tiempo quieta:"). Pin names
  inside sentences are quoted. "X es nadie" → "queda vacío". The spawn boilerplate "según
  su propio adelante" → "hacia su propio frente" (8 nodes). "inundar" → "saturar". The
  mono .wav sentence is rewritten in the 4 sound nodes.
- modeSettings.json was regenerated from loner_es.txt. The script also rewrote de and pl
  modeSettings.json; those were left unstaged.

## Glossary (docs/i18n-glossary/es.md)

These were added or changed:

- the regional-words list with neutral replacements, and "en Mac"
- straight quotes everywhere, with UI names quoted inside sentences
- kills: feminine, never "bajas"
- score = puntos; announcer = locutor
- creature HP = vida (the Salud tab is the server's)
- just now = hace un momento; side by side = en paralelo; A menudo / A veces / Rara vez
- the badge "Vale la pena revisar"
- built-in, never "Integrado"
- editor handles = controles; "alinear con la cara"
- spray flip = espejar
- USE in node help vs USAR in game
- WC3 ultimate / cooldown and race names
- LST_DROPPED
- Jailbreak presos / el Simon (jefe only for bosses)
- a "Fixed in review" block for the node terms above

## Checks

- `i18n-check.py es`: no PROBLEM lines, 100% (app 12183, nodes 8718, game 1290).
- `i18n-langcheck.py es`: 26 hits, all the existing "same as English" names and shortcuts.
  There are no new hits, and SC_HUD_LIVE's English "Good luck, have fun" is gone.
- `i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check` both pass.

## For the English side / code

- Neither review found English hardcoded in .tsx or other code for es. The community risk
  badges ("Runs server commands", noted in the pt-BR notes) still come from the backend in
  English.
- `server caps.answerTooBig`: {{what}} is already a noun phrase ("lista de servidores"),
  so the string now reads "Demasiado grande ({{what}}): el máximo es {{max}}." This avoids
  writing "La respuesta" around it.

## Delta review (2026-12-02)

Two reviewers read the 480 keys added or reworded after the main review (A: 32 blocks, B: 24,
mostly overlapping). Applied: 38 distinct fixes, none rejected outright. Picks where they
differed: stand up = "¡levántense!" / "el último en levantarse" (B; A's "¡de pie!" works too,
but the imperative matches ¡agáchense! / ¡salten!); navfix areasClickOneToChange "editarla …
pasa a "Dibujar área"" (B); hiddenServerComputerLoads_one "la única área" (A: drops the number,
which B's "la 1 área" kept); JB_TAKEOVER "El Simon murió … o será freeday" (B); run_command help
"solo se acepta un comando a la vez" (A).

Patterns swept across the whole language:
- «…» back to straight quotes in the new Jailbreak rows (JB_SIMON_START, JB_WHY_FOOLED,
  JB_GAME_OVER_*, JB_GAME_NONE_OUT, JB_RULES_SIMON); no «» left anywhere in es.
- "pararse"/"¡párense!" (= stop in Spain) → "levantarse"/"¡levántense!" in all 4 keys; glossary
  settled.
- Plural address to all prisoners: JB_SIMON_START "háganlo"; JB_RULES_SIMON "quietos".
- vent = "rejilla de ventilación" (JB_WHY_VENT, JB_RULES_2, + missing "a" in JB_RULES_2).
- `_one` with the number after an article: doctor allTexturesFound, editor usesAllCores and
  pickTheThings, servers allMatch/allMatchExtra/reinstallsExtra, toolsCommon
  replaceHintsImportedOnes and restoreDefaultsForAll, community withSounds, navfix
  hiddenServerComputerLoads.
- Count placeholders with no plural forms of their own moved after a colon: fastdlMirror
  ready*/readyRemoved* ({{copied}}, {{removed}}), allMatch*_one ({{checked}}), studio
  tables.didntFit/refused.
- UI names after "luego" without a verb: toolsCommon addedHintsWaypointsCheck_*,
  theyreAddedMapsHints; editor prefabPanel.pickSomeBrushesAndEntities; kits.forModeHelp quotes
  "Cualquier modo".
- "por vez" → "a la vez"; "Se ejecutó" del nodo da No → queda en No.

Cross-language items: JB_SIMON_START plural (checked the other JB_SIMON_*/JB_PLAIN_*/
JB_REACT_*/JB_WM_* lines: all ustedes). risk.question and trust.settingsRisky.note: "va más
allá de su propio modo de juego" (and risk.question/questionDiffers checks = "revisiones").
kits.marks "Marcador". JB_SPECIAL_LATE now reads as the refusal it is.

Checks: i18n-check es no PROBLEM, 100%; i18n-langcheck es 27 hits, all existing "same as
English" names (none from these changes); i18n-studio-nodes --check passes. No GMS_* keys
changed.
