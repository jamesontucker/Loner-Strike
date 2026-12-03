# In-game text (loner_en.txt)

What players read inside Counter-Strike 1.6 / Condition Zero: menus, chat lines, HUD text and
"toasts" (big centered announcements) from the Loner-Strike plugins. The file is an AMX Mod X
dictionary: `plugins/game/addons/amxmodx/data/lang/loner_<code>.txt`, sources in
`plugins/scripting/*.sma`. Read `docs/TRANSLATING.md` first.

## Format rules

- One line per key: `KEY = text`. Keys stay as they are. UTF-8 without a byte order mark,
  no comment lines, first line `[<code>]`.
- `%s` (text), `%d` (number), `%n` (a player's name, filled by the game from the player),
  `%.0f`, `%05.2f`, `%04.1f`, `%02d` (times and decimals): keep every one, **in the same
  order** as English. AMX Mod X fills them by position; you can't reorder them. If your
  grammar needs a different order, rephrase so the order still works.
  `%%` is a literal percent sign (`%d%%` = "40%").
- `^n` is a new line. Keep the line count of menu titles and HUD blocks the same if you can
  (more lines push the menu items down).
- Chat colors: `^1` normal (yellow-ish), `^3` team color (red/blue/grey), `^4` green. Keep
  them around the same words (a name, a command, a number) and always return to `^1`.
- Menu colors: `\y` yellow (titles), `\r` red (warnings, numbers), `\w` white (normal),
  `\d` grey (hints, disabled items). Keep them in front of the same words.
- `#KEY#` inside a value is not used in this file, but plugins pass other keys this way into
  `%s` (for example a rebel reason into `JB_REBEL`): those pieces are translated on their
  own key and dropped into the sentence, so they must fit grammatically there (see notes).
- The `PB_WELCOME_*` keys go into an HTML window (MOTD): `<b>`, `&middot;` are HTML. Keep them.

## Plurals

A line with a count has one key per plural form: the base key plus `_ZERO`, `_ONE`, `_FEW`,
`_MANY`, `_OTHER` (`PB_NEXT_MAP_VOTES_ONE`, `PB_NEXT_MAP_VOTES_OTHER`). English writes `_ONE`
and `_OTHER`; write the forms your language needs, by the CLDR rules: Ukrainian, Russian,
Polish `_ONE`, `_FEW`, `_MANY` (and `_OTHER`, for completeness), Latvian `_ZERO`, `_ONE`,
`_OTHER`, German, Spanish, Portuguese `_ONE`, `_OTHER`, Turkish and Chinese `_OTHER`. The
plugin picks the form for each player's language (`ls_pkey` in ls_lang.inc); a missing form
falls back to `_OTHER`. Keep `%d` in every form (Russian "one" also covers 21, 31...).
Plural keys now: `PB_NEXT_MAP_VOTES_*`, `PB_NEXT_MODE_VOTES_*`, `CP_TURRET_OUT_*`,
`CP_CREATURE_LEFT_*`, `EX_RESTART_IN_*`, `GC_MUTED_CHAT_MINS_*`, `GC_MUTED_VOICE_MINS_*`,
`GC_MUTED_BOTH_MINS_*`. (Other lines with "%d seconds" etc. are single keys still: word them so
they read well for any count, e.g. "%d s".)

## Size limits (bytes, not letters)

Latin letters are 1 byte, accented letters and Cyrillic 2, Chinese/Japanese/Korean 3.

| Where | Limit | Notes |
|---|---|---|
| Chat line | ~190 bytes total | includes the tag, e.g. `[Server] ` / `[Game Mode] `, and the names/numbers filled in. Longer text is cut off. |
| Toast (big announcement) | 128 bytes | LST_, BR_ toasts, after filling in |
| HUD line (gm_components) | 96 bytes per line, 2 lines | CP_ HUD hints |
| Menu | 512 bytes per page | title plus every item on the page; long items push the page over |
| Center print | ~128 bytes | short status lines (`CP_FOUND`, `CP_MK_UPGRADED`) |
| Reload note (GM_NOTE_*) | 128 bytes | stored in the server's language |

The English already near the edge: `EX_LONER_STRIKE_YOUR_LINK`, `EX_LINK_CONSOLE`,
`LST_LAST_STAND_HOLD_THE_2`, `CP_SQUADS_OF_SAY_SQUAD`, `BR_HEALING_ITEMS_SLOT_F`,
`GM_NAV_TITLE_MISSING`. Translate these short; drop filler words rather than meaning.

## Never translate

- Chat commands players type: `/rtv`, `/gm`, `/ready`, `/notready`, `/start`, `/pause`,
  `/unpause`, `/score`, `/w`, `/menu`, `/lr`, `/jb`, `/guns`, `/noclip`, `/god`, `/respawn`,
  `/save`, `/tp`, `/vip`, `/donate`, `/report`, `/link`, `/squad`, `/heal`, `/gear`,
  `/gearlist`, `/shop`, `/vote`, `/br`, `rtv`, `rtm`, `+hook`.
- Cvars and console commands (`bot_nav_analyze`), map names and prefixes (`de_`, `cs_`,
  `as_`, `es_`), Loner-Strike, Counter-Strike, Condition Zero, Discord, Steam, SteamID, AMX Mod X.
- Keys F3, F4, B, E, F, M, Space, ~ and "USE" (the game's use key: translate "USE" only if
  your language's CS keyboard settings call it something else).
- Weapon names as the game's buy menu shows them (AK-47, M4A1, AWP, Desert Eagle/Deagle,
  Scout, MP5, P90, SG-552, AUG, G3SG1, M249, USP, TMP): keep them unless your community
  really says otherwise. Descriptive words around them ("Auto shotgun", "Dual Elites",
  "Grenade pack") translate.
- `MR%d` (match format "max rounds", e.g. MR15), `LIVE`, `gl hf`, `gg`: CS slang, usually kept.
- Bot names, the shopkeeper names Barney and G-Man (Half-Life characters).

## Terms

- **round**: one CS round (buy, fight, someone wins). **freeze time**: the seconds at round
  start when nobody can move. **buy time**: how long the buy menu works.
- **Terrorists / T**, **Counter-Terrorists / CT**: the two teams; use what your CS community
  says (often T and CT stay). **spec / spectator**: watching, not playing.
- **bomb / C4, plant, defuse, defuse kit**; **hostage rescue**; **VIP** (the as_ mode's VIP,
  and in gm_vip a server supporter with perks: two meanings, see VP_).
- **spawn / respawn**: where/when you appear (again). **spawn protection**: can't be hurt
  briefly after spawning.
- **frag/kill**, **headshot**, **knife round** (a round with knives only that decides sides),
  **warmup**, **half-time**, **overtime**, **eco**.
- **bot navigation / nav**: the file that tells bots where they can walk on a map. "Learn
  this map" builds it (the game pauses a few minutes). **analyze**: finds hiding spots and
  approach routes. Keep "nav" if your players say it.
- **mode / game mode**: Deathmatch, GunGame, Zombie Plague, Jailbreak... Mode names are
  proper names; translate only descriptive ones ("Last Stand", "Battle Royale" usually stay).
- **preset**: a saved setup (mode + settings + bots) applied in one click.
- **rock the vote (RTV)**: players ask for an early map vote. **nominate**: suggest a map
  or mode for the next vote.
- **noclip**: flying through walls. **god mode**: can't be hurt. **slap / slay**: admin
  punishments (push with damage / kill).
- **Tour of Duty**: Condition Zero's single-player career missions (official CZ name; use
  the localized CZ name if one exists in your language).
