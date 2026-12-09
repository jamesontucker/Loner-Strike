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
(Not `friends.ini`: in that folder it's the server name and join password of Server settings' Friends tab,
`gamesecrets.rs` FRIENDS. The app never touches it.)
```
; Written by Loner-Strike: your bot friends (Play > Friends). Changed by the app: don't edit.
[people]
Nap|joker|humor=dry temper=calm style=lurk aim=60 reflexes=55 aggression=40 teamwork=70
[friends]
; name|invited|team|always|kind
Nap|1|with|0|bot
Mira|0|random|0|real
```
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

LSFriend Nap
	Skill = 57
	Aggression = 40
	Teamwork = 70
	WeaponPreference = ...
	VoicePitch = 100
End
```
Skill comes from the card's stats the same way a Career night does it (`career::night::profile_skill`, `guns`), so a
friend is never stronger than a stranger with the same numbers.

### BotProfile_Friends.db (composed: the app for the first map, gamemodes.amxx for later maps)
`friends_profiles.db` + a blank line + the bot style's file for that mode and map (the file the game would have loaded).
First line: `// friends + <style file>` so it's only rewritten when the source changes. Used only when botfriends.ini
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
`rel` and `fam` are what that bot thinks of you (gm_people's numbers). The app shows it as "Who was in your last game"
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
- `add`: `/friend <name>` in game (a bot in this game, matched like `/friend nap`); the plugin answers in chat. When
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
