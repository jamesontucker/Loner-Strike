# people: Bot people

Tools, Personalize, Bot people: decides who the bots are: kinds of people (archetypes) with
fixed or random traits, how common each trait value is, pairs that never go together, and the
names "regulars" get. Saved as `people.ini`. Used by players who want their bots to feel like
a real server crowd.

## Terms
- **kind of people** (archetype): a profile like "Rusher" or "Ex-clan pro"; each new bot is one.
- **trait**: one property (age, skill, temper, warmth, humor, ego, talk, role, hobby, where
  they're from, plays like, chats like). **value**: one option of a trait.
- **fixed / random trait**: same for every bot of the kind / rolled per bot by weight.
- **weight**: a number; bigger = more common. Not a body weight.
- **regular**: a bot with a lasting name and identity, like a regular on a server.
- **never together / pair**: two values a bot can't have both of.
- **hacker**: a bot that cheats on purpose (an option), with "how blatant".
- **salty, tilty, gg, nice shot**: gamer slang; use what players in your language say.
- Keep untranslated: people.ini, people.ini.new, game names (Warcraft III, World of Warcraft,
  Halo, CS: Source, Condition Zero) in the hobby list, the kind IDs typed into the name field
  (letters, digits, _).

## Placeholders
- `about100NewBots`: `{{share}}` a number (share of new bots).
- `regularsOfThisKind`: `{{join}}` bot names, `{{more}}` "…" or empty.
- `asAHacker`: `{{level}}` is `hackerCloset`/`hackerMixed`/`hackerRage`, `{{join}}` cheat names (kept in English: wallhack, aimbot...).
- `traitsLine`: `{{skill}}`, `{{style}}`, `{{talk}}` trait words as they are (capitalized), `{{region}}` a country name.
- `keepUnder32Characters`: the game limits names to 32 bytes; letters outside English take more than one.
- `common`: `{{word}}` a trait name ("Temper, how common").
- `for`: `{{game}}` a game name. `newName`, `removeAlt`: `{{n}}` a name.
- `removeRegularsKindBecome`: `{{archLabel}}` a kind's name.
- `showingTheFirstSearchTo`: `{{PAGE}}` a number.

## Keys
- `tabKinds`, `tabWeights`, `tabNever`, `tabNames`: the four tab names.
- Trait value words (`cold`/`neutral`/`warm`, `humble`/`normal`, `chill`/`tilty`,
  `silent`/`quiet`/`chatty`/`spammer`, `none`/`dry`/`goofy`/`troll`, `kid`/`teen`/`adult`,
  `newbie`/`average`/`good`, `regular`, `passingThrough`, `adminWannabe`, `clanMember`, `oftenAway`):
  short select options describing a person.
- Play styles (`rusher`, `roamer`, `lurker`, `careful`, `camper`, `knifer`, `ninja`, `nadeThrower`,
  `objectivePlayer`, `oddGuns`, `alwaysWantsAwp`, `lovesKnifeKill`, `exClanPro`): CS slang; use
  the words your players use (many keep "rusher", "lurker", "camper").
- Countries (`germany` ... `denmark`): where a bot is from; its English shows it.
- Hobbies (`lanParties`, `halo`, `warcraftIii`, `worldWarcraft`, `csSource`, `conditionZero`, `awp`
  "the AWP", `hisGirlfriend`): what a bot talks about; they fill sentences in bot chat (which stays
  English for now), so translate as short nouns.
- `keep` ("Keep") / `keepEveryones`: keep the names bots already have. `freshName` / `freshNamesEveryone`:
  give a new name (buttons).
- `putBack`, `putBackAlt`, `putBackPreviousFile`: restore the file from before the last save.
- `startLonerStrikes` / `startOver`: load the app's shipped kinds of people.
- `noYearsGameSkips`, `noQuotesGameCouldnt`, `keepUnder32Characters`, `noSpacesStartEnd`: name rules.
- `whoHasWhichName` ("Who has which name"), `fixedTraits`, `names`: headings.
- `weightNumber`: aria label of the number input.
