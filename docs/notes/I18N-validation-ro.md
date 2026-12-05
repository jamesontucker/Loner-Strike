# ro validation: what was applied

Inputs: two independent reviews of all of ro (app, Studio node catalog, loner_ro.txt). A: 247
findings, B: 208, so 455 in all. Many keys were named by both. Where they were, the better
wording won, and some pairs were merged.

- **Applied: 439** (A 242, B 197), as proposed, the better of A/B, merged, or reworded to fit
  the sweeps below.
- **Rejected as written: 16** (A 5, B 11), listed below. Each of those keys still got a fix
  unless the row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A nodes game~set_cvar.more | quotes „Setările jocului” | The real label in studio.json is „Setările modului” | B's wording („Setările modului” din „Modul ăsta”) |
| A nodes npc~behave.in.follow.help | rename to match help | The other way round is better: the label and choice became „Urmează”, as in the hostage nodes | „Urmează” |
| A nodes in~pressed.title | „Jucătorul a apăsat un buton” | Clashes with player_used „Buton apăsat” | B's „Tastă apăsată” |
| A studio debugPanel.left | „rămase” | Follows an m:ss timer, „1:30 rămas” is fine; taste | kept |
| A creatures bruteToughSlowHits | rewording without the type name | The other cards keep the type name (Runner, Zombie) | B's „Brute: rezistent…” |
| B nodes proj~on_hit.out.world | „World” | Reads half-translated | „Hartă”, like every other killer/geometry world |
| B nodes msg~killfeed.help | „niciunul: world” | Same | „harta” |
| B nodes squad~set (+ rename to „squad”) | „squad” on all squad nodes | Breaks the glossary (squad = „echipă”) | A's „Setează echipa (squad)” |
| B nodes player~set_velocity | „Setează velocitatea” | „velocitate” is rare in Romanian | A's „Setează vectorul vitezei” |
| B nodes game~max_players | „Maxim de jucători” | A reads better | A's „Număr maxim de jucători” |
| B nodes aim~point | change in nodes | The fix belongs to studio.json limits.aim_trace | kept in nodes |
| B nodes creature~nearest | „Față de punct/entitate” | A's form also fits go_to, flee_to, npc~move_to | A's „Spre punct/entitate” |
| B nodes event~round_ended.help | rewording | Taste | A's „La egal, „Câștigător” e „nicio echipă”.” |
| B toolsCommon break | „Desparte” | The shortcut row is Alt+click a wire: it disconnects, not splits a struct | A's „Desfă-l” |
| B game JB_WHY_DIDNT_GO | „la ring” | The reason comes from the go-to order (O_GOTO), not the ring | „nu s-a dus unde trebuia” |
| B editor commands.solidGrayClipOrangeNull | colon legend | Taste | agreement fixed (scări verzi, apă albastră) |

Partial: B community installedCount also asked for the colon form in updatingCount_other /
updatingWaiting_other. „20 se actualizează” has no noun, so no „de” is needed: kept.

## Picks between A and B (and small changes)

- bots/playercfg talking: A's „Voce și chat” (B: „Chat și voce”).
- settings game.notFoundAsk: neither „Nu ți-a găsit” nor the original; „Nu s-a găsit jocul?”.
- serverBrowser peopleOfSlots: A's parentheses „(sloturi: {{slots}})”.
- sharing shareControl.takeAwaySAccessTo: B's „încetează imediat să mai meargă pe el”.
- sharing sendItToThemHowever: A's singular „O lipește” plus B's real button „Adaugă un server
  partajat”.
- servers fastdlMirror.pointingTheServerAtThe: A's „Se setează serverul să folosească mirrorul…”.
- rules notes.gm_hack_level: A's „cei atenți o ascund” (hide the hacking, not themselves).
- health navAreas: colon form „zone nav în total: {{navAreas}}” (neither proposal fit a bare
  number).

## Patterns swept across all of ro (app, nodes.json, loner_ro.txt)

- Studio short labels shared across nodes in the first pass (pattern A1): every key with the
  same English was checked against its node and fixed one by one, about 55 keys: Round, Map,
  Item(s), Open, Clear, Cross, Defuser, On, By, Normal, Dot, Reverse, Pitch, Only these, How many,
  None, Do, Time. The rest of the shared labels in dedup.txt were fine.
- world: „lume / worldul” → „harta” (killer, geometry), „global / local” (space), „starea
  jocului” (netcode), „jocul” (paused debugger); about 40 keys. Offset → „Decalaj”; dangling
  articles „La entitatea” → „La entitate” and friends (about 45 keys); retitled nodes updated
  wherever help or examples quote them (about 70 keys).
- Calques of make / count / left out / reflexive busy labels: „Fă / Se face” → „Creează /
  Generează” (plugins, sharing, moderation, community, doctor, backup, studio, editor), „contează
  / se pun” → „se pune la socoteală / se aplică / se numără”, „lăsate afară” → „nu sunt incluse /
  excluse”, „Se omoară / Se uită / Se întreabă / Se ia / Se interoghează (router)” replaced
  (about 45 keys in all).
- Numbers with no plural key before a noun: every „Maximum {{max}} …” moved to the colon form
  (12 keys), „unități” → „u.”, „cele {{count}} fișiere” rewritten, 18 in-game „%d secunde” → „%d
  s” and other in-game counts to the colon form; „z” → „zile”; bytes → „octet / octeți”
  (about 70 keys).
- Bare inserted names: carrier nouns added (serverului, harta, modul, fișierul, folderul) or the
  colon form, about 35 keys in the app and game.
- Gendered words for the user: „Ești întrebat” → „Aplicația te întreabă”, „fii sigur” → „te
  asiguri”, „ești conectat” → „te-ai conectat”, plus viu / nou / pus / mutat / teleportat in
  game (about 17).
- Option and UI names quoted when they are the subject of a sentence (rules info.* / notes.*, 11
  keys; menu paths in game, 9).
- Consistency: „Caută servere”, „Adaugă un server partajat”, „marcaj de hartă”, „candidatură”,
  „recunoaște” (supporters), voice examples back to English (speech recognition is English only).
- Typos: Partaj-o (×2), porneș-o, ținești.

## Glossary (docs/i18n-glossary/ro.md)

New section "Settled by the validation review": world senses, Studio short-label senses, Break
(loop vs wire), make / making verbs, busy labels, count / left out, limits and units, and the
single terms settled this round (Voce și chat, Cumpărare, Spectatori, Treci spectator, Obiecte
decor, Pondere, Amabilitate, Joacă pe obiectiv, Listare, Rating cu boți, marcaj de hartă, Caută
servere, nu acceptă conexiuni, Jailbreak „a pierdut”, kill feed „e eliminat”).

## Checks

`i18n-check.py ro`: no PROBLEM lines, 100% (app 13513, nodes 8718, game 1521).
`i18n-langcheck.py ro --max 200`: 46 to look at, all expected (key combos, kept names, two
false "are" hits that are Romanian). `i18n-game-to-app.py` was run (GMS_* lines changed); only
ro's modeSettings.json and gameText.json are committed. RC_PLACE left as is (%d in gm_race.sma
although English is "-").
