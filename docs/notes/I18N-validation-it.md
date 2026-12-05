# it validation: what was applied

Inputs: two independent reviews of every Italian string except the generated modeSettings and
gameText (A: 202 findings, B: 235 blocks, some covering several keys). About 70 keys were named by
both; where they were, the better wording won, and some pairs were merged.

- **Applied: A 201, B 232** (as proposed, the better of A/B, or with small wording changes so they
  fit the sweeps below). About 520 keys changed in all, counting the sweeps.
- **Rejected as written: A 1, B 3** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game CP_TAG, CP_SQUAD_N, CP_LOBBY_*, CP_*SQUAD* | "Squad / Squad %d / LOBBY SQUAD…" | In game the BR and components lines (BR_*, CP_*, the mode name "Battle Royale: Squadre") all say "squadra", as Italian BR games do, and the player never sees T/CT teams there. Changing only CP_* would split one feature into two words | kept "squadra" in game; the Studio palette (where squad and team nodes sit side by side) now says "Squad", as the nodes do. Glossary note added |
| B creatures remix | "Fai il remix…" | "remixare" is used in ten other strings (server, editor, Community); the button stays consistent with them | kept "Remixa…" |
| B players tag.frozen | "congelato" | Gendered tag after a player name; the glossary chose "freeze" for that reason | kept "freeze" |
| B studio/nodes comp~create kind choices | "Generatore di ondate / di armi" | The nodes, the wave table help and Community all say "spawner di ondate" | kept "Spawner di …"; the glossary row now says spawner |

## Picks between A and B (and small changes)

- Viewer pin (fx~icon_over, hud~radar_blip): A's "Chi vede" / "Solo chi vede" over B's
  "Osservatore" (also a spectator word).
- logic~not: "NOT (negazione)" (A "NOT (non)", B "Negazione (NOT)").
- Beam family: B's "Fascio di luce / Fascio tra entità / Anello di luce", plus the env_beam choice.
- ent~detach Fall: "Caduta" (A "Fai cadere" and B "Cade" both read as a verb on a toggle).
- npc~choose Walked away: A's "Si allontana", and the help now says who does what.
- wave~table flee: B's "Fuggono se ferite gravemente". Max Players: "Giocatori max".
- maps hiding / showing: "In corso…" for the short ones, B's "Rimozione di {{name}} dagli
  elenchi…" / "Ripristino di {{name}} negli elenchi…" for the named ones.
- Changing the map (maps, play, misc): A's "Passaggio alla mappa {{map}}…".
- Following: B's "Stai seguendo". Painting: B's "Pennello:" (it sits before the name).
- GM_AUTODIFF_UP: A's "Sei on fire". GMS_GG_KILLS_BOTMOD_V: B's "Intero|Metà" (agrees with
  «Valore»). editor dialogs.stairs: A's "Gradini". toolsCommon showAll one: A's "Mostralo".
- community couldntUpdated: A's "Impossibile aggiornare {{count}} elemento/elementi: …".
- moderation supporterVip.joinMessageExample: B's wording, matching the in-game
  VP_A_LONER_STRIKE_SUPPORTER line (the `<name>` token stays as the tool requires).
- JB_RULES_2: B's "KOS: …" line, 167 bytes (English 172), so the tagged chat line stays under 190.

## Patterns swept across all of it (app, nodes.json, loner_it.txt)

- Gendered words about the user or other players: "viene kickato" in every ban question
  (admins useBanAsk, moderation useBan), "Vai da lui" / "Teletrasportami da lui", "se n'è andato"
  (serverExtras schedule), "chi viene ucciso da lui", "lo/bannarlo" for helpers, "certo/connesso"
  in the SSH texts, "il tuo amico / con lui", "visto". Glossary row "Go to them" fixed.
- Status labels written as imperatives: every "Disattiva" / "Ferma" used as a state (bots, misc
  voice and radio, the status icon node), and the six GMS_*_V setting values now
  "Disattivata" / "Attivata" (all their labels are feminine).
- English syntax: infinitive or gerund subjects ("Avviarla qui la sposta", "Rimuoverla rimuove",
  "Cambiandola", "Scegliendo uno spray") rewritten with "Se …"; "ogni pochi" → "ogni qualche";
  every "Di tutto ciò che… c'è un backup" sentence (setup, settings, play, mods, getMore, sounds).
- "giocare" + mode: "Gioca a {{mode}}", preset "Usare il preset".
- Word sense: "spruzzare", "sborone/sboroni" (→ sbruffone, also people and rules), "Cecchini" for
  weapon classes, "Fucile a pompa automatico" (also GM_GIVE_XM1014), "Esc smette" / "F la guarda"
  (navfix and editor), "Torna normale" (all node labels and help), "«Pin» è nessuno", "key" in
  node prose and labels (→ chiave/chiavi), "Tonalità" for Hue, "posti" (→ zone), "Ingresso…" busy
  labels (→ Connessione…), "Come …" placeholders (→ Es. …), "ad angoli" (→ vertici).
- Perk names in the Studio now match the game (Robustezza, Mani rapide, Passo leggero).
- Counts with no plural key: colon forms in SC_SCORE(_OT), GM_NAV_TITLE_*, backup usage, table
  rows, entity classes read, bots learned maps.
- Node titles renamed also in their example lines and in other help that quotes them.
- New key health:loaded translated ("Caricata").
