# pt-PT validation: what was applied

Inputs: two independent reviews of all European Portuguese text (A: 161 findings, B: 183, the B
count including its three helper parts for the Studio node catalog, server/editor/studio and
game/community). 344 findings in all; about 70 keys were named by both A and B. Where they were,
the better wording won, and some pairs were merged. The new key `health:loaded` ("Loaded",
bot map-knowledge status) was added as "Carregado" (next to "Não carregado").

- **A: 159 applied, 2 rejected.**
- **B: 176 applied, 7 rejected.**
- Applied means as proposed, the better of A/B, merged, or with small wording changes so they fit
  the sweeps below. Rejected rows below; each of those keys still got a fix unless it says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A glossary / games botStyle.5 (Locked in) | "Tryhards" | Collides with the people archetype "Tryhard" (two English words would collapse into one) | kept "Concentrados" |
| A servers consolePassword.orTypeYourOwn8 | "caracteres" | The app mostly writes AO90 "carateres"; the 9 old forms were swept the other way | "carateres" everywhere |
| B community shipsBotNav* and the B glossary row | "a nav" (feminine) everywhere | Settled masculine: "o nav" (the user's call), already the form in doctor/health/callouts/maps | all "a nav" swept to "o nav" |
| B studio/nodes player~push.help, bots~avoid.help | «Intensidade» in the help | A's fix was better: the labels became «Força» (the help already said it); "Intensidade" stays only for Drunk | labels "Força" |
| B studio/nodes ent~play_anim (Loop) | label "Repetir" and help «Repetir» | The help, the Length label and the timer nodes already say «Em ciclo» | label "Em ciclo"; B's "voltam atrás" fix applied ("voltam à animação deles") |
| B studio/nodes npc~follow_path.help | «Repetir» | Same: its Loop label is now "Em ciclo" | "(nunca com «Em ciclo»)" |
| B studio/nodes random~weighted.help | «Itens» / item | Array pins became "Elemento(s)" everywhere (B's own other block); the help already said «Elementos» | pins relabeled, help kept |
| B studio/nodes up~mod.help | "até à morte dele" | "até ele morrer" is normal written pt-PT; taste only | kept |

## Picks between A and B (and small changes)

- getMore slotsNear: B's "carregue mais do que isto faz parar o servidor".
- health didntFit: B's "Incompatível" (A: "Não corresponde"), also in botsLearnedAboutMaps.
- kd~left: A's "Tempo até morrer a sangrar" (B: "sangrar até morrer" repeats "até").
- world~team_limit: B's "Diferença máx. entre equipas" for title, pins and helps.
- people patient_holder: B's "Holder paciente"; british_lad: A's "Puto britânico"; average_joe: "Zé Povinho" (both).
- flow~pick_*: A's "com «Só estes», a escolha é feita numa lista"; for_each_*: B's "percorre, em vez disso".
- fun~burn: B's title "Incendiar jogador"; extinguish: A's "incendiado com «Incendiar jogador»".
- in~tell_bind: A's "Não é feito nenhum bind automaticamente" (B's "por ele" is gendered).
- canvas.flowPinsAndPins / ops.cantPromote: B's "pins do tipo «Qualquer valor»" (names the real type).
- server "too many at once": B's "Demasiados X de uma só vez" for all six keys.
- inspector.eachPlayerReset: "reposta" (the variable, feminine), not B's "reposto".
- p5Dialogs.thatsABrushEntityPick: A's "seleciona os brushes que a vão formar".
- mods desc.brDuos: B's neutral alternative "quando cais, a tua dupla levanta-te".
- game CP_PK_QUICK_REVIVE_D: "reanimas em 2 s; a solo, levantas-te uma vez" (both merged).
- game LAST_CHANCE: "oportunidade" (A) over "hipótese" (B).

## Patterns swept across all of pt-PT (app, nodes.json, loner_pt.txt)

- **nav is masculine**: 43 strings in server, navfix, toolsCommon, tools, editor and game moved
  from "a nav / esta nav / da nav / nav nova" to "o nav / este nav / do nav / nav novo".
- **CrossOver bottle**: all 13 "garrafa" strings (setup, settings, servers, server) now "bottle".
- **Restart = Reiniciar**: every "Recomeçar/recomeça" whose English says restart (rules, match,
  players, bots, misc quick menu) now "Reiniciar/reinicia"; "Recomeçar" stays for Start over.
- **Gerunds**: escrevendo/saltando/fazendo/mostrando/perguntando/substituindo plus the Studio helps
  (passando, dando, mantendo, seguindo, baixando) rewritten with "ao" + infinitive, "a" +
  infinitive or a finite verb. Left as fine pt-PT: "incluindo", "contando com", "ir + gerúndio".
- **"por ti" meaning "by you"** in passives: compiled / picked / packaged for you now "automaticamente".
- **precisar de**: "o que precisa" -> "aquilo de que precisa" in 10 strings.
- **"ao vivo" -> "em direto"** (webStatus, hltv, servers); live drawing/values "em tempo real".
- **"X a mais de uma vez"** and **"tem de 1 a 63"** constructions: none left.
- **carateres** (AO90) in all 9 remaining "caracteres/carácter" strings.
- **Placeholders**: "Tipo «…»" -> "Por ex. …" (friends, backup, sharing).
- **"pelo rádio"** for bots speaking on the radio (callouts, doctor, navfix).
- **Esc stops = "Esc termina"** in editor and navfix hint lines; tools hint lists use infinitives.
- **Inserted names**: "Ligado: {{name}}" / "Desligado: {{name}}" in sounds and getMore; lists get
  the noun "lista «{{label}}»"; demos {{FOLDER}} fallback "gestor de ficheiros" (no "no a pasta").
- **Gender-neutral user/players**: "Não, obrigado" -> "Agora não" (app and game), "Sê o primeiro",
  "sê o último de pé", "estás ligado/vinculado", "Tens de estar vivo", "Visto", "adicionado /
  convidado" all rephrased.
- **Studio shared short labels** fixed per node (put never copies an edited key): To entity/To
  point on go_to/flee_to/move_to, Map pins on Map: nodes, Pitch on Rotate Vector, Key on Tell Bind
  and Get Marker Key, Strength on Push/Avoid, Default on Switch, Loop on Play Animation/Follow Path,
  Item on array nodes, Heard on sound nodes, Alive on count nodes. Renamed node titles were also
  replaced inside every «…» quote (examples, other helps).
- `GMS_*` / `GM_MODE_DESC_BR` lines changed, so modeSettings.json and gameText.json were regenerated.
