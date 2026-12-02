# games

Labels for bot styles and how well bots play each mode. Shown on Play (Bot style dropdown),
on mode cards, and in the in-game quick bar. Players pick a style to choose how human the
bots feel.

## Terms

- **Bot style**: a preset of how bots aim, react and behave, named after the kind of server it imitates.
- **lobby**: the group of players on a server for a match (not a waiting room).
- **bunnyhop**: CS jump movement trick; use the community word. **wallhacks, aimbots, spinbots, triggerbots, headshot**: cheat/CS jargon; use what players say (often kept in English).
- **regular**: a bot that keeps coming back, like a regular on a real server.

## Keys

- `botStyle.<n>`: style names in a dropdown; numbers are IDs, not an order. Keep names short and evocative: "Pub server" (public server), "Matchmaking", "LAN party", "Old-timers", "Locked in" (fully focused), "Gods", "Hackers" (cheaters).
- `botStyleNote.<n>`: one-line description for the style with the same number.
- `botNote.*`: small tag on a mode card: how well bots play it. `weak` "Best with a friend" = bots are poor, bring a person; `none` = no bot support.
- `botRatingInfo`: tooltip explaining those tags.
