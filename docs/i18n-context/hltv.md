# hltv

The "Spectators & demos" tab of a server. HLTV is Counter-Strike's spectator relay: people watch a
match live with a delay without taking a player slot, and it can record every map as a demo file
(a replay). The host turns it on, sets delay, spectator limit, port and password, and manages demos.

## Terms

- **HLTV**: product name, never translated. **broadcast**: what HLTV sends to watchers.
- **spectator / watcher**: someone watching through HLTV (not a player in the game).
- **delay**: how many seconds behind the live game watchers see (stops them telling a team where enemies are).
- **automatic camera**: HLTV's director camera.
- **demo**: a recorded match file (`.dem`), watched with `viewdemo <name>` in the game console.
- **port**: HLTV's own UDP port (27020 by default), separate from the game server's.
- **upload**: the host's internet upload speed (KB/s).
- **router / forward a port / firewall / provider**: home and hosting networking terms.
- Untranslated: HLTV, `viewdemo`, `connect` commands, port numbers, `{{game}}` folder names (`cstrike`, `czero`).

## Keys

- `hltv.running/starting/stopped/off`: status badge, short.
- `hltv.watching` / `hltv.recording` / `hltv.game` / `hltv.broadcast`: labels of fact rows; values come after.
- `hltv.of`: "{{spectators}} of {{slots}}" watchers now / maximum.
- `hltv.followingTheMatchBehind`: `{{delay}}` is a duration like "30 s". `hltv.followingNoDelay`: the same with no delay.
- `hltv.recordDemosSavesEveryMap`: label + `<span>` hint; `hltv.recordDemos` is the plain label.
- `hltv.thisServersFolderDoesntHave2`: `<TabLink>` is a link to the Health tab (translate its text the same as the tab).
- `hltv.turningOnHltv` etc.: busy toasts, `{{name}}` is the server name.
- `addresses.fromTheInternet/fromThisNetwork/fromThisComputer`: labels next to a `connect` address.
- `addresses.peopleOutsideYourNetworkUse` + `theInternetAddressAbove` or `yourInternetAddressWithPort` +
  `openUdpPortOnYour`: one sentence in three pieces; the last starts with ". ".
- `demos.isInYourGamesFolder`: `{{name}}` demo file, `{{game}}` game folder, `{{cmd}}` the console command.
- `demos.recordingNow`: " · recording now" appended to a demo's size and date.
- `demos.show` = show the file in the file manager; `demos.download` = download it from the server.
- `wholeNumber`: `{{what}}` is a field label.
