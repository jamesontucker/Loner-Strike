# Writing bot chat

How to write lines for the bots (plugins/configs/gamemodes/botchat*.ini) so they read like
people on a 2004-2007 Counter-Strike pub. The system itself is in docs/bot-people.md; check
your lines with `python3 scripts/botchat-lint.py`.

## What real pub chat was like

Measured in shooter chat logs of the time (BZFlag, CS studies) and what players remember:

- Tiny. 1.4 words a line on average. About 60% of lines are 1 to 3 words: "ns", "lol", "wtf",
  "gg", "nt", "rr", "owned". Full sentences are rare (under 15%).
- Mostly reactions to play (about 57%), then sorting out play (20%: "go b", "drop awp"),
  replies (10%), greetings (6%), technical moaning (6%: lag, reg, steam). Off-topic (school,
  work, WoW) about 1%, only when dead or between rounds.
- About half is emotional: happy, angry, mocking, sorry.
- Most of it happens dead, in freeze time and at round end. The dead commentate.
- Arguments are about cheating ("hax", "wallhack", "aimbot"), camping and AWPs. They pile
  up, then fizzle with a joke or a new round.
- Lowercase, no full stop, "u", "ur", "r", "y", "cuz", "dont", "im", "plz". Stretched letters
  (nooo, lolol), CAPS only when raging, "!!!" and "!!1". Emoticons :) :D :P xD ^^ -_- o_O.
- Typos from typing mid-fight, and lines cut off when the player dies ("nice sh").

## Era words (2003-2007)

Fine: gg, gl hf, ns, nt (2004 on), wp, gj, lol, lolz, rofl, lmao, omg, wtf, stfu, ffs, gtg,
brb, afk, cya, k, np, ty, thx, plz, owned, pwned, 0wned, pwnt, noob, n00b, newb, nub, hax,
h4x, haxor, wallhack, wh, aimbot, camper, awp whore, lagger, reg, choke, eco, ninja defuse,
c1 (= ok), zomg, teh, ftw, l33t (a few teens, half joking), "1.5 was better", "steam sucks"
(WON shut down July 2004, Steam was slow and fell over), "source beta" (Aug 2004),
"CZ bots", xfire, msn, vent, ts, IRC, wc3, WoW (2004 on), Halo 2, LAN, dial-up, 56k.

Don't: gg ez, ez as a taunt, rekt, rush b no stop, cyka blyat, huehue, kek, pog, yolo, sus,
ratio, noice, lit, u mad, epic fail, baited, based, cringe, simp, af, streamer talk, skins,
"ace" as the CS:GO term, "rtv" is fine but rarer before 2007.

Regions: Russians "blya", "suka", "davai", "bistro", "privet" (Latin letters, never Cyrillic);
Brazilians "kkkkk", "rsrs", "vlw" (thanks), "flw" (bye); Spanish "jajaja", "que lag"; Poles
"kurwa", "siema", "ja pierdole"; Swedes "fan", "hej"; Germans "scheisse", "hallo". Mostly
English with a word of their own when angry or happy. Mild non-native grammar, never mockery.

## How to write a line

- Write it plain and lowercase-ish. The bot adds its own style when it types: its laugh for
  "lol", text-speak, typos, emoticon, pet word, capitals. Don't bake those in.
- Short. If it's longer than 6 words, ask whether a real player would have typed it while
  dead with 3 seconds to spare.
- Not clever. Nobody on a pub is a comedy writer. A plain "lol" beats a punchline.
- Not uniformly nice or uniformly toxic. Mild, mixed, human. Insults are 2004-mild
  ("noob", "camper", "lol owned", "stfu"); nothing hateful, no slurs, nothing about race,
  sex, religion or disability.
- No facts that could contradict themselves later ("im 14", "i live in ohio"): keep them vague.
- Specific beats generic only when the condition makes it true: a line for `temper=tilty
  deaths>=3` can be bitter; a `*` line has to fit anyone.

## The format

    [section]
    conditions|text

Conditions, space separated (all must hold; more of them = more specific = chosen first):
- `*` anyone
- old personality letters (`ts` = tryhard or salty) and moods (`-` tilted/losing, `+` streak
  or winning, `^` just joined, `=` knows the person)
