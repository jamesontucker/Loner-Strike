# serverBrowser

"Find servers": a server browser inside the app, like the game's own. Tabs: Internet (servers
other Loner-Strike players list), Favorites, History, and LAN (games on your own network).
Read by a player looking for a server to join.

## Terms

- **server**: a game server to join. **join**: connect and play.
- **latency / ping**: network delay in milliseconds ("ms" stays).
- **slots**: how many players fit. **bots**: computer players.
- **Valve Anti-Cheat** (VAC): Valve's anti-cheat; "Secure" = VAC-protected server. Keep the name.
- **favorites**: saved servers. **LAN / your network**: same Wi-Fi or local network.
- Untranslated: Loner-Strike, Counter-Strike, Condition Zero, map names, `play.example.com`, `1.2.3.4:27015`.

## Keys

- `tabs.*`: tab labels, short.
- `serverBrowser.servers/game/players/bots/map/latency`: column headers, very short.
- `serverBrowser.ms` / `serverInfo.ms`: "{{ping}} ms".
- `serverBrowser.noReply`: shown in the latency column when a server didn't answer.
- `ago.min/h/d`: compact relative times for "Last played" ("5 min ago"); no plural forms in source,
  use an abbreviation that works for any number.
- `count_*` + `hidden`: "12 servers" + ", 3 hidden by filters" in a status line.
- `filterBar.lessThanMs`: latency filter option.
- `serverInfo.serverInfo`: dialog title, `{{server}}` is the server's name.
- `serverInfo.secure` / `notSecure`: VAC status values.
- `addServer.playExampleComOr1`: input placeholder (example address), keep.
- `empty.*`: empty-list help text; "On the Loner-Strike server list" and "Who can join" quote UI names
  from the servers namespace: use the same translation.
