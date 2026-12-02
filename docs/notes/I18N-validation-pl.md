# pl validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 311 findings, B: 420) and one of
the Studio node catalog (79). 810 findings in all; 172 keys were named by both A and B. Where
they were, the better wording won, and some pairs were merged.

- **Applied: 792** (as proposed, the better of A/B, merged, or with small wording changes so they
  fit the sweeps below).
- **Rejected as written: 18** (below). Each of those keys still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game GMS_GM_HACK_LEVEL, A modeSettings gm_hack_level, B the same | "Jawność cheatów"; "Jak bardzo widać" | Neither agrees with the masculine choices (Ukryty, Mieszany, Rage) shown after the colon | "Styl cziterów" |
| B game GM_CRASH_DISMISS | "Pomiń" | Dismissing a notice is "Zamknij", as in common:toast.dismiss | "Zamknij" |
| B game GM_MAP_HIDDEN | "%s ukryta na liście map." | Makes a bare map name feminine | "Mapa %s jest ukryta. Przywrócisz ją w „Mapy > Ukryte mapy”." |
| A misc mute.mutedUntil, B the same | "{{name}} jest wyciszony…"; "Wyciszono: {{name}} (do odwołania)" | A genders the player; B drops "until you unmute" | "Wyciszono: {{name}}, dopóki nie zdejmiesz wyciszenia" |
| A creatures wallsBulletsMeetMost, B the same | "o co zahaczają ściany"; "o co obijają się ściany" | Walls still do the hitting | "To, co zderza się ze ścianami i w co trafiają pociski. …" |
| B editor tour.hollowItWithTheBox | "Wydrąż je…" | "it" is the box (bryła, feminine) | "Wydrąż ją{{keys}}: przy zaznaczonej bryle przycisk „Wydrąż” …" |
| B players akaMore_* | "Grał też jako {{names}} i jeszcze {{count}}." | Keeps the gendered "Grał" | "Inne nicki: {{names}} i jeszcze {{count}}." |
| B studio results.nodeRunsASecond | "/s – tyle razy uruchamiają się node'y." | Follows a bare number; a leading "/s" reads broken | A's "uruch. node'ów/s." |
| B toolsCommon doubleClickCallMacro | "Dwuklik na „Wywołaj” albo Makrze" | Half quoted, half declined | "Dwuklik na „Wywołaj” albo „Makro”" |
| A editor extrude.extrudeUnits / flatHandles.shear | "Wyciągnij: {{units}} jedn." | Colon form loses "by"; B's "o … jedn." already fits any number | "Wyciągnij o … jedn.", "Pochyl o … jedn." |
| B editor compilePanel.botsWerentTaught/botsNotTaught | "…nauczyć botów {{map}}" | Same as A's rows but drops "mapy" | A's "Nie udało się nauczyć botów mapy {{map}}" |
| A server tools.callouts.namedFromUsual | partial replace | B's row writes the whole plural set | B's four forms |
| B serverExtras kickers.youTheHostNeverAre | "Ciebie jako hosta też to nigdy nie dotyczy." | "też" makes it ambiguous | A's "Ciebie, hosta, to nie dotyczy." |

## Picks between A and B (and small changes)

- Menu paths and UI names: A's quoted forms usually won over B's "w sekcji" without quotes; tabs
  are "w zakładce „…”" (not "na karcie"); where both proposed quotes, A's wording was kept.
- "Lost track of X": A's "Nie wiadomo, jak idzie X" won over B's "co z X"; the remaining
  "Utracono kontakt" lines were swept to the same form.
- Busy labels: A's "Czekam na odpowiedź…" and "Odpytywanie routera…" (B: "Łączenie…").
- sharing addShared: B's "Będziesz móc:" (A: "Będziesz mieć prawo:").
- moderation modTab.starItOutStillSends: "Opcja „Gwiazdki” i tak wysyła…" (A says singular, B
  plural; naming the option settles it).
- people fixedTraitSameBot: A's "zakładka" + B's "co wyróżnia ten rodzaj".
- tools dragTurnRightDrag, toolsCommon dragRightDrag / rightDragSpace: the glossary drag form
  ("Przeciąganie prawym") instead of "Prawy przycisk –" / "Przeciągnij prawym".
- match pauseLeft: B's "Za {{count}} sekundę/sekundy/sekund każdy będzie mógł ją zakończyć".
- servers importServer.addedMoved: B's impersonal "przeniesiono {{count}} adminów i VIP-ów", with a
  matching one / other form.
- rules info.bot_allow_rogues: A was right that the option is "Żadne", not "Brak".
- Studio nodes: kd~on_down's attacker pin took the reviewer's "Sprawca"; the other By pins are
  "Kto". creature~go_to / flee_to: "Albo do encji o nazwie" (a target, not a place to spawn).

## Patterns swept across all of pl (app, nodes.json, loner_pl.txt)

