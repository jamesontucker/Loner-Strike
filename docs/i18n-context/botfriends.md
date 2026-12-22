# botfriends

Bot friends: bots the player likes or made, who come along to their games. After a game the
player can add bots from it as friends (up to 32); on Quick play a "Bot friends" row picks who
comes (up to 8), on which team. The People page lists them, makes new ones (a player card with a
points budget, like Career's) and imports/exports them. In Career, friends can try out for the
clan or stand in for one night as a **ringer**. A friend can unfriend the player after too many
teamkills or insults. Tone: friendly, a bit of fun about the bots, plain about limits and numbers.

## Terms

- **bot friend**: a bot the player keeps. Real people are a different feature ("Play with
  friends"): keep "bot" in the name so they're never confused.
- **bring** (to a game) / **always bring**: invite to the next game / invite first every time.
- **Met in a game** / **Made** / **After a real player** (`kinds.*`): where a friend came from.
  "After a real player" = modeled on a real person (a tribute), with chat that never claims to be
  them.
- **player card**: the friend's numbers. **points** / **budget**: points to spread over the stats.
- **stats** (`stats.*`): Aim, Reflexes, Nerve (keeping calm in clutches), Teamwork, Utility
  (grenades), Aggression. Short labels.
- **position** (`pos.*`): Entry (first in), AWPer, Support, Lurker, Anchor (holds a site). Use your
  community's role names.
- **kind of person** / **traits**: personality presets and quirks (Bot people page).
- **regular**: a bot that keeps showing up on the player's games.
- **Career**: **tryouts** (testing players before signing), **ringer** (a one-night stand-in),
  **starter**, **sits out**, **scrim**, **match**, **night**: same words as the career catalog.
- **mic**: voice chat (talking vs typing in chat).

## Keys

- `row.label`: the row title on Quick play. `row.change` / `row.hide`: small toggle buttons.
- `row.count`: "{{count}} coming (up to {{max}})": numbers; no plural keys, keep it count-neutral.
- `row.countNote`: `{{bots}}` total bots = `{{friends}}` friends + `{{rest}}` others.
- `row.countOver`: `{{bots}}` is a number; "(always bring first)" refers to the Always bring tick.
- `row.invite`: accessible label of a checkbox, `{{name}}` a bot name. `row.team`: label of the
  team picker; `row.teams.*`: With you / Against you / Random.
- `last.*`: the "who was in your last game" box after a game. `{{map}}`, `{{when}}` (a short
  date like "Dec 21"). `last.kd`: kills and deaths. `last.likes.*`: tiny tags, "Not a fan" is
  light-hearted.
- `unfriend.*`: a notice, the bot leaves on its own: a little sad, not angry. `dismiss`: "OK".
- `people.note`: `{{count}} of {{max}}`; second sentence: friends get no hidden bonus.
- `people.empty`: keep `/friend <name>` exactly: a chat command; `<name>` is not markup, translate
  only the word "name" if your players would.
- `people.history`: `{{games}}` number, `{{when}}` a short date.
- `people.mics.*` / `micAuto`: how much the friend talks on the mic; `{{habit}}` is one of
  `people.mics.*`. `people.mic`: label with a colon.
- `make.note`: `{{budget}}` points. `make.left` / `make.over`: `{{count}}` points (no plural keys:
  write it so it reads for any number, or keep the number apart from the word).
- `make.realRule`: a clear responsibility note for modeling a friend on a real person.
- `make.archNone`: option "Rolled from the name" (picked at random from the name).
- `career.recruitNote`: "their numbers show" (normally hidden until tryouts).
- `career.ringerShort`, `career.notNow`: Career lineup notices. `career.sendHome`: button.
- `career.mark` / `career.friend`: a short "Friend" tag next to a name.
