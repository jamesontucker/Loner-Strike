# sv validation: what was applied

Inputs: two independent reviews of all player-facing text, Studio node catalog and in-game file
(A: 254 findings, B: 189). About 70 keys were named by both; where they were, the better wording
won, and some pairs were merged.

- **Applied: A 252, B 188** (as proposed, the better of A/B, merged, or with small wording changes
  so they fit the sweeps below).
- **Rejected as written: A 2, B 1** (below).

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A studio typePicker.group.Handles | "Referenser" | „handtag“ is the Studio's term for a handle in ~20 pin helps (ljudloophandtag, entitetshandtag); renaming one group would split the term | kept „Handtag“ |
| A game GM_GIVE_XM1014 | "Auto-shotgun" | The rest of the game file says „hagelgevär“ (SMG & hagelgevär); taste | kept „Automatiskt hagelgevär“ |
| B panels areaCount (+ navArea, areasTinted…, navMadeAnotherVersion) | „område/områden“ for nav areas | Settled the other way: nav area = „area/areor“ everywhere (the nav tools already say it) | swept server/toolsCommon/viewer/editor to „area/areor“ instead |

## Picks between A and B (and small changes)

- bots smartChat.tryNote, match settings.playersToStart, mods desc.brDuos, creatures finerPoints
  („Finjusteringar“), creatures summary.speed.* („snabb/kvick/långsam i benen“), toolsCommon
  holdPoint („Försvarsplats“, next to Campplats/Sniperplats), studio isYoursNow, rolesCard („Ge
  Loner-Strike-supporters deras VIP“): B's wording.
- match switchAskPlayers, mapCopy theMapGoesWithWhat („kopieras med allt den behöver“), agents
  limits.text (merged: „gör något offentligt eller tillgängligt på nätet. Det här kan bara du
  göra:“), SC_PAUSED („Den som pausade kan skriva …“): A's wording.
- GM_QUICK_HEAL: B's „Läk mig“ (A: „Full hälsa åt mig“). Drunk View: „Berusad vy“ (B) over
  „Fyllevy“ (A). Bomb/Grenade Exploded: „Bomb exploderade“ / „Granat exploderade“ (event titles
  are past tense without article, like „Spelare lämnade“).
- putBackAlt (people, playercfg): „Återställt.“ instead of A's „Tillbakalagt.“ / B's „Lade
  tillbaka filen.“. backup prefsNote: noun list („Uppdateringskontroll när appen startar, att
  servrar fortsätter köra …“).
- Holds (Studio type selector): „Värdetyp“ rather than B's „Elementtyp“ (it also sits on Equal,
  Select and Map nodes); the 39 helps saying „under ”Innehåller”“ were swept with it.
- Player About To Be Hurt: renamed „Innan spelare skadas“ (A) and the examples' word order fixed
  („När en spelare just ska skadas“, B).
- Learn this map menu line: „Lär bottarna banan nu“ per glossary.

## Patterns swept across all of sv (app, nodes.json, loner_sv.txt)

- English word order after a fronted phrase („I X, öppna“, „Med X, använd“, „För att X, gör Y“,
  „Annars, anslut inte“, „Under X, under Y, lägg till“): about 40 strings beyond the findings,
  rewritten as „Öppna … i X“, „Kör du X använder du …“, „Vill du X gör du …“ or „Använd … för att
  …“ (friends, setup, settings, match, servers, server, community, plugins, admins, moderation,
  hltv, misc, webStatus, hostingGuide, Studio node helps).
- nav gender: neuter everywhere („ett nav“, „navet“, „inget nav“, „ett annat nav“, „Bot-navet är
  skadat“), 20 strings in doctor, health, panels, callouts, navfix, tools, toolsCommon, community,
  server and the game file.
- nav area: „area/areor“ everywhere (server tools.callouts/navfix, toolsCommon, viewer, tools,
  editor); „yta“ stays for brush faces, „område“ for zones and cordons.
- Game Mode Menu left in English in 7 strings: now „lägesmenyn“.
- Renamed Studio node titles had every quoted reference updated (Avväpna, Berusad vy, Slunga upp,
  Skriv i lagchatten, Antal röster, Tid stilla, Skriv till logg, Sätt friendly fire/all talk …).
- „Lost track of“ = „Kan inte längre följa …“ (settings, sounds, mapCopy); „går in“ for updates =
  „installeras“ / „börjar användas“; „rösta om“ (re-vote) = „rösta fram“ / „röstas ut“;
  „heltäckande“ = „ogenomskinlig“ / „täckande“; „Esc slutar“ = „Esc avbryter“; „Ta ut“ = „Ta
  bort“; „hylla“ = give VIP; „supportrar“ = „supporters“; „prickskyttegevär“ = „snipers“; console
  key „§ under Esc“; „en nyare Loner-Strike“ = „en nyare version av Loner-Strike“; „det mesta“
  (the most) = „högst“ / „maxgränsen“; parser „väntade“ = „förväntade“ with ”…” quotes.
- Inserted names: three more „redan en/ett {{name}}“ lines got a noun („en fil som heter
  {{name}}“, „Namnet {{name}} finns redan“).
