# Class Studio: the page's design (2026-12-07, branch class-ux)

The page was called a mess twice (STUDIO-UX.md was the first repair). This is the rethink: what
people come to do, what got in the way, the layouts tried, and how the page is put together now.

## What people come to do

| Job | What got in the way before |
|---|---|
| Make a class (fast, double jumps) and play it | Seven things with a claim to be next: page tabs, a three-step strip, preview tabs, play buttons, a long form, Save, New. Saving, turning it on and starting the game were three errands in three places, in one right order. |
| Make it theirs: a name, a look | The look was a file path in a dropdown (`player/arctic/arctic.mdl`). |
| Make it tough, quick, high-jumping | Numbers ("1.15×") with a note each; the comparison was on another tab. |
| Give it powers | "Behaviors", "triggers", a box per raw number. |
| Give it a gun, also a custom one | A dropdown per weapon. |
| Say who may pick it, and in which modes | Team in one section, modes on another page, limits in two more; nothing summed up. |
| "Why can't my friend pick it?" | Six possible reasons, in six places. |

## Layouts tried (static mock-ups)

1. **Character creator.** Cards on the left, the class tall in the middle, its steps as tabs on the right.
2. **Stage on top.** The class across the page, a strip of faces on it, tabs and settings underneath.
   A standing figure in a wide, low picture is small, and the settings start below the fold at 680 px.
3. **Character sheet.** The figure in the middle with stats, weapons and abilities as boxes around it,
   each with "Edit". Everything open at once is the old page's problem again, and each edit is a popup over
   the thing being edited.

The first was built: a standing figure is tall, so is its column; only one step's settings are
on screen; and it folds well (three columns, two with the cards behind a button, one).

## How it works now

- **One class at a time, one step at a time**: Look, Stats, Weapons, Abilities, Who can pick it (`tabs.ts`
  says which field is where). Each holds its few settings; the rest is under More in the same tab, which
  says what's inside and opens by itself on something to fix.
- **The picture never leaves** (`ClassStage`) and shows what the tab is about: the look by itself, speed and
  jump beside a normal player, the gun in its hands, abilities played, the menu players will see.
- **Play it** is the one main button (`Classes.tsx` `play`). It does whatever's left: saves, asks for the mode and
  turns the class on there, starts the game, or makes you the class in the running one. With unsaved
  changes Save (the app's own bar) is the main button instead.
- **Nothing is kept until Save**, the modes included: a class added to a mode, a mode's list, who can pick
  it. The page says "(once you save)" beside it, one Undo and one recovery copy cover all of it
  (`Classes.tsx` `edits`), and a mode takes classes that aren't saved yet. What has to save first says so on
  its button: Save and play, Save and share, Save and send. The one thing that's done at once is Make my copy
  of an installed class (the app makes the copy).
- **What the picture adds is said to be the studio's**: the View menu lists it under "Shown here, not in
  the game", words over heads have a dashed edge, and an ability the game draws nothing for says so. The
  game itself draws: the glow on someone frozen (blue), burning (orange), poisoned (green), marked or slowed (pale blue), going
  see-through, a grapple's rope, a blast, a scream's shaking screen (its victims'), and an ability's own
  effects. Nothing for speed, heal, aura, shield, power, armor, ammo or gravity.
- **Add to modes…** (beside the name, as in Weapon Studio: common/ModesSheet) puts a class in modes. A mode's whole list and how it hands
  classes out is the studio's Modes tab (`ModesTab`), also opened from the mode's Change or More.
- **A new class needs no dialog**: it's there at once with its name selected. Until it's first saved, its
  name in files follows the one typed.
- **Words**: player, look, ability, mode. Not: behavior, trigger, factor, stock, model file, offer.

## Parts

`Classes.tsx` (state, saving, playing), `ClassList` (cards), `ClassStage` + `ClassRangeView` (the picture, on
`range/`), `Editor` and the five tabs, `parts.tsx` (Slide, More, Block, Gallery), `powers.tsx` (an ability's icon
and plain sliders), `portraits.tsx` (pictures of player models, drawn once each), `ModesTab` (the Modes tab, shared with Weapon Studio: common/ModesPage), `PlaySheet`.

`range/` got one addition: `Setup.alone` (no normal player beside the class, the camera closer).
The class's own cameras are in `range/` too: `shotOf` (sim.ts) plays what was pressed through once, unseen,
to find everywhere anyone gets to and what kind of thing it is; `RangeStage.aim` fits all of that in the
picture from where it's seen best, gets there before it starts (0.4 s), stays still, and goes back. A view
turned by hand is left alone. What's done to someone is said over their head (`Actor.tag`).

## What fresh testers stumbled on

Three rounds, a new tester each time with no explanation, then the owner.

| Stumble | Now |
|---|---|
| "Everyone can pick it" over a mode that still said CTs only: two settings for one question (all three rounds) | The line says what's true in each mode; the checklist has one "Let everyone" for all of it; choosing who can pick it also lifts a mode's own team limit when it's saved |
| Some things saved by themselves, others didn't (rounds two to four) | Everything waits for Save |
| Giving out at random, found only by luck under "Settings" | "Change", beside "Players pick it from a menu"; that choice is first in the sheet |
| A second, giant medic in the picture; a health bar belonging to nobody | Nobody but the class unless an ability being played needs them; everyone starts fresh each time |
| Share and Send refused until saved | They save first |
| New class hidden in a menu at 1280 px | The cards stay down to 940 px of room; "+ New" beside the class's button below that |
| Two Ninjas after copying an installed one | The copy is "My Ninja", its name selected |
| An added custom gun wasn't in its hands | The last gun given is |
| Chill did nothing to see (the owner): the enemy was at the picture's edge, only its speed changed, and a Counter-Strike model's walk holds its arms straight out | Both in the picture; it runs, then slows, with "Slowed to 40%" over its head and the game's own pale glow |
| A dash too fast to follow with the camera moving (the owner) | A still camera with the whole way in it, marked with a dotted line; a view to choose; slow motion |
| Build your own was named after its first power (the owner) | "My ability", name first and selected |
