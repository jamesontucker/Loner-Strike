# de validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 398 findings, B: 564) and one of
the Studio node catalog (55). 1017 findings in all, about 240 keys named by both A and B; where
they did, the better wording won. Several A and B blocks cover dozens of keys at once (busy
labels, Models, Map-Wechsel, Join-Passwort).

- **Applied: about 995** (as proposed, the better of A/B, or with small wording changes so they
  fit the sweeps below).
- **Rejected as written: 22** (below). Each of those keys still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A assets/spray/plugins/navfix saving, admins busy.savingThem (5) | „Speichern…“ | The agreed busy rule is third person; the infinitive reads like a menu item | „Speichert…“ (and every other „Speichern…“ busy label, 27) |
| A demos lookingDemos / readingDemo (2) | „Demos werden gesucht…“ / „Demo wird gelesen…“ | „Sucht Demos…“ / „Liest die Demo…“ are already third person and can't be read as done | kept |
| A panels.thinking | „Gedanken“ | Its siblings in the bot panel are verb labels („Blickt auf“, „Macht gerade“) | kept „Denkt“ |
| B editor iOPanel.nothingHasThisName | German closing quote “ | IOPanel.tsx:133 hardcodes the English opening “ before the name; a German closing quote would pair wrongly | kept until the code is fixed (below) |
| B mapCopy lookingAtYourServers, servers servers.joining / actionLabel.joining, servers actionLabel.working (4) | „Prüfe deine Server…“, „Verbinde mit {{name}}…“, „Arbeite an {{name}}…“ | Still first person | „Prüft deine Server…“, „Verbindung zu {{name}}…“ (A), „Arbeitet an {{name}}…“ |
| B people.puttingBack | „Zurückspielen…“ | Infinitive busy label | „Wird zurückgespielt…“ |
| B setup noGame.choosing, settings game.choosing (2) | „Wird geöffnet…“ | The busy state is choosing a folder, not opening one | „Auswahl…“ (A) |
| B friends direct.asking / opening, sharing askingYourRouter (3) | „Router wird gefragt/gebeten…“ | Long passive where a short third person works | „Fragt deinen Router…“, „Bittet deinen Router, den Port zu öffnen…“ |
| A game GMS_BOT_WALK, B the same | „Bots gehen nur langsam“ / „Bots schleichen nur“ | Both A and B's modeSettings rows for the same line say „Bots rennen nie“, which is clearer | „Bots rennen nie“ |
| A/B GMS_GM_BF_FLASHLIGHT (modeSettings) | „Bots knipsen die Taschenlampe (an)“ | „knipsen“ alone needs an/aus | „Bots spielen mit der Taschenlampe“ (A's game row) |
| nodes col~semiclip / game~voice_rules „Teamkollegen“ (2) | „Teamkollegen“ | App and game say „Teammate“ (10 strings); the nodes were the odd ones out | every „Teamkollege(n)“ in nodes.json is now „Teammate(s)“; the comma fix was applied |
| nodes save~top.more | „einen „Gespeicherter Wert““ | Ungrammatical next to the article | „für einen gespeicherten Wert („Gespeicherter Wert“, über seinen Namen)“ |
| A „schreiben“ for chat commands (sweep note) | „/respawn schreiben“ everywhere | The game file says „Sag ^3/x^1“ in 20 lines and the app mixes both; both read fine | the broken fragments were fixed; no sweep (glossary allows both) |
| B „jede Entity“ (gender drift) | das Entity everywhere | The Studio node catalog uses die Entity in 277 strings, with pronouns built on it; flipping it is a rewrite, not a fix | left; see Open below |

## Picks between A and B (and small changes)

- Busy labels with a participle look-alike always took „Wird …t…“ (A); otherwise B's shorter third
  person won („Startet das Spiel…“, „Sendet an {{count}} Server…“, „Fügt hinzu…“, „Behebt…“).
  Progress lines with no „…“ in English stayed without one („Lädt den Map-Compiler“).
- mapEditor.leave: B's „Verwerfen“ (it's the danger button that drops unsaved changes, as
  menuBar.leave / projectPanel.leave already say), not A's „Später“.
- hltv demos.show: B's „Im Ordner zeigen“ (it opens the folder). Every other plain „Zeigen“
  button became „Anzeigen“.
