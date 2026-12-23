# practice: Practice

Play > Practice. A training page: pick a drill (grenade lineups, prefire, retakes, aim and
deathmatch warmup, executes), a map and a spot; it starts the player's game with practice
tools (grenade path preview, rethrow, noclip, bots standing where real teams stood). A
**Review** tab shows sessions, weekly trends and "what to practice next"; **Build a drill**
lets players place spots in game and save their own drills or get them from Community. The
reader is a CS player who wants to get better: write like a training app or a pro's guide,
in CS slang.

## Terms

- **drill**: one practice exercise/kind. **session**: one practice run with its numbers.
- **lineup**: a grenade throw from an exact spot that lands in an exact place (smoke lineup).
  Not a team lineup, and not the creature "wave lineup": use your players' grenade word
  (many keep "lineup"; de glossary's „Aufstellung“ is the creature sense, don't use it here).
- **prefire**: shooting at a common angle before seeing the enemy. **retake**: winning a site
  back after the bomb is planted. **execute**: a team's planned site take. **dry run**: the
  other side stands still. **sparring side**: the bot team you practice against. Keep the
  words your players use (most keep prefire, retake, execute).
- **rethrow**, **flash check** (whether your flash blinds), **path preview**, **noclip** (fly
  through walls; console word, usually kept).
- **era / era demos**: the 2008-09 pro scene; bot spots and lineups come from real pro demos
  of that time. "era CTs" = pro CTs of that era.
- **book / your book**: the player's Playbook in Tactics (match `tactics`). **plan**: as there.
- **tap / burst / spray**: firing one bullet, a few, or holding the trigger; **headshot (HS)**,
  **kills a minute**, **reaction**: keep CS terms.
- **off-night** (Career): a practice session that counts as training for the player's Career
  clan, for a small form boost. Match `career`/`coop`.
- **DM**: deathmatch. **F3**: opens the drill's menu in game; keep F3.
- Keep untranslated: `/savethrow`, `.place_bot`, `.place_spawn`, `.place_plant`,
  userconfig.cfg, key names in `jump.placeholder` (v, mouse4, kp_enter: game bind names).

## Keys

- `modes.*.name` / `.line`: drill cards: name and one line. `kind.*`, `source.*`: short tags.
- `live.*`: buttons while practice runs (Rethrow, Back to the spot, Previous, Next, Reset,
  Noclip, End the drill): tight.
- `drills.siteA` / `siteB`: the letters A and B (bomb sites): keep.
- `lineups.how.*`: throw kinds (Stand / Crouch / Jump / Run throw); `lineups.throwGroup.*`
  group headings. `lineups.breaksNote` / `opensNote` / `shutNote`: the drill breaks a
  window or opens/shuts a door the lineup needs.
- `record`, `recordBest`: "{{landed}} of {{tries}} landed"; `recordBestTip` explains units.
- `review.*` table headers (Week of, Sessions, Active min, Head %, Landed %): tight columns.
  `review.stat.*`: lowercase labels after a number.
- `review.mistake.*`: coaching tips with numbers; keep the direct coaching tone
  ("Go in sooner.", "In 1.6, stop before you shoot."). `{{id}}` is a lineup number.
- `review.offnight*`: `{{clan}}` a clan name, `{{what}}` is `offnightAim`/`offnightUtility`.
- `jump.*`: binding a jump-throw key in the player's config; `{{key}}` is a bind name.
- `build.placed`: `{{bots}}`, `{{spawns}}`, `{{plants}}` are the `build.*_one/_other` phrases.
- `build.namePlaceholder` "Long A, my way": an example drill name; use a local-sounding one.
- `last`: `{{kind}}` a drill kind, `{{when}}` a relative time.
