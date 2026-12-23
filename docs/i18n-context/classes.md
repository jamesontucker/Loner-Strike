# classes: Class Studio

Class Studio (Tools > Studios > Class Studio, new in 2.0) makes player classes: kinds of
player like a fast Scout, a tough Tank, a Medic or a zombie Crawler, with their own health,
speed, gravity, look (player model), starting weapons and up to four abilities on keys. A
class is off until it's added to a game mode; players then pick it with `/class` or get it
from the mode. Users are mode makers and hosts; the tone is a game's character editor,
friendly and plain.

Name the studio the way your language named Creature Studio in feature-names.md
(de Kreaturen-Studio → Klassen-Studio; ru Студия существ → Студия классов), and Weapon
Studio as in `weapons.md`. Use the same names everywhere.

## Terms

- **class**: a kind of player (RPG/class-based shooter sense), not a school class or a code
  class. Use your players' gaming word (TF2, Overwatch, CoD classes).
- **ability**: something a player does on a key (dash, jetpack, heal). **power** (`ab.behaviors`,
  `preset.*`): what an ability or trigger does; the same powers as Weapon Studio's `bh.*`.
- **trigger / moment** (`trg.*`, `trgWhen.*`): things that happen by themselves (they spawn,
  get hurt, are low on health) and run powers.
- **cooldown** ("Ready again after"), **uses each life**, **passive** ("Always on").
- **look**: the player model. **stock player**: a normal CS player, for comparison.
- **effective health** (`viz.m.ehp`): how much rifle damage it takes to go down, armor counted.
- **ability menu**: a quick in-game menu for abilities that have no key of their own.
- **Remix**: make your own copy of an installed community class.
- Teams: Terrorists / CTs (`team.*`) as in the game; **T**, **CT** short forms. Zombie modes:
  humans / zombies. Jailbreak: guards (CT) / prisoners (T). Keep Jailbreak.
- Keep untranslated: `/class`, `ls_ability {{n}}`, classes.ini, `lsw:<name>`, key letters F, N,
  T, E (the game's default flashlight, nightvision, spray and use keys).

## Keys

- `tab.*` (Look, Stats, Weapons, Abilities, Who can pick it): tight tabs.
- `key.*`: field labels; `note.*`: help lines under fields. `key.knockback` "Pushed by hits".
- `says.*`: short comparisons shown beside a stat ("20% faster", "none"); `says.floatier` =
  lower gravity.
- `botNote.*`: which kind of bot picks the class (bots' personalities).
- `wclass.*` "Any pistol"... and `wkind.*` plural group names: weapon categories.
- `modes.pickWord.*` / `whenWord.*` / `changeWord.*`: short options; their `*Note.*` explain.
- `keyPlain.*` and `abKeyShort.*`: the same keys, long and short. Translate key names the way
  your keyboard prints them, but keep the letters (F, N, T, E).
- `ab.*For`, `slotAria`, `viz.barsAria`, `menuAria`: screen-reader labels.
- `viz.row_*`, `viz.timerRow_*`, `viz.usesIn_*`: the ability timeline chart's rows.
- `menuStats` "{{hp}} hp, speed x{{speed}}, jump x{{jump}}": a line in the in-game pick menu
  preview; keep it short (hp = health points, use your players' short form).
- `check.*`: a "Someone can't pick it?" troubleshooter, one short fact per line.
  `check.fix.*` are tiny buttons.
- `where.line.*`: sentences with `{{modes}}` a comma list of mode names.
- `in.pick_*` / `in.given_*`: `{{name}}` is one or more class names (plural for several).
- `copyOf` "{{name}} 2": the default name of a duplicate.
- `starter.*`, `presetNote.*`: one-line pitches; keep them short.
- `send.*`: same as Weapon Studio's send dialog: keep the wording identical.
