# pt-BR validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 173 findings, B: 129) and one of
the Studio node catalog (76). 378 findings in all. Many A and B rows name the same key; where they
did, the better wording won.

- **Applied: 364** (as proposed, the better of A/B, or with small wording changes so they fit
  the sweeps below).
- **Rejected as written: 14** (below). Each of those keys still got a fix unless the row says
  "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B plugins.warning | "Aviso" | The glossary keeps compiler "warning" (Plugin Studio); "aviso" is for app notices | kept "Warning" |
| nodes game~run_command.help / game~amx_command.risk (2) | quote the badge as "roda comandos do servidor" / "roda comandos do AMX" | The badges come from the backend in English (`community.rs` RISKS) and show untranslated in every language | All three help texts now quote the badge as the app shows it: "Runs server commands", "Runs AMX Mod X commands" |
| A panels.locksAll | "Travado por (todos)" | Wrong meaning: it's the name of a kind of entity (multisource) in a list of entity kinds | "Travas (exigem todas)" |
| A editor.panels.keepBehind / keepInFront (2), B the same (1) | "Manter trás" / "Manter frente"; "Manter o lado de trás" | Still not natural Portuguese | "Manter atrás" / "Manter na frente" |
| A sharing.*.makesThemAnInGame (2), B the same (2) | "…possam banir, mutar ou kickar ela"; "…deem ban, mutem ou kickem ela" | Spoken-only object pronoun ("kickar ela"), one of the patterns being swept | "…e a protege de ban, mute e kick de outros Moderadores" |
| B mods.desc.brDuos | "…seu parceiro te levanta" | Mixes "te" with "você" | "Battle Royale em dupla: antes de morrer você cai, e seu parceiro levanta você" |
| B game GMS_GM_HACK_NOFLASH | "Sem flash e sem smoke" | Its sibling cheat settings keep their English names (No recoil, No spread) | A's "No flash / no smoke" |

## Picks between A and B (and small changes)

- "Lost track of X": A's "Perdemos o andamento" / "Perdi o rastro" and B's "Perdemos o
  andamento" are calques too. Every instance (9 keys) now says "Não deu para acompanhar X".
- settings.trouble.noBots: A's "não conecta ao jogo" became "não consegue falar com o jogo", to
  match the app's usual "falar com".
- GM_BOMB_OFF: A's "Plant…desativado" and B's "Plantio…" became "Plant da bomba desligado." (in
  game, On/Off = Ligado/Desligado).
- spray.builtIn: A's "Do app" lost to the glossary's "De fábrica".
- toolsCommon.pickNothing: "Limpar seleção", the same as editor commands.selectNone.
- editor: toWorld / makeItsBrushesPlainWorld use B's glossary wording ("Mover…para o mundo");
  checksPanel uses B's "vistas"; modelBoxes uses B's text.
- Smoke grenade (nodes): weapon choices say "Granada de fumaça". The grenade-type choices keep
  "Smoke" next to "Granada HE; Flashbang".
- toolsCommon quick add / rowBreakNoKey: done in the all-language commit before this one.
  rowBreakNoKey's "no key" means no modifier key, so every language now says "without Alt", not
  "without a key".

## Patterns swept across all of pt-BR (app, nodes.json, loner_bp.txt)

- "Perdemos o acompanhamento" → "Não deu para acompanhar…" (9 keys).
- God mode → "Modo Deus" (players, misc, node title, example, help).
- hint → "dica"; node stays "node"; boss stays "boss"; Squads; kills (not "abates").
- Built-in → "De fábrica" (common, community, creatures, misc add-ons, mods, toolsCommon,
  spray, studio snippets, built-in enums). "Embutidas" stays only for textures embedded in a map.
- Editor terms in server/editor: mesclar (merge), vértice (corner), aresta (edge), "Ajustar ao
  grid", vincular, "Buscar e substituir".
- "alcançar" for connections → "Não foi possível falar com…"; the status "can't reach it" →
  "sem resposta"; hostingGuide "não tem acesso ao firewall".
- "trancado com a senha" → "protegido por senha"; "Você será perguntado" → "O app pergunta";
  "não é mexido" → "não é afetado".
- Steam and Cloudflare are feminine; HLTV is masculine ("pelo HLTV").
- Spoken-only object pronouns ("usa ele", "Abra ela", "Restaurar elas"): about 120 strings
  rewritten with clitics or the noun.
- Search-empty states: "corresponde" → "Nenhum X encontrado" (about 20 strings).
- Labels that a value follows: "Time dos bots: Qualquer", "Valor das kills em bots: Inteiro",
  "Vontade do bot de ativar armadilhas", "Respawn instantâneo para mim".
