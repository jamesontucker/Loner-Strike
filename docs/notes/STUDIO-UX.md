# Weapon Studio and Class Studio: UI/UX audit (2026-12-06, branch studio-ux)

Looked at as a CS 1.6 player who never modded anything, and as a server admin, at 1440, 1024 and
390 px. S1 stops people or loses their work, S2 makes them guess, S3 is polish. "Done" says what
changed; what's left is at the end.

## Tasks walked (before)

| Task | Steps | Where it goes wrong |
|---|---|---|
| A first gun from a stock one | 6+ | No stock gun to copy: only invented examples, in a dropdown under the list called "New from…". The name asked for is the file name; the new gun still shows the example's name. 14 sections follow, most open. |
| A rocket launcher | 8+ | "Projectile and effect" is folded by default, so the one thing needed is hidden, with two more sections ("Projectile physics", "Effects") further down. |
| A medkit | 3 | Fine from the example; nothing says how players get one. |
| A fast class with a double jump | 9 | "Add a behavior" starts as Knockback; double jump is one of 30 words; its numbers say "default" with no number or unit; the key has to be changed to "Jump in the air" by hand or it does nothing sensible. |
| A tank only CTs can pick | 3 | Team, Side and Jailbreak role sit together and look like the same question three times. |
| A class with a custom weapon | 2 | Fine. |
| Turn a class on in a mode | 5 | Nothing on the Classes tab says it's needed. Modes tab has its own Save. |
| Try it in the game | 3-5 | Below the 3D view, often off screen; a gray button and one reason at a time. |
| Send to a server | 3 | Works; "Save first" is only in a tooltip. |
| Why doesn't it show up? | - | No answer anywhere: unsaved, in no mode, map not changed and plugin missing all look the same. |

## Findings