- **wave**: one attack of creatures in Last Stand/survival modes. **boss**, **swarm**,
  **hound pack**: wave types. **armory/shop**, **barricade**, **revive**, **down/out**
  (down = can be revived; out = gone until next wave).
- **zone / safe zone**: the shrinking circle in Battle Royale. **loot (up)**: grab gear.
  **squad**: a small team (duos, squads of 4). **crate**: a lootable box.
- **perk**, **Mk II / Mk III** (gun upgrade levels, keep the roman numerals), **rarity**
  (Common ... Legendary, the usual loot-game words in your language).

## By plugin / key prefix

### GM_ : Game Mode Menu (gamemodes.sma)

The admin/host menu (F3) and quick actions (F4) that switch modes, maps, bots and settings;
plus chat notices about bot map learning. Text goes to **menus** (`*_TITLE`, `GM_MAIN_*`,
`GM_MAPS_*`, `GM_NAV_*` items, `GM_SET_*`, `GM_PACT_*`, `GM_GIVE_*`, `GM_QUICK_*`,
`GM_ADMIN_*`, `GM_PRESET*`, `GM_CRASH_*`), **HUD** (`GM_HUD_*`), the rest is **chat** with the
tag `GM_PREFIX` ("Game Mode").

- Menu titles start with a breadcrumb: `\yGame Mode Menu \d> \yMaps`. Keep the `>` path
  short; menu pages are 512 bytes including all items.
