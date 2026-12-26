# Bot friends (2.0.0)

Design: `~/loner-strike-bench/season-mockup/BEYOND-CAREER.md` section 1 (approved 2026-12-08, Discord note 2026-12-09).
Decisions: friends can be made after real players (personality-only chat, no claims about the real person);
friends are NOT stronger than strangers (a friend plays at its own card's level).

## Pieces
- **App** (`app/src-tauri/src/botfriends.rs`): the saved list (`<app dir>/botfriends.json`), at most 32 friends, at most 8
  invited at once. A friend is a `.lsplayer` card (`career::rosters::PlayerFile`, plus `arch`) and things that stay
  on this computer: kind (`bot` met in a game, `made`, `real` made after a real player), invited, always bring, team
  (`with` / `against` / `random`), added, and the shared history (games together, last played, affinity, kills each way).
  Export = the card only (`.lsplayer`, no history). Import = a `.lsplayer` as a new friend (kind `made`).
- **Plugins**: `gamemodes` (profile file with friends first + `bot_add` by name, team placement), `gm_pubserver`
  (never renames, churns or quota-kicks a friend), `gm_people` (friends' fixed people, affinity starts high and moves
  slowly, `/friend`, last game list, rare unfriend), `gm_botchat` (greet by name, chat to you more, banter, defend you,
  stick with you / trade you), `gm_tactics` (more likely to follow your calls when Tactics isn't on Always),
  `gm_humanbots` (friends never cheat outside a Hackers lobby).
- **Career** (`app/src-tauri/src/career/friends.rs`, route `POST /api/career/:id/friends`): friends offered as first
  recruits (a tryout candidate you already know: numbers shown, `friend` = the friend's id) and as ringers (one per
  night, for the next scrim or match before it starts; short of four starters the ringer fills the gap, otherwise a
  starter you pick sits out; after that night, or turned down, the ringer goes home and the starter is back).
- **App routes** (`/api/botfriends`): list (GET; applies friend_events.txt and last_game.ini), add (from the last
  game by name, or a made card with kind made/real), update (invited, always, team; `dismiss` clears unfriend notes),
  remove (asks agents), import (a .lsplayer's text), `GET /api/botfriends/:id/export` (the card). Never a path.

"You" for friends is the person playing in the app's game: the listen server's host (player 1 on a listen server).
On a dedicated server there are no friends files, so nothing changes there.

## Files (all in `addons/amxmodx/data/gamemodes/` of the game the app plays)

### botfriends.ini (app writes; on every change to the list and before every Play start)
(Renamed from `friends.ini` by the plugins half, 2026-12-09: `data/gamemodes/friends.ini` is already the server
name and join password of Server settings' Friends tab (JSON, a secret file: `servers.rs`, `gamesecrets.rs`,
`gamemodes.sma` migrate_secret). Every plugin reads `botfriends.ini`.)
```
; Written by Loner-Strike: your bot friends (Play > Friends). Changed by the app: don't edit.
[people]
Nap|joker|humor=dry temper=calm style=lurk aim=60 reflexes=55 aggression=40 teamwork=70
[friends]
; name|invited|team|always|kind
Nap|1|with|0|bot
Mira|0|random|0|real
```
- Names never contain `|` (it separates fields): the plugins match a player called `GG | Glacier` to `GG / Glacier`,
  and write names with `/` in its place everywhere (events, last game).
- `[people]` lines are gm_people's fixed-people format (name|archetype or -|traits and numbers). gm_people reads the
  `[people]` of this file in every game (not only Career nights), so a friend is the same person everywhere.
- `[friends]` lists every friend (invited or not): a friend who turns up as a regular is still a friend.
  `invited` 1: the plugin brings them into this game. `kind real`: chat lines never claim things about the real person
  (no "real" facts; personality only), same as Career.
- Missing or empty file: no friends, every plugin behaves as before.

### friends_profiles.db (app writes, with botfriends.ini)
Bot profile blocks for the invited friends only, with their own template so the blocks stand alone:
```
// Written by Loner-Strike: your invited bot friends. Changed by the app: don't edit.
Template LSFriend
	Skill = 60
	...every attribute set...
End

LSFriend "Nap"
	Skill = 57
	Aggression = 40
	Teamwork = 70
	WeaponPreference = ...
	VoicePitch = 100
End
```
The name is quoted (as Career's are): the game splits words on spaces, and an unquoted name with a space
stops the whole file there (2.0.1 fix: only the friends before it loaded, and the bot count fell to theirs).
Skill comes from the card's stats the same way a Career night does it (`career::night::profile_skill`, `guns`), so a
friend is never stronger than a stranger with the same numbers.

### BotProfile_Friends.db (composed: the app for the first map, gamemodes.amxx for later maps)
In `addons/amxmodx/data/gamemodes/` like the others; `bot_profile_db` is that relative path
(`addons/amxmodx/data/gamemodes/BotProfile_Friends.db`).
`friends_profiles.db` + a blank line + the bot style's file for that mode and map (the file the game would have loaded).
First line: `// friends + <style file>`. gamemodes.amxx compares the whole file with what it would write (that line,
friends_profiles.db, a blank line, the style file) and rewrites it only when something differs, so a new invite with
the same style is picked up too. Style file = the bot style's file for the next map's mode (botplay.ini's
`_Solo`/`_Hold` variant), else the roster picked in the menu, else `BotProfile.db`. If the map loaded another file,
gamemodes.amxx reloads the first map once (as it already does for the bot style), so nobody is brought in from a
file without the friends' blocks. Used only when botfriends.ini
has someone invited and the profiles file exists, and never on a Career night (`+localinfo ls_career`).
It lives in the data folder like the other files: the app starts the map with
`bot_profile_db "addons/amxmodx/data/gamemodes/BotProfile_Friends.db"` (a path in the game folder). With no bot
style set, the style's file is the game's own `BotProfile.db`. The app removes friends_profiles.db while nobody is
invited.

### last_game.ini (gm_people writes; at each round end and map end)
```
map=de_dust2
mode=classic
when=<unix seconds>
[players]
; name|archetype|traits with aim= reflexes= aggression= teamwork=|kills|deaths|rel|fam|bot|friend
Nap|joker|humor=dry temper=calm aim=60 reflexes=55 aggression=40 teamwork=70|12|9|3|4|1|1
```
`rel` and `fam` are what that bot thinks of you (gm_people's numbers). Everyone but you is listed: people too
(`bot` 0, archetype `-`, empty traits, rel/fam 0), and players who left during the map (as they were when they left).
Bots are listed by their own name (no clan tag; a renamed newcomer's real one). The traits are every trait
(`warmth= ego= temper= talk= humor= age= skill= role= region= style=`), `hobby=` twice, then `aim= reflexes=
aggression= teamwork=` (a fixed person's own; else aim/reflexes from how good it plays: gm_humanbots' level or the
skill trait, and aggression/teamwork as the brain is told). Written as a `.part` file and renamed. The app shows it as "Who was in your last game"
(Play, after a game) with Add friend, and updates the friends' history from it (games together, affinity, kills).
The app counts a game once: the same map and mode written again within 3 hours with nobody's numbers lower is the
same game (only the new kills and deaths are added); `when` going back or numbers going down is a new game.
A bot added from this list gets a card from its traits: `style=` gives the position (rusher/ninja/knifer entry,
awper awp, lurker/roamer lurk, careful/camper anchor, else support), `temper=` the nerve (chill 75, normal 62,
tilty 50), utility 60, then the usual budget.

### friend_events.txt (gm_people appends; the app reads and then empties it)
```
add|Nap|joker|humor=dry temper=calm aim=60 reflexes=55 aggression=40 teamwork=70|<unix>
unfriend|Nap|tk|<unix>
```
- Until the app empties the file, every plugin applies it on top of botfriends.ini's `[friends]` (an `add` is a
  friend already, not invited; an `unfriend` isn't one any more), so a friend made in game counts at once.
- `add`: same traits as last_game.ini. `/friend <name>` in game (a bot in this game, matched like `/friend nap`); the plugin answers in chat. When
  botfriends.ini already lists 32, the plugin says the list is full and writes nothing.
- `unfriend`: rare and earned: a friend you keep teamkilling or insulting (affinity to you at -3 or lower, after
  several teamkills or insults in a day). The bot says why in chat once; reason `tk` or `insult`.

## In game
- **Invites**: at map start gamemodes.amxx lowers `bot_quota` by the number of invited friends not yet in the game,
  then `bot_add_ct` / `bot_add_t` / `bot_add` "<name>" each (always-bring ones first; at most the bot count), so the
  count still says how many bots there are and the rest fill as today. Queued commands only (`server_cmd`), never
  `server_exec`.
- **Team**: `with` you, `against` you, `random`: placed just before a round starts (like gm_clans: swap with a
  non-friend bot so team sizes stay), only in plain team modes, never in a match/scrim.
- **Greet** you by name when you join (or when they join and you're there).
- **Chat to you more**: more lines aimed at you, more replies to what you type (inside the director's budgets).
- **Banter** with you and with other friends; **defend you** in chat when someone insults or blames you.
- **Stick with you**: on some rounds a teammate friend shadows/trades you (the "trade me" order), never forced in a bad spot.
- **Your calls**: when Tactics isn't on Always listen, a friend is more likely to go along with "Let's do" and
  suggestions; never a guarantee.
- **Affinity** starts high (rel 3 the first time) and moves at a third of the usual speed; good and bad.
- **Never cheat** outside a Hackers lobby.

## Plugins (what's built, friends-120-pl)
- `include/ls_friends.inc`: reading botfriends.ini (+ friend_events.txt), matching a player to a friend (name
  without its clan tag, any case; a `(1)Nap` is someone else), and "you".
- **You**: cvar `gm_friends_you "<name>"` (registered by gm_people; a bench server stands a bot in for you). Empty:
  the listen server's host (player 1). A dedicated server with it empty has no "you": no greetings, no affinity
  change, no last_game.ini.
- **gamemodes**: BotProfile_Friends.db as above (map start, settings changes, bot style off/on, roster change).
  Invites at 4.3 s (after the saved bot count is back, before gm_pubserver's few-at-a-time joins at 6 s); on a
  listen server it waits for the host. Already full: `bot_quota` down first, the adds 1 s later; bots still joining:
  `bot_quota <full count - n>` then the adds; quota mode `match`: adds, then the count set back. `bot_add_t`/`_ct`
  when the friend is with/against you and you're on a team (plain team modes), else `bot_add`. Team placement 3.6 s
  after a round ends (gm_clans is 3.5 s): a dead friend on the wrong side swaps with a dead non-friend bot on the
  side it wants, or moves when that side is two or more short. Log lines: `Friends: bringing <name> (bot_add_ct)`,
  `Friends: <name> moved to CT (with you)`, `Friends: wrote BotProfile_Friends.db (friends + <style>)`.
- **gm_pubserver**: a friend's profile name is kept (no regular name, no tweak); an invited friend's name is never
  handed to another bot; friends never churn out, are never picked to make room, and are left out of clan sides.
- **gm_people**: botfriends.ini's `[people]` read in every game (before Career's people_fixed.ini, which wins);
  first time as a friend: rel 3 (vault `#fr|<name>`); a friend's feelings about you move at a third (remainder
  carried). `/friend <name>` (say, say_team), `friend <name>` (console), `gm_friend <name>` (server console, as
  you): only you; chat answers `PPL_FRIEND_*` (loner_en.txt) and the bot says a `[friend_added]` line. Unfriend: a
  teamkill or an insult/accuse note from you counts (vault `#unf|<name>`, per day); at 3 in a day with rel <= -3.
  Natives: `people_is_friend(id)`, `people_friend_kind(id)` (0 none, 1 bot, 2 made, 3 real), `people_you()`,
  `people_friends_you()` (how many friends are in the game). Line condition `friend=1` (this bot is your friend,
  said to you) / `friend=2` (two friends).
- **gm_botchat**: sections in `configs/gamemodes/botchat-friends.ini`: `friend_hi` (a friend joins, you're here),
  `friend_welcome` (you join), `friend_banter` (to you), `friend_pals` (to another friend), `friend_defend` (to
  whoever trash-talked you), `friend_trade` (team chat as it sticks with you), `friend_added`, `friend_unfriend_tk`,
  `friend_unfriend_insult`. Friend lines to you: x1.8 chance and x1.5 bid, inside the director's caps; replies to
  what you type x1.4 with friends in; friends weigh x3 as the one answering you; chat requests to a friend +0.25
  (`req_odds`). On 30% of rounds (brain, not a match/deathmatch/steered mode) a teammate friend that isn't carrying
  the bomb, holding an AWP, on an order, in a fight or busy with its role gets the "trade me" order on you.
- **gm_humanbots**: a friend is never picked as the occasional hacker (and loses it if it was).
- **gm_tactics**: on "Let's do" with Tactics not on Always, it sets `bot_ls_plan_friends "<odds> <id> ..."` (each
  friend on your side: odds + 55% of what's left, at most 97) before `ls_plan call`, when the brain has that cvar.
  **Brain follow-up needed** (not in the plugins): the plan's per-bot roll (`cs_bot_ls_plans.cpp`, `Assign`:
  `if (s.odds < 100 && RANDOM_LONG(1, 100) > s.odds) continue;`) should use the cvar's odds for a bot listed there.
  Until then a friend goes along with a plan at the team's odds; chat requests (follow, cover, hold, go b...) already
  favor friends.
- Not changed for friends anywhere: aim, reflexes, skill, the profile's numbers (friends play at their own card's
  level).

## AI Conversation and friends made after a real player (2026-12-10)
The user's rule: a friend made "after a real player" (kind `real`) is a fictional character with that personality
only, and the chat model is told so; it never makes claims about the real person.
- Trained model (gm_botchat, `gm_ai_model`): that bot's system line gets "<Name> is a fictional character with this
  personality only: never claim anything about the real person the name comes from." (`MODEL_PRE_FICTION`, the same
  for its warm-up and its asks, so the cache holds), and its `[card]` drops the made-up age/city/job for
  "fictional character, personality only".
- The app's model (`POST /api/botchat/reply`): the plugin sends `"fictional": true`; `smartchat/reply.rs` adds it to
  the line about who the bot is (`FICTION`) and a rule to the system prompt (`FICTION_RULE`), and the Try it trained
  prompt says it too. Tests: `fictional_friend_is_told_so`.
- Written lines: {age} {city} {job} lines (asked how old, where from, what job) are shrugged off for such a friend
  ("lol not telling") instead of a made-up life that would read as facts about the person.

## Memories (memory step 1, 2026-12-10)
Friends use the moments and nicknames of docs/bot-people.md ("Moments and nicknames"): half a friend's hellos to you
bring up a shared moment from another day ([memory_hi]), a third of its banter ([memory_banter]); "again" lines
come at full odds from a friend (0.7 from others). AI Conversation's [memory] line has the 2 strongest moments and the
nickname.
