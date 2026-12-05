# et validation: what was applied

Inputs: two independent reviews of all Estonian text (app, Studio node catalog, game file):
A 329 findings, B 267 (many blocks cover a group of keys). Where both named the same key, the
better wording won or the two were merged.

- **Applied: A 325, B 264** (as proposed, the better of A/B, merged, or reworded to fit the
  sweeps below).
- **Rejected as written: A 4, B 3** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A doctor radarMaker (+ openRadarMaker) | „Radarilooja“ | Tool name is fixed in the glossary as „Radari looja“ (with „Spray looja“) and used across the app | kept; HLTV-vaatajad fixed in the same row |
| A playercfg rawMouseInput | „Raw input (hiir otse)“ | Glossary term „toores hiiresisend (raw input)“ already carries the English name players know | kept |
| A studio/nodes copy_rot | „Vaata samas suunas kui „Olemi juures““ | Taste only; a quoted pin name inside a field label reads worse | kept |
| A servers tabs.library | „Teek“ | This tab groups Maps/Mods; Steam's Estonian UI calls Library „Kogu“. „Teek“ stays for the Studio library | kept |
| B studio/nodes action titles („Saada bot“, „Pane olend ründama“) | verb-object rewrites | Settled form is the colon form | „Bot: mine kohale“, „Olend: ründa“, „Botid: …“ |
| B people showingTheFirstSearchTo | „esimesed“ | „Näidatakse esimest 50“ is correct (partitive after a number) | kept |
| B spray / server „spreimiseks“ | invented verb | Avoids a made-up verb | A's „Vajuta mängus T, et see seinale panna“ in both |

## Picks between A and B (and small changes)

- bots addingT/CT: A's „Boti lisamine terroristidele…“; learning: B's „…õppimise alustamine…“.
- common pageFailed.title: „Lehte ei õnnestunud laadida“ (B's construction, A's shortness).
- editor contentBrowser.used: A's „Kasutusel“ + „{{count}} olemis“ (works for 1 and N);
  elsewhere "Used by" = „Kasutavad“.
- game GMS_BOT_ALLOW_ROGUES_V „Mõned|Puuduvad“; GMS_GM_HACK_LEVEL_V A's „Segatud“ (swept to
  rules and people); GMS_GM_HB_DISRESPECT A's „ülbed“; SC_GOING_LIVE B's „Kohe LIVE“ + „raundi“.
- game JB_RULES_2: A's shorter line (about 157 bytes, with the Jailbreak tag well under the
  chat limit).
- Hook: A's „Hook“ (players' word, +hook command) everywhere, not „haakkonks/Konksuhaak/
  haaratskonks“; glossary updated.
- Percent: A's „40%“ applied to the 13 Studio perk strings so the whole app writes 40% alike.
- mapCopy: B's „kas see avaneb“; maps/mods sort: B's „Esmalt X“.
- Studio: Switch and pins A; Playtest, „Jäta pikali“, „Pööra vaade“, „Näita mängijale
  bind-käsku“ B; Screen Fade „Ekraani värvitäide“ (A's „varjutus“ is wrong for a white flash).

## Patterns swept across all of et (app, nodes.json, loner_et.txt)

- „botide/botidele/botidega“ → „bottide/bottidele/bottidega“: about 40 keys; glossary fixed.
- Bare „nav/navi“ in sentences → „nav-fail“: about 35 keys (callouts, overview, doctor, server…).
- „põhitõed“ → „põhikomplekt“ (setup, mods, sounds): 12 keys.
- „just praegu“ → „äsja“: 9 keys.
- Invented mouse words „paremlohista/vasaklohistus“ → „lohista parema nupuga“ / „vasaku nupuga
  lohistamine“: 19 keys (editor, tools, toolsCommon, navfix).
- „Mängulisus“ → „Mängumehaanika“ (editor panels + creatures paths): 7 keys.
- „Matši režiim“ → „matširežiim“: 10 keys. „… ei sobi“ (no results) → „… ei leitud“: 9 keys.
- „Jäta need“ (discard) → „Hülga need“ and unsaved-changes questions: 8 keys.
- Tautological „tagasivõtmine võtab tagasi“ → „„Võta tagasi“ tühistab“: 4 keys.
- „Teisendus“ (Transform) → „Transformatsioon“ in editor: 4 keys. „Eriline kleepimine“ →
  „Kleebi teisiti“: 4 keys.
- „Õpi see kaart / Õpi uuesti“ → „Õpeta bottidele …“ / „Õpeta uuesti“ (app and game menu).
- macOS dialog labels and paths in English („Allow“, „System Settings > Network > Firewall“).
- „Bottide inimesed“ → „Bottide isiksused“: 5 keys. Last Stand → „Viimane kaitse“: 4 keys.
- Studio: action titles to the colon form (48 titles plus every quote of them); chat titles and
  help „vestlus“ → „chat“ (25); playback „mängi“ → „esita“ (29); shared short labels fixed per
  key (Element 23, Sõnastik 8, Helitugevus 12, Kallak 3, Klahv 2).
- Server side: split compounds joined (36), count grammar after numbers (9), commands where a
  state is meant (13), „kahur“ → „kahurtorn“, „katkestatakse“ → „ühendus katkeb“ (9).