- traits: `warmth=cold|neutral|warm`, `ego=humble|normal|showoff`, `temper=chill|normal|tilty`,
  `talk=silent|quiet|normal|chatty|spammer`, `humor=none|dry|goofy|troll`,
  `age=kid|teen|adult|old`, `skill=newbie|average|good|pro`,
  `role=regular|drifter|admin|clan|afk`, `region=us|uk|de|se|pl|ru|br|fr|nl|es|au|fi|dk|lv|tr|ua|cn` (a bot of another language is from where it's spoken), `lang=en|de|es|lv|pl|bp|ru|tr|ua|cn` (the language it types in),
  `style=rusher|roamer|lurker|careful|camper|awper|knifer|nader|ninja|objective|weirdgun`,
  `hobby=wc3|wow|halo|school|work|cars|music|lan|cz|source|awp|sleep|food|girlfriend|footy|metal` (and the
  host's own in people.ini's `[hobbies]`),
  `arch=<archetype name from people.ini>`; with >= <= != for the ordered ones
- what's going on: `kills>=2` (this round), `deaths>=3` (in a row), `frags`, `kd>=1.5`,
  `alive<=1` (its team), `diff<=-3` (score), `vs>=3` (it killed the other one this map),
  `vsby>=3` (the other one killed it), `joined<=120` (seconds), `phase=dead|freeze|live|end`,
  `other=human|bot|none`, `team=t|ct`, `time=night|morning|day|evening`, `map=dust2`, `flag=name`
- memory (once gm_people remembers): `rel>=2` / `rel<=-2` (how it feels about the other one,
  -5..5), `fam>=3` (sessions together), `days>=7` (since it last saw them), `rival=1`
- options: `!odds=30` (only that often, percent), `!cd=300` (not again for that many
  seconds), `!once=map` (or `!once=session`), `!set=name/120` (raise a flag for 120 s that `flag=name` can check)

Text: placeholders {name} {other} {map} {place} {weapon} {hs} {carrier} {us} {them} {diff}
{timeleft} {nextmap} {tag} {hobby} (the hobby the line's `hobby=` names, else one of the bot's two at
random); inline choices {nice|ns|good one}; `@` at the start =
team chat; ` >tag` at the end asks the one it's about (or another bot) for a reply from
[r_tag]. Plain ASCII, no | outside {a|b}, under 100 characters (aim for under 40).

## Your own lines

Loner-Strike's own files are replaced by every update, so lines of your own go in **botchat-user.ini**,
one per language: `configs/gamemodes/botchat-user.ini` for English, `configs/gamemodes/botchat/<lang>/botchat-user.ini`
for a language (UTF-8 there, plain ASCII in English). Loner-Strike never ships that file and never writes
over it. gm_botchat reads it after its own files (at every map change, and on `gm_botchat_reload`):

    ; my lines
    [greet]
    arch=sk8_kid hobby=skate|anyone up for {hobby} after this map
    [kill]
    *|{nice|sick} one

    [_off]
    greet|*|hey
    death

    [_hobby]
    *|skate=skateboarding

- **Sections** add to Loner-Strike's (the same names, the same format and conditions as above). A section
  nothing in the game asks for is never said; a reply section of your own (`[r_mytag]`, asked for with
  ` >mytag`) works.
- **`[_off]`** turns Loner-Strike's lines off before yours are read: `section|conditions|text` the line
  written exactly so (as the shipped file has it), `section` alone every shipped line of that section (only
  yours are said there then). In a language's own file, `section` alone also keeps English out of it: bots
  typing that language say only your lines there, and nothing when none of yours fit (a single line turned
  off still lets English stand in when nothing else in the language fits). A line an update has changed isn't
  matched any more and is said again; the page tells you. To change one of Loner-Strike's lines, turn it off
  and add your own.
- **`[_hobby]`** is what bots call a hobby in that language for `{hobby}` (people.ini's `[hobbies]`;
  docs/bot-people.md, Hobbies): `*|id=word`. Yours win over Loner-Strike's (`style.ini`'s `[_hobby]`); in
  English there's no shipped one, so a hobby is its id until you name it.
- The game's limits: a section name of 47 characters, 1024 sections in all, 95 characters of conditions,
  127 bytes a line in English (255 in a language), 100 characters of text (180 bytes in a language), and a bot
  picks from the first 256 lines of a section that fit.

**The Bot chat page** (Library › Yours › Bot chat; tools/botchat.rs, views/tools/botchat) does all of this
without the syntax:

- Every section in plain words ("Joining the server", "It died", "Answer: money") under the files' headings,
  with how many of Loner-Strike's lines are on and how many are yours; a search over section names, notes
  and the lines themselves; filters for sections with your lines and with lines turned off.
- A section's lines with what each condition means ("is into skateboarding; it's dead; only 40% of the
  times it fits"). Loner-Strike's lines: **Turn off** / **Turn on**, **Turn off all of Loner-Strike's lines
  here**, and **Edit a copy** (turns the line off and starts one of yours from it). Yours: **Edit**, **Remove**.
- The line editor: what the bot types, with placeholders to put in and a choice `{a|b}`, **Team chat only**
  (`@`) and **Ask for a reply** (`>tag`); conditions added from pickers grouped as *Who says it* (kind of
  person, traits, hobby, man or woman, language, old personality letters and moods), *What's going on*
  (dead or alive, kills, deaths, the round, the side, the map, the mode...), *The one it's said to or about*
  (a person or a bot, how it feels about them, days together, moments...) and *How often* (`!odds`, `!cd`,
  `!once`), each said in words, with the line as the file writes it underneath. The preview: which of 60
  sample regulars (your named bots, then the regulars' names) could say it, what it waits on, and the line
  with its placeholders filled in for a few of them.
- Per language: the app's language when bots type in it, else English; **Lines in** picks another. A
  language without a section says English's (the page says how many).
- Problems are checked against the game's limits as you go (errors stop a save). **Save** backs the old file
  up (the app's botchat/backups, 10 kept) and makes a running game read it again; **More › Put back the
  previous file** restores it.
- Agents: GET /api/tools/botchat?lang=, POST /check {lang, mine?, line?}, /save {lang, mine}, /restore {lang}
  (asks). `gm_botchat_selftest` checks the file is read after Loner-Strike's, `[_off]`, and that nothing
  changes without it.
