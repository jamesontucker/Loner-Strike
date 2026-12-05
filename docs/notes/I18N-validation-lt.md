# lt validation: what was applied

Inputs: two independent reviews of all Lithuanian text (A: 197 findings, B: 155), covering the
app, the Studio node catalog and loner_lt.txt. Many findings name several keys. Where A and B
named the same string, the better wording won, and some pairs were merged.

- **A: 196 applied** (as proposed, merged with B, or reworded to fit the sweeps below), **1 not
  applied** (blocked, below).
- **B: 152 applied**, **3 rejected or not applied** (below).

## Rejected or not applied, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A + B studio/nodes in~tell_bind (Key) label | „Klavišas“ | A local safety hook blocks any command line that names this key path, so it could not be edited here | Left as „Raktas“; needs a one-line hand edit |
| B community builtIn | „Įtaisytas“ everywhere | A's „Integruotas“ is the usual software word; „įtaisytas“ reads as hardware fitted into a device | Swept every „įtaisyt…“ to „integruot…“ (18 strings); map-embedded files are „įterpta“ |
| B editor layout.maximize (and 3 related) | „Padidinti“ | Reads as zoom in inside the map editor; „išdidinti“ is the standard term for maximize | Kept „Išdidinti“ |

## Picks between A and B (and small changes)

- Show in Finder / Explorer: B's „Rodyti per Finder / Explorer“ (A had „„Finder“ lange“ in the
  editor), used in settings, plugins and editor.
- navfix drop links: B's „Kritimas, iš kurio botai negali užlipti atgal“ (A: „kuriuo“), and
  „(arba spustelėk su nuspaustu Shift)“ without a gendered participle. Bare „nav“ stays in
  navfix and toolsCommon, where players say it (user decision); elsewhere it is „nav failas“.
- callouts spotsFarApart: colon form for all three forms („{{p}}: vietos toli viena nuo kitos
  ({{count}})“) instead of A's „išmėtyta“, which agrees with the inserted name.
- assets props: „Propai“ (A: „Objektai (props)“), matching the node catalog's „propas“.
- community madeMe / madeAlt: „Mano kūrinys“ / „Tavo kūrinys“ (A: „Mano sukurtas“): the chip sits
  on maps, modes and creatures alike, so a participle can't agree with all of them.
- studio palette.category.downed: B's „Partrenktieji“ (A: „Partrenkti“, which reads as an infinitive).
- Jailbreak orders to all prisoners: plural „Pritūpkite! / Atsistokite! / Šokite! / darykite“,
  the full -kite form the other orders already use (A proposed the short -kit).
- callouts drag a box: „vilk rėmelį“ (A: „stačiakampį“, B: „tempk rėmelį“).
- Timeline too busy (server): colon forms for {{rate}} and {{updates}} (B) plus A's „nustatymą
  „Tiko intervalas““ / „„Atnaujinti“ grandinę“.
- Mode Menu capacity: „Režimų meniu gali turėti daugiausia režimų: {{max}}“.
- Dot / Cross outputs: the full glossary terms „Skaliarinė sandauga“ / „Vektorinė sandauga“.
- Entity Takes Damage: „Nustatyti, ar esybę galima sužeisti“ (a setter, so an infinitive title).

## Patterns swept across all of lt (app, nodes.json, loner_lt.txt)

- Shared Studio short labels: Map → Žodynas (8), sound Volume → Garsumas (8), rotation Pitch →
  Posvyris, array Item(s) → Elementas/Elementai (9), By → Pagal, Order → Tvarka, radio To → Kam,
  sound channel Stream → Srautinis; every pin label now matches its own help prefix.
