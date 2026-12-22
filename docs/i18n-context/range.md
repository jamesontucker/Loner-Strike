# range: the test range (Weapon Studio, Class Studio)

The 3D test range inside Weapon Studio and Class Studio: a small scene where a weapon is fired
at a player-sized target, or a class runs, jumps and uses its abilities beside a normal
player. Buttons fire, reload, use items and abilities; captions say what happened in plain
words ("Killed in one hit."), with measurements drawn in the scene. It's a preview, so it says
which parts are the game's exact rules and which are only shown for the picture. Short,
factual, like a game's training-room HUD.

## Terms

- **stock player**: a normal CS player (100 health), for comparison.
- **projectile**, **blast radius**, **clip**, **spare ammo**, **spread**, **recoil / kick**,
  **point blank**, **slow motion**, **first person**: use your players' game words.
- **Telefrag**: killing someone by teleporting into them; gamer word, often kept.
- **units**: Half-Life distance units; **m**: meters. Keep both symbols.
- Power names (freeze, slow, burn, poison, heal, lifesteal, shield, jetpack...) come from
  `weapons` `bh.*`: use the same words.

## Keys

- `doIt`, `fire`, `alt`, `reloadKey`, `held`, `pickup`, `use`, `replay`, `slow`, `reset`:
  buttons in a toolbar: tight.
- `note.did.*`: shown as "<power name>: <this text>", e.g. "Freeze: can't move for 2 s." The
  power name (`weapons:bh.*`) comes first, so write a lowercase fragment that reads after a
  colon. Subjects vary: "you're there now" (the shooter), "they're pushed away" (the target),
  "reeled in" (whoever it hits).
- `note.*` (others): full one-line captions.
- `said.*`: tiny words floating over a projectile or player in 3D ("bounce 2", "sticks",
  "armed"): very short, lowercase.
- `tag.*`: short tags over the target ("Frozen", "Slowed to 40%"): very short.
- `layer.*`: View menu toggles (what's drawn: damage numbers, health bars, trails, circles).
  Short noun phrases.
- `targets.*` / `does.*` / `doing.*`: how the dummy target moves; `does.*` is lowercase and
  fills `targetAuto` "Auto ({{does}})".
- `staged.*`, `shows.*`: the "What this shows" box: game rules / close to the game / staged
  for the picture. Keep the honest tone.
- `caption.*`, `m.*`: labels drawn in the 3D scene and the "what an edit changed" caption;
  `{{m}}` meters, `{{u}}` units, `{{deg}}` degrees, `{{pct}}` a percent number (the `%` is in
  the text; some keys have a space before `%`, follow your language's rule).
- `m.part.*`: hit areas with a damage multiplier, "Head ×{{x}}".
- `m.read.*`: a readout panel, "Label: value".
- `result`: "{{hits}} of {{of}} hit, {{dmg}} damage."
- `label`, `labelItem`: screen-reader description of the whole scene.
- `inGame` / `showHere`: legend markers: drawn by the game too / only here.
