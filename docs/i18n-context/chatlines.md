# chatlines

The Bot chat page (Tools, also linked from the Bots page): an editor for what bots type in chat.
Lines are grouped into **sections**, one per thing that happens in a game (a kill, a round won,
someone saying hi, being asked "where u from"). Loner-Strike's own lines are read-only: the host
can turn them off and add their own lines, each with **conditions** (who says it, when). The lines
themselves live in `botchat*.ini` files and are translated there (TRANSLATING.md, Bot chat), not
here: this catalog is the page's UI plus the names of the ~540 sections, the conditions and the
placeholders.

Almost everything here is **UI** (app voice: plain, short, friendly). The only **chat voice** is
example text a host might type (`editor.textPlaceholder`, `editor.choiceInfo`) and short quoted
chat inside section names (`"ns"`, `"ez"`, `"kys"`, `"send nudes"`, `"rush b"`, `"who wants
pizza"`): write those the way players in your language really type them in a pub, crude where
the English is, not cleaned up. A host writing lines in your language should recognize them.

## Terms

- **line**: one thing a bot can type. **section**: a group of lines for one game moment
  (`[kill_headshot]` in the files). **group**: a heading over several sections (`group.*`).
- **Loner-Strike's lines** (shipped, read-only, an update replaces them) vs **your lines** (the
  host's own file, never touched by updates). Keep this pair clear everywhere.
- **turn off / turn on**: hide or bring back one of Loner-Strike's lines (it's never deleted).
- **condition**: a rule a line needs ("is a woman", "Kills this round: at least 3"). **fact**
  (`fact.*`): what a condition looks at. **regulars**: the server's recurring bot characters.
- **flag**: a short-lived marker one line raises so another line can follow up on it.
- **thread** (`group.t`, `section.t_*`): a person keeps talking to a bot after its answer.
- **kind of person**, **traits**, **hobbies**, **made-up life** (age, city, job): the bots'
  invented personalities, set on the Bot people page. "Made-up" = invented for the bot, not real.
- **team chat**: only the bot's team sees it (the line starts with `@`).
- CS words keep your community's usual term: freeze time, eco, force buy, full buy, pistol round,
  clutch, trade, ace, wallbang, no-scope, teabag, bunny hop, ninja defuse, camping, votekick,
  drop (giving a teammate a gun), AWP, mic spam, ghosting, freekill, KOS.
- **Jailbreak** sections: warden, guard, prisoner, cells, freeday, last request (LR), rebel,
  Simon says, red light green light. Use your Jailbreak community's words (many keep "freeday",
  "LR", "KOS" in English).
- **Locker room**: Career's team chat (see lockerroom.md); `section.locker_*` are its sections.

## Keys

- `section.*`: section names in the list; plain descriptions of the moment, short. "It" is the
  bot that types; "a person" is a human player; "someone" is either. Keep that split: a host
  filters by it. `section.r_*` = the bot **answers** something said to it; `section.t_*` = a
  person keeps a thread going; `section.jbw_*` = the bot is the Jailbreak warden being asked.
- `sectionPrefix.r` / `.t`: shown for a section with no name here; `{{rest}}` is the raw section
  id with spaces (English). 
- `group.*`: headings; `group.r` "Answers", `group.t` "Threads: a person answers back".
- `fact.*`: labels of what a condition checks. Many end in `(1)` or give a range (`-5 to 5`,
  `1 it, -1 them`): keep the numbers, they're the values the file uses.
- `op.*` (`is`, `is at least`...) and `numOp.*` (`exactly`, `more than`...) are slotted into
  `say.trait` = `{{what}} {{op}} {{value}}` and `say.number` = `{{what}}: {{op}} {{value}}`:
  `{{what}}` is a `fact.*` label, `{{value}}` a word from `value.*` or a number. Reorder freely so
  the result reads as a sentence fragment in your language.
- `say.*`: a condition in words, shown as chips ("is a woman", "in freeze time", "only 30% of the
  times it fits"). Lowercase fragments; `say.any` "anyone" when there's none.
  `say.mood_-`, `_+`, `_^`, `_=` describe the bot's mood markers.
  `say.bad`: `{{value}}` is raw file text the game doesn't know.
- `value.*`: words that fill `{{value}}` (`value.eco` "an eco round", `value.t` "Terrorists"):
  pick forms that fit after `say.words` "{{what}}: {{value}}".
- `placeholder.*`: what each `{name}`, `{other}`, `{weapon}`... in a line stands for. The token
  itself is shown next to it by the app (single braces) and stays English; translate only the
  explanation. `placeholder.weapon` gives examples as bots type them ("deag, ak, awp"): use what
  your players call them. The ones marked "(Locker room)" are filled from Career's Locker room.
- `editor.textPlaceholder`: an example line, `{other}` stays as is (a bot chat placeholder, single
  braces, not i18n): "like: nice one {other}" in your players' words.
- `editor.choiceInfo`: `{a|b|c}` and `{nice|ns|good one}` are line syntax: keep the braces and
  `|`, translate the three example words into what your players would type.
- `editor.textInfo`: tells hosts to write like people typed on a 2004 pub; keep the spirit.
- `editor.fitAll` / `fitSome` / `fitNone`: `{{of}}` is how many sample regulars were checked.
- `counts`: "{{shipped}} + {{mine}} yours" next to a section (a narrow column).
- `englishFallback_*`, `staleOff_*`: plural keys; add your language's forms.
- `filterAll`, `filterMine`, `filterOff`, `turnOff`, `turnOn`, `off`, `edit`, `remove`, `editor.done`:
  short buttons and tags.
- `for`: keep `<strong>…</strong>` around `{{game}}`.
- `onDisk.*`: the file changed on disk while the page was open; `reload` vs `keep` buttons.
- `save.putBack`: restores the previous saved file of the host's own lines.
- `openPeople`: link text to the Bot people page (match `nav`).