- Node names changed with every help/example that quotes them: Alltalk, Trasuojanti kulka,
  Paleisti radijo frazę, Groti garsą iš esybės, Groti garsą ciklu, Atšaukti laikmatį, propas (19
  strings), Paslaptinga dėžė (declined: paslaptingą dėžę), „Žiūrėti ta pačia kryptimi kaip
  esybė“ (16, also removing nested quotes), „(vietoj …)“ for „svarbiau už“ (11), Maks. with the
  period (22) and Maks. atstumas for Didž. (24 + GMS_MP_LIMITTEAMS).
- Gendered forms for the user or players: „tavo paties“, „pats“, half-participles (norėdamas,
  duodamas, ieškojęs, leisdamas, kompiliuodamas, nežaidęs, spustelėdamas, atsisiųsdamas,
  įdėdamas, gavęs, krisdamas, nesulėtėdamas), „miręs / negyvas“ tags → „žuvo“, „jis / jo“ for a
  player.
- Labels with plain plural participles → definite forms (Neseniai žaistieji, Neseniai
  naudotieji, Įdiegtieji, Tik patikrintieji, Pažymėtieji).
- Quoted page / tool / folder names after a verb or preposition got a noun (skiltį, skirtuką,
  įrankį, aplanke, skydelį, mygtuku, meniu „Options“, Loner-Strike Discord serveryje, Cloudflare
  skydelyje): about 45 strings.
- Numbers with no plural key: number after the noun (Raundas {{round}}, Eilutė {{line}} in 22
  editor parser errors, per bangą %d), colon forms ({{value}} %, kadrų: {{MAX_FRAMES}}).
- Typography: space before % (app), "..." → "…" in prose (51), „ir kt.“ for "...".
- Calques: Kažkas nutiko ne taip (4), maitina → perduoda/gauna reikšmes, ateina/atėjo su →
  pateikiami kartu su, keisti dalykus, jaučiasi, ant (over) → vietoj, pratęsti (resume) → tęsti,
  prilyginti (snap) → prilipdyti, po CrossOver → su CrossOver, „laike“ → „metu“ (5), pilnai →
  visiškai (4), podėlis → laikinieji failai (cache), pasirinktiniai failai → papildomi.
- Terms: paslauga → servisas (13, with gender agreement), šablonas → ruošinys for plugin
  templates, Groti → Leisti for playback and animations, Rotacija ir priedai → Rotacija ir kita,
  greitieji → greiti veiksmai (game), in-game bot style names = the app's, nuspaudas →
  kontrolinis kodas, Integruotas.
- macOS / iOS system labels now as those systems show them (English): firewall, microphone
  privacy, Share / Add to Home Screen. Windows and Android labels stay Lithuanian.
- modeSettings.json and gameText.json were regenerated from loner_lt.txt (GMS_* lines changed).

## Glossary (docs/i18n-glossary/lt.md)

Changed: fingerprint (SSH) = kontrolinis kodas, service = servisas, the bare-nav rule (allowed
in the nav tools), server tab „Rotacija ir kita“, OS labels (macOS/iOS English, Windows/Android
Lithuanian), Clear Timer, Dot/Cross. Added a block of terms settled by this review (integruotas,
papildomi failai, tik skaitymui, prilipdyti, Leisti/Groti, Tęsti/Išdidinti, Rodyti per Finder,
Viršai, propas, Paslaptinga dėžė, alltalk, Maks., Blokuoja, renamed nodes, „(vietoj X)“,
Srautinis, grobio rinkimas, parkrito, užšalimo metu, ruošinys, test-run words, feeds, numbers
after the noun, percent spacing, nouns in front of quoted names).

## Checks

`i18n-check.py lt`: no PROBLEM lines, 100% (app 13513, nodes 8718, game 1521).
`i18n-langcheck.py lt --max 200`: only the kept-English hits (soundtrack names, radio lines,
mode names, LIVE / gl hf, language names).

## For the user

- studio/nodes `nodes.in~tell_bind.params` Key label is still „Raktas“: set it to „Klavišas“ by
  hand (the safety hook blocks the key path in shell commands).
