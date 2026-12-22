# weapons: Weapon Studio

Weapon Studio (Tools > Studios > Weapon Studio, new in 2.0) makes custom weapons, items and
power-ups for CS 1.6 / CZ servers: copy a stock gun or a starter (translocator, grappling hook,
medkit...), change its numbers in a form, watch it in a 3D test range and charts, put it in
game modes and send it to servers. It runs server-side: players download nothing extra
except models and sounds. Users are mode makers and server hosts who know CS guns well, so
the stat words must read like a CS player's, not a physics textbook.

Name the studio the way your language named Creature Studio in feature-names.md
(de Kreaturen-Studio → Waffen-Studio; ru Студия существ → Студия оружия). Use the same name
in `classes`, `studio`, `toolsCommon` and server.json. "Game Mode Studio" and "Creature
Studio" appear here too: use their settled names.

## Terms

- **weapon** vs **item**: a weapon is held and fired; an item is picked up or carried and
  used (medkit, Quad Damage). **power-up**: an item with a timer.
- **stock weapon / the game's guns**: CS's own (AK-47, M4A1, AWP, Deagle). **base** ("Works
  like", "Built on the {{base}}"): the stock gun it copies its slot, animations and armor
  penetration from. **Automatic** = the app picks the base.
- **Remix**: make your own editable copy of a community weapon (same word as `community`).
- **clip / spare ammo (reserve)**, **reload**, **recoil**, **spread**, **pellets**,
  **headshot**, **kevlar / helmet**, **kill feed**, **HUD**, **buy menu**, **ping**: CS words;
  use what your players say (many keep recoil, spread, HUD, ping). Keep **AWP**, **SMG**.
- **Fire modes** (`mode.*`): Semi, Auto, Burst, Pump, Bolt: short select options.
- **Spread kinds** (`spread.*`): Laser (perfectly accurate), Cone (random in a cone),
  Pattern (fixed shotgun pattern, like a choke).
- **projectile**: anything that flies instead of hitting at once (rocket, grenade, plasma,
  bolt = crossbow bolt here, not the rifle bolt of `mode.bolt`).
- **split / child / Part only**: a projectile that breaks into smaller projectiles (cluster
  grenade); the children are another weapon marked "Part only".
- **behavior / power** (`bh.*`): a special ability attached to a trigger (`trg.*`). Terms like
  Telefrag, Knockback, Lifesteal, Homing, Grapple, Jetpack, Double jump, Wall climb are
  gamer words: use the ones your players know from games (many keep English).
- **effect** (`fx.*`): the game's built-in visual effects (dynamic light, sparks, beam ring,
  decal, screen shake). No downloads needed.
- **logic graph**: a Game Mode Studio graph attached to one weapon for rules the form can't
  express.
- **game unit / units**: Half-Life distance unit (about 2.5 cm); **m** = meters.
- **Send to servers**: copy weapons with their files to the user's own game servers.
- Keep untranslated: `/weapons`, `/use`, `lsw_use`, `lsw:<name>`, weapons.ini, file names,
  `v_`/`p_`/`w_` model meanings ("In your hands" etc. are already plain words).

## Keys

- `tab.*`, `viz.tab.*` (Range, Damage, Timing, Recoil, Flight, Money, Path, Model): tight tabs.
  `viz.tab.fire` "Range" = how far it reaches, not the test range.
- `section.*`: form section headings; `section.hint.*`: a short gray note beside them.
  `section.hint.item` and `bh.unit.none` are empty on purpose: leave them empty.
- `key.*`: field labels (short). `note.*`: one-line help under a field.
  `key.class` "Kind" = weapon class (pistol, rifle...) for bots and menus.
- `fx.event.fire` "On fire" means **when it fires a shot**, not "burning". Similarly
  `trg.primary` "Fire" = the fire button.
- `trg.*` are trigger names in a "When" dropdown; `trgNote.*` explain them (lowercase
  fragments after the name).
- `bh.who.*`, `bh.to.*`, `fx.who.*`: lowercase target words that fill a phrase.
- `layer.word.*`: dropdown options; `layer.key.*` / `layer.note.*`: advanced fields
  (projectile physics, ricochet, wall pass, chain, flame cone, item use).
- `stat.toKillValue_*`: "{{count}} shots, {{secs}} s" (shots to kill and the time).
- `setCount_*` "{{count}} set" = how many fields in that section are changed from default.
  `detail.changed` "set" is the same word on its own.
- `viz.*Aria`, `slotAria` etc.: screen-reader text, full sentences.
- `viz.econNote`: `${{reward}}` is a dollar amount: keep `$` before the number.
- `pair.*`: warnings when two settings interact (bounce + stick, fuse + lifetime).
- `note.pattern`: "across up" are the two numbers' order (horizontal, vertical degrees).
- `nameChars`: the listed characters stay as they are.
- `starter.*`: one-line pitch for each ready-made weapon; keep them punchy.
- `send.state.*`: short status chips. `send.result*`: lowercase fragments joined in a list.
- `modes.how`, `send.online`, `predictNote`: the game's buy menu can't show new weapons, so
  players type `/weapons`; online shots show "a ping late" (no client prediction).
- `icon.small`: `{{w}} × {{h}}` pixel sizes; keep ×.