- `GM_MAIN_TITLE`: mode name, map name. `GM_MAIN_BOTS`: bot count, difficulty word
  (`GM_DIFF_0..3`). `GM_MAIN_MAPS_BATCH`, `GM_NAV_STOP`, `GM_NAV_BATCH`: map counts.
- `GM_ON` / `GM_OFF`: dropped into `%s` of toggle items (`GM_PACT_GOD`, `GM_QUICK_NOCLIP`,
  `GM_QUICK_PEACE`): "God mode: On". Short words.
- `GM_DIFF_0..3`: bot difficulty; also fills `GM_AUTODIFF_UP/DOWN` ("Bots are now Hard") and
  the HUD summary.
- `GM_MAPCAT_*`: map category headings in the map menu; keep the prefixes in parentheses.
- `GM_LIST_ALL`, `GM_LIST_CAT`: the red `*` marks maps without bot nav; keep `\r*\d`.
- `GM_PLAYERS_ME`: your own name. `GM_TEAM_*_SHORT`, `GM_PLAYERS_TAG_BOT/DEAD` are tags added
  after a player's name in the player list (", bot", ", dead"): keep the leading comma style.
- `GM_PACT_TITLE`: player name, health, money. `GM_PACT_*` are actions on that player
  (verbs, menu items). `GM_PACT_BRING`: teleport that player to where I aim.
- `GM_GIVE_*`: weapon names (see Never translate).
- `GM_ADMIN_*`: links to standard AMX Mod X menus; match AMX Mod X's own translation
  if your language has one.
- `GM_HUD_SUMMARY*`: `%s%s%s` = mode name, a separator ("  -  " or nothing), preset name;
  then bot count and difficulty. Keep all three `%s` together at the start.
- `GM_HUD_LEARNING`: `%s` is one of `GM_LEARN_STEP_*` (lowercase phrase: "walking the map"),
  `%d%%` the percent done.
- `GM_HINT_*`: one chat line when joining; `%s` = mode name. `GM_HINT_CRASH`: map name.
- `GM_MAP_TOO_MANY_MODELS`: map, mode, models needed, engine limit.
- `GM_NOTE_*`: chat line after the map reloads, explaining why. `%s` = mode or map name;
  `GM_NOTE_SAFE_MODE`: "%s" is the name of the mode that crashed (written after the word
  "mode", so the sentence doesn't depend on the name's gender), then "Classic" (the fallback
  mode name, keep). `GM_NOTE_PLAIN` wraps the note (`%s.`). Max 128 bytes.
- `GM_DEMO_SAVED`: folder / file name. `GM_SET_NEXT_ROUND` etc.: `%s` = a setting name (GMS_).

### GMS_ : settings names and values (gamemodes.sma)

Setting labels in the Game Mode Menu (and the values you cycle through). Pairs:
`GMS_<CVAR>` = the setting name (menu item, short), `GMS_<CVAR>_V` = its values separated by
`|`.

- **Keep exactly the same number of `|`-separated values, in the same order.** If the count
  differs, the menu falls back to English for that setting.
