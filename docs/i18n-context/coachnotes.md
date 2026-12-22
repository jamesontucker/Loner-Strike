# coachnotes

Career's coach: the half-time talk during a Career match and the coach's map on a night's result
page. At half-time the coach sorts what happened into what's working, what's hurting you, what to
try in the next half, and what to remember for when you play the other side again. The coach's
map shows where your players and theirs died and pins the coach's notes on it. The notes' own
text comes from elsewhere; this file is the frame around them. Voice: a calm clan coach talking
to the captain, short and plain.

## Terms

- **half-time**: the switch of sides in a match. **side**: T or CT; `{{side}}` is "T" or "CT".
- **trades**, **sites** (bomb sites), **plans** (the strategies the bots run), **the money**
  (economy): CS words; use your community's terms.
- **note**: one point the coach makes; **pin** (`map.pin`): a numbered marker for a note on the map.

## Keys

- `half.title`: "Half-time: the coach" heading.
- `half.score`: "{{us}} : {{them}} after {{round}} rounds" (`{{round}}` is a number above 1).
- `half.kind.*`: tags in front of each note, bold, short (one or two words): `keep` = this works,
  keep doing it; `cost` = this is costing you rounds; `try` = try this in the next half;
  `later` = "When you're {{side}} again" (for the next time you play that side).
- `half.none`: shown when there's nothing to say. `half.what`: a one-line footnote on what the
  coach looked at.
- `map.label`: accessible description of the whole map picture. `map.death`: hover text,
  "Round 7, 42 s: Vex killed by Rook" (`{{t}}` seconds into the round, `{{of}}` victim, `{{by}}`
  killer). `map.pin`: "Note 3".
- `map.yourDeaths` / `map.theirDeaths`: legend entries next to a ✕ and a ● marker.
- `map.noMap`: `{{map}}` is a map name missing from the player's game.
- `words.writing`: busy label while the coach writes; `words.written`: tag on a finished note.
