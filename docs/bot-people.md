# Bot people: who the bots are and how they talk

The goal: a 2004-2007 public server full of individual people. Each bot is someone, the same
someone every time it shows up, who plays and talks the way that person would, remembers you,
and has history with the other regulars. Most of the time, like real players, it says nothing.

This replaces the single personality letter per bot (gm_botchat's PERSONAS) with traits,
archetypes and rules, in stages that each keep everything working.

## Plugins

| Plugin | Job |
|---|---|
| gm_people | Who everyone is: traits, archetype, typing style, relationships and memory. Natives for the rest. |
| gm_botchat | What gets said: the rules over lines, the director (who speaks, when), typing it out, AI Conversation. |
| gm_humanbots, gm_botfun, gm_botping | How they play, fidget and connect: read traits from gm_people. |

During the move every archetype also maps to the nearest old personality letter, so code
that still asks `botchat_persona()` keeps working.

## Traits

Ten axes, small integers, from a stable seed (the bot's name; a regular keeps them):

| Axis | Values |
|---|---|
| warmth | 0 cold, 1 neutral, 2 warm |
| ego | 0 humble, 1 normal, 2 show-off |
| temper | 0 chill, 1 normal, 2 tilty |
| talk | 0 silent, 1 quiet, 2 normal, 3 chatty, 4 spammer |
| humor | 0 none, 1 dry, 2 goofy, 3 troll |
| age | 0 kid, 1 teen, 2 adult, 3 old-timer |
| skill | 0 newbie, 1 average, 2 good, 3 ex-clan |
| region | us, uk, de, se, pl, ru, br, fr, nl, es, au, fi, dk, lv, tr, ua, cn, ro, bg, rs, hr, cz, sk, hu, lt, it, pt, kz, az, uz, vn, id, mn, gr, ee, by, ph, my, tw, jp, kr, th (2.0.1: every country with bot chat, and Thailand, whose bots type English since the game can't draw Thai; `[weights]` reads them in this order, and a people.ini from before 2.0.1 with 13 weights never rolls the ones after dk). A bot that types another language is from where it's spoken. Each country has its cities (gm_botchat's persona, `{city}`), English lines for a bot from there (`region=hu\|...`), first names in `[names]` and handles in regular_names.ini |
| role | 0 regular, 1 drifter, 2 admin-wannabe, 3 clan member, 4 afk-er |
| hobby | two of people.ini's `[hobbies]` (Loner-Strike's 16: wc3, wow, halo, school, work, cars, music, lan, cz, source, awp, sleep, food, girlfriend, footy, metal; and 2.0's 34, from starcraft to dog; see Hobbies below) |

Plus a man or a woman: not rolled with the rest but from the name's own number against the
Bots page's Men / Women slider (`gm_women`, the percent who are women, 10 by default), so a bot is
the same every game and moving the slider only ever makes more of them women. A name that says
who someone is (people.ini `[names]`: Dave, Queen) keeps that. Hobbies have no say (2.0): none is
for men or women, a bot's hobbies are rolled without regard to it, and "girlfriend" no longer makes a
man. Lines only one of them would say carry `sex=man` or `sex=woman`. Her voice follows, and AI
Conversation is told.

Plus a playstyle (rusher, roamer, lurker, careful, camper, awper, knifer, nader, ninja,
objective, weirdgun) that gm_humanbots and the bot profiles act on.

Coherence: archetypes fix some axes; `[conflicts]` in people.ini rules out combinations
(kid + old-timer age, silent + spammer...); correlations nudge weights (show-off leans troll,
old-timer leans dry). Most values sit in the middle: only the extremes show.

## Archetypes

About 120 presets in configs/gamemodes/people.ini ("rager kid", "polite swede", "bitter
vet", "lurker sniper", "wannabe admin", "wow addict"...). Each has a weight, the axes it
fixes, a playstyle and the old letter it maps to. The rest of the axes are rolled.

## Typing style

Rolled separately and applied after a line is picked, so one written line comes out many
ways: capitals (lower / proper / CAPS when raging), abbreviations (u, ur, r, 2, plz),
leet (rare), laugh, emoticon, pet word, typo rate, punctuation habit (... !!! ?), typing
speed, the stray chat-key letter at the start ("yok", "ugo b"), "c1" for ok, a line cut off
when it dies mid-typing. Region adds a native word now and then (suka, kurwa, kkkk, vlw,
jajaja, fan, scheisse) and mild ESL grammar.

## Lines and rules

Lines stay in configs/gamemodes/botchat.ini, `[section]` then `conditions|text`. The
conditions are space-separated:

- `*` anyone; old personality letters (`ts`) still work: "has one of these"
- `axis=value`, `axis>=n`, `axis<=n` (`ego=2`, `temper>=1`, `age=kid`, `region=br`)
- `arch=awper`, `style=rusher`, `hobby=wow`
- `sex=man`, `sex=woman` (lines only one of them would say: "wife's asleep")
- facts about now: `kd>=1.5`, `deaths>=3` (in a row), `kills>=3`, `phase=dead|freeze|live|end`,
  `alive<=1`, `human` (the other one is a person), `latenight`
- the relationship with the other one: `rel>=2`, `rel<=-2`, `fam>=3` (sessions together),
  `days>=7` (since last seen), `owns` (kills it more than it dies to it), `owned`
- options after `!`: `!odds=40` (only that often), `!cd=60` (not again for a minute),
  `!once=map`, `!once=session`, `!set=key/ttl`, `!then=victim:section`
- mood marks (- + ^ =) as before

The most specific line that fits wins: lines are scored by how many conditions they meet;
the top score is picked from (one tier lower now and then, so it's not always the same).
`*` lines are the fallback, so general lines come first and specific ones are added on top.

Placeholders as before ({name} {other} {map} {place} {weapon} {us} {them}...) plus inline
choices `{a|b|c}` and {hobby}. A line that still has a `{slot}` nobody filled in when it's about to
go out (a slot from another filler, a host's own line, the model writing a template back) is
never typed or said on the mic: it's let go and the AMXX log says so (`ls_placeholder.inc`;
a clan tag in braces that's part of someone's name, `{SoB} Tank`, isn't a slot).
`python3 scripts/placeholder-check.py [botchat-user.ini ...]` checks every shipped chat source
(and any file you name) against the slots the plugins fill in.

No repeats: the existing per-bot and server-wide memory of recent lines and themes stays.

## The director

Silence is the default. When something happens, the bots who might react make an offer
(the best line they have, how much they talk, how involved they are: killer, victim, the
one named, else a bystander) and the director picks one, now and then a second, almost
never a third. Budgets per phase: little mid-fight, more in freeze time, at round end and
among the dead. Replies come after reading and typing time; a thread ends on its own if
the moment has passed.

## Memory

Per bot and person (nVault): affinity (-5..5), familiarity (sessions together), last seen,
kills on and deaths to, a nickname, up to three memories ("knifed me on italy"), an inside
joke. Per pair of bots: affinity and rivalry. Affinity drifts back toward 0 over weeks;
memories fade. All of it is a condition lines can use.

### Moments and nicknames (2.0.0, memory step 1)

gm_people keeps, per bot and person (never bot and bot), up to 3 **moments** and a **nickname**
next to the numbers (vault key `m|<bot>|<person>`, a few hundred bytes):

| Kind | When | Good? | Strength |
|---|---|---|---|
| `clutch` | you win a round as the last one standing against 2 or more; every bot on your side | good | N-1 for a 1vN |
| `trade` | you kill the one who killed it less than 5 s ago (3 in 10 times) | good | 1 |
| `knife` | it knifes you | good (for it) | 2 |
| `kept` | you promised it a drop in chat ("ill drop u an awp", to it by name or "u" to the bot that was just talking to you) and a gun you dropped reached it that round | good | 2 |
| `tk` | you teamkill it | bad | 2 |
| `knifed` | you knife it | bad | 2 |
| `broke` | you promised it a drop and the round ended with you both alive and nothing dropped (either of you dying first lets it go; not on a Career night, whose Locker room checks its own promises) | bad | 2 |
| `rude` | you insult or blame it (people_note insult/accuse) | bad | 1 |

- Once a map per kind. The same kind again: one stronger (at most 5), and it fades from then;
  where and when it **first** happened stay the story ("again?? like dust2").
- Fading: a good moment lasts 14 + 7 x strength days, a bad one 4 + 3 x strength (**bad memories
  fade faster**, the user's pick). A 4th moment replaces the one that would fade first, if that
  one would fade before the new one.
- Nickname: from the strongest moment once it's strength 2+ ("clutch god", "1v3 guy", "inferno
  hero", "tk guy", "stabby"...), or from the start of your name after 3 days together. One from a
  bad moment goes when that moment fades; a strong good moment (3+) replaces it.
- **gm_memory** (Bots > Bots remember you; on by default, public servers too): 0 remembers
  nothing new and brings nothing up; what's saved stays until cleared.
- Conditions: `moment>=1`, `mgood>=1`, `mbad>=1`, `mkind=clutch` (the line's moment), `mdays>=1`,
  `nick=1`. Slots: `{nickname}`, `{moment_map}`, `{moment_kind}`, `{moment_detail}` (1v3),
  `{moment_when}`, `{days}`. Lines: `botchat-memory.ini` ([memory_hi] when you join,
  [memory_banter] from a friend, [memory_again_<kind>] when it happens again on another day).
  `{other}` is now and then the nickname (1 in 5).
- Brought up rarely: at most 3 joining lines a map, and "again" lines once a bot and 4 in all a map;
  friends bring them up more (half their hellos, a third of their banter).
- AI Conversation: the [memory] line gets `remembers: <the 2 strongest in words>` and
  `calls them: <nickname>`; the app's model gets them as `memory` and `nickname`.
- Files (data/gamemodes): `memories.txt` (gm_people writes it: what the bots remember about *you*,
  the app's player; bots not in this game keep their lines) and `memory_forget.txt` (the app
  writes `all|<unix>` or `bot|<name>|<unix>`; gm_people forgets everything from before then at map
  start and before writing memories.txt). App routes: `GET /api/botmemory`, `POST
  /api/botmemory/clear {bot?}` (MCP: asks). The "What bots remember" page is step A2.

### What bots remember (2.0.0, memory step A2)

- **The page** is Bots › Memory (a tab beside AI & voice; links from Bots › AI & voice, Settings ›
  Privacy, Bot people and Career settings' Locker room memory; Jump to "Bot memory" and the Go
  menu open it). The switch first (`gm_memory` of your game: live when it runs, else for its next
  start), then one compact row per bot, newest first: name, its nickname for you, how it feels,
  how many memories (how many bad), last played; a search, filters (likes you, doesn't like you,
  has bad memories), 20 at a time with Show more (Play has hundreds of bots). A row opens inline:
  its moments in plain words by kind (good and bad marked, when, when it fades) with Forget on
  each, its numbers, and Forget me. Clear all at the foot. Bot people shows the same for a bot
  friend or a regular who remembers you. Each hosted server has its own switch and clear in its AI
  & voice tab (every player's memories there: its bots remember players by Steam ID).
- **memories.txt** lines carry a 4th field, the numbers: `bot|nickname|moments|feeling:days:killed_you:you_killed:last_day`
  (feeling in tenths -50..50, last_day in days since 1970). A bot with a day together and nothing
  else is listed too.
- **memory_forget.txt** takes `moment|<bot>|<kind>|<first>|<unix>` as well: that one moment (kept as
  `#mdel|<bot>|<kind>|<first>` in the vault, so a copy loaded later is dropped too). "Forget me" and
  Clear all now forget the numbers too: a pair saved before the clear time is read as new
  (people's, not bots' about each other). `gm_memory_forget` (server command) applies the file at
  once; the app sends it after writing one, so a running game forgets straight away.
- **Routes**: `GET /api/botmemory` (adds `on`, `servers`, each bot's `numbers`), `POST /forget
  {bot, kind, first}` (asks), `POST /clear {bot?, server?}` (asks; with `server`, on that hosted
  server), `POST /switch {on, server?}` (a change).

## Hobbies (2.0)

What bots can be into is data: people.ini's `[hobbies]`, one per line, `id|how common`:

    [hobbies]
    wc3|10
    girlfriend|10
    skate|20

- **id**: a letter, then small letters, digits and `_`, 15 at most (gm_people's HOBBY_LEN). It's what
  kinds (`hobby=skate`), never-together pairs, named bots and chat lines (`hobby=skate`) name. A later
  line for the same id is skipped; 64 hobbies at most (MAX_HOBBIES).
- **how common**: 0-100, 10 is usual (an empty one is 10). 0: never rolled, only a kind or a named bot
  that names it is into it.
- **Hobbies are anyone's.** There's no "only men" or "only women": the Men / Women slider (`gm_women`)
  decides who is a woman (with `[names]` for a name that says so), and hobbies are rolled without regard to it. A file written before
  this has a third field (`|man`, `|woman`, `|-`): it's read past, the hobby is kept, and the app's next
  save writes the line without it.
- **Loner-Strike's 50.** The 16, all at 10, then 2.0's 34, each a different kind of 2003-2008 pub
  player, at 2-7 (tools/people.rs MORE_HOBBIES; they add up to what the 16 do, so a draw keeps its old
  hobby about half the time): games (starcraft, diablo, runescape, gta, pokemon), Counter-Strike
  (mapping, surf, hltv, skins), sports (skatepark, snowboarding, basketball, nfl, hockey, paintball, gym),
  music (guitar, rap, djing, punk), computers (overclocking, linux, irc, limewire), TV (anime, simpsons,
  wrestling) and life (fishing, poker, cooking, mall, college, army, dog). Each id is what bots type in
  English chat, and each has about ten English lines (greet, leave, idle, r_idle, smalltalk,
  r_irl_upto, r_irl_plans, some afk_back, late_night and tilt). `age=kid` never goes with college, army,
  mall, poker or djing. Setup adds the ones a person's changed people.ini was never offered to its list
  (after their own lines; a file without a list gets one: the 16, then these), once: the install
  record's `hobbies_offered` keeps what was offered, so one they take out stays out (setup::core,
  people::add_new_hobbies). They aren't among the 16 the game keeps knowing when a list leaves them out.
- **Loner-Strike's 16 stay known.** One a list leaves out is kept after it at how common 0: never rolled,
  but a named bot, a Career player (people_fixed.ini) or a bot friend written into it keeps it, and chat
  lines about it still find it. A host's own hobby taken out is gone for them too: set it to 0 instead.
- Read at every map change (and `gm_people_reload`). **No section** (every people.ini before 2.0, and a
  host's own that kept theirs): Loner-Strike's 16, all 10, as before. A section
  with fewer than two hobbies that can be rolled is logged and the 16 are used instead.
- **Bots keep their hobbies.** The draws from a bot's name are the ones made before 2.0, in the built-in
  16's places (so the rest of who someone is, which comes from the same random stream, never moves);
  `hobby_from` turns a draw into one of the list's hobbies. With the shipped list (the 16, all equally
  common) every bot is into exactly what it was. With a host's own list, in the shares the weights say:
  the "extra" (their own hobbies, and how much more common than the usual weight some built-in ones
  are) takes some bots, the same ones as more is added (raising one keeps everyone already into it). Which
  extra hobby: each holds as many tickets as its extra weight, each a number from the name and the hobby's id
  (hobby_ticket), and the lowest wins, so an edit only moves draws to or from the hobby it changed (raising
  gym 6 to 12 on the shipped 50 moves about 2% of draws, all to gym); a
  built-in hobby made less common than usual or taken out lets some or all of its bots go to the
  others. Everyone else keeps theirs. Nothing about hobbies is in nVault (only a name's kind is), so a
  changed list takes effect for every bot at the next map. The app's `who` (tools/people.rs) repeats it
  exactly (`everyone_keeps_the_hobbies_their_names_gave_them` compares it with the old roll on every
  regular's name).
- **What bots call it in chat** (`{hobby}`): `[_hobby]` lines `*|id=word` in the bot chat files. A
  language's own (botchat/<lang>/style.ini) names Loner-Strike's 16; the host's go in their own
  botchat-user.ini for that language (English too: `*|skate=skateboarding`), read after Loner-Strike's,
  the last line for an id winning. Without a word, the id itself (so a new hobby needs one when its id
  isn't a word). AI Conversation's card says the English word.
- **Bot people › Hobbies** edits it: the list with each hobby's name (what bots type in English), how
  common (and about how many in 100 bots are into it),
  grouped by kind (Loner-Strike's in their groups, a host's own last, under "Your own"),
  Rename (Loner-Strike's hobbies keep their ids, which its lines name: only what bots type changes; a host's
  own hobby gets a new id, and kinds, pairs, named bots, their chat lines and words follow), Remove (first
  shows what names it: kinds and named bots, which then roll another; pairs, which go; Loner-Strike's
  lines about it per language and their own, never said while it's gone; their words, which go; Career
  players and bot friends into it), Add (the English name, plain letters), and "What bots call them in" a
  language (checked as typed: 40 bytes, no `| { } >` or control characters; Save is off while one is
  wrong). Save checks every word and reads every file first, then writes people.ini and the
  botchat-user.ini files the words are in (backups first; a running game re-reads both); if one can't be
  written the others are put back, so it's all or nothing. A hobby renamed twice before a save is one
  rename from the id in the file. "Put back the previous file" puts back the people.ini from before the
  last save and what that save changed in the chat files (a file Bot chat changed since only gets its
  hobby ids back).
- Routes: GET /api/tools/people (people.hobbies: the section or null; catalog.hobbies as the game reads
  it, catalog.builtinHobbies, catalog.shippedHobbies: every one Loner-Strike ships; hobbyWords: their English words), POST /save takes `words [{lang, hobby, word}]`,
  `renamedHobbies [[from, to]]` and `removedHobbies [ids]`, GET /hobby-words?lang=, POST /hobby-uses {id,
  people?}. `gm_people_selftest` checks the list (none, the shipped one, a host's own, too few) and that
  every bot keeps its hobbies with the 16.

## Your own bot chat lines (2.0)

The lines Loner-Strike ships are replaced by every update; a host's own go in **botchat-user.ini**, one
per language (configs/gamemodes/ for English, botchat/<lang>/ for the rest), which Loner-Strike never
ships or touches. gm_botchat reads it last: its sections add to the shipped ones, `[_off]` turns shipped
lines off first, `[_hobby]` names hobbies. The format and the page are in docs/bot-chat-style.md, "Your
own lines". The app's **Bot chat** page (Library › Yours) browses every line by section with a search,
turns Loner-Strike's lines off (and on), and adds, edits and removes the person's own, conditions picked
and said in plain words, with a preview of which regulars would say a line and how it reads.

## Named bots and BotProfile.db import (2.0)

A named bot is a `[people]` line in people.ini, `name|kind|trait=value ... aim= reflexes= aggression=
teamwork=`: the same person in every game, whatever its name would roll (gm_people reads up to 512
`[people]` lines in all: people.ini's named bots, at most 440, bot friends' and a Career night's
players). Bot people › Named bots lists them, edits them (kind, play style, the four numbers or
"from who they are") and brings them in from a Counter-Strike / Condition Zero **BotProfile.db**:

- The file is read the way the game reads it (ReGameDLL bot_profile.cpp: Default, then each
  template's non-Default values in order, then the bot's own lines; the first WeaponPreference in a
  block starts the list again). What shared files do is read anyway and told: `Skill=50` with no
  spaces, `;`/`#` comment lines, a missing End, a template that isn't there, CS:GO's aim-focus and
  look-angle fields. A note marked strict is one the game itself would stop at.
- Skill -> aim = 60 + (Skill - 60) / 1.6 (the reverse of Career's profile_skill: Skill 100 is aim 85,
  a pro; 0 is 23); ReactionTime -> reflexes, 0.3 s = 50, 25 per 0.1 s (5 to 95); Aggression and
  Teamwork as they are when the file gives the bot its own (not only Default's); the first gun:
  awp/scout/sg550/g3sg1 -> style=awper, m3/xm1014/m249/shield -> weirdgun, knife -> knifer.
- Not used, and the page says why: Difficulty (bots are picked by the bot style), Cost, AttackDelay,
  the rest of the gun list, VoicePitch (every bot has its own voice), Skin, Team, VoiceBank, and
  templates as kinds (a profile says nothing about how someone talks: that's rolled from the name).
- The preview shows every bot with the game's values and what it becomes: new (ticked), already a
  named bot (replaced only when ticked), a bot friend's name (never touched), or a name the game
  can't use (gm_pubserver's rules: a year, a quote, 32 characters...). Their names join the
  regulars' names, or become the only ones (asked first), or aren't added.
- App routes: POST /api/tools/people/botprofile/preview {text} (nothing changes) and
  /botprofile/import {text, only, replace, names: add|only|none, replaceNames} (saves like Save).

**Played with** (Bot people › Played with) lists the bot regulars you've played with and makes any of
them a named bot from who they are now:

- `people_played.txt` (data/gamemodes; gm_people write_played, with last_game.ini at each round's end
  and the map's): every bot in a game with you (not a Career match's, not plain bots'), exactly as the
  game played them: `v=1`, then `[bots]` lines `name|when|games|archetype|traits`, traits as a
  `[people]` line's plus `sex=` and `named=1` (and a named bot's `voice=` / `micspam=`). Each one's line
  is replaced in place (games together: one more a map); others stay, at most 400, none older than 120
  days. A reader takes a shorter line as far as it goes and skips words and fields it doesn't know.
  It's a record only: who a bot is stays worked out as before (the kind kept for the name, the rest
  from the name and the lobby).
- Who they are: people_played.txt first, then last_game.ini, then worked out from the name with
  people.ini now; each row says which ("As you last played them, Dec 22" or "Worked out from their
  name"). The editor marks each field as played or set by you, with Reset per field and Reset all;
  several can be kept as they are, put back as played or unnamed at once. App routes: GET
  /api/tools/people/played, POST /played/edit {name, reset?, ...} and /played/bulk {names, action:
  keep|reset|unname} (save like Save; MCP asks).

## Voices (2.0)

- gm_botvoice: every bot gets one voice for good, by its name and who gm_people says it is (a man or a
  woman, its age, where it's from); no two bots on a server share one (`assigned.ini`, `retired.ini`).
  Every voice is invented: Qwen3-TTS voice design from a plain written description, blended and baked
  (experiments/bot-voice/cast), never a copy of a real person.
- **Ages:** a bot's voice fits the age it says in chat (gm_botchat's made-up life: kid 13-15, teen 15-19,
  adult 19-34, old 35-48, and about one old bot in ten a grandpa or grandma gamer of 72-88). Voice bands:
  kid 12-16, teen 15-21, adult 22-45, old 40-90, the very old voices (75-90) only for the grandpa gamers.
  First a voice of its band near its age, then any of its band, then the nearest age the pack has (a pack
  from before the 2.0 kid and very old voices). A kid or grandpa gamer on such a stand-in gets one of its
  own once the pack has it; every other stored voice stays. `gm_botvoice_selftest` checks the match.
- The voice pack (`addons/amxmodx/data/gm_botvoice`): `voices.ini`, `lines.ini`, `<voice>/<line>.lsv` (the
  made-ahead lines as the game's own voice packets), `<voice>/voice.spk` (the fingerprint), `voice.txt`
  (its calm pitch), `preview/`. The app downloads it once (botvoice/pack.rs, checked by sha256) and puts
  it into each game hosted on the computer before its bots talk; `gm_botvoice_reload` re-reads it.
- **Talk vs type** (`gm_botvoice_talk`, percent, 60 by default; a game setting, so per game and per server):
  with live lines ready, about that share of the bot chat lines people can hear is said on the mic
  instead of typed, kept to it as the game goes (a line that couldn't be said makes the next ones a
  little likelier). With the pack alone, every line the pack has is said and the rest typed. A line
  that's said isn't also typed. One speaker at a time: a line waits up to 3 s for the one before it
  (and for the host while he talks to the bots), else it's typed. A line is said only when every
  person it's for hears the bot (an all-chat line with the other team about and no all talk is typed);
  with dead bots' chat shown to everyone, a dead bot's voice reaches the living too.
- **Mic habit** per bot: loves talking, sometimes, rarely ("silent" bots never talk), shifting its
  share around the level (about x1.6, x1, x0.35). From who it is: how much it talks counts most, then
  its age (the young talk more), ego, warmth, a clan player, and a little of its name, so it's the same
  every game (gm_botvoice habit_from; the app's twin is botvoice::mic_habit). A Career player's or bot
  friend's card may set it; the app writes `mic.ini` (habit<TAB>name) before the night.
- A line the pack has ("nice one", "one B") is said from the pack. One it doesn't have can be made live
  (opt in, the app's AI & voice tab): ls-tts (app/tts-agent) runs Qwen3-TTS 1.7B CustomVoice on the player's own computer with
  the bot's fingerprint, a mood from the line's words and the made-ahead lines' quick pace; only chat
  bot chat already wrote (and filtered). The app measures a line's time once per place (card or
  processor) and tells the games `gm_botvoice_live` only where it's quick enough
  (`gm_botvoice_live_wait`, 2.5-4 s); a line not ready in time is typed.
- **Languages** (pack 2d): bots speak aloud in the voice model's languages: English, Chinese, French, German,
  Italian, Japanese, Korean, Portuguese, Russian and Spanish. Bot chat hands each line over with the language
  it wrote it in (`botvoice_say`'s lang, LS_LANG_DIR's code), and ls-tts is told that language: it isn't
  guessed from the letters (German typed without umlauts is plain ASCII and still German). A bot that chats in
  one of them gets a voice of that language's **native cast** (voices.ini's 6th field `native`: invented voices
  of people from there, VoiceDesign references in the language, baked like the rest; experiments/bot-voice/langs),
  from the pack's other voices only when the cast has none left that fits; its stored voice is picked again
  from the cast when it isn't of it, unless the app pinned it (`pinned.ini`: the card voices of the game about
  to start). Portuguese (Brazil and Portugal) and Chinese (simplified and traditional) share one cast each: the
  model has one Portuguese and one Chinese, and a fingerprint carries the timbre, not the accent. The casts
  have made-ahead lines too (the pack's lines their chat types, and each language's most typed lines), so
  they talk without live lines as well. ls-tts says a line the way players say it on a mic (speech.rs):
  text-speak in full ("vllt", "спс", "ㄱㄱ"), English place names spelled the way that language's players say
  them ("long a" in Russian: "лонг эй"), laughs laughed; slang and swearing as written. The line in chat
  keeps how it was typed. A line in any other language (Polish, Turkish, Ukrainian...) isn't made live: the
  model would garble it, so it's typed (a pack line, a clip of its own words, can still be said).
- **Mic spammers** (Bots › Mic spammers, and a server's Mic spammers tab: `gm_micspam` 0 off (the default) or 1
  on; `gm_micspam_bots` how many bots: 1 rare (about 1 in 25 of the average kind), 2 some (1 in 11), 3 lots (1 in 5);
  `gm_micspam_rate` how often they play: 1 now and then, 2 often, 3 constantly; `gm_micspam_music`,
  `gm_micspam_sounds`; a named bot's own **Mic spam** in Bot people, `micspam=never|music|sound` on its [people]
  line (gm_people's people_micspam): Never, or that kind whoever it is, still only while mic spam is on): a rare kind of person, the 1.6 pub player with HLDJ, HLSS or "Stereo Mix" on. Who is
  one comes from who the bot is (gm_botvoice spam_score_from: chatty, goofy or a troll, young, a show-off, a
  bit tilty, a music hobby; an admin, a clan player or someone older hardly ever) and its name, against the
  level, so it's the same bots every game and more of them at a higher level; "silent" bots never. A music hobby plays songs, a troll spams sounds, others either. A
  song plays 20 s to a minute (45%: typed "now playing: ..." or a [micspam_play] line); a sound once to
  four times in a row. When: freeze time, just after its kill, once it's dead, after the round, while
  waiting, and now and then at the wrong time (alive mid-round); a quarter as often while it's alive in a
  round, never in a clutch, its own pace between plays (songs every few minutes). In a Career match's live
  rounds only a bot whose personality really fits (score 7 or more), and rarely. It stops when a person
  who hears it says so, typed or with voice to text ("stop the music", "turn that off", "stop spamming";
  "stop" or "stfu" alone while it plays), quiet for 6-12 minutes, and for the rest of the map after a
  votekick is mentioned ("votekick", "kick him", "kick <its name>"). Other bots react now and then
  ([micspam_bad], [micspam_good], [micspam_spam], [micspam_funny] in botchat-voice.ini); told off, it stops
  about half the time ([micspam_stopped], [micspam_kick]). One speaker at a time: while it plays, other
  bots' lines are typed. Who hears it is the game's rule (teammates, all talk, the dead), and the
  scoreboard's mute holds for it and every bot voice (the client's vban). The host talking to the bots
  (Play voice) stops it.
  The soundboard is the app's (botvoice/micspam.rs, Bots > Mic spammers, up to 200 clips): your own MP3, WAV,
  Ogg or FLAC files, sound packs (a zip, rar or 7z, or a folder: each clip in it, a song or a sound by its
  length), tracks from the Sounds page (one at a time or all at once), and five clips Loner-Strike makes in
  code (CREDITS.md).
  Each is decoded, made mono at 24 kHz, trimmed, cut to 57 s, brought to about -20 dB (gated loudness, about
  7 dB above the voice pack's lines; a peak limiter at -2 dB, never above -18 dB) and encoded like the live lines (app/tts-agent/src/lsv.rs,
  Opus 32 kbps). The ones that are on go into every game hosted on the computer and the Linux servers:
  `addons/amxmodx/data/gm_micspam/clips.ini` (`id<TAB>music|sound<TAB>seconds<TAB>name`) and `<id>.lsv`;
  `gm_micspam_reload` re-reads them. Console: `gm_micspam_who`, `gm_micspam_play <bot> [clip]`,
  `gm_botvoice_selftest`.

## Stages

1. Rules over lines and the director, with the existing lines unchanged.
2. gm_people: traits, archetypes, typing style; the old letters map from archetypes.
3. Memory of people and between regulars.
4. Lines: about 1,700 to start, written per trait and situation, then more over time.
