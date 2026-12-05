# cs validation: what was applied

Inputs: two independent reviews of all Czech text, each with helpers for the Studio node catalog,
editor/studio and the server pages. A: 299 findings (44 in studio/nodes, 50 in game), B: 357
(37 in studio/nodes, 47 in game). 656 findings in all. Many name groups of keys, and about 150
keys were named by both A and B. Where both named a key, the better wording won, and some pairs
were merged.

- **Applied: 647** (A 296, B 351), as proposed, the better of A/B, merged, or with small wording
  changes so they fit the sweeps below.
- **Rejected as written: 9** (A 3, B 6, below). Each of those keys still got a fix.

## Decisions given up front

- **Bot command examples go back to English.** misc `botCommands.lines.*` (moving, buying,
  grenades, callouts, bomb, questions, fun) are the English lines again: the bots only parse
  English for now, and per-language order files come later. `botCommands.note` gained one sentence
  telling players to type the commands in English.
- **Gendered user forms, whole language.** Greps for `jsi \w+l`, `\w+l jsi`, `abys`, `bys`, `sis`,
  `ses`, `sám` (aimed at the user), `jistý`, `rád` now find nothing aimed at the user. The last
  ones found by the sweep: „Když jsi mrtvý“ (admins), „přesměruj port sám“ (server, 2), „sám se
  jednou zvedneš“ (game CP_PK_QUICK_REVIVE_D). Other people get noun/colon forms too: „autor:“,
  „Rozhodnutí:“, „Další přezdívky:“, „poprvé {{ago}}“, „Má ban“, „dostane kick“, „umírá“,
  „odchází“, „letí ze serveru“, „Odpojí se.“
- **Shared short Studio labels, per key.** Volume → „Hlasitost“ on 8 sound pins (trigger volume
  pins keep „Volume“), Pitch → „Pitch“ on Rotate Vector (sounds keep „Výška“), Item → „Předmět“ on
  game-item pins (lists keep „Položka“), Items → „Položky“ on Weighted Random, By → „Podle“ (Find
  All) and „Kdo srazil / Kdo zvedl / Kdo zvedá“ (knock-down), Lit by / Revived by → „Kdo zapálil /
  Kdo oživil“, From/To → „Od/Komu“ on Radio, source → „Zdroj“, Viewer → „Kdo vidí“ (2 + choices +
  helps), At → „U entity“ (9 spawn-style pins) and „Na entitu“ (Look At, Supply Drop), Times →
  „Násobek“ (all 9), Clear → „Je vidět“, On (trail) → „Na kom“, Name (player) → „Jméno“, Tie →
  „Nerozhodně“, Ready (cooldown) → „Připraveno“. Edits went into each key; `put` never copied an
  edited key to others.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A servers rebuilding (4 keys) | „Obnova od nuly“ | Reads as restore; navfix already says „Přestavba“ | „Přestavba“ everywhere |
| B servers maintenance.stopToRebuild, rebuildingOnItTakes5 | „Nové postavení“ | Same term question | „Přestavba“ |
| B servers actionLabel.rebuilding, failedOnComputer.* | „Nové postavení“ | Same | „Přestavba“ |
| A game SC_VOTES_STAY | „hlasuje pro zůstání“ | „zůstání“ is barely a word | „%s hlasuje pro stejnou stranu.“ |
| B game SC_VOTES_STAY | „pro zůstání na straně“ | Same | as above |
| B game SC_SWITCH | „Vítězové mění stranu.“ | Adds a claim the English doesn't make | „Týmy si mění strany.“ |
| A navfix botsHaventStudiedMap | „jim znalosti postav tady“ | Unidiomatic | „nebo jim nav postav tady“ |
| B navfix botsHaventStudiedMap | „jim znalosti postav znovu tady“ | Same | as above |
| B match commands.ready | „ready ke startu“ | A bare English adjective in a command list | „hlásí připravenost ke startu (/notready to vezme zpět)“ |

## Picks between A and B (and small changes)

- Revive: A's „Zvednout / Zvednut“ over B's „Postavit na nohy / Hráč vstal“; the game and the BR
  duo descriptions now say „zvednout“ too (LST_HUD_DOWN, CP_REVIVE, CP_PK_QUICK_REVIVE_D).
- Viewer: A's „Kdo vidí“ over B's „Pro hráče“. Scope: B's „puškohled“ over A's „scope“.
- Outnumbered: B's „proti přesile“ (A's „v oslabení“ is right too, but less CS-like).
- GM_MAP_TOO_MANY_MODELS: B's order with A's „co engine zvládne“. GM_NAV_LEARNING, GM_NAVBATCH_START,
  GM_DEMO_RECORDING, JB_WARDAY, EX_KICK_AFK, PB_YOU_ALREADY_ROCKED_THE, CP_EXTRACTED, CP_VOTED_OUT: A.
  GM_HUD_NAVBATCH, VP_YOU_VE_ALREADY_RESPAWNED, EX_KICK_VOTED, PB_IS_ALREADY_NOMINATED: B.
- Team chat node: A's „Zpráva do týmového chatu“ (example updated). Make/Break in toolsCommon:
  „Sestavit / Rozložit“ as in nodes.json.
- Reset: B's „Resetovat / Resetování…“ in bots and rules (all reset keys).
- games botNote.ok: A's idea, shorter: „Boti to hrají obstojně“. panels setOff: „Spouští ji“
  (an entity), same as the editor.
- Creatures fromCommunityReadOnly, callouts areaNamedYourselfKept: A's full plural sets.
- studio pins: B's „Pole typu {{type}}“, „Mapa {{key}} → {{type}}“; usedBy* rewritten as „Používá
  ji …“ / „Použito v … nodech“ so it no longer reads "it uses N nodes".

## Patterns swept across all of cs (app, nodes.json, loner_cz.txt)

- Carrier noun before inserted names: `z/v/do/pro/na {{game}}` → „ze hry / ve hře / do hry / pro
  hru / na hru {{game}}“ (19 + mods, settings, play, nav), `{{server}}`, `{{map}}`, `{{mode}}`,
  `{{label}}` (playercfg, spray), and the game file (`Mapa %s`, `režim %s`, `Hra %s`).
- Menu paths and UI names: comma paths („Nastavení, Záloha a obnovení“) → „Nastavení > …“ in
  quotes; unquoted „X > Y“ / „X › Y“ paths quoted (editor, creatures, community, moderation, server);
  „Web, stahování a Discord“ quoted in running text (17 keys); bare button names quoted.
- „Linux stroj / Linux server“ in running text → „linuxový stroj / server“ (22 keys); UI labels
  „Linux server (VPS)“ and „Nastavení Linux serveru“ kept.
- God mód → God mode (game 5, misc, admins, players). „pro + verbal noun“ calques rewritten where
  they read as broken (admins /god, /noclip, fast downloads, rtv, welcome, demo, nav batch).
- Node titles to infinitives: Bot/Tvor/NPC/Rukojmí action nodes (13 titles + examples + references),
  Plácnout, Respawnout, Seskočit, Umlčet hlas, Změnit nastavení, Negace; „Vliv povahy“ (6 keys),
  „Zabarvení obrazovky“, „Bod respawnu“, „Lobby skončilo“.
- Checked with no hits left: „Stavění znovu“, „Dávání“, „přestřelky“, „zuření“, „Stojí za pohled“,
  „liky“, „jde s tím / jdou pod“, „Udělat svým“, old node titles.