| # | Sev | Finding | Done |
|---|---|---|---|
| 1 | S1 | The 3D model view reloads once a second, forever, after another weapon's model opens. Cause: the view is taken down while the next model is looked up; React Three Fiber drops the old view's WebGL context half a second later; the context-lost listener answered that by making a new view, which dropped the last one... | yes |
| 2 | S1 | The angle is lost on every edit, resize, tab, item and recovery. | yes |
| 3 | S1 | Chart labels black on dark green (Weapon Studio): `.ws-grid` is the page layout and the chart grid line, so the whole page inherited a dark stroke and every SVG letter was outlined with it. | yes |
| 4 | S1 | A class does nothing until a mode offers it, and nothing says so. | yes |
| 5 | S1 | A Game Mode Studio mode's class or weapon list set on the Modes tab is deleted when the mode is next built: the build writes its graph's own list, and the Modes tab only wrote the file. | yes (the tab writes the graph's list too) |
| 6 | S2 | Where to start: one dropdown under the list; the empty page points at it in words. | yes |
| 7 | S2 | Class Studio doesn't say what a class is or that it works in any mode; Zombie Plague and Jailbreak settings are among the first things asked. | yes |
| 8 | S2 | One very long form, all of it open; what most people want isn't first. | yes |
| 9 | S2 | Abilities are lists of "behaviors" with bare numbers. | yes (presets; the real default and unit in each box) |
| 10 | S2 | The name asked for when making one is the file name, and the copy keeps the example's shown name (two "Scout"s). | yes |
| 11 | S2 | First shot in the range stutters. | yes |
| 12 | S2 | Jargon: "Stands on", "the base's", "View / Player / World model", "Passive triggers", "Use the team's model", "the team's own", "Its model". | yes |
| 13 | S2 | "Modes" wants mode ids typed by hand. | yes (picked from the list) |
| 14 | S2 | Class Studio's T/CT switch over the preview shows for classes that look the same on both teams. | yes |
| 15 | S3 | Placeholders, switched-off buttons and quiet chart marks under AA contrast. | yes |
| 16 | S3 | Chart letters under 12 px on screen. | yes |
| 17 | S2 | Chain lightning hurts everyone but draws one link (game and range): hit effects used up the shot's effect room. | yes |

## Left

- Creature Studio keeps its own "New from a template…" list and "Try it" block: its specs need the
  app's server, which can't be built on this Mac, so a change there couldn't be checked. It does get
  the 3D fixes (the same view).
- The Modes tabs save on their own, beside the studios' save bar.
- The other languages' texts for these two studios aren't written yet (English only until 1.2.0).

## Check in the game (studio-ux)

1. Chain lightning at four bots standing near each other: a beam from each to the next, with hit
   effects on; nothing about skipped beams in the log at a normal rate of fire.
2. A shotgun and a ricochet weapon with a trail effect; a cluster grenade with impact effects; a
   flame cone: each draws its trails and the server log stays quiet.
3. A mode made in Game Mode Studio: turn a class on from Class Studio, build the mode again, the
   class is still offered.

## Round two (2026-12-07, branch ui-120): Weapon Studio and the shared parts

The three-step strip is one line (the name, where it's on, the one thing to do next); the range and the
charts are tabs; labels and controls share a line; what was typed as a path is picked. Class Studio's
pages are redesigned on class-ux; StudioHead, useHead, Popover, FilePick and PreviewBoundary are for it too.

### What each setting changes in the preview

`tests/range-fields.spec.ts` changes each one and checks the range comes out different. "Live" is at
once, with the camera kept; after a moment the range plays the change by itself (no sound).

| Setting | What's seen | Before | Now |
|---|---|---|---|
| Kind, Works like, fire mode and pace (auto base) | the gun in hand, its sounds, kick | after the server's check | live (pickBase, the app's own rule) |
| In your hands / others' hands | first person / side view; Model tab | the gun vanished while loading | live, the last one stays up meanwhile |
| On the ground | Model tab | not shown | shown |
| Sounds | heard when fired or reloaded | yes | yes; the pickers play them |
| Damage, headshot, distance, reach | hits and numbers | headshot only by luck | Aim: Head |
| Clip, spare ammo, reload time | an ammo counter; it runs dry and reloads | nothing | live |
| Time between shots, fire mode, burst | pace | clicks ignored the pace | kept |
| Recoil, zoom | the view | yes | yes |
| Spread, cone, pattern, pellets, stance | where shots land | only in the dots | a circle at the target, the cone from the side; the shooter runs, jumps, ducks |
| Walk speed | stride and sway while Moving | nothing | live |
| Shoots, speed, drop, model, blast, effect | the shot | yes | yes |
| Projectile physics | the flight | yes | yes; bounces and sticking are labeled |
| Ricochet, chain, cone, heal | the bullets | yes | yes |
| Wall pass | said (the range's wall is too thick) | said | said |
| Effects, each kind and number | drawn | yes | yes |
| Powers, each kind and number | done or said | double jump, climb and aura not for weapons; "for you" powers shown wrong in the form | done or said |
| Item: how used, powers, sound | picked up and used | yes | yes |
| Class: speed, jump, gravity, abilities, reactions | Run, Jump, their buttons | yes | yes, by themselves after an edit |
| Class: health, armor, helmet, knockback | Get shot, beside a stock player | nothing | live |
| Class: first weapon | in its hands | nothing | live (stock guns) |
| Price, who may buy, modes, limits, bots, names | can't be seen | - | - |

### Where one setting overrides another

Said under the setting (`weapons/pairs.ts`): bounces before sticking, a fuse and hits, lifetime shorter
than the fuse or the return, remote and zoom or alt-fire powers, mines with a fuse, piercing before
sticking, orbiting over everything else, flame cones over bullets.

### The weapon icon (`hud`)

It works: a .spr of at least 170 x 45; the app writes sprites/weapon_lsw_<name>.txt pointing at its top
left corner for the plain and the picked icon, the plugin sends both files and renames the HUD entry.
Make sprite started at 64 x 64, which is too small: it starts at 176 x 48 there now (its sizes go by 8).

### Left

- A knockback power on a bullet pushes from where it hit: above the middle, that's mostly down, so its
  Up does little (plugin, as it was).
- A weapon's name may be 24 letters, its logic graph's id has room for 20 of them: two that start alike
  now get told (they silently shared one).
- Building a mode's graph still deletes hand-written lists (round one's note).

### Check in the game

4. A weapon icon made with Make sprite: shown when switching weapons, at 640 x 480 and at a large
   resolution (the 25th anniversary client), plain and picked.
5. A custom weapon of each kind with Works like on Automatic is built on the gun the studio shows.

## Round 3: the test range's controls (December 2026)

- **View menu** (`range/ViewMenu.tsx`, `layers.ts`): each thing drawn over the range is a layer, on or
  off, remembered for each studio on this computer. Only layers with something to show are listed.
  A hidden layer isn't made. Words like "Bounce 2" start off in Weapon Studio.
- **Measurements** (`range/measure.ts`): the numbers come from playing the shot or power through the
  range's own simulation once, unseen. Focusing a setting that has one shows it meanwhile.
- **Fire is a trigger**: held, an automatic fires till dry; let go, it stops. A quick click is a short
  spray. The other fire modes fire once a press. A ring shows the wait on slow weapons and reloads.
- **Target**: Auto says what it does. Anything else is exactly what the target does. The "?" lists what
  is the game's rule, what's close to it and what's set up for show, with switches for the last.
- **Distances** 1, 5, 15, 30 and 60 m. 1 m is 40 units between two players' middles (they're 32 wide).
- **No restyling at a shot**: the app's `:has()` styles restyle the whole page when an element or text
  is added to it or taken away. Over the range, elements are kept and hidden, and text is changed in
  place.
- **A weapon is off in a mode until it's added.** Sending to a server can add it to the same modes there
  (`common/SendModes.tsx`, `tools/modelists.rs`).
- **Nothing is kept until Save**, the modes included, as in Class Studio: "(once you save)" beside what isn't
  saved, one Undo and one recovery copy (`Weapons.tsx` `edits`), and Save and share / Save and send.
- **The View menu says what only the studio draws** ("Shown here, not in the game"); its words over the
  picture have a dashed edge.
