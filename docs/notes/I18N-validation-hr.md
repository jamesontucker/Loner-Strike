# hr validation: what was applied

Inputs: two independent reviews of all Croatian text (app, Studio node catalog, game file).
A: 465 finding blocks (107 in studio/nodes, 66 in game), B: 286 (45 in studio/nodes, 19 in game).
751 blocks in all. Many name groups of keys, and roughly 150 keys were named by both A and B.
Where both named a key, the better wording won, and some pairs were merged.

- **Applied: 748** (A 463, B 285). These went in as proposed, as the better of A and B, merged, or
  with small wording changes so they fit the sweeps below. A's RC_PLACE note ("%d." is intended)
  needed no change.
- **Rejected: 3** (below). Every key still got a fix, except where the row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A navfix split | „Podijeli“ | Split is a view layout next to Top-down and 3D (S toggles it), not an area action | Kept „Podijeljeno“ |
| A creatures wander | „Lutaj“ | The Does options describe what the creature does. Luta, Lovi and Drži se podalje are already 3rd person | B's fix: Čuva, Patrolira, Stoji na mjestu; Luta kept |
| B game LST_WAVE_A_HOUND_PACK | „čopor pasa“ | Hound is the Half-Life creature name, and Creature Studio keeps it everywhere („Hound: čuva svoj teritorij“, „čopori houndova i snarkova“) | Kept „čopor houndova“ |

## Picks between A and B (and small changes)

- Unclaim (moderation): A's „Poništi preuzimanje“ / „Preuzimanje servera poništeno“ won over B's
  „Odustani od preuzimanja“.
- copyMods.toAdd: neither A's „Za dodavanje“ nor B's „Dodaje se“. It's „Treba dodati: {{count}}“
  to match „Treba popraviti“.
- toolsCommon faces: A's „Orijentacija“ (B: „Okretanje“). clearPartsSeeThrough: B's „u boji za
  prozirnost“ with A's „neprozirno“. spriteHoldsFramesLeft: B's safe colon form.
- game PB_SWITCHING_TO_ON_IN / GM_SWITCHING_MODE: B's carrier nouns („na način … na mapi …“) won
  over A's parentheses. PB_WELCOME_HI: B's „Pozdrav, %s!“ (A: „Bok“), matching the app greeting.
  JB_GAME_OVER: A's quotes „Kraj igre „%s““. GMS_GG_KILLS_BOTMOD: A's label with B's values.
- creature~spawn Pay: „Nagrada“ (A; B added „($)“). count_role: A's „Broj igrača s ulogom“.
  kd~revive: „Podigni igrača“ (merged). Burn's Lit by: B's „Palitelj“ (A: „Zapalio ga“).
- Planter / Defuser pins: A's „Tko je plantao / Tko je defuzao“. The status icon is „Defuse kit“.
- Health on barricades and collision props became „HP“ (A). Players and creatures keep „Zdravlje“.
- quest blurb: „vrati mu je i on ti plati“ (A's „plati ti“ read as an imperative).
- servers useApplyUpdates: „pa će igrači biti odspojeni“ in all forms (both).

## Patterns swept across all of hr (app, nodes.json, loner_hr.txt)

- **Shared Studio labels split per sense** (about 120 keys, plus their pin helps and „Odaberi:“
  lists): Normal → Normalno in 7 choice sets (the surface-normal pins keep „Normala“), Dot →
  Skalarni produkt, Cross icon → Križ, Pitch (angle) → Pitch, sound Volume → Glasnoća (8 pins),
  array Item/Items → Stavka/Stavke (13 pins), Solid → Čvrsto, Loop → Ponavljaj / U krug, math Round
  → Zaokruži, keyboard Key → Tipka, Name → Naziv on 15 non-person pins, Times → Množitelj (10),
  Pay → Nagrada, None → Bez razine / Bez, By/To/From/At → Prema/Kome/Izvor/U, Clear → Vedro,
  Box → Kvadar, Alive → Živih/Živi. Node titles renamed this way were also renamed in their
  examples and in helps that name them.
- **„za + infinitive“**: all of them, the ~60 in the findings plus about 12 more (server, plugins,
  panels, nodes). Now „nema se što …“, „treba …“ or
  a verbal noun. „Ostavi prazno za bez X“: none left.
- **Carrier nouns for bare names after prepositions or before participles**: about 55 strings
  beyond the findings. These are hltv, webStatus and servers („na serveru/stroju …“), nav and
  settings („igru {{game}}“), play („način“, „mapu“), editor/plugins/server („datoteka“), sharing
  („s korisnikom“, colon forms), and the game file („Mapa %s …“).
- **Plurals after „prije“/„oko“**: every `_one` with „prije {{count}}“ or „oko {{count}}“ now uses
  the genitive (settings, sharing, community, studio, misc).
- **Term drift**: Killovi → Fragovi in score, column, HUD and stat labels (nav, players, moderation,
  health, tools, game, nodes; running sentences keep „kill“). Najavljivač → Spiker, Kupovina →
  Kupnja (app, nodes and node helps), Rad u tijeku → Obrada, bot brain → mozak botova (14 node
  helps), vanzemaljac → izvanzemaljac, Kevlar → Pancir in choices, Favorit → omiljeno/omiljeni
  (editor, Studio palette), prefaba → prefabova for the plural.
- **Gendered forms for the user**: „sam“ in the tagline, „posljednji preživjeli“, „si spojen“, „si
  povezan“, „spreman“ (/ready), „Ažuriraj sam“, „Sam proslijedi“ and „ubio“ in the kill feed are
  all gone. The remaining „sam“ hits refer to things (the server, the router), not the user.
- **Serbian forms**: „ne daji“, „treba da“, „budu“ in main clauses, „vanzemaljac“. None left.

The glossary has a new section, „Settled by the validation review“, with the per-sense Studio
labels, the carrier-noun cases, and the terms above.
