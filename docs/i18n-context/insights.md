# insights

Two panels of the Map editor (Tools > Studios > Map editor) that tell a mapper how their map
plays, while they build:

- **Quick bot test**: compiles the map, teaches bots its layout, then lets bots play a few quick
  rounds out of sight. The results are drawn on the map: routes bots used, deaths, fights, stuck
  spots, and the round wins per side.
- **Timings**: seconds it takes to run from each team's spawns to the bomb sites, hostages, mid
  (or a mode's goal: the escape, the end of a deathrun, the climb), worked out from the floors as
  you build, without compiling.

Users are map makers. Read `editor.md` first and use the same words (compile, nav, spawn,
Playtest, Map simulator, Compile panel). Tone: plain and practical; numbers matter.

## Terms

- **Quick bot test**: a short test run with bots (a panel and menu name; keep it the same in
  `panelBots`, `menuTryIt`, `botTest`, `tryIt`).
- **Map simulator**, **mode balance tester**: longer bot tests (other Tools); match their names in
  the tools catalog. **Playtest**: playing the map yourself (as in `editor`).
- **teach bots the layout**: generate the bots' navigation (.nav) for the map.
- **compile** / **SDHLT** (keep the name): turning the map into a playable .bsp.
- **spawn**: where players start. **bomb site**, **hostages**, **mid**: CS map words; use your
  community's terms.
- **Terrorists** / **CTs**: the teams; "CTs" is the short form players use (Counter-Terrorists).
- **heat map**: colors showing where things happened most. **hot spot**: one busy spot.
- **stuck spot**: where a bot couldn't move for 8 s or more.
- **knife speed**, **run speed**: how fast a player runs holding the knife or a rifle (CS players
  know the knife is fastest). **units**: map units.
- **fly there**: move the editor's 3D camera to that spot.

## Keys

- `panelBots`, `panelTimings`: dock panel titles (short). `panelBotsSub`, `panelTimingsSub`:
  subtitles. `menuTryIt`, `menuTimings`: menu items (`…` means it opens something);
  `menuTryItHint`, `menuTimingsHint`: their hints.
- `seconds`, `secOnly`: "{{n}} s" / "{{s}} s": keep the short unit. `minSec`: "{{m}}:{{s}}",
  a clock; keep it as is.
- `minutesOfPlay_*`, `botsCount_*`, `tryItTitle_*`, `takes_*`, `roundsPlayed_*`, `*Ago_*`,
  `tWon_*`, `ctWon_*`: plurals; add your forms. `botsCount_other`: `{{side}}` bots on each side.
- `step*`: four short progress steps. `stop` / `stopping`: button and busy label.
- `winsLabel`: accessible text for the win bar. `tWon_*` / `ctWon_*`: `{{pct}}%` is a percent.
- `madeFrom`: `{{minutes}}`, `{{bots}}`, `{{kills}}` numbers; `{{mode}}` a mode name.
- `endedEarly`: `{{why}}` is a reason from the system (may be English).
- `routesUsedHelp`, `deathsHelp`, `fightsHelp`, `stuckHelp`: tooltips; colors orange (T), blue
  (CT), purple (falls) must match the drawing.
- `kind_*`: tiny filter tags.
- `intro_*`: intros for other modes' maps (Zombie Escape, Deathrun, Base Builder, climb/Kreedz,
  Surf). `intro_surf`: "ridden, not walked" (surf maps are slid along ramps, so walk times mean
  nothing).
- `to`, `colT`, `colCT`, `difference`: table headers (narrow). `colSub`: "knife / {{rifle}}",
  `{{rifle}}` a gun name like AK-47.
- `ctSooner` / `tSooner`: "CTs 4 s sooner". `together`: "About the same". `cantReach`: a cell.
- `timesTitle`: hover text; `{{knife}}`, `{{rifle}}`, `{{slowest}}` seconds, `{{gun}}` a gun name,
  `{{length}}` units.
- `meet`: "CTs can meet them on the way: T {{t}} s, CT {{ct}} s".
- `speedsNote`: `{{knife}}`, `{{ak}}`, `{{m4}}` units a second. Keep AK-47, M4A1.
- `howWorkedOut`: `{{places}}` count, `{{grid}}` units; lists the moves the calculation allows.
- `differenceHelp`: explains why CTs should reach sites first on bomb maps; keep it clear.
- `mode`, `modeMadeFor`, `modeOthers`: a mode picker and its groups.
- `fullReport`, `fullReportTitle`: link to the Map simulator's report and its tooltip.
