# webStatus

The "Website, downloads & Discord" tab of a server on a Linux machine. It installs a small web
service on the machine that posts live status to Discord, gives players fast downloads, lets
helpers use Shared control, and lets the host show the server's status and a visit counter on
their own website. Read by a host who may be new to DNS, HTTPS and Cloudflare.

## Terms

- **the service**: the small web program the app installs on the server's machine.
- **address / hostname / domain**: a web name the host owns, like `status.example.com`; separate from
  the address players connect to in game.
- **fast downloads** (FastDL): players get missing maps, sounds and models over HTTP in seconds.
- **Shared control**: the sharing feature (see sharing.md); keep the same name.
- **webhook (URL)**: a Discord channel link the app posts to. **live status message**: one message kept up to date.
- **HTTPS certificate**, **DNS record (type A)**, **TCP ports 80 and 443**, **firewall**: web hosting terms.
- **Cloudflare Tunnel**, **Zero Trust**, **Networks**, **Tunnels**, **Install connector**, **public hostname**,
  **gray/orange cloud**, **SSL/TLS mode Full**, **Cloudflare Pages previews**: Cloudflare's own UI names;
  use what Cloudflare shows in your language or keep English.
- **visit counter**: counts page visits on the host's own site (no cookies).
- Untranslated: Caddy, Cloudflare, cloudflared, Discord, Hetzner, `sudo systemctl start cloudflared`,
  `cloudflared service install`, `http://localhost:{{port}}`, SSH, HTTPS, DNS.

## Keys

- `title.websiteDownloadsDiscord`: the tab name; must match servers:tabs.websiteDownloadsDiscord.
- `webStatus.settingUp/turningOff/notAnswering/running/off`: short status badges.
- `webStatus.dnsRecordAt` / `dnsRecordAtServer`: `{{domain}}` the site's address, `{{ip}}` the server's IP address.
- `webStatus.inCloudflareTheTunnelsPublic` and `addAPublicHostnameWith`: `<code>{{service}}</code>` is a
  `http://localhost:port` value (stays).
- `webStatus.settingUpInstalls`: `{{name}}` is "cloudflared" or "Caddy" (program names). `secretShow.*` / `secretHide.*`: the eye button's label next to each secret field.
- `webStatus.keepsAMessageInA`: `{{hookHowto}}` is the Discord webhook how-to sentence (servers:hookHowto).
- `webStatus.pasteStatusAndCounter`: `pasteTheStatusPageAddress` with the visit counter's sentence added.
- `webStatus.playingOn` / `playingOnBots`: preview of the status line, e.g. "My server, 5 of 20 playing on de_dust2 (3 bots)".
- `webStatus.yourAddress`: stands in for a domain not typed yet inside other sentences.
- `webStatus.visitCounterCountsEachVisit`: label + `<span>` hint.
- `hookField.webhookUrlFor`: placeholder text; `{{what}}` is `webStatus.theChannelForTheLive` or
  `webStatus.theChannelPeopleChatIn`.
- `portNote.portInUse`: `<code>` holds the `http://localhost:port` value to use in Cloudflare (stays).
- `health.notWorking`: `{{why}}` is a reason from the check (may be English).
- `secretInput.show/hide`: toggle on a password-like field.
