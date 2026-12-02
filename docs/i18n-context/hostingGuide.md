# hostingGuide

"Setting up a Linux server": a step-by-step guide on the Servers page, from renting a VPS to the
first game. The reader is a player who may never have rented a server or used SSH: they pick a
provider, make an SSH key, create the machine, open ports, add it in Loner-Strike, and keep it safe.

## Terms

- **VPS / machine / instance / droplet**: a rented Linux computer in a data center. "Instance" and
  "droplet" are what Oracle/AWS and DigitalOcean call it: keep those words as providers use them.
- **host (provider)**: the company renting the machine (Oracle Cloud, Hetzner, DigitalOcean, Vultr,
  AWS Lightsail). Not the same as "host" = the person running a server.
- **server**: the game server; "New server" is the app's button.
- **SSH key**: a key pair; the **public key** (`.pub`, starts with `ssh-ed25519`) goes to the provider,
  the **private key** (file without `.pub`) stays secret. **passphrase**: a password on the key.
- **fingerprint / known_hosts**: SSH's way to confirm it's your machine.
- **firewall / security list / security group**: provider network filters (keep the provider's names).
- **vCPU, GB, Mbps, x86, Arm, aarch64, AMD, Intel, IPv4, public IP**: technical units and names, stay.
- **service**: a background program on Linux (`systemd`), named in `<code>`.
- Untranslated: provider and product names, plan names (`VM.Standard.E2.1.Micro`, CX, CPX, CAX), Ubuntu 24.04,
  Terminal, PowerShell, Cmd+Shift+G, `~/.ssh`, `ubuntu`, `root`, `lsctl` commands, `0.0.0.0/0`,
  `ssh-keygen -R`, `~/.ssh/authorized_keys`, port numbers, GitHub.

## Keys

- Headings `hostingGuide.n1ChooseAHostAnd` ... `n6JoinAndManageIt`: numbered step titles; keep the number.
- `sizingTable.*`: table cells; `n1Vcpu`, `n1Gb`, `n5Mbps` are values (translate units only if your
  language writes them differently).
- `<code>`, `<code2>` ... `<code5>`: inline code (commands, user names, paths): keep the content as is,
  translate around them. `<b>` marks the bold lead-in of a bullet ("Your SSH key.").
- `hostingGuide.theAppOpensThePorts` + `0.0.0.0/0` + `hostingGuide.leaveSshTcp22Open`: one sentence
  around a code value; the second part starts with ").".
- `hostingGuide.user`: "· user {{user}}" after a provider name (default SSH user).
- `hostingGuide.pickANameTheGame`, `whoCanJoinListedOn`, `newServerAndPickA`: quote the app's own
  buttons and options ("New server", "My game", "Start fresh", "Listed on Steam", "Anyone with the address"):
  use the same translations as in servers.json.
- `hostingGuide.theFullGuideIsOn` + `github` link: one sentence.
- `providers.*`: per-provider tips; provider UI names (Networking, Firewalls, Change SSH key pair) stay as
  the provider shows them.
- `trouble.*`: pairs of a problem (in quotes when it's the game's own message, like
  "Failed to contact game server", which players see in English in the game: keep it in English)
  and its fix.
