# share: Share cards

The Share button on many pages (match results, stats, a squad of friends, a bot replay, a
weapon's facts) makes a picture "card" to post: pick a size for the network, add a caption,
then save, copy, open the system's share sheet, post to the user's own Discord channel by
webhook, or open X / Reddit / Bluesky with the caption filled in. Private details (addresses,
IDs, passwords) are left off the card. Tone: a social app's share dialog, short and friendly.

## Terms

- **card**: the picture made to share. **caption**: the text posted with it.
- **webhook** (Discord): keep the word as Discord's own UI in your language does; "Edit
  Channel", "Integrations", "Webhooks", "Copy Webhook URL" in `discordSetupHint` are Discord's
  menu names: use Discord's own translation for your language.
- **share sheet** (`sheet` "Share…"): the operating system's share menu.
- **Story**: the phone "story" format (Instagram/Snapchat stories): use the word those apps use.
- Keep untranslated: X, Reddit, Bluesky, Instagram, Mastodon, Discord, pixel sizes (1200 × 675).
- **squad**: the user's group of friends in game; **Hosting** = the user is hosting the game.
- **Ace**, **Multi-kill**, **MVP**-style words: CS/esports slang; keep what players say.

## Keys

- `button`, `size.*` (Wide, Square, Discord, Story, Whole page): tight buttons/segments.
- `sizeHint.*`: "1200 × 675: X, Bluesky, Reddit": keep numbers and names, translate the rest.
- `*.kicker`: a small label above the card's title ("Match result", "Stats", "Friends",
  "Replay"); short.
- `stats.*`, `facts.*`, `replay.*`: labels printed on the card itself; short.
  `replay.inSeconds` "in {{s}} seconds" follows a kill count ("3 kills in 4 seconds").
- `showName`: `{{name}}` is the player's in-game name.
- `hidden_*`: how many private details were left off.
- `privacy`, `captured`: trust notes; keep them reassuring and exact.
- `discordPlaceholder`: a URL: keep as is.
- `failed`: `{{reason}}` is English text from the system.