- tour.drawARoomTheBox: B's „in der Ansicht „Oben““ (the view's name), not „Draufsicht“.
- creatures.goes: B's „Ziel“ (a label before Nearest / Weakest…).
- Transform is neuter: A's „Ganzen Transform kopieren“ became „Ganzes Transform kopieren“.
- server mcp aiAgentWantsWritePlace: A's „das Wegenetz der Bots“ (both forms).
- remixOfBy / remixCreditLine: A's „(Original von {{author}})“.
- panels.doing: B's „Macht gerade“ (siblings are verbs); panels.moves: A's „Bewegung“ (another panel).
- Backup passwords: „verschlüsselt“ for all three locked-password strings (A had „geschützt“ for one).

## Patterns swept across all of de (app, nodes.json, loner_de.txt)

- **Busy labels**: no first person („Lese/Kopiere/Starte/Suche/Wechsle…“, about 150), no
  infinitive („Speichern…“, „Öffnen…“, „Importieren…“, 33), and „Wird …t…“ for every form that
  equals the done word (Installiert, Entfernt, Aktualisiert, Kopiert, Importiert, Exportiert,
  Erstellt, Kompiliert, Pausiert, Ersetzt, Beendet, Beansprucht, Entbannt, Entmutet…, about 60).
  No „Joint…“ left („Verbindet…“, „Verbindung zu {{name}}…“).
- Terms: Models (3D; AI and voice „Modelle“ stay), Join-Passwort / Konsolenpasswort, Map-Wechsel
  (hyphenated, 13 strings), Crosshair (rules, spray), Knopf (map button), Transform (das),
  World, Unit/Units (also nodes „32-Unit-Box“), Grid (navfix), kompilieren for build, Übersicht
  for overview, Eingebaut for built-in (community, mods, spray, misc, servers), Kachel for a card
  in a grid, Bombenplatz, Völker (WC3), entmuten, Warden, Vote-Kick / Vote-Ban, Schlüssel for
  table and collection keys, Optionen for choices, „den/dem Graphen“ (19).
- Falls: „gestürzt“, not „gefallen“ (panels, health, nodes); knocked down = niedergeschlagen /
  am Boden.
- „Lost track of X“: „X lässt sich nicht mehr verfolgen.“ (9 keys).
- Word order: {{when}} before the participle (editor lastCompile*/lastPlaytest*), „am {{date}}“,
  „um {{time}}“, „läuft {{when}} ab“; „Version ({{whenText}})“ so today/yesterday read right.
- „Klick auf X“ for bare „Klick X“ (15 strings), „sich verbinden“, „Rechtsklick-Ziehen“ /
  „Linksklick-Ziehen“ (toolsCommon, tools, callouts, navfix).
- Multi-word UI names in sentences quoted: „Wer joinen darf“, „In Steam gelistet“, „Mehr
  holen“, „Server suchen“, „Diagnose kopieren“, „Demos aufnehmen“, rules option names.
- Menu items that act are infinitives („1 Stunde bannen“).
- Studio nodes: „Ausgang 0/1“ (Multi Gate) matching studio.json pins.outN „Ausgang {{n}}“;
  Absprung (BR drop, all help), Abnahme / Hörweite (falloff), Energydrink, Nachtsichtgerät,
  Von / Ersatz / Ziel / In der Nähe von pins, Lebende, Bombenleger, Normale, Element, das Tag,
  Raserei, Verbindungsdauer, Untätig (Sekunden), Unendliche Munition, „Mono-.wav-Dateien“ in
  all four sound nodes; renamed titles also fixed in their examples. Limits names quoted in
  help now match studio.json limits.* („Spielerbefehle pro Sekunde“, „Loop-Sounds
  gleichzeitig“, „Plätze in ‚Top-Spieler‘“).

## Glossary (docs/i18n-glossary/de.md)

