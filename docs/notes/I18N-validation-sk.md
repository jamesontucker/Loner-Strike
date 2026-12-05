# sk validation: what was applied

Inputs: two independent reviews of every Slovak string (A: 145 findings, B: 175), each covering
the app, the Studio node catalog and `loner_sk.txt`. Many blocks name several sibling keys. About
60 strings were flagged by both; the better wording won, and some pairs were merged.

- **A: applied 142, rejected 3.** **B: applied 169, rejected 6.** "Applied" includes the cases
  where the other reviewer's wording, or a merge, was used for the same key.
- `modeSettings.json` / `gameText.json` regenerated from the game file (GMS_* and GM_MODE_* lines
  changed).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A misc botCommands.note | Drop the added sentence "Boti zatiaľ rozumejú len anglickým príkazom…" | It's true: the bots' chat parser reads English only for now (translator convention), and the examples stay English | kept |
| A community madeMe / madeAlt | "Áno, moja" / "Tvoja" | These are source chips for any item (map, mode, prefab: Built in / Made by you / Community), not answers about a map; neuter fits all | kept "Moje" / "Tvoje" |
| A admins theHookAddOnIsnt, abilities.grapplingHook | Rename to "Hook" / "Hook (lano)" | The game calls the add-on "Hák (hook)" (GM_ADDON_NAME_HOOK, VP_AB_HOOK); one name everywhere | "Doplnok „Hák“ nie je nainštalovaný…" (quoted name), label kept "Hák" |
| B server archive.downloadFileNamedCould / downloadFilePointsOutside / downloadFileWhoseName | "…preto sa nenainštalovalo" (agree with "stiahnutie") | "Toto stiahnutie" is itself a calque | A's "Stiahnutý balík obsahuje…, preto sa nenainštaloval" in all archive.* keys (unpack: "nerozbalil") |
| B people archetype.grammar_nerd, letterDesc.G | "Gramatický nácko" | English says nerd, not nazi | A's "Gramatický puntičkár" |
| B creatures used / usedAlt | "Používajú ho" | "ho" doesn't fit a list heading | "Kde sa používa", same as assets:used and studio |
| B navfix botsHaventStudiedMap | "…alebo im znalosti postav tu" | Bot knowledge is computed, not built | A's "…alebo ich znalosti prepočítaj tu" (button "Prepočítať znalosti botov") |

## Picks between A and B (and small changes)

- Busy "Asking…": A's "Čaká sa na odpoveď…" / "Čaká sa na odpoveď routera…" (B: "Čaká sa na router…"); swept to sharing too.
- players: A's "Posielanie $16,000" / "Pridávanie zbrane" + B's slot form "Pridávanie ({{weapon}}): {{name}}…" (the value can be "zbraň"); B's imperfective "Pleskanie", "Zabíjanie", "Umlčovanie".
- editor Bottoms/Tops: B's "Spodné okraje / Horné okraje"; contentBrowser: B's "Použitie" + "{{count}} entity"; setOff: "Kto ju spúšťa".
- demos show/showAlt: B was right ({{FOLDER}} is "Finder" on a Mac) but the dash read oddly; used "Zobraziť {{name}} ({{FOLDER}})", theFolder "priečinok".
- spray: B's "Arkádový" (fits "Prázdny" next to it) over A's English "Arcade"; A's "Krúžok" over B's "Prstenec"; A's "Stencil tag".
- community risk.question: A's "zasahuje aj mimo vlastnej hry"; name clash: "nekolidujú".
- gore: A's "fŕkance krvi"; people backseat: A's "Kibic"; map voter "Večne hlasuje o mape".
- studio limits.*: B's "Počet …" labels; nodes perk names: the game's set.
- CP_PK_*_D: space before % applied (the text goes in through %s, so no format risk).

## Glossary clashes settled

- Perks: one set everywhere (game and Studio): Odolnosť, Rýchle ruky, Dvojitý zásah, Rýchle zdvihnutie, Ľahké nohy. The Studio-catalog line (Tvrďas, Double tap, Quick revive kept, Ľahký krok) was dropped.
- Speaker = "Kto hovorí" (npc~say and npc~choose), not "Hovorca".
- Rotation & extras = "Rotácia a extra" (the sidebar); Doplnky stays the Add-ons page.
- predvoľby = presets only; app preferences = "nastavenia aplikácie" (settings, backup, server).
- Publish = "Publikovať" everywhere; Community no longer says "Zverejniť", and names it in
  sentences as "karta „Publikovať“".

## Patterns swept across all of sk (app, nodes.json, loner_sk.txt)

- Keyboard key: masculine "kláves" in every namespace (about 40 strings: playercfg, misc
  playVoice, editor commandPalette incl. clash plurals and "Sada klávesov", server playvoice, game
  GM_ADDON_DESC_HOOK / GMS_SH_MAXBINDS / VP_MINE_HOOK, mods, rules, admins, overview, spray,
  serverExtras, studio, toolsCommon "bez klávesu").
- "platí do {{when}}" → "vyprší {{when}}" (3 keys); "Mala by pomôcť preinštalovanie" → "Malo"
  (6 keys).
- Killy → Fragy in stats (moderation, health, panels, rules gm_botchat, mods gungame); "tímové
  killy" → "teamkilly".
- Bare option/page names in sentences quoted or given a noun (rules bot options, match, mods and
  misc "na stránke Zvuky/Doplnky", doctor, demos, overview, community, serverExtras).
- "v prázdnom mieste" → "na prázdnom mieste" (5 keys); "Učenie botov mapu" → "Boti sa učia mapu"
  (3 keys); "2000-tych" → "nultých rokov" (3 keys); cordon box → "rámček kordónu"; tube → "rúra"
  (3 server keys); "Obnoviť cez" → "Prepísať … zálohou"; "biť sa" → "kolidovať" (4 keys).
- Team names lowercase in running text (GM_NOW_T/CT, SC_TS_WIN, LST_HUD_WAITING, creatures,
  server); option lists keep capitals.
- Studio short labels fixed per key (put never copies an edited key): rotate Pitch, tell_bind Kláves,
  radio Od/Komu, amx call Žiadny, radar blip Skryť, random Desatinné.