- "tocar" for animations, demos and Timelines → "rodar" / "reproduzir"; "liso" → "fluido" / "leve".
- {{game}} gets its article ("do {{game}}", "no {{game}}"; mods, backup, server).
- Studio nodes: "X: verbo" titles (Bot/Criatura/NPC/Refém) and their quotes; USE → USAR; "para a
  frente, para a direita e para cima"; "ligado por fio"; "Som em loop", "Trigger volume", "Voltar
  ao normal na morte", "Cancelar timer", "Colocação" (Rank), pitch → "tom".

## Glossary (docs/i18n-glossary/pt-BR.md)

Added or changed: Modo Deus (no English), cheat names that stay English, the scope of
built-in = de fábrica, the written-UI rules (no spoken pronouns, no English passives, labels
that read with their value), "Não deu para acompanhar", "falar com" / "sem resposta",
"encontrado", fluido, o HLTV, a Cloudflare, Colocação, the "X: verbo" node titles, and the
tocar/rodar/reproduzir rule. The "Quick add" row now says to use the node's title from
studio/nodes.json.

## Checks

`i18n-check.py pt-BR`: no PROBLEM lines, 100% (app, nodes, game). `i18n-langcheck.py pt-BR`:
73 hits, the same as before the changes. `i18n-studio-nodes.py --check` and
`i18n-game-to-app.py --check` both pass. modeSettings.json was regenerated from loner_bp.txt.

## For the English side

The community risk badges ("Runs server commands"…) are English-only strings from the backend,
so every language shows them in English. They should probably go through the catalog.

## Delta review (2026-12-02)

Two reviewers read the 480 keys added or reworded after the main review (A: 20 findings, B: 13,
overlapping on 9). Applied: 27 distinct fixes, none rejected. Picks where they differed:
JB_TOSS_START "recebe a pistola de volta carregada" (B's noun, both added "de volta"); JB_RULES_2
B's restructure ("Fica marcado para morrer quem …", "pegar uma arma") with A's "duto de
ventilação"; JB_HIDE_SEEK A's "Lá vamos nós! Quem não se escondeu, já era" (the Brazilian
esconde-esconde call instead of the "Prontos ou não" calque); run_command help "só é aceito um
comando por vez" ("por vez" is fine in Brazil, only the missing verb was fixed).

Patterns swept across the whole language:
- Plural address to all prisoners: JB_SIMON_START "obedeçam", JB_RULES_SIMON "congelem"
  (checked the other JB_SIMON_*/JB_PLAIN_*/JB_REACT_*/JB_WM_* lines: all vocês).
- vent = "duto de ventilação" (JB_WHY_VENT, JB_RULES_2); "recebe ela" was the only spoken
  object pronoun in the new rows; JB_RR_CLICK "*clic*"; JB_GAME_NONE_OUT "ninguém ficou de fora".
- `_one` with the number after an article: doctor allTexturesFound, editor usesAllCores and
  pickTheThings, servers allMatch/allMatchExtra/reinstallsExtra, toolsCommon
  replaceHintsImportedOnes and restoreDefaultsForAll, moderation removeHandled, navfix
  hiddenServerComputerLoads.
- Count placeholders with no plural forms of their own moved after a colon: fastdlMirror
  ready*/readyRemoved*, allMatch*_one ({{checked}}), studio tables.didntFit/refused.
- UI names in instructions quoted: toolsCommon addedHintsWaypointsCheck_*,
  theyreAddedMapsHints; navfix areasClickOneToChange_* (also "editá-la"); kits.forModeHelp;
  serverBrowser noGamesFoundOnYour; servers inDiscordOpenTheChannels.
- Smaller: sounds overLimit_* "sorteia"; studio ops.cantPromote type "Qualquer"; kits.radiusHelp
  "um círculo"; risk.questionDiffers listing = "item dele na Comunidade".

Cross-language items: risk.question and trust.settingsRisky.note "vai além do próprio modo de
jogo"; kits.marks "Marcador"; JB_SPECIAL_LATE now reads as the refusal ("Dia especial só pode
começar antes de as celas abrirem").

Checks: i18n-check pt-BR no PROBLEM, 100% (app, nodes, game); i18n-langcheck pt-BR 74 hits, all
existing "same as English" names (none from these changes); i18n-studio-nodes --check passes. No
GMS_* keys changed.

## Zero counts (after the delta review)

In Brazilian Portuguese the CLDR "one" form covers 0 and 1, so a `_one` text without the
number ("o único arquivo…", "Jogo:") would also show for 0. Every such key (34) got a `_zero`
form equal to its `_other` text; the app picks `_zero` when the count is 0.