- Bare UI names after prepositions or as subjects: about 55 more strings beyond the findings, now
  quoted or with a noun ("kliknij „Napraw”", "otwórz stronę Mody", "w „Pobierz więcej”", "w
  „Ustawienia > Sieć i Internet”", "wybierz „Utwórz sieć” z menu „Sieć”").
- Few forms: every `_few` set was checked. "graczy" for 2-4 was only in the two reported keys;
  the rest of the genitive few forms are governed by a verb or preposition and are correct.
- Counts with no plural key: colon form or abbreviations (jedn., s, min, d, FPS). The grid snap
  line now says "co {{grid}} jedn." (32 and 64 are few numbers).
- Gendered forms for the user or other people: none left ("(a)", "-łeś", "mógł", "sam",
  "połączony", "obaj").
- "Lost track": every "Utracono kontakt" line; "and N more" → "i jeszcze N" (5 keys); "dn." → "d";
  "Odczytywanie…" → "Wczytywanie…"; "Robienie…" → "Tworzenie…" / "Zwalnianie miejsca…".
- In game: team subjects "Drużyna CT/TT" + singular; revive = podniesienie; GC_REPORT_SENT
  uses the parentheses form for the name; CP_YOU_RE_NEXT_SPAWN reads "Od następnego spawnu twoja
  klasa: %s."
- Studio nodes: unit labels "(sekundy)", "(minuty)", "(jednostki)", "(stopnie)" → "(s)", "(min)",
  "(jedn.)", "(°)" (42 strings); multi-word pin names in help quoted ("„Za każdym razem”",
  "„Potem”"); the example template drops "jego" ("…, a wynik trafia do konsoli serwera", 35
  strings); "Dźwięki na mapie najlepiej mono" → "Używaj plików .wav mono" (4); "ewakuacji VIP-a" →
  "bezpieczeństwa VIP-a" (11); every renamed node title was updated where help or examples quote it.
- modeSettings.json was regenerated from loner_pl.txt (GMS_* lines fixed there).

## Glossary (docs/i18n-glossary/pl.md)

Added or changed: the written-UI rules (quote or frame UI names, menu paths always quoted, tab =
zakładka), inserted names never declined, neutral forms for people, busy-label words, "Lost
track" / "and N more", Loner-Strike neuter vs {{game}} masculine, the few form and number-without-
plural-key rule, Studio unit labels and the pin words that changed (Kto, Sprawca, Żywi/Żywe,
Otwórz, Idź za, Widać, Iloczyn, Trafiło, W górę), setter titles as imperatives, the example
template without "jego", "Odtwórz dźwięk w punkcie", and a list of terms settled this round
(solid = z kolizją, podnieść, zdejmij wyciszenie, " · autor: X", callouty, dzieło, Powtórka,
Stary wyjadacz, Szpaner, Zamknij, Info, Daj rolę X, Twój nick, Styl cziterów, Drużyna botów).

## Checks

`i18n-check.py pl`: no PROBLEM lines, 100% (app, nodes, game). `i18n-langcheck.py pl`: the same
46 hits as before the changes. `i18n-studio-nodes.py --check` passes. Running
`i18n-game-to-app.py` also rewrote de and es modeSettings.json; those were left unstaged.

## For the English side / code

No findings pointed at English hardcoded in code. The Studio Limits setting names (limits.ts)
are still English-only in the app, as before.

## QA

- App (visual QA): `common:units.hMin` „{{h}} godz. {{min}} min” → „{{h}} h {{min}} min” (SI symbol, fits any number): the Played column on Stats wrapped to two lines.

## Delta review (2026-12-02)

Two reviews (A: 15 rows, B: 17) of the 480 keys added or reworded after the main pass; 23 distinct
findings once the overlaps are merged.

- **Applied: 21.** Picks: A's «wykracza poza własną grę» over B's «wychodzi poza własną rozgrywkę»
  (shorter, "game" as in the EN); B's «do domyślnego stanu Loner-Strike» in all four askMany forms
  (matches askOneOriginal); A's «Ekipa Loner-Strike wycofała to dzieło … go» for trust.pulled.note;
  B's «Wyrzuca gracza» for kick.risk (kick = wyrzucać, as the badge says) with A's «node'em»; A's
  run_command.help with «mają oznaczenie»; B's «Znaleziono jedyną teksturę» (pl `_one` is only 1);
  JB_HIDE_SEEK B's idea, shortened to «Kto się nie schował, ten odpada: strażnicy szukają!»; JB_RR_BANG
  «BACH!» rather than A's «PAF!» (a gunshot).
- **Rejected: 2.**

| Finding | Proposal | Why not |
|---|---|---|
| A editor faceSheet.justifyCenter | «Wyśrodkuj» | It sits under «Wyrównaj» with «Do lewej», «Do prawej», «Do góry», «Do dołu»: «Do środka» reads as "align to center" there; a verb would break the set. Kept. |
| B game JB_ORDER_REDLIGHT etc. (optional) | «Baba Jaga patrzy» | The game is driven by the light calls (JB_RED / JB_GREEN, «na czerwonym»), which would then no longer match the game's name; the literal name is understood. Kept. |

Patterns swept across all of pl:
- Jailbreak warden calls to all prisoners are plural now (SIMON_*, PLAIN_*, SIMON_LAST_*, REACT_*),
  not only JB_SIMON_START.
- «robi więcej niż jego własna gra» → «wykracza poza własną grę» (also community modeMoreOwnGame,
  and «wpis na liście» → «opis» in risk.questionDiffers).
- Bare UI names in sentences quoted with a verb: navfix areasClickOneToChange (4 forms), addedHints
  (4), community couldntReachGamebananaLoner, noMapProjectsEditors, pickAllSeeEverything, demos
  noHltvDemosYet.
- Declined noun after a number without plural keys: tables.cell.tooLong, tables.didntFit, server
  editor.shear.thatsTooSteepToShear.
- Node risk texts «pokazuje „…”» → «ma oznaczenie „…”» (run_command.risk, amx_command.risk); «nodem» →
  «node'em» (kick.risk, amx~call.risk, fx~marker.help).

Checks: i18n-check pl 100%, no PROBLEM lines; i18n-langcheck pl 50 hits, none from these keys;
i18n-studio-nodes --check passes. No GMS_* keys changed.
