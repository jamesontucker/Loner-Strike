# lockerroom

The Locker room: Career's team chat between nights. Career is 2.0's big mode: you run a clan
through a made-up 2000s Counter-Strike scene (leagues, scrims, LANs, Vent, IRC) with bots as your
players. Between nights the clan talks in an IRC-style channel: a bot brings something up (a
teamkill, a new mouse, a birthday, a rival typing "ez"), you pick one of 2-3 answers (or type your
own), the bot answers back, and the answer changes feelings, morale, the clan fund, the lineup,
a rivalry or the reputation. This catalog holds those conversations plus the small UI around them.

Most of this file is **chat voice**, not UI. Write those lines the way a native player of your
country typed in a clan channel around 2004: lowercase, short, dry jokes, local slang and
abbreviations ("gg", "lol", "ez", "nt" if your scene used them; your own scene's words if not).
Crude where the English is crude, never cleaned up or made polite. Don't translate word for
word: a joke that doesn't land in your language gets a local joke with the same point. Keep it
short: these are IRC lines, one thought each.

## Which keys are what

- **UI (app voice, plain and friendly, normal capitals):** `noAnswer`, `noAnswerAll`, `ui.*`,
  `fx.*`, `ctx.*`, every `ev.*.context`, every `ev.*.choices.*.hint`, every `mem.*`.
- **Bot chat voice:** `ev.*.say.*` (the bot's opening lines, in order, one IRC message each),
  `ev.*.choices.*.reply` (the bot's answer to your pick), `chat.*.*` (short exchanges between
  clanmates during the week: `0`, `1`, `2` are usually different people answering each other).
- **Your chat voice:** `ev.*.choices.*.label` is what *you*, the captain, type. Same IRC style
  (lowercase, short), but it's the leader talking: it can be warm, blunt, sarcastic or harsh, as
  the English is. Each answer must stay clearly different from the others: the player picks by it.
- `_off` variants (`label_off`, `reply_off`): the same line after your season has ended; "sunday"
  (match day) becomes "next season". Translate both so they match.

## Terms

- **night**: one Career evening: a scrim or a league match. "Before the next night" = before the
  next one starts.
- **clan**: the team (2000s word; use what your scene called a team then: clan, team, "mix").
  **captain**: you.
- **scrim** / **pcw**: a practice match against another clan. **match**: an official league game.
  **pub**: a public server. **mix**: a pickup game.
- **ringer**: a stand-in player for one night (`#findringer`); **bench** / **sub**: players who
  don't start; **starter**: plays the match; **tryouts**: where you test and sign players;
  **roster lock**: the date after which nobody can join or leave.
- **clan fund**: the clan's shared money (`{{cost}}`, `{{fund}}`, `{{n}}` with a `$` in front:
  keep the `$`, it's in-game money for the clan, not real currency formatting).
- **morale**: how good the clan feels (affects how bots play); **form**: how well someone is
  playing lately ("cold form" = off form); **tilt**: playing worse after a bad run.
- **reputation**: how the scene sees your clan. **rivalry** / **heat**: bad blood with a clan.
- **league**, **division**, **cup**, **ladder**, **LAN**, **admins**, **dispute**, **demo**:
  the 2000s league scene. Use your scene's words (many kept "demo", "LAN", "admin").
- **Vent** (Ventrilo) and **TeamSpeak**: voice chat programs; keep the names. **IRC**, **mIRC**,
  **HLTV**, **Steam**, **WCG**, **MySpace**, **Xfire**: names, keep them.
- **entry / AWPer / lurker / anchor / support**: player roles; use your community's terms.
- Era details are on purpose: ball mouse vs optical, CRT vs LCD, dial-up, internet cafe, flash
  intros on clan sites, the move to Steam, CS:Source coming out, MR12 to MR15. Keep them; don't
  modernize them.

## Formats to keep

- `* {{name}} sends everyone a virtual soda`: an IRC action (`/me`). Keep the leading `* ` and
  write it in the third person, present tense, as an IRC client would show it. Also
  `* topic changed: "..."`, `* {{name}} sets away: ...`, `* netsplit: ...`: client messages,
  keep the `* ` start and translate the wording the way your language's mIRC/IRC client showed it
  where you know it.
- `<{{vs}}> lol we'll see`: a line from someone in another clan, IRC style. `<{{vs}}>` is the
  speaker's nick prefix, not markup: keep it exactly at the start.
- `[{{league}}] ...`: a message from the league's admin bot: formal, a bit stiff. Keep the
  `[{{league}}]` prefix.
- `#find-a-scrim`, `#findringer`, `#findclan`: IRC channel names; keep them as written (the
  context text refers to them).
- `...`, `cool cool cool`, CAPS for shouting (`THANK you`, `ONE`), missing apostrophes
  (`thats`, `its`) are on purpose: keep the effect in your language.
- `aim_map`, `de_dust2` and other map names: keep. `1.3`, `beta 5`: old CS versions, keep.

## Placeholders

- `{{name}}`: the clanmate talking (or the one it's about); `{{withName}}`: a second clanmate;
  `{{asker}}` (in `ctx.*`): the one who asked. `{{who}}` (in `fx.*`): a name, or `fx.someone`
  ("They") when there's none.
- `{{vs}}`, `{{nextVs}}`, `{{newClan}}`, `{{rival}}`, `{{clan}}`: clan names (a plural subject in
  English: "{{vs}} are trying"; pick what works in your language). `{{league}}`, `{{division}}`:
  league names.
- `{{us}}-{{them}}`, `{{us}} : {{them}}`: the score, our side first. `{{k}}`, `{{d}}`: kills,
  deaths; `{{od}}`: times they died first; `{{ok}}`: opening duels won; `{{clutch}}`, `{{streak}}`,
  `{{lock}}`, `{{week}}`, `{{n}}`, `{{cost}}`, `{{fund}}`: numbers. `{{map}}`, `{{nextMap}}`: map
  names. `{{place}}` with `{{clans}}` (`midTable`): a league table position out of `{{clans}}`
  clans, written "{{place}}th": use your language's ordinal form (or "place {{place}}"), and
  keep the IRC line `{{place}}th` just as short. `{{tag}}`: the clan tag inside joke tags like
  `xXx{{tag}}xXx`, `~*{{tag}}*~`: keep those decorations.
- There are no plural keys here: lines with a number are written so they read in any count
  (`{{streak}} in a row`). Keep it that way in your language (put the number where no ending
  depends on it), and don't add `_one`/`_other` keys.

## Keys

- `ui.why`: bold label before the context ("What's going on: ..."). `ui.does`: accessible label
  of the effect chips. `ui.nothing`: chip when an answer changes nothing.
- `ui.defaultNote`: `{{n}}` is the answer's number (1, 2, 3). `ui.cantAfford`: `{{fund}}` after `$`.
- `fx.*`: short chips under each answer ("Vex likes you more", "$40 out of the clan fund"):
  keep them short. `fx.morale` is a tooltip.
- `ctx.*` and `ev.*.context`: one or two plain sentences that explain the situation and what each
  kind of answer does. App voice, not chat: clear to someone who never played in a 2000s league.
- `ev.*.choices.*.hint`: one plain UI sentence under an answer (where to do it in Career:
  "Team > Bring a ringer", "Tryouts"); match the Career page names.
- `mem.*`: what a bot remembers of your answer, shown in their memory list ("You backed them in
  the flash bug thread"). Second person, past tense, a short plain sentence. `mem.X.N` is what
  the asker remembers of answer N; `mem.X.otherN` is what the *other* clanmate in that story
  remembers. `career:locker.times` may add "(3 times)" after it.
- `noAnswer` / `noAnswerAll`: end with a colon; the default answer's text follows.