- Values are short words shown after the name ("Freeze time: 6s"). Keep numbers, `$`, `s`
  (seconds), `min`, `x` as your language writes them (e.g. `5 s`), but don't change the
  values themselves.
- Mode prefixes: `WC3` Warcraft 3 mod (races, levels, ultimates), `ZP` Zombie Plague
  (Nemesis, Survivor, Sniper, Assassin are special-round names: usually kept), `HNS`
  Hide and Seek, `PBR`/`PBMOVES` Paintball, `KZ` Kreedz (climb maps; hook = grappling hook),
  `DEATHRUN`/`DR` Deathrun (one player springs traps on runners), `BB` Base Builder,
  `SJ` SoccerJam, `SH` Superhero mod, `GG` GunGame (one kill per gun level), `GMDM`
  Deathmatch, `LST` Last Stand (wave survival), `BR` Battle Royale, `MP`/`SV`/`BOT` standard
  CS and bot settings.
- `GMS_GM_BOTSTYLE_V`: bot lobby styles (Newbie lobby, Pub server, LAN party, Matchmaking,
  Veterans, Old-timers, "Locked In" = fully focused tryhards, Gods = perfect, Hackers =
  blatant cheaters). Translate as lobby types players recognize.
- `GMS_GM_HACK_*`: cheat names (wallhack, ESP, aimbot, triggerbot, spinbot, no recoil,
  backtrack, bhop script): use the words cheaters/players in your language use, often English.
  `GMS_GM_HACK_LEVEL_V`: Closet (hides it) | Mixed | Rage (obvious).
- `GMS_GM_MOOD_V` Toxic = rude lobby. "tilt" (`GMS_GM_HB_TILT`) = getting upset after losing.
- `GMS_MP_ROUNDTIME_V`, `GMS_MP_BUYTIME_V`: minutes:seconds; keep the colon format.
- `GMS_SV_GRAVITY_V`: "Scoutz & Knivez" is a mode/map name; keep it.
- `GMS_LST_SHOPKEEPER_V`, `GMS_LST_CREATURES_V`: "(next map)" = applies after a map change.

### GC_ : chat moderation and reports (gm_community.sma)

