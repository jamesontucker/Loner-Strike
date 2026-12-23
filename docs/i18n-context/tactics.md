# tactics: Tactics

Tools > Map extras > Tactics. A whiteboard on a map's radar where players draw plans for the
bots: groups of bots, the stops each group walks to, where they wait, what grenade they throw
and what happens after the plant. A **Playbook** tab says which plan runs in which round
(pistol, after a loss, last round of the half), and **Saved throws** lists grenade lineups the
player saved in game. Bots carry the plans out; players can call a plan by saying its name in
chat. The reader is a CS player who knows how teams play; write like a coach or a clan's
strat doc, in your players' CS slang.

## Terms

- **plan** (a "strat"): what a team does in a round. Use your players' word (many say
  "strat", "taktika"). **Playbook**: the set of plans per side.
- **group**: some of the team moving together. **stop**: a point on the plan's route.
  **spot**: a place to hold after the plant.
- **site** (A / B bomb site), **T spawn**, **CT spawn**, **mid**, **rotate**, **stack**,
  **retake**, **execute**, **split**, **fake**, **rush**, **eco**, **anti-eco**, **force buy**
  ("Buy anyway"), **save**, **pistol round**, **trade (kills)**, **flank**, **lurk**: CS
  slang. Keep the words your players use (most keep rush, eco, fake, retake, stack).
- Roles (`kinds.*`): AWPer, Entry fragger, Support, Lurker, Anchor, Rotator, Caller, Bomb
  carrier: CS team roles; many languages keep the English.
- Grenades: Flash, Smoke, HE grenade (`nades.*`), and "flash out", "smoke out", "nade out"
  (`log.*`): what players shout; use your players' callouts.
- **nav**: the map's bot navigation file. **map doctor**: the tool that teaches bots a map
  (match `doctor`). **Callouts**: place names on the map (feature name, see feature-names.md).
  **Map simulator**: bots play test matches (match `health`).
- Keep untranslated: `/savethrow`, map names, 2-1-2 and 3-2 (setup notation).

## Keys

- `tabs.*` (Plans, Playbook, Saved throws): tabs.
- `templates.*.name` / `.text`: ready-made plan types and a one-line description. The name
  becomes the plan's name, which players say in chat to call it: keep it short and typeable.
- `groups.*`: default group names given by the templates (the key is the English name, with
  spaces in some). The name is saved in the plan; keep short (Rush, Entry, AWP, Mid...).
- `near.*`, `somewhere`: names for an unnamed stop, from what it's near.
- `acts.*` (Keep going, Wait for all, Hold here, Go in): what the group does at a stop.
- `waits.*`, `ends.*` ("Go early on: seeing an enemy / a kill / a smoke landing"), `faces.*`
  (Look: compass directions on the radar, north = up), `floors.*` (which floor on multi-level
  maps).
- `extrasBy.*`, `pris.*`, `buys.*`, `guns.*`, `jobs.*`, `often.*`: dropdown options; keep them
  short. `often.never` "Only when asked" = only when a player calls it.
- `*Info` keys: tooltips, full sentences.
- `modesInfo`: lists how T/CT map to sides in special modes; keep mode names as the glossary
  has them (Hide and Seek, Jailbreak, Base Builder, Last Stand, Zombie Plague, Battle Royale).
- `book.slot.*` / `book.info.*`: round types for the playbook. `book.order` / `book.mix`: how
  gun rounds cycle plans.
- `throws.how.*`: lowercase adverbs (crouching, jumping, running) in a throw's line.
- `throws.step1-3`: a how-to; `/savethrow mid smoke` is a chat example: translate the
  example name ("mid smoke") into what your players would type, keep `/savethrow`.
- `placing`: `{{group}}` is a group name; "Esc" a key name.
- `record_*`: "Won {{won}} of {{count}} rounds so far."
- `skipped_*`, `newer`: file-read warnings; plain and calm.
- `builtin.*`: the read-only "Built in" list on the Plans tab: the playbooks that ship with Loner-Strike for a
  map (era playbooks from real teams), in a Pro and a Main version (Main = Career's Main division word). "Bot
  style" and "Bots use tactics" are setting names: use the locale's own words for them; the style names in
  `playsNone` are the Bot style names (games.json `botStyle`). `{{side}}` is T or CT. `copy` parallels
  `shared.add` ("Add to my plans").
- `builtin.replaceLabel`, `replaceSides`, `replaceBoth`: a per-map choice, the label over a dropdown and its two
  options ("Your plans replace: Just the sides you made plans for / Both sides"): the label can read as a lead-in
  to the options. `builtin.side.*`: one side's status, joined as "T: your plans play · CT: built-in plays";
  keep them short. `offOwnSide`, `offBoth`: the Built in list's status line, like `offStyle`.