The busy-label rule is rewritten (third person, „Wird …t…“ where the plain form looks done; the
old „Installiert…“ example is now the counter-example). Added: the sentence-shape rules (dates,
separable verbs, sich verbinden, Klick auf), quoting UI names, infinitive menu items, „lässt sich
nicht mehr verfolgen“, and terms: Map-Wechsel, Teammate, Bombenlegen / Bombenentschärfung /
Bombenleger, niedergeschlagen vs gefallen, Sturz, Crosshair, Unendliche…, Völker, chat
commands, Eingebaut, Kachel, Anzeigen, verschlüsselt, Transform (das), verschmelzen, carven,
Rechtsklick-Ziehen, Mehrfach einfügen, Knopf, Unit, Grid, Bombenplatz, Übersicht, the Entity
gender split, Ausgang {{n}}, Graphen, Optionen, Schlüssel, Idle / Renn-Animation, abspielen,
Ziel, Absprung, and the new node pin words.

## Checks

`i18n-check.py de`: no PROBLEM lines, 100% (app, nodes, game). `i18n-langcheck.py de`: 45 hits,
the same as before the changes. `i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check`
pass. modeSettings.json was regenerated from loner_de.txt.

## Code bugs found (not translations; to fix after the other languages)

- `CommandPalette.tsx` builds “{{name}}'s keys” with a hardcoded English "'s keys", so German
  shows English there.
- `IOPanel.tsx:133` hardcodes the English opening quote “ before the name that
  `editor:iOPanel.nothingHasThisName` closes, so German can't use „…“. Once the quote moves into
  the catalog, de gets „{{name}}“: nichts hat diesen Namen.

## Open

- Entity gender: the app, editor and server.json say „das Entity“; the Studio node catalog says
  „die Entity“ (277 strings). Pick one in a later pass if players trip over it.

## QA

- Servers > New server > A Linux server: the "Use a machine you already have" picker's first
  entry was cut off in the select on a phone. `servers:newServer.pickOneOrTypeA` „Wähl eine aus
  oder trag unten eine neue Maschine ein“ → „Wähl eine aus oder trag unten eine neue ein“ (the
  field's label already says Maschine). Visual QA, area servers.

## Delta review (2026-12-02)

Two reviewers read the 480 keys added or reworded after the main review (18 findings each,
heavily overlapping). Applied: all 25 distinct findings, none rejected. Picks where they
differed: JB_SIMON_LAST_STAND (both high, reversed meaning) „Wer als Letzter aufsteht, fliegt
raus“ (B; JB_SIMON_LAST_JUMP aligned); JB_RL_START „Bei Grün geht ihr zum Ring, bei Rot bleibt
ihr stehen“ (B, keeps the rule order); JB_HIDE_SEEK „Ob ihr bereit seid oder nicht, wir kommen“
(B); JB_SPECIAL_LATE „Einen Spezialtag gibt es nur, bevor die Zellen aufgehen“ (A).

Patterns swept across the whole language:
- JB_WHY_* reasons all finite now (incl. JB_WHY_OUT_OF_LR „hat keine Last Requests mehr übrig“).
- „erstarren“ → „stehen bleiben“; „Einheiten“ → „Units“ (JB_TOSS_WIN); „Modelle“ for 3D models
  → „Models“ (AI/voice „Modelle“ kept).
- „dorthin, wo ich hinschaue“ → „dahin, wo ich schaue“ (JB_WM_REDLIGHT, JB_WM_GO, JB_WM_RACE,
  GM_PACT_BRING).
- `_one` with the number after an article: doctor allTexturesFound, editor usesAllCores and
  pickTheThings, servers allMatch/allMatchExtra/reinstallsExtra, toolsCommon
  replaceHintsImportedOnes, moderation removeHandled, navfix hiddenServerComputerLoads.
- UI names after „dann“ without a verb: toolsCommon addedHintsWaypointsCheck_*,
  theyreAddedMapsHints, wayBotsLikePaths; community fixWhatsMarkedMust, noMapProjectsEditors.
- Node risk texts „damit … es“ → „mit diesem Node … ihn“ (player~kick, and the call-plugin node).
- Editor drag readouts as noun + value: turnDeg „Drehung {{deg}}°“, flatHandles.moveBy
  „Verschiebung {{du}}, {{dv}}“.

Cross-language items: JB_SIMON_START was already plural throughout (checked the other
JB_SIMON_*/JB_PLAIN_*/JB_REACT_* lines too). risk.question and trust.settingsRisky.note:
„wirkt über seinen eigenen Spielmodus hinaus“. kits.marks already „Marker“.

Checks: i18n-check de no PROBLEM, 100%; i18n-langcheck de no hits from these changes;
i18n-studio-nodes --check passes. No GMS_* keys changed.
