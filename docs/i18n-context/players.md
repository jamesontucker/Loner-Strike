# players

The Players page: who is in the game or on the server right now, with admin actions per
player (kick, ban, mute, slay, slap, god mode, noclip, give weapon, teleport, roles) and a
live kill/chat feed. Read by hosts and server admins mid-game.

## Terms

- **kick** (remove from the server, they can rejoin), **ban** (block from rejoining), **mute** (block chat), **slay** (kill instantly), **slap** (small hit that knocks them), **freeze**, **respawn**, **spectate / spectators**: classic admin actions; use the words your CS admin community uses.
- **God mode**, **noclip**: cheats (invulnerable / fly through walls).
- **Bring to me** / **Go to them**: teleport the player to you / you to them.
- **SteamID**: the player's Steam ID (STEAM_0:…). STEAM_ID_LAN is the literal value for players without one; keep both.
- **role**: Owner, Admin, Moderator, VIP; server permission levels.
- **feed**: the live list of kills and chat.
- **Moderation**: the page with reports, bans, chat log.
- Keep: $16,000, Kevlar, Desert Eagle, Dual Elites (CS weapon names as the game shows them in your language).

## Keys

- Ban lengths (`hour`, `day`, `week`, `forever`) each have whole sentences: `banFor.*` (menu item "Ban for 1 day"), `banAsk.*` (the confirm question), `banned.*` (the toast after).
- `banAsk.*`: `{{more}}` is one of `banNote.*` (a sentence of its own).
- `menu.*`: items in a player's "…" menu. `menu.help`: submenu "Help and fun" (heal, money…).
- `busy.*`, `*ing` keys: busy labels.
- `tag.*`: tiny lowercase tags next to a player name (you, bot, god, noclip, frozen).
- `killFeed.*`: words in the kill feed: "died", "headshot", "(team)" marks team chat.
- `aBot`: tooltip on the bot tag. `you`/`show`/`everyone`: tiny group labels in the action bar.
- `vip.days30` / `vip.forever`: menu items.
- `roleIs`, `roleUntil`: `{{role}}` = a role name, `{{date}}` a date.
- `seen_*`: `{{count}}` visits, `{{date}}` first visit. `aka*`: `{{names}}` = other names they used.
- `copySteamIdFailed`: `{{steamid}}` is the raw ID.
- `reportsUnder`: keep `<tab>` (link to the Moderation tab).
- `weapons.*`: weapon names in the Give dropdown.
