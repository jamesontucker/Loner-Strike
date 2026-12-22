# botmemory

What bots remember (Bots › Memory tab, also linked from App settings › Privacy and each server's
AI & voice tab). Bots remember moments they shared with the player in games (a clutch together, a
trade, a knife kill, a teamkill, a rude word, a promised drop), give the player a nickname, and
like or dislike them; now and then they bring it up in chat. This page shows every bot's memories
and lets the player forget one moment, make a bot forget them, or clear everything. A switch turns
it off. Servers have their own switch (bots remember their players by Steam ID). Career keeps its
own memories per save (Locker room memory). Tone: warm and a little playful about the bots, clear
and exact about privacy and deleting ("for good" means it can't be undone).

## Terms

- **memory** / **moment**: one thing a bot remembers. **bad memory**: a sore one; bad ones fade
  faster than good ones (**fade**: the bot forgets it after some days).
- **forget** (one moment) vs **forget me** (everything about the player, one bot) vs **clear all**
  (every bot, everything). Keep the three clearly different.
- **nickname**: what the bot calls the player in chat.
- **clutch** (`1v{{n}}`), **trade** (avenging a teammate's death), **knife kill**, **teamkill**,
  **drop** (giving a teammate a gun): CS words; your community's terms.
- **Play** / **Quick play**: the game the player starts from the app (match `nav`).
- **AI & voice** (a server tab), **Career settings › Locker room memory**: names of other places;
  match those catalogs. Keep the `›` separator.

## Keys

- `feeling.*`: "{{bot}} really likes you" … "{{bot}} can't stand you": five steps, keep the order
  clear. `feelShort.*`: the same as short tags ("Neutral", "Just met").
- `nick`: "calls you "{{nick}}"": a fragment after the bot's name. Use your language's quote marks.
- `numbers.*`: short fragments joined in one line ("3 days together, killed you 12 times, last
  played together {{date}}"). Plurals: add your forms. `{{date}}` is a formatted date.
- `moment.*`: one sentence per memory, past tense, second person: `{{bot}}` bot name, `{{map}}`
  map name, `{{n}}` number of enemies in the clutch (keep `1v{{n}}`). `moment.when`: just the date.
  `moment.again`: "more than once" tag. `moment.fades*`: small note; plurals.
- `group.*`: filter / heading names for the kinds of moments (plural nouns).
- `forget.title`: tooltip of the Forget button. `forget.ask`: `{{what}}` is a `moment.*` sentence
  in quotes. `forget.ok`, `forgetMe.ok`, `clearAll.ok`: confirm buttons.
- `botsNote_*`: plural. `noMatch`: `{{q}}` is the search text.
- `servers.*`: the server's version of the switch; `{{name}}` is a server name.
  `changedLive` (applied now) vs `changedNext` (applies when the server next starts).
- `count_*`, `countBad_*`, `showMore_*`, `remembersYou_*`: plurals; `countBad` is a small badge
  ("2 bad", meaning bad memories).
- `filters`: the label "Show" before filter buttons. `filter.*`: short buttons.
- `tab`: "Memory", a narrow tab on the Bots page. `link`, `friendsLink`: link texts.
- `privacy.*`: the entry on App settings' Privacy section.
- `remembersHide`: `{{bot}}` is a bot name.