Mutes, word filter and `/report`. **Chat**, tag `GC_TAG` ("Server"). `GC_REPORT_HOW`: keep
`/report <name> <what happened>`; translate the words inside `<>` and the example's
"wallhacking" but keep "/report Bob". `GC_REPORT_ADMIN`: reporter, reported player, reason
(the reporter's own words).

### DM_ : Deathmatch gun menu (gm_deathmatch.sma)

Gun picker on respawn: **menu** (`DM_CHOOSE_*`, `DM_SAME_*`, `DM_MENU_*`) and chat.
`DM_SAME_AS_LAST`: primary gun + pistol names.

### RC_ : Race (gm_race.sma)

Racing laps and checkpoints on race courses. **Chat** (`RC_FINISHED`, `RC_WINS`,
standings `RC_STAND*`) and **HUD** (`RC_HUD*`).

- `RC_FINISHED`: name, place ("1st"), time. `RC_HUD_FINISHED`: place, time.
- `RC_PLACE`: how places are written. English leaves it `-` (meaning "use English 1st,
  2nd, 3rd"). Set it to your language's pattern with `%d`, e.g. `%d.` or `%d-й` (the checker
  doesn't compare one-character English values like this one).
- `RC_STAND`: position number, name, lap, checkpoint/total.

### SC_ : Scrim / match mode (gm_scrim.sma)

Competitive match flow: warmup with `/ready`, knife round for sides, live match with
half-time and overtime, captain pauses. **Chat** (tag `SC_TAG` "Match"), **HUD**
(`SC_HUD_*`) and a **menu** (`SC_VOTE_TITLE`, `SC_STAY_*`, `SC_SWITCH_*`: side vote after
the knife round).

- `SC_HOST` ("The host") fills `%s` as the one who did something: `SC_STARTED`,
  `SC_RESTARTED*`, `SC_STOPPED`, `SC_PAUSE_CALLED`, `SC_PAUSE_ENDED` ("%s started the match").
  Write it so it works as a sentence subject. A pause by the host has its own line,
  `SC_PAUSED_HOST`.
- `SC_KNIFE_WON_CT` / `_T`: the side that won the knife round. `SC_OVER_WIN_CAPTAIN` /
  `SC_HUD_OVER_WIN_CAPTAIN`: a team is named after its captain ("Team %s" = the captain's
  name); `_NUMBER`: a team without a captain, `%d` is 1 or 2. Then the score.
- `SC_ROUND`, `SC_OT_ROUND`, `SC_CTS_WIN`, `SC_TS_WIN`, `SC_ROUND_DRAWN`, `SC_HALFTIME`: the
  trailing `%s` is the score line (`SC_SCORE*`).
- `SC_GOING_LIVE`: rounds to win, then MR number. `SC_TIED`: overtime number, start money.
- `SC_PAUSED`: who, pauses left for their team, seconds until anyone may unpause.
- `SC_HUD_WARMUP_WAIT*`: `%s` = names of players not ready yet.

### VP_ : VIP / supporter perks (gm_vip.sma)

Here "VIP" is a server supporter (donor), not the as_ map VIP. Self-service commands
(`/noclip`, `/god`, `/respawn`, `/save` + `/tp`, `/donate`, `/vip`). **Chat**, tag `VP_TAG`.

- `VP_AB_*`: names of abilities dropped into `VP_ISN_T_AVAILABLE_TO` / `VP_IS_OFF_IN_THIS`
  ("%s isn't available to you"): sentence subjects.
- `VP_LIST_*`, `VP_MINE_*`: lowercase list items joined with commas into `VP_VIPS_GET` /
  `VP_YOU_CAN_USE`. `VP_LIST_MONEY`: amount per round. `VP_LIST_CHATTAG`: keep `[VIP]`.
- `VP_A_LONER_STRIKE_SUPPORTER`, `VP_JOINED`: player name (leading space before `%s` is on
  purpose, after the color code).
- `VP_SLOT_KEPT`: kick reason shown in the disconnect box.

### JB_ : Jailbreak (gm_jail.sma)

Prisoners (T) obey a warden (a CT guard) who gives orders; guards may only kill "rebels";
killing others is a "freekill"; the last prisoner gets a "last request" (LR) duel.
**Chat** (tag `JB_TAG`), **HUD** (`JB_HUD_*`), **menus** (`JB_WARDEN_MENU`, `JB_WM_*`,
`JB_LR_*`).

- Keep Jailbreak slang your community uses: warden, freeday (a day prisoners may do
  anything), freekill, rebel, LR/last request, "the ring".
- `%n` = a player's name (the game fills it from a player number).
- `JB_HOW_*` (picked at random by the game / took over from a bot / claimed with /w) fill
  `JB_WARDEN_IS` ("X is the warden (%s)").
- `JB_WHY_*` (lowercase reasons) fill `JB_REBEL` ("X is a rebel (%s)"). `JB_WHY_OUT_OF_LR`:
  the last prisoner won every last request the server allows, so they're a rebel now.
- `JB_ORDER_*` fill `JB_ORDER_BY` (warden name: order) and the HUD's "Order: %s".
  `JB_WM_*` are the same orders as menu items, worded as commands from the warden ("Follow
  me"). `JB_WM_CELLS_OPEN` is the greyed-out item when the cells are already open.
- `JB_DUEL_*`: duel weapons, fill `JB_LR_AGAINST` and `JB_LR_START`.
- `JB_FREEKILLED`: killer, victim, count, limit before demotion.
- `JB_HUD_OPEN/SHUT`: day text (`JB_HUD_DAY*`), warden name or `JB_HUD_NO_WARDEN` ("none"),
  order.
- `JB_YOU_ARE_WARDEN` is a HUD line: short.
- Round 3 (2026-12): "rebel" in chat became **kill on sight** (KOS): `JB_KOS` (X is kill on
  sight (reason)), `JB_OUT` (X is out of a game (reason): kill on sight), `JB_HUD_REBELS` ("KOS: names").
  The menu item `JB_WM_MARK` and `JB_RULES_1` still say rebel: same people.
- `JB_WARN` / `JB_WARN_HUD`: a warning before KOS, with a `JB_WHY_*` reason. `JB_ZONE_WARN_ARMORY/_CONTROL`:
  a prisoner in a restricted area; `JB_ZONE_HUD` takes `JB_ZONE_ARMORY` / `JB_ZONE_CONTROL` (nominative, after a colon).
- The warden's games (orders `JB_ORDER_SIMON/REDLIGHT/REACT/HIDE`, also menu items in `JB_GAMES_MENU`):
  `JB_SIMON_*` / `JB_PLAIN_*` / `JB_REACT_CROUCH/JUMP` are the warden's spoken calls, shown after his name
  (`JB_ORDER_BY`) and big on screen: short imperatives to all prisoners. In Simon Says only calls that start
  with the game's phrase count, so `JB_SIMON_*` must start with exactly the words of `JB_ORDER_SIMON` and the
  `JB_PLAIN_*` must not. `JB_GREEN` / `JB_RED`: big calls and a HUD suffix. `JB_GAME_OVER` (plural: game name,
  count out), `JB_GAME_NONE_OUT`: a game name as `%s`.
- New `JB_WHY_*` reasons (lowercase, after a name in brackets): armory, control room, vent, Simon Says
  mistakes, last to jump / stand / crouch, moved on red, last to the ring, didn't do it, found.
- Special days (`JB_MENU_SPECIAL`, `JB_SPECIAL_MENU`): warday (`JB_WARDAY`, big `JB_WARDAY_BIG`), hide and seek
  day (`JB_HNSDAY`, plural seconds); `JB_HUD_DAY_WARDAY/_HNS` replace `JB_HUD_DAY` that day.
- Plural keys (`_ONE/_FEW/_MANY/_OTHER`, `_ZERO` in lv): `JB_TAKEOVER`, `JB_FD_NO_ORDERS`, `JB_HIDE_START`,
  `JB_HIDE_EYES` (a center-print countdown), `JB_HNSDAY`, `JB_GAME_OVER`, `JB_HUD_GAME_OUT` (the HUD's "(%d out)"
  after the order).
- Duels (`JB_DUEL_*`, fill `JB_LR_AGAINST`, `JB_LR_START`, the HUD): shot for shot, gun toss, no-scope,
  dodgeball (HE grenades), Russian roulette, race. `JB_S4S_TURN`, `JB_RR_TURN`, `JB_RR_CLICK` ("%d of 6"),
  `JB_TOSS_WIN` (name, two distances in game units), `JB_RACE_GO` (a big call).

### EX_ : server extras (gm_extras.sma)

AFK and high-ping kicks, join/leave lines, vote kick/ban, scheduled restarts, and `/link`
(links a SteamID to the Loner-Strike Discord). **Chat** (tag `EX_TAG` "Server"),
**menus** (`EX_VOTE_*_TITLE`, `EX_VOTE_*_WHO`, `EX_YES/NO`), **kick reasons** (`EX_KICK_*`,
shown in the disconnect box), **console** (`EX_LINK_CONSOLE`), **HUD** (`EX_LINK_CODE_IN_THE`).

- `EX_LONER_STRIKE_*`: shown after a green `[Loner-Strike]` tag (`EX_LS_TAG`, keep that name); long lines are split
  over two chat lines, but keep them tight.
  `EX_LONER_STRIKE_YOUR_LINK`: the code twice. `EX_LONER_STRIKE_LINKING_NEEDS`: the player's
  SteamID as the server sees it.
- `EX_JOINED`: name, country. `EX_YOUR_PING_IS_HIGH`: ping, limit, warning n of m.
- `EX_THE_NEXT_VOTE_CAN`: minutes:seconds (`%d:%02d`).
- `EX_THE_VOTE_FAILED_OF`: yes votes, voters, needed, name.

### PB_ : public server votes and welcome (gm_pubserver.sma)

Rock the vote, nominations, end-of-map map and mode votes, and the welcome window.
**Chat** (tag `PB_TAG`), **menus** (`PB_NOMINATE_*`, `PB_VOTE_*`), **welcome window**
(`PB_WELCOME_*`, HTML).

- `PB_RTV_*`: start with the player's name already colored; the last `%s` is the word to
  say (`rtv` or `rtm`): never translate it.
- `PB_NEXT_MAP_VOTES_*`, `PB_NEXT_MODE_VOTES_*`: map or mode, then the vote count; plural
  keys (see Plurals at the top).
- `PB_NEXT_ON_WHEN_THIS`, `PB_SWITCHING_TO_ON_IN`: mode, then map.
- `PB_VOTE_KEEP_PLAYING`: current map. `PB_VOTE_THIS_MAP`: map name + "(this map)".
- `PB_WELCOME_NOW`: mode, map, player count. `PB_WELCOME_MODE_MENU`: mode name + "menu".
  The other `PB_WELCOME_*` are short lowercase descriptions beside a command in a table
  (`/rtv` = "vote for a new map"). `PB_WELCOME_MAP_WORD` is the word "map" used in a command
  hint. `PB_WELCOME_DEFAULT_NOTE`: the server's default message.

### BC_ : bot chat notices (gm_botchat.sma)

Chat lines: bots are still learning the map; result of a vote kick started by a bot
(name, yes votes, voters).

### LST_ (and LS_TAG): Last Stand (gm_laststand.sma)

Co-op survival: players (CT) and bots hold a base against waves of creatures, buy and repair
barricades, revive downed teammates. **Toasts** (big announcements, 128 bytes: wave starts,
overrun, power-ups), **chat** (tag `LS_TAG` "Server"), **HUD** (`LST_HUD_*`, `LST_TEAM_*`,
`LST_GATE*`), **shop menu** (`LST_ITEM_*`).

- `LST_PU_*`: power-up names; `LST_FULL_RESUPPLY` etc. end with `(%s)` = who picked it up.
- `LST_WHY` wraps one of `LST_WHY_*` (why the base fell); `LST_WHY_BARRICADES_FINE` and
  `LST_WHY_HAVE_3` are reasons an item can't be bought (lowercase, after a dash).
- `LST_ITEM_*` = item name, `LST_ITEM_*_D` = its short description (lowercase).
- `LST_HUD_WAVE_OF`: wave, total waves, creatures left. `LST_HUD_WAVE_BEST`: wave, left,
  best wave. `LST_TEAM_DOWN` / `LST_TEAM_OUT` / `LST_TEAM_MORE`: tiny tags beside teammates
  (keep 3-6 letters).
- `LST_GATE_COMPASS`: compass direction (`CP_COMPASS_*`, your letters) + "gate" ("N gate"). `LST_GATE_REBUILDING`: percent.
- `LST_GREET`, `LST_GREET_GMAN`: the shopkeeper's line (G-Man speaks with pauses "...":
  keep that style).

### BR_ : Battle Royale (gm_battleroyale.sma)

Last one standing: loot crates, a shrinking zone, solo or squads. **Toasts** (`BR_BATTLE_
ROYALE_LOOT_UP`, `BR_FIGHT_LEFT`, `BR_WINNER*`, `BR_YOU_PLACED`), **chat** (tag `LS_TAG`),
**HUD** (`BR_HUD_*`), **kill feed** (`BR_FEED_*`).

- `BR_DIR_*` fill `BR_SUPPLY_DROP_COMING_DOWN` ("%d m %s": meters, direction).
- `BR_YOU_RE_IN_S`: squad leader's name. `BR_WINNER_SQUAD`: a player's name + "'s squad".
- `BR_FEED_KNOCKED`: attacker, victim ("knocked down" = downed, can still be revived).

### ZE_ : Zombie Escape (gm_ze.sma)

`ZE_INFECTION_IN`: countdown before the first zombie is picked (HUD/center, short).

### CP_ : shared mode components (gm_components.sma)

Building blocks that Game Mode Studio modes use: capture points, the zone, extraction,
crates and gear, healing items, classes, squads, shop, perks, gun upgrades, traps, mystery
box, turrets, meetings/vote-outs (a social-deduction mode), keepers (shopkeeper NPCs).
Mostly **HUD** (96 bytes a line, two lines), **center prints**, **toasts**, **menus**
(`CP_CHOOSE_A_CLASS`, `CP_VOTE_WHO_GOES`, `CP_SHOP_*`, squad menu, gear panel) and some
**chat** (tag `CP_TAG` "Squads").

- `CP_POINT_*`, `CP_TAKING_POINT`, `CP_YOUR_TEAM_CAN_T`: `%s` right after "Point" is the
  point's label **with its own leading space** (" A") or empty. Write it so "Point" + optional
  " A" works; keep `%s` glued to the word.
- `CP_TOOK_POINT`, `CP_T_TOOK_POINT`, `CP_CT_TOOK_POINT`: point label without a space.
- `CP_DIR_*`, `CP_COMPASS_*` fill "%d m %s" lines (`CP_OUTSIDE_THE_ZONE_M`,
  `CP_SAFE_ZONE_M`, `CP_NEXT_ZONE_M`, `CP_CREATURE_LEFT_*`). `CP_DIR_*` and `BR_DIR_*` are the
  same four directions ("ahead of you").
- `CP_YOU_RE_NEXT_SPAWN`, `CP_YOU_RE`: `%s` is a class name ("You're Medic from your next
  spawn"), not a distance.
  Compass letters are 1-2 characters; use your language's abbreviations.
- `CP_DANGER`: `%s` is a word set by the mode maker (often English, from the mode file).
- `CP_FOUND`: a list of item names. `CP_CRATE_OF`: dead player's name.
- `CP_RARITY_1..5`: loot rarity names; `CP_RARITY_TAG_*`: one-letter version of each.
- `CP_PK_*`: perk name; `_D`: effect (keep `+50%` etc.; note `%` here is literal text
  because the line isn't formatted with numbers); `_T`: 2-3 letter tag on the HUD.
- `CP_WHY_*`: lowercase reasons something can't be bought, shown after the price.
- `CP_PERK_2`: machine name, perk, price, reason. `CP_BENCH_HUD`: Mk level, price, reason.
  `CP_TRAP_HUD`: trap name, price, seconds. `CP_MK_UPGRADED`: gun name, "II"/"III".
  `CP_MK_SUPER`: gun name, special name, rounds.
- `CP_LABEL_CLOSED*`: `%s` = a shop's own label set by the mode maker.
- `CP_HEAL_*`: healing item names; `CP_HEAL_DESC_*` effect; `CP_X_F_OR_SAY`,
  `CP_HEAL_PICKED*`: item, count. `CP_X_F_S_CLICK`, `CP_HEAL_MENU_ITEM`: item, count,
  description, seconds to use (`%.0f`).
- `CP_LAP_F`: lap, minutes, seconds (`%05.2f`); `CP_CHECKPOINT_F`: checkpoint/total,
  minutes:seconds (`%04.1f`). Keep the formats.
- `CP_TURRET_OUT_*`, `CP_CREATURE_LEFT_*`: plural keys (see Plurals at the top).
- `CP_FEED_KILL`: killer, weapon, victim, players left.
- `CP_LOBBY_*`, `CP_SQUAD_*`: squad lobby before a game; `%s` = squad join code (keep
  `/squad %s`).
- `CP_KEEPER_BARNEY_*`, `CP_KEEPER_GMAN_*`: one-liners from shopkeepers Barney (friendly
  security guard) and G-Man (slow, with pauses). `CP_NPC_STRANGER`: name for an unnamed NPC.
- `CP_PRESS_E_TO_TALK`, `CP_PRESS_E_TO_USE`, `CP_HOLD_USE_*`: key hints, keep the key.
- `CP_MEETING*`, `CP_VOTED_OUT`, `CP_NOBODY_VOTED_OUT`, `CP_SKIP`: a social-deduction
  meeting where players vote someone out.
