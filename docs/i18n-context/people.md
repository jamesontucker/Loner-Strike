# people: Bot people

Tools, Customize, Bot people: decides who the bots are: kinds of people (archetypes) with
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

## 2.0 additions

- `groupWho`, `groupNames`: two groups of tabs ("Who they are", "Names & friends"). `tabNamed`,
  `tabHobbies`: new tabs (Named bots, Hobbies).
- `onDisk.*`: the files changed on disk while the page was open; "Load the new files" vs
  "Keep my edits".
- `sexFor`: "Man or woman for {{n}}", `{{n}}` a bot name (a select's label).
- **Named bots** (`named.*`): a bot with a fixed identity (kind of person, aim, reflexes,
  aggression, teamwork, play style) whatever its name would roll. Can be brought in from a
  **BotProfile.db** (keep the file name; it's CS/CZ's bot list with Skill, ReactionTime,
  Aggression, Teamwork, templates and Default: keep those field names in `named.map.*`,
  `named.gameLine`). `named.level.*` (Newbie, Average, Good, Pro) are skill bands.
  `named.status.*`, `named.count.*`: short tags in the import preview. `named.col.*`: table
  heads. `named.map.*`: how the file's numbers convert; keep the formula and numbers exactly.
  `named.line` "Line {{n}}:" prefixes a file note. `named.micspam*`: whether the bot plays
  music or sound clips over voice chat; "Mic spammers" is the Bots page setting's name.
- **Hobbies** (`hobbies.*`, `hobbyWord.*`, `hobbyGroup.*`): what bots talk about in chat.
  `hobbyWord.*` are the hobbies' names in the list, a mid-2000s gamer's life (LimeWire-era
  "Downloading music", MySpace, Neopets, a paper route): translate as short nouns, keep game
  and brand names (StarCraft: Brood War, RuneScape, GTA: San Andreas, Pokémon, Warhammer,
  Magic: The Gathering, Habbo Hotel, MapleStory, HLTV, NFL, UFC, Formula 1). Where a hobby
  is local to the US or UK (NFL, a paper route, the mall job), translate the meaning; don't
  swap it for a local hobby. `hobbyGroup.own` "Your own" = hobbies the user added.
  "What bots call them in {{lang}}" (`hobbies.callIt*`, `wordsIn`): the word bots **type in
  chat** in that language, separate from the UI name: short, slangy (examples: "cant, wow
  raid"). `hobbies.newHobby*`, `plainName*`: a new hobby's id is its English name in A to Z
  letters. `hobbies.wordLong`: byte limits; keep the numbers. `hobbies.usedBy*_one/_other`:
  `{{list}}` names, `{{lang}}` a language name. `hobbies.onlyFixed`, `aboutIn100`: how common
  a hobby is.
