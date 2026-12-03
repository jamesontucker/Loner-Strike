# friends

The "Play with friends" page (and "Who can join" for a server): how friends connect to the
user's game or server: same network (LAN), Direct (router port via UPnP), playit.gg relay,
Tailscale, ZeroTier, Radmin VPN, Hamachi, or a server on a rented machine. Step-by-step
guides plus an invite message to copy and send to friends.

## Terms

- **LAN / LAN party / LAN tab**: local network; the LAN tab is in the game's Find Servers window. Use the game's own labels for "Find Servers" and "LAN" in your language.
- **port**, **router**, **UPnP**, **firewall**, **relay**, **virtual LAN**, **ping**: networking terms; use the common ones.
- **sharing**: making the game reachable through playit.gg (not file sharing).
- **dedicated server**: a separate server process that keeps running while you play.
- **console (~)**: the game's command console opened with the ~ key.
- **player slots**: how many players fit on a server.
- Keep: playit.gg, Tailscale, ZeroTier, Radmin VPN, Hamachi, Steam, Counter-Strike, Network ID, my.zerotier.com, tailscale.com/download, UDP, CrossOver.

## Keys

- `method.*.name`/`blurb`/`tag`: connection method cards. `tag` is a tiny badge ("LAN party", "UPnP", "Windows only").
- `invite.*`: the message the user copies and sends to friends: write it as the user speaking to a friend ("Join my game"). `{{game}}` game name, `{{name}}` server name, `{{pw}}` password.
- `playit.approve` + `playit.comeBack`: one sentence; the first is a link, `comeBack` starts with ", then".
- `playit.signUp`, `vlan.download`, `tailscale.letInNote`: keep `<link>`. `vlan.seeLan`, `lan.joinNote*`: keep `<b>`.
- `vlan.*`: shared steps for ZeroTier/Radmin/Hamachi; `{{app}}` = that app's name, `{{site}}` its website.
- `busy.*`: busy labels.
- `direct.elsewhere*`, `vps.firewall`: `{{port}}` = port number. `vps.note`: `{{name}}` server, `{{host}}` machine.
- `direct.sendNoteWho` / `sendNoteServer`: "Who can join" / "Your server" are section names on this page.
- `which.which`: link text "Which should I use?".
- `fullServer`: keep `<tab>` (link to the server's Overview tab).
- `makeRoom`: button that kicks bots so friends fit.
- `server.makeOne`: button that generates a password.
- `inGame`: `{{names}}` = players in the game.
- `cantGetIn`: keep `<link>`.
- `lanOnly`: quotes the server's Who can join tab and its options ("Anyone with the address", "Listed on Steam"): use the same words as `friends:titleServer` and the servers namespace (`servers:…anyoneWithTheAddress`, `…listedOnSteam`, `…whoCanJoin`).
