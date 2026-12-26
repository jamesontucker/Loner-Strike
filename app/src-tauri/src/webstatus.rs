//! Website status for a server on a Linux machine (a VPS): a tiny service on the machine
//! that tells a website the server's live name, map and players, and can count visits.
//!
//! On the machine: webstatus.py (stdlib Python) at /opt/lonerstrike-status/status.py,
//! root-owned, run by `lonerstrike-<id>-status` as its own system user
//! (lonerstrike-status: no login, no home, no sudo) on 127.0.0.1:<port>, with its visit
//! count in /var/lib/lonerstrike-status/<id>. It asks the game on the same machine with
//! A2S_INFO over UDP.
//!
//! HTTPS in front of it, one of two ways:
//! - "caddy": Caddy from the distro (or Caddy's own apt repo), one site block per server in
//!   /etc/caddy/loner-strike.d/<id>.caddy, TCP 80 and 443 opened in the machine's firewall.
//!   Caddy gets the certificate itself once the DNS record points at the machine.
//! - "tunnel": a Cloudflare Tunnel the host made in Cloudflare's dashboard; cloudflared
//!   (Cloudflare's apt repo) runs as `lonerstrike-<id>-tunnel` with the tunnel's token in a
//!   root-only file. Nothing is opened in the firewall.

use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::servers::{self, Entry};
use axum::extract::Path as UrlPath;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get as route_get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::net::{IpAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;

/// The service itself, written to the machine as /opt/lonerstrike-status/status.py
pub const STATUS_PY: &str = include_str!("webstatus.py");

/// The service's own system user on the machine
pub const USER: &str = "lonerstrike-status";
/// [Caps] A status page answer is a few hundred bytes; the domain is one the person typed.
const MAX_STATUS_ANSWER: u64 = 1 << 20;

const SCRIPT: &str = "/opt/lonerstrike-status/status.py";
const DATA: &str = "/var/lib/lonerstrike-status";
/// Root-only folder for tunnel tokens on the machine
const SECRETS: &str = "/etc/lonerstrike-status";
const CADDY_DIR: &str = "/etc/caddy/loner-strike.d";
const CADDY_IMPORT: &str = "import /etc/caddy/loner-strike.d/*.caddy";
/// Status services take ports from here up, one per server on a machine
const FIRST_PORT: u16 = 8090;
const LAST_PORT: u16 = 8189;
const MAX_ORIGINS: usize = 10;

// ---- settings --------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    /// The status page's host name, like status.example.com
    pub domain: String,
    /// Sites allowed to read the answers (https://example.com)
    pub origins: Vec<String>,
    /// Counts visits at /visit
    pub counter: bool,
    /// "caddy" (its own HTTPS, TCP 80 and 443) or "tunnel" (a Cloudflare Tunnel)
    pub mode: String,
    /// The port on 127.0.0.1 the service listens on, picked once and kept (a tunnel's
    /// hostname in Cloudflare points at it)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Tunnel mode with the app's own cloudflared service (from a token pasted in the app);
    /// false: a Cloudflare Tunnel already on the machine (the stock cloudflared.service,
    /// set up by hand), which the app uses but never changes or removes
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub own_tunnel: bool,
    /// Players' downloads (sv_downloadurl) served from the game folder at /fastdl
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fastdl: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { enabled: false, domain: String::new(), origins: Vec::new(), counter: false, mode: "caddy".into(), port: None, own_tunnel: false, fastdl: false }
    }
}

impl Settings {
    pub fn is_unset(&self) -> bool {
        *self == Settings::default()
    }
    /// Reached from the internet (Caddy or a tunnel in front): only with an address. Without
    /// one the service runs for the Discord messages alone.
    pub fn public(&self) -> bool {
        !self.domain.is_empty()
    }
    fn tunnel(&self) -> bool {
        self.public() && self.mode == "tunnel"
    }
    /// The app runs its own cloudflared for this server
    fn own_tunnel(&self) -> bool {
        self.tunnel() && self.own_tunnel
    }
}

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}-status")
}

/// Where players download from with fast downloads on (sv_downloadurl; the game adds the
/// file's path after a /).
pub fn fastdl_url(domain: &str) -> String {
    format!("https://{domain}/fastdl")
}

/// The game folder as the service sees it: bound in read-only, inside its own data folder.
fn fastdl_mount(id: &str) -> String {
    format!("{DATA}/{id}/files")
}

pub fn tunnel_unit(id: &str) -> String {
    format!("lonerstrike-{id}-tunnel")
}

const DOMAIN_HELP: crate::i18n::Msg = crate::i18n::Msg::new("webstatus.enterNameLikeStatus", "Enter a name like status.example.com.");

/// A host name for the status page: at least two labels, letters, digits and dashes,
/// not an IP address. Comes back lowercase.
pub fn clean_domain(text: &str) -> Result<String, String> {
    let t = text.trim().trim_end_matches('.').to_ascii_lowercase();
    let t = t.strip_prefix("https://").or_else(|| t.strip_prefix("http://")).unwrap_or(&t).trim_end_matches('/').to_string();
    if t.is_empty() || t.len() > 253 || !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
        return Err(DOMAIN_HELP.en());
    }
    let labels: Vec<&str> = t.split('.').collect();
    let label_ok = |l: &&str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-');
    if labels.len() < 2 || !labels.iter().all(label_ok) || labels.last().unwrap().chars().all(|c| c.is_ascii_digit()) {
        return Err(DOMAIN_HELP.en());
    }
    Ok(t)
}

/// A site allowed to read the answers: https://host[:port], https://*.suffix (any subdomain
/// of it, like Cloudflare Pages' previews), or http://localhost[:port] for trying a site on
/// your own computer. No path. Comes back lowercase, without a final /.
pub fn clean_origin(text: &str) -> Result<String, String> {
    let bad = || crate::i18n::Msg::new("webstatus.notASiteAddress", "\"{{site}}\" isn't a site address. Enter one like https://example.com.").arg("site", text.trim()).en();
    let t = text.trim().trim_end_matches('/').to_ascii_lowercase();
    let (scheme, rest) = t.split_once("://").ok_or_else(bad)?;
    let (host, port) = match rest.rsplit_once(':') {
        Some((h, p)) => {
            if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) || p.parse::<u16>().map_or(true, |n| n == 0) {
                return Err(bad());
            }
            (h, Some(p))
        }
        None => (rest, None),
    };
    let local = host == "localhost" || host == "127.0.0.1";
    if let Some(suffix) = host.strip_prefix("*.") {
        if scheme != "https" {
            return Err(crate::i18n::Msg::new("webstatus.useHttps", "Use https:// for {{host}}.").arg("host", &host).en());
        }
        clean_domain(suffix).map_err(|_| bad())?;
        return Ok(match port {
            Some(p) => format!("https://{host}:{p}"),
            None => format!("https://{host}"),
        });
    }
    match scheme {
        "https" => {}
        "http" if local => {}
        "http" => return Err(crate::i18n::Msg::new("webstatus.useHttpsSiteOwn", "Use https:// for {{host}}. Only a site on your own computer (localhost) can use http://.").arg("host", &host).en()),
        _ => return Err(bad()),
    }
    if !local {
        clean_domain(host).map_err(|_| bad())?;
    }
    Ok(match port {
        Some(p) => format!("{scheme}://{host}:{p}"),
        None => format!("{scheme}://{host}"),
    })
}

/// A Cloudflare Tunnel token as pasted: the token alone, or the whole
/// `cloudflared service install <token>` line Cloudflare shows (the token is its last word).
pub fn clean_token(text: &str) -> Result<String, String> {
    let t = text.split_whitespace().last().unwrap_or("");
    let ok = (40..=4096).contains(&t.len()) && t.chars().all(|c| c.is_ascii_alphanumeric() || "+/=_-".contains(c));
    if !ok {
        return Err(crate::i18n::Msg::new("webstatus.thatDoesntLookLikeA", "That doesn't look like a tunnel token. Copy it from the tunnel's Install connector page in Cloudflare: the long text after cloudflared service install.").en().into());
    }
    Ok(t.to_string())
}

/// Another server on the same machine.
fn same_machine(me: &Entry, o: &Entry) -> bool {
    // (by address or SSH identity: one machine can be saved as its IP and as a host name)
    o.id != me.id && o.remote.as_ref().zip(me.remote.as_ref()).is_some_and(|(a, b)| crate::remote::same_machine(a, b))
}

/// A new service's port: not one the app's other servers on that machine have, and with
/// nothing listening there on it or on its shared control port (ls-control: + PORT_OFFSET)
/// now (`busy`: the machine's TCP ports in use).
fn pick_port(me: &Entry, all: &[Entry], busy: &std::collections::BTreeSet<u16>) -> Option<u16> {
    let taken: Vec<u16> = all.iter().filter(|o| same_machine(me, o)).filter_map(|o| o.web_status.port).collect();
    let control = crate::control::agent::PORT_OFFSET;
    (FIRST_PORT..=LAST_PORT).find(|p| !taken.contains(p) && !busy.contains(p) && !busy.contains(&p.saturating_add(control)))
}

/// The port the service has, or the one it would get.
pub fn port_of(me: &Entry, all: &[Entry]) -> u16 {
    let taken: Vec<u16> = all.iter().filter(|o| same_machine(me, o)).filter_map(|o| o.web_status.port).collect();
    match me.web_status.port {
        Some(p) if !taken.contains(&p) => p,
        _ => (FIRST_PORT..=LAST_PORT).find(|p| !taken.contains(p)).unwrap_or(LAST_PORT),
    }
}

/// The port shown before the service is installed: the one Install will take, so also
/// passing over ports something already listens on at the machine (asked over SSH, at most
/// once a minute per server). Once installed, the one it has.
/// The port each server's form last showed before its service was installed (preview_port), and
/// when: Install takes that one while it's still free (C10: the form showed 8091, Install took 8092).
static SEEN: std::sync::Mutex<Option<std::collections::HashMap<String, (std::time::Instant, u16)>>> = std::sync::Mutex::new(None);

/// The port the form showed for a server not installed yet, if it showed one.
fn shown_port(id: &str) -> Option<u16> {
    SEEN.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|m| m.get(id)).map(|(_, p)| *p)
}

/// The first install's port: the one the form showed while nothing took it since, else the next free one.
fn install_port(me: &Entry, all: &[Entry], busy: &std::collections::BTreeSet<u16>, shown: Option<u16>) -> Option<u16> {
    let taken: Vec<u16> = all.iter().filter(|o| same_machine(me, o)).filter_map(|o| o.web_status.port).collect();
    let control = crate::control::agent::PORT_OFFSET;
    shown.filter(|p| (FIRST_PORT..=LAST_PORT).contains(p) && !taken.contains(p) && !busy.contains(p) && !busy.contains(&p.saturating_add(control))).or_else(|| pick_port(me, all, busy))
}

fn preview_port(e: &Entry, all: &[Entry]) -> u16 {
    use std::time::Instant;
    let (Some(r), None) = (e.remote.as_ref(), e.web_status.port) else { return port_of(e, all) };
    if let Some((at, p)) = SEEN.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|m| m.get(&e.id).copied()) {
        if at.elapsed() < Duration::from_secs(60) {
            return p;
        }
    }
    let p = match crate::remote::listening(r) {
        Ok((_, tcp)) => install_port(e, all, &tcp, shown_port(&e.id)).unwrap_or_else(|| port_of(e, all)),
        Err(_) => return port_of(e, all),
    };
    SEEN.lock().unwrap_or_else(|x| x.into_inner()).get_or_insert_with(Default::default).insert(e.id.clone(), (Instant::now(), p));
    p
}

/// The service has a job: something reached at its address, or Discord messages to send.
fn needs_something(s: &Settings, discord: bool) -> bool {
    s.public() || discord
}

/// Checks and tidies new settings for server `me` (`all`: every server).
pub fn validate(mut s: Settings, me: &Entry, all: &[Entry]) -> Result<Settings, String> {
    if me.remote.is_none() {
        return Err(crate::i18n::Msg::new("webstatus.websiteDownloadsDiscordServers", "Website, downloads & Discord is for servers on a Linux machine.").en().into());
    }
    if s.mode != "tunnel" {
        s.mode = "caddy".into();
    }
    s.domain = if s.domain.trim().is_empty() { String::new() } else { clean_domain(&s.domain)? };
    let mut origins: Vec<String> = Vec::new();
    for o in s.origins.iter().filter(|o| !o.trim().is_empty()) {
        let o = clean_origin(o)?;
        if !origins.contains(&o) {
            origins.push(o);
        }
    }
    if origins.len() > MAX_ORIGINS {
        return Err(crate::i18n::Msg::new("webstatus.enterAtMostSites", "Enter at most {{max}} sites.").arg("max", &MAX_ORIGINS).en());
    }
    s.origins = origins;
    if s.enabled {
        // only what's reached from the internet needs an address: fast downloads, the
        // website's status and counter (and shared control for helpers, which follows the
        // address when there is one). Discord messages go out from the server on their own.
        if s.domain.is_empty() {
            if s.fastdl {
                return Err(crate::i18n::Msg::new("webstatus.fastDownloadsNeedAnAddress", "Fast downloads need an address, like files.example.com. Players' games download from it.").en().into());
            }
            if s.counter || !s.origins.is_empty() {
                return Err(crate::i18n::Msg::new("webstatus.showingStatusWebsiteNeeds", "Showing the status on your website needs an address, like status.example.com.").en().into());
            }
        }
        if s.counter && s.origins.is_empty() {
            return Err(crate::i18n::Msg::new("webstatus.theVisitCounterCountsVisits", "The visit counter counts visits to your website. Enter your site under Sites that may show it, like https://example.com.").en().into());
        }
        if let Some(o) = all.iter().find(|o| o.id != me.id && o.web_status.enabled && o.web_status.domain == s.domain) {
            return Err(crate::i18n::Msg::new("webstatus.addressAlreadyUsed", "\"{{name}}\" already uses {{host}}. Pick another address.").arg("name", &o.name).arg("host", &s.domain).en());
        }
    }
    // picked once and kept, so a tunnel's hostname in Cloudflare stays right
    let probe = Entry { web_status: s.clone(), ..me.clone() };
    s.port = Some(port_of(&probe, all));
    Ok(s)
}

/// A name for the status page next to the server's public address: status.<its domain>.
pub fn suggested_domain(public_address: Option<&str>) -> Option<String> {
    let host = public_address?.split(':').next()?.to_ascii_lowercase();
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return None;
    }
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    match labels.len() {
        0 | 1 => None,
        2 => Some(format!("status.{}", labels.join("."))),
        _ => Some(format!("status.{}", labels[1..].join("."))),
    }
}

// ---- the tunnel token (kept on this computer, like the app's other secrets) -------------

fn token_path(id: &str) -> PathBuf {
    crate::sys::app_dir().join("secrets").join(format!("tunnel-{id}.token"))
}

pub(crate) fn save_token(id: &str, token: &str) -> Result<(), String> {
    let p = token_path(id);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("webstatus.couldntSaveTheToken", "Couldn't save the token ({{reason}}).").arg("reason", &e).en())?;
    }
    std::fs::write(&p, token).map_err(|e| crate::i18n::Msg::new("webstatus.couldntSaveTheToken", "Couldn't save the token ({{reason}}).").arg("reason", &e).en())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub(crate) fn read_token(id: &str) -> Option<String> {
    std::fs::read_to_string(token_path(id)).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Forgets a server's tunnel token and Discord links (the server was deleted).
pub fn forget_token(id: &str) {
    let _ = std::fs::remove_file(token_path(id));
    for kind in HOOKS {
        let _ = std::fs::remove_file(hook_path(kind, id));
        let _ = std::fs::remove_file(removed_path(kind, id));
    }
}

// ---- Discord (webhook links, kept on this computer like the tunnel token) ---------------

/// "live": the message kept up to date with the server's status; "busy": where it says
/// people have come on to play
pub const HOOKS: [&str; 2] = ["live", "busy"];

fn hook_path(kind: &str, id: &str) -> PathBuf {
    crate::sys::app_dir().join("secrets").join(format!("discord-{kind}-{id}.url"))
}

/// A link the host emptied here that the server may still have: kept until a script that takes
/// it off the server finishes (a failed or unreachable apply tries again next time), or a new
/// link is saved. Without it, a removal that didn't reach the server looked like a link this
/// computer never had (Unknown), which is left on the server.
fn removed_path(kind: &str, id: &str) -> PathBuf {
    crate::sys::app_dir().join("secrets").join(format!("discord-{kind}-{id}.removed"))
}

pub(crate) fn read_hook(kind: &str, id: &str) -> Option<String> {
    std::fs::read_to_string(hook_path(kind, id)).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

pub(crate) fn save_hook(kind: &str, id: &str, url: Option<&str>) -> Result<(), String> {
    let p = hook_path(kind, id);
    let Some(url) = url else {
        let _ = std::fs::remove_file(&p);
        let gone = removed_path(kind, id);
        if let Some(d) = gone.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        return std::fs::write(&gone, b"").map_err(|e| crate::i18n::Msg::new("webstatus.couldntSaveTheDiscordLink", "Couldn't save the Discord link ({{reason}}).").arg("reason", &e).en());
    };
    let _ = std::fs::remove_file(removed_path(kind, id));
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("webstatus.couldntSaveTheDiscordLink", "Couldn't save the Discord link ({{reason}}).").arg("reason", &e).en())?;
    }
    std::fs::write(&p, url).map_err(|e| crate::i18n::Msg::new("webstatus.couldntSaveTheDiscordLink", "Couldn't save the Discord link ({{reason}}).").arg("reason", &e).en())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// The saved Discord links, so diagnostics can leave them out.
pub fn saved_hooks(id: &str) -> Vec<String> {
    HOOKS.iter().filter_map(|k| read_hook(k, id)).collect()
}

/// A Discord webhook link as pasted (Channel settings, Integrations, Webhooks, Copy Webhook
/// URL): https://discord.com/api/webhooks/<id>/<token>, without anything after it.
pub fn clean_hook(text: &str) -> Result<String, String> {
    // (the same steps as the app's pages: WebStatus.tsx HOOK_HOWTO)
    const HELP: crate::i18n::Msg = crate::i18n::Msg::new("webstatus.notADiscordWebhookLink", "That isn't a Discord webhook link. In Discord, open the channel's settings (Edit Channel), then Integrations, then Webhooks. Make a new webhook and press Copy Webhook URL.");
    let t = text.trim();
    let rest = ["https://discord.com/api/webhooks/", "https://discordapp.com/api/webhooks/", "https://ptb.discord.com/api/webhooks/", "https://canary.discord.com/api/webhooks/"]
        .iter()
        .find_map(|p| t.strip_prefix(p))
        .ok_or_else(|| HELP.en())?;
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let mut parts = rest.split('/');
    let (Some(hid), Some(token)) = (parts.next(), parts.next()) else { return Err(HELP.en()) };
    let ok_id = !hid.is_empty() && hid.len() <= 25 && hid.chars().all(|c| c.is_ascii_digit());
    let ok_token = (20..=100).contains(&token.len()) && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !ok_id || !ok_token || parts.next().is_some_and(|x| !x.is_empty()) {
        return Err(HELP.en());
    }
    Ok(format!("https://discord.com/api/webhooks/{hid}/{token}"))
}

// ---- what runs on the machine ----------------------------------------------------------

/// The status service's systemd unit. `discord`: which webhook links it has (HOOKS order),
/// read through systemd's credentials from root-only files, and the address people join.
/// `fastdl`: the game folder on the machine (a placeholder the install script fills in), bound
/// in read-only so the service can serve players' downloads from it.
pub fn status_unit_text(id: &str, listen: u16, game_port: u16, origins: &[String], counter: bool, discord: [bool; 2], address: &str, fastdl: Option<&str>) -> String {
    let mut counter = if counter { format!(" --counter {DATA}/{id}/visits.txt") } else { String::new() };
    // (no sites: no --origins at all, an empty value would take the next option's place)
    let origins = if origins.is_empty() { String::new() } else { format!(" --origins {}", origins.join(",")) };
    let mut load = String::new();
    if let Some(dir) = fastdl {
        // "-": a game folder that isn't there yet doesn't stop the status page
        load.push_str(&format!("BindReadOnlyPaths=-{dir}:{}\n", fastdl_mount(id)));
        counter.push_str(&format!(" --fastdl {}", fastdl_mount(id)));
    }
    for (kind, on) in HOOKS.iter().zip(discord) {
        if on {
            load.push_str(&format!("LoadCredential=discord-{kind}:{SECRETS}/discord-{kind}-{id}.url\n"));
        }
    }
    if discord.iter().any(|on| *on) {
        counter.push_str(&format!(" --discord-state {DATA}/{id}/discord.json --unit lonerstrike-{id}"));
        if !address.is_empty() {
            counter.push_str(&format!(" --address {address}"));
        }
    }
    format!(
        "[Unit]
Description=Loner-Strike website status {id}
After=network-online.target
Wants=network-online.target

[Service]
User={USER}
Group={USER}
{load}ExecStart=/usr/bin/python3 {SCRIPT} --listen {listen} --game {game_port}{origins}{counter}
Restart=always
RestartSec=5
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
ReadWritePaths={DATA}/{id}
RestrictAddressFamilies=AF_INET AF_INET6{unix}
CapabilityBoundingSet=
AmbientCapabilities=
MemoryMax=64M

[Install]
WantedBy=multi-user.target
",
        // looking up discord.com can go through systemd-resolved's socket
        unix = if discord.iter().any(|on| *on) { " AF_UNIX" } else { "" }
    )
}

/// cloudflared for one server's tunnel, as a throwaway user. `token_file`: this cloudflared
/// takes --token-file (the token comes in through systemd's credentials, from a root-only
/// file); otherwise the token is read from a root-only environment file. Either way it never
/// shows in the process list.
pub fn tunnel_unit_text(id: &str, token_file: bool) -> String {
    let (load, exec) = if token_file {
        (format!("LoadCredential=token:{SECRETS}/tunnel-{id}.token"), "/usr/bin/cloudflared tunnel --no-autoupdate run --token-file %d/token".to_string())
    } else {
        (format!("EnvironmentFile={SECRETS}/tunnel-{id}.env"), "/usr/bin/cloudflared tunnel --no-autoupdate run".to_string())
    };
    format!(
        "[Unit]
Description=Loner-Strike website status tunnel {id}
After=network-online.target
Wants=network-online.target

[Service]
DynamicUser=yes
{load}
ExecStart={exec}
Restart=always
RestartSec=5
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX AF_NETLINK
CapabilityBoundingSet=
AmbientCapabilities=
MemoryMax=256M

[Install]
WantedBy=multi-user.target
"
    )
}

/// Caddy's site block: only /status and /visit go to the service, /control/… to the
/// server's shared control service (control/agent.rs: helpers' apps, with /control taken
/// off, small bodies only), everything else is a 404.
pub fn caddy_site(domain: &str, port: u16, fastdl: bool) -> String {
    let files = if fastdl { " /fastdl/*" } else { "" };
    let control = port.saturating_add(crate::control::agent::PORT_OFFSET);
    format!(
        "# Loner-Strike website status. Written by the app; changes here are replaced.
{domain} {{
\theader -Server
\t@status path /status /visit{files}
\thandle @status {{
\t\treverse_proxy 127.0.0.1:{port} {{
\t\t\theader_down -Server
\t\t}}
\t}}
\thandle_path /control/* {{
\t\trequest_body {{
\t\t\tmax_size 64KB
\t\t}}
\t\treverse_proxy 127.0.0.1:{control} {{
\t\t\theader_up -CF-Connecting-IP
\t\t\theader_down -Server
\t\t}}
\t}}
\thandle {{
\t\trespond 404
\t}}
}}
"
    )
}

/// What the scripts below say when they fail (`fail "..."`, read back as @@FAIL): templates the
/// reply middleware recognizes (i18n::annotate), byte for byte what the script prints with the
/// shell's and @NAME@ values in the placeholders
#[allow(dead_code)]
const SCRIPT_TEXTS: [crate::i18n::Msg; 9] = [
    crate::i18n::Msg::new("webstatus.script.noSudo", "The user {{user}} can't use sudo without a password, which this needs."),
    crate::i18n::Msg::new("webstatus.script.noPython", "Python 3 isn't on the server. Update Valve's server files on the server's Health tab (that installs it too), then try again."),
    crate::i18n::Msg::new("webstatus.script.noCaddy", "Couldn't install Caddy, the web server that gives the status page HTTPS."),
    crate::i18n::Msg::new("webstatus.script.portsTaken", "Another program already uses port 80 or 443 on the server (a web server?). Stop it, or pick Cloudflare Tunnel."),
    crate::i18n::Msg::new("webstatus.script.caddyRefused", "Caddy didn't accept the settings. Is {{domain}} already used in /etc/caddy/Caddyfile?"),
    crate::i18n::Msg::new("webstatus.script.noCloudflared", "Couldn't install cloudflared, Cloudflare's tunnel program."),
    crate::i18n::Msg::new("webstatus.script.cloudflaredMissing", "cloudflared isn't where it should be (/usr/bin/cloudflared)."),
    crate::i18n::Msg::new("webstatus.script.serviceDidntStart", "The status service didn't start ({{reason}})."),
    crate::i18n::Msg::new("webstatus.script.tunnelNotRunning", "The Cloudflare Tunnel on this machine (cloudflared) isn't running. Start it with sudo systemctl start cloudflared, or paste a tunnel token in the app."),
];

/// The start of every script: sudo (or root without it), apt, and failing with a reason.
const HEAD: &str = r#"set -eu
fail() { echo "@@FAIL $*"; exit 3; }
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ "$1" = -n ] && shift; "$@"; }
sudo -n true 2>/dev/null || fail "The user $(whoami) can't use sudo without a password, which this needs."
apt_get() { sudo env DEBIAN_FRONTEND=noninteractive NEEDRESTART_MODE=a apt-get -o DPkg::Lock::Timeout=600 "$@" </dev/null; }
"#;

/// Takes away the Caddy site block (Caddy itself stays installed).
const DROP_CADDY: &str = r#"if [ -f @CADDY_DIR@/@ID@.caddy ]; then
  sudo rm -f @CADDY_DIR@/@ID@.caddy
  if systemctl is-active --quiet caddy; then sudo systemctl reload caddy >/dev/null 2>&1 || true; fi
fi
"#;

/// Takes away the tunnel (cloudflared itself stays installed).
const DROP_TUNNEL: &str = r#"sudo systemctl disable --now @TUNIT@ >/dev/null 2>&1 || true
sudo rm -f /etc/systemd/system/@TUNIT@.service @SECRETS@/tunnel-@ID@.token @SECRETS@/tunnel-@ID@.env
"#;

const INSTALL_SERVICE: &str = r#"echo "@@STEP service"
[ -x /usr/bin/python3 ] || fail "Python 3 isn't on the server. Update Valve's server files on the server's Health tab (that installs it too), then try again."
# its own user: no login, no home, no sudo
id -u @USER@ >/dev/null 2>&1 || sudo useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin @USER@
sudo install -d -o root -g root -m 755 /opt/lonerstrike-status @DATA@
sudo install -d -o @USER@ -g @USER@ -m 750 @DATA@/@ID@
sudo install -d -o root -g root -m 755 @DATA@/@ID@/files
sudo tee @SCRIPT@ >/dev/null <<'LSPY'
@PY@LSPY
sudo chown root:root @SCRIPT@
sudo chmod 644 @SCRIPT@
@UNIT_WRITE@# the game folder is under this user's home: its full path goes in now
sudo sed -i "s|@GAME_DIR@|$HOME/@SERVER_DIR@|" /etc/systemd/system/@UNIT@.service
"#;

const INSTALL_CADDY: &str = r##"echo "@@STEP caddy"
if ! command -v caddy >/dev/null; then
  for i in 1 2 3; do apt_get update -qq >/dev/null 2>&1 && break; sleep 10; done
  if ! apt-cache policy caddy 2>/dev/null | grep -q 'Candidate: [0-9]'; then
    # not in this release's own packages: Caddy's official repository
    apt_get install -y -qq curl gnupg ca-certificates >/dev/null
    curl -fsSL --proto '=https' https://dl.cloudsmith.io/public/caddy/stable/gpg.key | sudo gpg --dearmor --yes -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
    curl -fsSL --proto '=https' https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt | sudo tee /etc/apt/sources.list.d/caddy-stable.list >/dev/null
    apt_get update -qq >/dev/null 2>&1 || true
  fi
  apt_get install -y -qq caddy >/dev/null || fail "Couldn't install Caddy, the web server that gives the status page HTTPS."
fi
other=$(sudo ss -Hltnp 2>/dev/null | awk '$4 ~ /:(80|443)$/' | grep -v '"caddy"' || true)
[ -z "$other" ] || fail "Another program already uses port 80 or 443 on the server (a web server?). Stop it, or pick Cloudflare Tunnel."

echo "@@STEP firewall"
if command -v iptables >/dev/null; then
  for p in 80 443; do
    if ! sudo iptables -C INPUT -p tcp --dport $p -j ACCEPT 2>/dev/null; then
      # above a final REJECT rule if there is one (Oracle's images have one)
      pos=$(sudo iptables -L INPUT --line-numbers -n | awk '$2=="REJECT" {print $1; exit}')
      if [ -n "$pos" ]; then sudo iptables -I INPUT "$pos" -p tcp --dport $p -j ACCEPT
      else sudo iptables -A INPUT -p tcp --dport $p -j ACCEPT; fi
    fi
  done
  if command -v netfilter-persistent >/dev/null; then sudo netfilter-persistent save >/dev/null 2>&1 || true
  elif [ -d /etc/iptables ]; then sudo sh -c 'iptables-save > /etc/iptables/rules.v4'; fi
fi
if command -v ufw >/dev/null && sudo ufw status | grep -q "Status: active"; then sudo ufw allow 80/tcp >/dev/null; sudo ufw allow 443/tcp >/dev/null; fi

echo "@@STEP site"
sudo mkdir -p @CADDY_DIR@
sudo tee @CADDY_DIR@/@ID@.caddy >/dev/null <<'LSCADDY'
@CADDY_SITE@LSCADDY
CF=/etc/caddy/Caddyfile
# Caddy's own example page (the file as installed) is replaced; anything else is kept
stock=$(grep -v '^[[:space:]]*#' "$CF" 2>/dev/null | tr -d ' \t' | grep -v '^$' | tr '\n' '|' || true)
if [ ! -s "$CF" ] || [ "$stock" = ':80{|root*/usr/share/caddy|file_server|}|' ]; then
  printf '%s\n' "# Written by Loner-Strike: each status page has a file in @CADDY_DIR@" "@IMPORT@" | sudo tee "$CF" >/dev/null
elif ! sudo grep -qxF "@IMPORT@" "$CF"; then
  printf '\n%s\n' "@IMPORT@" | sudo tee -a "$CF" >/dev/null
fi
if ! sudo caddy adapt --config "$CF" --adapter caddyfile >/dev/null 2>&1; then
  sudo rm -f @CADDY_DIR@/@ID@.caddy
  fail "Caddy didn't accept the settings. Is @DOMAIN@ already used in /etc/caddy/Caddyfile?"
fi
"##;

const INSTALL_TUNNEL: &str = r#"echo "@@STEP cloudflared"
if ! command -v cloudflared >/dev/null; then
  apt_get install -y -qq curl ca-certificates >/dev/null
  sudo install -d -m 755 /usr/share/keyrings
  curl -fsSL --proto '=https' https://pkg.cloudflare.com/cloudflare-main.gpg | sudo tee /usr/share/keyrings/cloudflare-main.gpg >/dev/null
  echo 'deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main' | sudo tee /etc/apt/sources.list.d/cloudflared.list >/dev/null
  for i in 1 2 3; do apt_get update -qq >/dev/null 2>&1 && break; sleep 10; done
  apt_get install -y -qq cloudflared >/dev/null || fail "Couldn't install cloudflared, Cloudflare's tunnel program."
fi
[ -x /usr/bin/cloudflared ] || fail "cloudflared isn't where it should be (/usr/bin/cloudflared)."
@WRITE_TOKEN@if /usr/bin/cloudflared tunnel run --help 2>&1 | grep -q -- '--token-file'; then
  sudo rm -f @SECRETS@/tunnel-@ID@.env
  sudo tee /etc/systemd/system/@TUNIT@.service >/dev/null <<'LSUNIT'
@TUNNEL_FILE@LSUNIT
else
  sudo sh -c 'umask 077; printf "TUNNEL_TOKEN=%s\n" "$(cat @SECRETS@/tunnel-@ID@.token)" > @SECRETS@/tunnel-@ID@.env'
  sudo tee /etc/systemd/system/@TUNIT@.service >/dev/null <<'LSUNIT'
@TUNNEL_ENV@LSUNIT
fi
"#;

/// The tunnel's token: root-only, sent through this script's input (never on a command line).
const WRITE_TOKEN: &str = r#"sudo install -d -o root -g root -m 700 @SECRETS@
sudo sh -c 'umask 077; cat > @SECRETS@/tunnel-@ID@.token' <<'LSTOKEN'
@TOKEN@
LSTOKEN
"#;

/// A token this computer doesn't have (the tunnel was set up from another one): the server's.
const KEEP_TOKEN: &str = r#"sudo test -s @SECRETS@/tunnel-@ID@.token || fail "This computer doesn't have the tunnel's token, and the server has none. Paste the tunnel's token from Cloudflare."
"#;

/// The Discord links: root-only, sent through this script's input (never on a command line).
const DISCORD_HOOK: &str = r#"sudo install -d -o root -g root -m 700 @SECRETS@
sudo sh -c 'umask 077; cat > @SECRETS@/discord-@KIND@-@ID@.url' <<'LSHOOK'
@HOOK@
LSHOOK
"#;

const START: &str = r#"echo "@@STEP start"
sudo systemctl daemon-reload
sudo systemctl enable @UNIT@ >/dev/null 2>&1
sudo systemctl restart @UNIT@
@FRONT@
sleep 3
systemctl is-active --quiet @UNIT@ || fail "The status service didn't start ($(sudo journalctl -u @UNIT@ -n 1 --no-pager -o cat 2>/dev/null))."
@CHECK_FASTDL@@CHECK_FRONT@
echo "@@STEP ready"
"#;

/// Tunnel mode with the machine's own Cloudflare Tunnel: it has to be running.
const USE_EXISTING: &str = r#"systemctl is-active --quiet cloudflared || fail "The Cloudflare Tunnel on this machine (cloudflared) isn't running. Start it with sudo systemctl start cloudflared, or paste a tunnel token in the app.""#;

/// Is there a Cloudflare Tunnel on the machine the host set up by hand (the stock
/// cloudflared.service)? "running", "stopped", or None when there's none.
fn existing_tunnel(r: &crate::remote::RemoteInfo) -> Result<Option<&'static str>, String> {
    let (_, out) = crate::remote::exec_quick(r, "if systemctl is-active --quiet cloudflared; then echo running; elif [ -f /etc/systemd/system/cloudflared.service ] || [ -f /lib/systemd/system/cloudflared.service ]; then echo stopped; else echo none; fi")?;
    Ok(match out.trim() {
        "running" => Some("running"),
        "stopped" => Some("stopped"),
        _ => None,
    })
}

fn fill(t: &str, id: &str) -> String {
    t.replace("@CADDY_DIR@", CADDY_DIR)
        .replace("@IMPORT@", CADDY_IMPORT)
        .replace("@SECRETS@", SECRETS)
        .replace("@SCRIPT@", SCRIPT)
        .replace("@DATA@", DATA)
        .replace("@USER@", USER)
        .replace("@TUNIT@", &tunnel_unit(id))
        .replace("@UNIT@", &unit(id))
        .replace("@ID@", id)
}

/// A secret this computer hands the server (a Discord link, the tunnel's token).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Secret<'a> {
    /// This computer has it: written to the server
    Set(&'a str),
    /// The host took it away here, now: taken off the server too
    Removed,
    /// This computer doesn't have it (set up from another computer, or a move without the
    /// passwords and webhooks): the server's own copy stays as it is, and is used if it's there.
    /// (An update from a second computer took the Discord links off the server and froze
    /// the status messages: 2.0.0)
    Unknown,
}

impl Secret<'_> {
    fn known(&self) -> Option<bool> {
        match self {
            Secret::Set(_) => Some(true),
            Secret::Removed => Some(false),
            Secret::Unknown => None,
        }
    }
}

/// The shell that writes the status unit: with a Discord link this computer doesn't know, the
/// unit follows what's on the server (its credential line and flags only when the server
/// has the link), one unit text for each way it can be.
fn unit_write_sh(id: &str, hooks: [Secret; 2], text: impl Fn([bool; 2]) -> String) -> String {
    let unit = format!("/etc/systemd/system/{}.service", unit(id));
    let write = |t: String| format!("sudo tee {unit} >/dev/null <<'LSUNIT'\n{t}LSUNIT\n");
    if hooks.iter().all(|h| h.known().is_some()) {
        return write(text(hooks.map(|h| h.known() == Some(true))));
    }
    let mut sh = String::from("# a Discord link this computer doesn't have stays as the server has it\n");
    for (kind, h) in HOOKS.iter().zip(hooks) {
        match h.known() {
            Some(on) => sh.push_str(&format!("lsd_{kind}={}\n", on as u8)),
            None => sh.push_str(&format!("lsd_{kind}=0; if sudo test -s {SECRETS}/discord-{kind}-{id}.url; then lsd_{kind}=1; fi\n")),
        }
    }
    sh.push_str(&format!("case \"$lsd_{}$lsd_{}\" in\n", HOOKS[0], HOOKS[1]));
    for both in [[false, false], [true, false], [false, true], [true, true]] {
        // (only the ways this computer leaves open)
        if hooks.iter().zip(both).any(|(h, on)| h.known().is_some_and(|k| k != on)) {
            continue;
        }
        sh.push_str(&format!("{}{})\n{};;\n", both[0] as u8, both[1] as u8, write(text(both))));
    }
    sh.push_str("esac\n");
    sh
}

/// Sets up (or updates) the status service and its HTTPS front on the machine, taking away
/// the other front if it was used before. `token` is needed for a tunnel. Safe to run again.
/// Progress lines start with @@STEP; a failure with @@FAIL.
/// `game`: the server's game folder name (cstrike or czero), for fast downloads.
/// `token`: the app's own tunnel's (with own_tunnel; Unknown keeps the server's copy). `hooks`:
/// the Discord links (HOOKS order): only one the host Removed here is taken off the server.
pub fn install_sh(id: &str, s: &Settings, listen: u16, game_port: u16, token: Secret, hooks: [Secret; 2], address: &str, game: &str) -> String {
    let mut sh = String::from(HEAD);
    // (the script and unit go in as they are: substitutions happen before, in the template)
    let service = fill(INSTALL_SERVICE, id).replace("@SERVER_DIR@", &format!("{}/{game}", crate::remote::server_dir(id)));
    let unit_sh = unit_write_sh(id, hooks, |discord| status_unit_text(id, listen, game_port, &s.origins, s.counter, discord, address, s.fastdl.then_some("@GAME_DIR@")));
    sh.push_str(&service.replacen("@PY@", STATUS_PY, 1).replacen("@UNIT_WRITE@", &unit_sh, 1));
    for (kind, hook) in HOOKS.iter().zip(hooks) {
        match hook {
            Secret::Set(url) => sh.push_str(&fill(DISCORD_HOOK, id).replace("@KIND@", kind).replacen("@HOOK@", url, 1)),
            Secret::Removed => sh.push_str(&format!("sudo rm -f {SECRETS}/discord-{kind}-{id}.url\n")),
            Secret::Unknown => {}
        }
    }
    // fast downloads: the service has to see the game folder's maps
    let check = if s.fastdl {
        format!("{} -c 'import json,urllib.request,sys; sys.exit(0 if json.load(urllib.request.urlopen(\"http://127.0.0.1:{listen}/status\", timeout=5)).get(\"fastdl\") else 1)' || fail \"Fast downloads can't read the server's game folder. Is the server set up on this machine?\"\n", crate::remote::PYTHON)
    } else {
        String::new()
    };
    let sh_start = |t: String| t.replace("@CHECK_FASTDL@", &check);
    if !s.public() {
        // no address: only the service (for Discord), nothing in front of it
        sh.push_str(&fill(DROP_CADDY, id));
        sh.push_str(&fill(DROP_TUNNEL, id));
        sh.push_str(&sh_start(fill(START, id)).replace("@FRONT@", "").replace("@CHECK_FRONT@", ""));
    } else if s.tunnel() && !s.own_tunnel() && !matches!(token, Secret::Set(_)) {
        // the Cloudflare Tunnel already on the machine (cloudflared.service): used, never changed
        sh.push_str(&fill(DROP_CADDY, id));
        sh.push_str(&fill(DROP_TUNNEL, id));
        sh.push_str(&sh_start(fill(START, id)).replace("@FRONT@", "").replace("@CHECK_FRONT@", USE_EXISTING));
    } else if s.tunnel() {
        sh.push_str(&fill(DROP_CADDY, id));
        let t = fill(INSTALL_TUNNEL, id);
        sh.push_str(
            &t.replacen("@TUNNEL_FILE@", &tunnel_unit_text(id, true), 1)
                .replacen("@TUNNEL_ENV@", &tunnel_unit_text(id, false), 1)
                .replacen("@WRITE_TOKEN@", &match token {
                    Secret::Set(t) => fill(WRITE_TOKEN, id).replacen("@TOKEN@", t, 1),
                    // a token this computer doesn't have: the one on the server, if it's there
                    _ => fill(KEEP_TOKEN, id),
                }, 1),
        );
        let tu = tunnel_unit(id);
        sh.push_str(
            &sh_start(fill(START, id))
                .replace("@FRONT@", &format!("sudo systemctl enable {tu} >/dev/null 2>&1\nsudo systemctl restart {tu}"))
                .replace(
                    "@CHECK_FRONT@",
                    &format!("systemctl is-active --quiet {tu} || fail \"The tunnel didn't start ($(sudo journalctl -u {tu} -n 1 --no-pager -o cat 2>/dev/null)). Check the token.\""),
                ),
        );
    } else {
        sh.push_str(&fill(DROP_TUNNEL, id));
        sh.push_str(&fill(INSTALL_CADDY, id).replace("@DOMAIN@", &s.domain).replacen("@CADDY_SITE@", &caddy_site(&s.domain, listen, s.fastdl), 1));
        sh.push_str(
            &sh_start(fill(START, id))
                .replace("@FRONT@", "sudo systemctl enable caddy >/dev/null 2>&1 || true\nsudo systemctl reload-or-restart caddy || fail \"Caddy didn't start. Something else may be using port 80 or 443.\"")
                .replace("@CHECK_FRONT@", "systemctl is-active --quiet caddy || fail \"Caddy didn't start. Something else may be using port 80 or 443.\""),
        );
    }
    sh
}

/// Turns the status page off: the service and the tunnel stopped and their units gone,
/// Caddy's site block gone (Caddy stays). The visit count is kept for next time.
pub fn off_sh(id: &str) -> String {
    let mut sh = String::from("[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ \"$1\" = -n ] && shift; \"$@\"; }\n");
    sh.push_str(&format!("sudo systemctl disable --now {} >/dev/null 2>&1 || true\n", unit(id)));
    sh.push_str(&format!("sudo rm -f /etc/systemd/system/{}.service\n", unit(id)));
    sh.push_str(&fill(DROP_TUNNEL, id));
    sh.push_str(&fill(DROP_CADDY, id));
    sh.push_str(&format!("sudo rm -f {SECRETS}/discord-live-{id}.url {SECRETS}/discord-busy-{id}.url\n"));
    sh.push_str("sudo systemctl daemon-reload\n");
    sh
}

/// For removing a server: everything off_sh does, and its visit count too.
pub fn remove_sh(id: &str) -> String {
    format!("{}sudo rm -rf {DATA}/{id}\n", off_sh(id))
}

// ---- applying --------------------------------------------------------------------------

/// The Discord links as this computer knows them (HOOKS order): the link, and whether the host
/// emptied it here without the server having been told yet.
fn hooks_here(id: &str) -> ([Option<String>; 2], [bool; 2]) {
    (HOOKS.map(|k| read_hook(k, id)), HOOKS.map(|k| read_hook(k, id).is_none() && removed_path(k, id).exists()))
}

fn hook_secrets<'a>(urls: &'a [Option<String>; 2], removed: [bool; 2]) -> [Secret<'a>; 2] {
    [0, 1].map(|i| match (&urls[i], removed[i]) {
        (Some(url), _) => Secret::Set(url),
        (None, true) => Secret::Removed,
        (None, false) => Secret::Unknown,
    })
}

/// A script that took these links off the server finished: nothing left to tell it.
fn removals_done(id: &str, removed: [bool; 2]) {
    for (kind, gone) in HOOKS.iter().zip(removed) {
        if gone {
            let _ = std::fs::remove_file(removed_path(kind, id));
        }
    }
}

/// Writes the status service on the machine and turns it on, or takes it away. Only a Discord
/// link the host emptied on this computer goes from the server (until that has worked, every
/// apply takes it off again); one this computer doesn't have stays as the server has it.
pub fn apply(e: &Entry, on: bool) -> Result<(), String> {
    let (urls, removed) = hooks_here(&e.id);
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("webstatus.websiteDownloadsDiscordServers", "Website, downloads & Discord is for servers on a Linux machine.").en())?;
    let script = if on {
        let s = &e.web_status;
        let listen = s.port.unwrap_or(FIRST_PORT);
        let token = if s.own_tunnel() { read_token(&e.id) } else { None };
        let token = token.as_deref().map_or(Secret::Unknown, Secret::Set);
        let hooks = hook_secrets(&urls, removed);
        // the address people join with, when it's one others can reach
        let address = if e.public_address.is_some() { e.connect() } else { String::new() };
        install_sh(&e.id, s, listen, e.port, token, hooks, &address, &e.game)
    } else {
        off_sh(&e.id)
    };
    let mut failed = String::new();
    let mut last = String::new();
    let code = crate::remote::exec_stream(r, "bash -s", script.as_bytes(), |line| {
        if let Some(why) = line.strip_prefix("@@FAIL ") {
            failed = why.to_string();
        } else if !line.starts_with("@@") && !line.trim().is_empty() {
            last = line.trim().chars().take(160).collect();
        }
    })?;
    match code {
        0 => {
            // (off_sh takes every link off the server)
            removals_done(&e.id, if on { removed } else { [true, true] });
            Ok(())
        }
        _ if !failed.is_empty() => Err(failed),
        _ if on => Err(if last.is_empty() {
            crate::i18n::Msg::new("webstatus.setUpFailed", "Couldn't set up the status page on the server.").en()
        } else {
            crate::i18n::Msg::new("webstatus.setUpFailedWhy", "Couldn't set up the status page on the server ({{reason}}).").arg("reason", &last).en()
        }),
        _ => Err(crate::i18n::Msg::new("webstatus.couldntTurnTheStatusPage", "Couldn't turn the status page off on the server.").en().into()),
    }
}

/// After a rebuild or a port change: written again if it's on (errors show in its status).
pub fn refresh(id: &str) {
    if let Some(e) = servers::get(id).filter(|e| e.remote.is_some() && e.web_status.enabled) {
        let _ = apply(&e, true);
    }
}

// ---- is it answering -------------------------------------------------------------------

fn error_text(e: &dyn std::error::Error) -> String {
    let mut s = e.to_string();
    let mut src = e.source();
    while let Some(x) = src {
        s.push_str(": ");
        s.push_str(&x.to_string());
        src = x.source();
    }
    s.to_lowercase()
}

fn resolve(host: &str) -> Vec<IpAddr> {
    (host, 443).to_socket_addrs().map(|a| a.map(|x| x.ip()).collect()).unwrap_or_default()
}

/// What the status page answers from the internet: Ok(the answer) or Err(why not, in plain words).
fn check(e: &Entry) -> Result<Value, String> {
    let s = &e.web_status;
    let d = &s.domain;
    let host = e.remote.as_ref().map(|r| r.host.clone()).unwrap_or_default();
    let ips = resolve(d);
    if ips.is_empty() {
        return Err(if s.tunnel() {
            crate::i18n::Msg::new("webstatus.check.noDnsTunnel", "The name {{domain}} doesn't point anywhere yet. Add it as a Public hostname on the tunnel in Cloudflare.").arg("domain", d).en()
        } else {
            crate::i18n::Msg::new("webstatus.check.noDns", "The name {{domain}} doesn't point anywhere yet. Add its DNS record. New records can take a few minutes to show up.").arg("domain", d).en()
        });
    }
    let res = crate::sys::http().get(format!("https://{d}/status")).timeout(Duration::from_secs(6)).send();
    match res {
        Ok(resp) => {
            let code = resp.status().as_u16();
            let text = crate::caps::text_up_to(resp, "status page", MAX_STATUS_ANSWER).unwrap_or_default(); // [Caps]
            let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            if code == 200 && v.get("online").is_some() {
                return Ok(v);
            }
            Err(match code {
                502 | 503 | 504 if !s.tunnel() => crate::i18n::Msg::new("webstatus.check.caddyNoService", "Caddy answers, but the status service behind it doesn't (error {{code}}).").arg("code", code).en(),
                502 | 503 | 504 => crate::i18n::Msg::new("webstatus.check.tunnelNoService", "Cloudflare reaches the tunnel, but not the status service (error {{code}}). Check the hostname points at http://localhost:{{port}}.").arg("code", code).arg("port", s.port.unwrap_or(FIRST_PORT)).en(),
                530 | 1033 => crate::i18n::Msg::new("webstatus.check.tunnelUnreachable", "Cloudflare can't reach the tunnel. Check the tunnel shows Healthy in Cloudflare and the token is right.").en(),
                521..=526 => crate::i18n::Msg::new("webstatus.check.cloudflareNoServer", "Cloudflare couldn't reach the server (error {{code}}). Set Cloudflare's SSL/TLS mode to Full, or turn the orange cloud off (DNS only), and check TCP 80 and 443 are open.").arg("code", code).en(),
                404 => crate::i18n::Msg::new("webstatus.check.notStatusPage", "{{domain}} answers, but not with the status page (error 404). Check the DNS record points at this server ({{host}}).").arg("domain", d).arg("host", &host).en(),
                _ => crate::i18n::Msg::new("webstatus.check.httpError", "{{domain}} answered with error {{code}}.").arg("domain", d).arg("code", code).en(),
            })
        }
        Err(err) => {
            let t = error_text(&err);
            let at_server = resolve(&host);
            let elsewhere = !s.tunnel() && !at_server.is_empty() && !ips.iter().any(|ip| at_server.contains(ip));
            let points = || crate::i18n::Msg::new("webstatus.check.pointsElsewhere", "{{domain}} points at {{ips}}, not at this server ({{host}}). Fix the DNS record, or wait a few minutes after changing it.").arg("domain", d).arg("ips", ips.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")).arg("host", &host).en();
            Err(if t.contains("certificate") || t.contains("tls") || t.contains("handshake") || t.contains("ssl") {
                if elsewhere {
                    points()
                } else {
                    crate::i18n::Msg::new("webstatus.check.noCertificate", "The HTTPS certificate isn't ready yet. Caddy gets one by itself once the DNS record points at this server and TCP 80 and 443 are open. That can take a minute.").en()
                }
            } else if elsewhere {
                points()
            } else if err.is_timeout() {
                crate::i18n::Msg::new("webstatus.check.noAnswer", "No answer from {{domain}}. Check your provider's firewall allows TCP 80 and 443 to the server.").arg("domain", d).en()
            } else if t.contains("refused") {
                crate::i18n::Msg::new("webstatus.check.refused", "{{domain}} refused the connection. Check Caddy is running and port 443 is open.").arg("domain", d).en()
            } else {
                crate::i18n::Msg::new("webstatus.check.unreachable", "Couldn't reach {{domain}} ({{reason}}).").arg("domain", d).arg("reason", err.without_url()).en()
            })
        }
    }
}

/// The status website's last check, by server: (when, state, why), for diagnostics.
static LAST_CHECK: std::sync::Mutex<Option<std::collections::HashMap<String, (std::time::Instant, String, Option<String>)>>> = std::sync::Mutex::new(None);

/// How the status website's last check went this session: (seconds ago, state, why).
pub fn last_check(id: &str) -> Option<(u64, String, Option<String>)> {
    LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(id).map(|(at, s, w)| (at.elapsed().as_secs(), s.clone(), w.clone()))
}

/// The saved tunnel token, so diagnostics can leave it out.
pub fn saved_token(id: &str) -> Option<String> {
    read_token(id)
}

fn status(e: &Entry) -> Value {
    let all = servers::load();
    let s = &e.web_status;
    let port = preview_port(e, &all);
    let (state, reason, live) = if !s.enabled {
        ("off", None, None)
    } else if !s.public() {
        // no address to ask from outside: the machine says whether the service runs
        match e.remote.as_ref().map(|r| crate::remote::unit_state(r, &unit(&e.id))) {
            Some(Ok((true, _))) => ("running", None, None),
            Some(Ok((false, _))) => ("not_answering", Some(crate::i18n::Msg::new("webstatus.serviceNotRunning", "The service isn't running on the server. Press Save and update to start it again.").en()), None),
            _ => ("not_answering", Some(crate::i18n::Msg::new("webstatus.machineUnreachable", "Couldn't reach the server to see whether the service runs. Check it's on.").en()), None),
        }
    } else {
        match check(e) {
            Ok(v) => ("running", None, Some(v)),
            Err(why) => {
                // the machine itself may say more: a service that isn't running
                let mut why = why;
                if let Some(r) = &e.remote {
                    let u = if s.own_tunnel() { tunnel_unit(&e.id) } else if s.tunnel() { "cloudflared".into() } else { "caddy".into() };
                    // (each a whole message, with the check's own inside {{text}})
                    let front = if s.tunnel() {
                        crate::i18n::Msg::new("webstatus.tunnelNotRunning", "The tunnel isn't running on the server. Press Install again. {{text}}")
                    } else {
                        crate::i18n::Msg::new("webstatus.caddyNotRunning", "Caddy isn't running on the server. Press Install again. {{text}}")
                    };
                    for (unit_name, said) in [(unit(&e.id), crate::i18n::Msg::new("webstatus.statusServiceNotRunning", "The status service isn't running on the server. Press Install again. {{text}}")), (u, front)] {
                        if let Ok((false, _)) = crate::remote::unit_state(r, &unit_name) {
                            why = said.arg("text", &why).en();
                            break;
                        }
                    }
                }
                ("not_answering", Some(why), None)
            }
        }
    };
    LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(e.id.clone(), (std::time::Instant::now(), state.to_string(), reason.clone()));
    // only asked about while tunnel mode is picked or could be (a remote server)
    let existing = e.remote.as_ref().and_then(|r| existing_tunnel(r).ok().flatten());
    let urls = (!s.domain.is_empty()).then(|| (format!("https://{}/status", s.domain), format!("https://{}/visit", s.domain)));
    json!({
        "remote": e.remote.is_some(),
        "host": e.remote.as_ref().map(|r| r.host.clone()),
        "settings": {"enabled": s.enabled, "domain": s.domain, "origins": s.origins, "counter": s.counter, "mode": s.mode, "fastdl": s.fastdl},
        "fastdl_url": (!s.domain.is_empty()).then(|| fastdl_url(&s.domain)),
        "token_saved": read_token(&e.id).is_some(),
        "discord": {"live": read_hook("live", &e.id).is_some(), "busy": read_hook("busy", &e.id).is_some(), "address": e.public_address.is_some().then(|| e.connect())},
        "own_tunnel": s.own_tunnel(),
        "existing_tunnel": existing,
        "port": port,
        "suggested_domain": suggested_domain(e.public_address.as_deref()),
        "state": state,
        "reason": reason,
        "live": live,
        "status_url": urls.as_ref().map(|u| u.0.clone()),
        "visit_url": urls.as_ref().filter(|_| s.counter).map(|u| u.1.clone()),
    })
}

// ---- API -------------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> (StatusCode, Json<Value>) {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> (StatusCode, Json<Value>) {
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into())))
}

fn entry(id: &str) -> Result<Entry, String> {
    servers::get(id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())
}

/// Whether the rest works from outside, asked when the page opens (not with every status
/// check: Discord would see a request every few seconds): shared control's address, fast
/// downloads (the current map, as a player's game would fetch it), and the Discord links.
fn health(e: &Entry) -> Value {
    let s = &e.web_status;
    if !s.enabled {
        return json!({});
    }
    let http = crate::sys::http();
    let said = |r: Result<(), String>| match r {
        Ok(()) => json!({"ok": true}),
        Err(why) => json!({"ok": false, "why": why}),
    };
    let control = (s.public() && crate::control::agent::used_for(e)).then(|| crate::control::agent::url(e)).flatten().map(|url| {
        said(crate::control::agent::reachable(&url, s.tunnel()).and_then(|v| if v == crate::control::VERSION { Ok(()) } else { Err(crate::i18n::Msg::new("webstatus.health.controlVersion", "it runs version {{version}}, this app {{app}}. Open the Shared control tab, which brings it up to date, then check again").arg("version", &v).arg("app", crate::control::VERSION).en()) }))
    });
    let fastdl = (s.fastdl && s.public()).then(|| {
        let map = http.get(format!("https://{}/status", s.domain)).timeout(Duration::from_secs(6)).send().ok().and_then(|r| crate::caps::read_up_to(r, "status page", MAX_STATUS_ANSWER).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["map"].as_str().map(String::from)).filter(|m| crate::control::common::safe_arg(m)); // [Caps]
        said(match map {
            None => Err(crate::i18n::Msg::new("webstatus.health.noMap", "the service didn't say which map is on, so there's nothing to try. Start the server and check again").en()),
            Some(map) => match http.head(format!("{}/maps/{map}.bsp", fastdl_url(&s.domain))).timeout(Duration::from_secs(8)).send() {
                Ok(r) if r.status().is_success() => Ok(()),
                Ok(r) => Err(fastdl_fix(&map, r.status().as_u16(), s.tunnel())),
                Err(err) => Err(crate::i18n::Msg::new("webstatus.health.fastdlNoAnswer", "it didn't answer ({{reason}}). Check the Service box above says Running, then check again").arg("reason", err.without_url()).en()),
            },
        })
    });
    let discord: serde_json::Map<String, Value> = HOOKS
        .iter()
        .filter_map(|k| read_hook(k, &e.id).map(|url| (k, url)))
        .map(|(k, url)| {
            // a GET only reads the webhook: nothing is posted
            let r = match http.get(&url).timeout(Duration::from_secs(6)).send() {
                Ok(r) if r.status().is_success() => Ok(()),
                Ok(r) if matches!(r.status().as_u16(), 401 | 404) => Err(crate::i18n::Msg::new("webstatus.discordSaysWebhookDeleted", "Discord says this webhook was deleted. Make a new one and paste it here.").en()),
                Ok(r) => Err(crate::i18n::Msg::new("webstatus.discordAnsweredHttpDiscordMay", "Discord answered HTTP {{status}}. Discord may be having trouble: check again in a few minutes.").arg("status", &r.status().as_u16()).en()),
                // (never the error itself: it carries the webhook's address, token and all)
                Err(err) => Err(if err.is_timeout() { crate::i18n::Msg::new("webstatus.health.discordTimeout", "Discord didn't answer in time. Check again in a few minutes").en() } else { crate::i18n::Msg::new("webstatus.health.discordUnreachable", "couldn't reach Discord from this computer. Check your internet connection, then check again").en() }),
            };
            ((*k).to_string(), said(r))
        })
        .collect();
    json!({"control": control, "fastdl": fastdl, "discord": discord})
}

/// A fast download that didn't work, with what to do about it.
fn fastdl_fix(map: &str, code: u16, tunnel: bool) -> String {
    // (each case one whole message)
    let m = match code {
        404 if tunnel => crate::i18n::Msg::new("webstatus.health.fastdl404Tunnel", "maps/{{map}}.bsp didn't download (HTTP {{code}}). Press Save and update, so the service serves the game folder. If it stays, check the tunnel's hostname in Cloudflare has no path, so /fastdl reaches the server"),
        404 => crate::i18n::Msg::new("webstatus.health.fastdl404", "maps/{{map}}.bsp didn't download (HTTP {{code}}). Press Save and update, so the server's settings include fast downloads. If it stays, check the map is in the server's maps folder (Library, Maps)"),
        403 => crate::i18n::Msg::new("webstatus.health.fastdl403", "maps/{{map}}.bsp didn't download (HTTP {{code}}). The service can't read the server's game folder. Press Save and update"),
        502..=504 | 530 => crate::i18n::Msg::new("webstatus.health.fastdlProxy", "maps/{{map}}.bsp didn't download (HTTP {{code}}). The address answers, but not the service behind it. Press Save and update, then check again"),
        _ => crate::i18n::Msg::new("webstatus.health.fastdlOther", "maps/{{map}}.bsp didn't download (HTTP {{code}}). Press Save and update, then check again"),
    };
    m.arg("map", map).arg("code", code).en()
}

async fn api_health(UrlPath(id): UrlPath<String>) -> (StatusCode, Json<Value>) {
    blocking(move || entry(&id).map(|e| health(&e))).await
}

async fn api_status(UrlPath(id): UrlPath<String>) -> (StatusCode, Json<Value>) {
    blocking(move || entry(&id).map(|e| status(&e))).await
}

#[derive(Deserialize)]
struct SaveReq {
    enabled: bool,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    origins: Vec<String>,
    #[serde(default)]
    counter: bool,
    #[serde(default)]
    mode: String,
    /// a new tunnel token; empty keeps the saved one
    #[serde(default)]
    token: String,
    /// Discord webhook links: absent keeps the saved one, "" takes it away
    #[serde(default)]
    discord_live: Option<String>,
    #[serde(default)]
    discord_busy: Option<String>,
    #[serde(default)]
    fastdl: bool,
}

async fn api_save(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    // settings and turning it on or off: the owner (the computer or their phone), not helpers
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    blocking(move || {
        let e = entry(&id)?;
        if !e.ready {
            return Err(crate::i18n::Msg::new("webstatus.waitForTheServersSetup", "Wait for the server's setup to finish first.").en().into());
        }
        let wanted = Settings { enabled: req.enabled, domain: req.domain, origins: req.origins, counter: req.counter, mode: req.mode, port: e.web_status.port, own_tunnel: e.web_status.own_tunnel, fastdl: req.fastdl };
        let all = servers::load();
        let mut s = validate(wanted, &e, &all)?;
        // a service turned on for the first time: its port (and its shared control's) also
        // checked against what listens on the machine now, a server the app doesn't know or
        // another program
        let shown = e.web_status.port.is_none().then(|| shown_port(&id)).flatten();
        if s.enabled && e.web_status.port.is_none() {
            if let Some(r) = &e.remote {
                let (_, tcp) = crate::remote::listening(r)?;
                let probe = Entry { web_status: s.clone(), ..e.clone() };
                s.port = Some(install_port(&probe, &all, &tcp, shown).ok_or_else(|| crate::i18n::Msg::new("webstatus.everyPortStatusService", "Every port the status service can use on this machine is taken.").en())?);
            }
        }
        let token = (!req.token.trim().is_empty()).then(|| clean_token(&req.token)).transpose()?;
        if s.mode == "tunnel" {
            // a new token: the app's own tunnel. Otherwise the one it has, or the machine's own
            // (a computer without the token keeps the app's own tunnel: the server has its token)
            s.own_tunnel = token.is_some() || e.web_status.own_tunnel;
            if s.enabled && s.public() && !s.own_tunnel {
                let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("webstatus.websiteDownloadsDiscordServers", "Website, downloads & Discord is for servers on a Linux machine.").en())?;
                if existing_tunnel(r)? != Some("running") {
                    return Err(crate::i18n::Msg::new("webstatus.theresNoCloudflareTunnelRunning", "There's no Cloudflare Tunnel running on this machine. Paste the tunnel's token from Cloudflare.").en().into());
                }
            }
        } else {
            s.own_tunnel = false;
        }
        // checked before anything is saved
        let hooks: Vec<(&str, Option<Option<String>>)> = vec![("live", req.discord_live), ("busy", req.discord_busy)]
            .into_iter()
            .map(|(k, v)| v.map(|t| if t.trim().is_empty() { Ok(None) } else { clean_hook(&t).map(Some) }).transpose().map(|v| (k, v)))
            .collect::<Result<_, _>>()?;
        // without an address the service is only there for Discord
        let discord_after = hooks.iter().any(|(k, h)| match h {
            Some(new) => new.is_some(),
            None => read_hook(k, &id).is_some(),
        });
        if s.enabled && !needs_something(&s, discord_after) {
            return Err(crate::i18n::Msg::new("webstatus.nothingSetPasteDiscord", "There's nothing to set up yet. Paste a Discord webhook, or enter an address for fast downloads or your website.").en().into());
        }
        if let Some(t) = &token {
            save_token(&id, t)?;
        }
        // (a link emptied here is marked removed, and goes from the server at the apply below)
        for (kind, hook) in hooks {
            if let Some(hook) = hook {
                save_hook(kind, &id, hook.as_deref())?;
            }
        }
        let store = |s: &Settings| {
            servers::edit(|l| {
                if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                    x.web_status = s.clone();
                }
            })
        };
        if s.enabled {
            // saved first: a setup that stops part way can still be turned off
            store(&s)?;
            apply(&entry(&id)?, true)?;
        } else {
            // taken off the machine first: it only shows as off once it is
            if e.web_status.enabled {
                apply(&e, false)?;
            }
            store(&s)?;
        }
        // the game downloads from it while it's on, and stops when it's off (an address the
        // host typed in Server extras is left alone)
        let ours = |s: &Settings| (s.enabled && s.fastdl && !s.domain.is_empty()).then(|| fastdl_url(&s.domain));
        let (was, now) = (ours(&e.web_status), ours(&s));
        if was != now {
            if let Some(g) = servers::game_for(&id, || None) {
                crate::extras::set_fastdl(&g, now.as_deref(), was.as_deref())?;
            }
        }
        // a port that had to move: a tunnel's hostname in Cloudflare must follow it
        // (or the first install's, when it isn't the one the form showed)
        let moved = e.web_status.port.or(shown).is_some_and(|p| s.port.is_some() && Some(p) != s.port);
        Ok(json!({"ok": true, "port": s.port, "port_moved": moved}))
    })
    .await
}

#[derive(Deserialize)]
struct SecretReq {
    /// "live" or "busy" (a Discord link), or "token" (the tunnel's)
    kind: String,
}

/// A saved secret, for the eye next to its field: on the computer only, never the phone (its
/// link travels over plain Wi-Fi). The phone can still save new ones, which never come back.
async fn api_secret(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<SecretReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || on.is_none() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let value = match req.kind.as_str() {
        "token" => read_token(&id),
        k if HOOKS.contains(&k) => read_hook(k, &id),
        _ => return (StatusCode::BAD_REQUEST, Json(json!({"error": crate::i18n::Msg::new("webstatus.unknownSetting", "Unknown setting.").en()}))),
    };
    (StatusCode::OK, Json(json!({"value": value})))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/servers/:id/webstatus", route_get(api_status).post(api_save))
        .route("/api/servers/:id/webstatus/secret", axum::routing::post(api_secret))
        .route("/api/servers/:id/webstatus/health", route_get(api_health))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(id: &str, host: Option<&str>) -> Entry {
        let mut v = json!({"id": id, "name": format!("Server {id}"), "game": "cstrike", "port": 27016, "dir": "/tmp/x", "kind": "crossover", "ready": true});
        if let Some(h) = host {
            v["remote"] = json!({"host": h, "key": "/k"});
        }
        serde_json::from_value(v).unwrap()
    }

    /// C10: Install takes the port the form showed while it's still free, so the form and the
    /// service agree; a port taken since (or its control port) moves on to the next free one.
    #[test]
    fn install_takes_the_port_the_form_showed() {
        let me = server("b", Some("box"));
        let mut other = server("a", Some("box"));
        other.web_status.port = Some(FIRST_PORT);
        let all = vec![other, me.clone()];
        let none = std::collections::BTreeSet::new();
        assert_eq!(install_port(&me, &all, &none, None), Some(FIRST_PORT + 1));
        assert_eq!(install_port(&me, &all, &none, Some(FIRST_PORT + 3)), Some(FIRST_PORT + 3));
        // what the form showed is busy now (or its shared control port is): the next free one
        let busy: std::collections::BTreeSet<u16> = [FIRST_PORT + 3].into();
        assert_eq!(install_port(&me, &all, &busy, Some(FIRST_PORT + 3)), Some(FIRST_PORT + 1));
        let control: std::collections::BTreeSet<u16> = [FIRST_PORT + 3 + crate::control::agent::PORT_OFFSET].into();
        assert_eq!(install_port(&me, &all, &control, Some(FIRST_PORT + 3)), Some(FIRST_PORT + 1));
        // another server's port is never taken
        assert_eq!(install_port(&me, &all, &none, Some(FIRST_PORT)), Some(FIRST_PORT + 1));
    }

    #[test]
    fn domains() {
        assert_eq!(clean_domain(" Status.LonerStrike.com. ").unwrap(), "status.lonerstrike.com");
        assert_eq!(clean_domain("https://status.example.com/").unwrap(), "status.example.com");
        for bad in ["", "localhost", "1.2.3.4", "a..b.com", "-a.com", "a.com:443", "a b.com", "status.example.com/x", "x.123"] {
            assert!(clean_domain(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn origins() {
        assert_eq!(clean_origin("https://LonerStrike.com/").unwrap(), "https://lonerstrike.com");
        assert_eq!(clean_origin("https://www.example.com:8443").unwrap(), "https://www.example.com:8443");
        assert_eq!(clean_origin("http://localhost:5173").unwrap(), "http://localhost:5173");
        assert_eq!(clean_origin("https://*.Loner-Strike.pages.dev/").unwrap(), "https://*.loner-strike.pages.dev");
        for bad in ["http://*.loner-strike.pages.dev", "https://*.dev", "https://*", "https://a.*.com", "https://**.a.com", "lonerstrike.com", "http://lonerstrike.com", "https://example.com/page", "ftp://example.com", "https://", "https://a.com:0", "https://a.com:x", "*"] {
            assert!(clean_origin(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn tokens() {
        let t = "eyJhIjoiMTIzNDU2Nzg5MCIsInQiOiJhYmNkZWYiLCJzIjoiWldGelpXVmxaV1U9In0=";
        assert_eq!(clean_token(t).unwrap(), t);
        assert_eq!(clean_token(&format!("sudo cloudflared service install {t}\n")).unwrap(), t);
        assert!(clean_token("short").is_err() && clean_token(&format!("{t}'; rm -rf /")).is_err());
    }

    #[test]
    fn settings_are_checked() {
        let a = server("a", Some("1.2.3.4"));
        let mut b = server("b", Some("1.2.3.4"));
        b.web_status = Settings { enabled: true, domain: "status.example.com".into(), origins: vec!["https://example.com".into()], port: Some(8090), ..Settings::default() };
        let other_machine = Settings { port: Some(8091), ..b.web_status.clone() };
        let mut c = server("c", Some("5.6.7.8"));
        c.web_status = other_machine;
        let all = vec![a.clone(), b.clone(), c.clone()];
        let on = |d: &str, o: &[&str]| Settings { enabled: true, domain: d.into(), origins: o.iter().map(|x| x.to_string()).collect(), ..Settings::default() };
        let s = validate(on("Live.Example.com", &["https://example.com/", "https://example.com", " "]), &a, &all).unwrap();
        assert_eq!(s.domain, "live.example.com");
        assert_eq!(s.origins, vec!["https://example.com"]);
        assert_eq!(s.port, Some(8091), "8090 is b's on the same machine; c's machine doesn't count");
        assert_eq!(s.mode, "caddy");
        assert!(validate(on("status.example.com", &["https://example.com"]), &a, &all).is_err(), "b uses that name");
        assert!(validate(on("", &["https://example.com"]), &a, &all).is_err(), "a website needs an address");
        // no website: no sites needed (fast downloads, shared control and Discord work without one)
        assert!(validate(on("live.example.com", &[]), &a, &all).is_ok(), "an address alone");
        assert!(validate(Settings { fastdl: true, ..on("live.example.com", &[]) }, &a, &all).is_ok(), "fast downloads without a website");
        assert!(validate(Settings { counter: true, ..on("live.example.com", &[]) }, &a, &all).is_err(), "the counter counts a website's visits");
        // no address: only for Discord
        assert!(validate(on("", &[]), &a, &all).is_ok(), "Discord alone needs no address");
        assert!(validate(Settings { fastdl: true, ..on("", &[]) }, &a, &all).unwrap_err().contains("Fast downloads need an address"));
        assert!(validate(Settings { counter: true, ..on("", &["https://example.com"]) }, &a, &all).is_err());
        assert!(!needs_something(&on("", &[]), false) && needs_something(&on("", &[]), true) && needs_something(&on("x.example.com", &[]), false));
        assert!(!Settings { mode: "tunnel".into(), ..on("", &[]) }.tunnel(), "no address, no tunnel");
        assert!(validate(Settings { enabled: false, ..on("", &[]) }, &a, &all).is_ok(), "off: nothing needed");
        assert!(validate(on("live.example.com", &["https://example.com"]), &server("l", None), &all).is_err(), "not on a Linux machine");
        // a port once picked is kept
        assert_eq!(validate(Settings { port: Some(8100), ..on("live.example.com", &["https://example.com"]) }, &a, &all).unwrap().port, Some(8100));
        // and one another server on the machine has is moved off
        assert_eq!(validate(Settings { port: Some(8090), ..on("live.example.com", &["https://example.com"]) }, &a, &all).unwrap().port, Some(8091));
        assert_eq!(validate(Settings { mode: "weird".into(), ..on("live.example.com", &["https://example.com"]) }, &a, &all).unwrap().mode, "caddy");
    }

    #[test]
    fn old_servers_load_and_save_without_it() {
        let e = server("a", None);
        assert!(e.web_status.is_unset());
        assert!(!serde_json::to_string(&e).unwrap().contains("web_status"));
    }

    #[test]
    fn suggested_names() {
        assert_eq!(suggested_domain(Some("play.lonerstrike.com:27016")).as_deref(), Some("status.lonerstrike.com"));
        assert_eq!(suggested_domain(Some("lonerstrike.com")).as_deref(), Some("status.lonerstrike.com"));
        assert_eq!(suggested_domain(Some("1.2.3.4:27015")), None);
        assert_eq!(suggested_domain(None), None);
    }

    #[test]
    fn discord_links() {
        let good = "https://discord.com/api/webhooks/1568456826754961408/AbCdEf_gh-IJKLmnopQRSTuvwxyz0123456789";
        assert_eq!(clean_hook(&format!("  {good}  ")).unwrap(), good);
        assert_eq!(clean_hook(&format!("{good}?wait=true")).unwrap(), good);
        assert_eq!(clean_hook(&good.replace("discord.com", "discordapp.com")).unwrap(), good);
        for bad in ["", "http://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz", "https://evil.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz",
                    "https://discord.com/api/webhooks/12a/abcdefghijklmnopqrstuvwxyz", "https://discord.com/api/webhooks/1/short",
                    "https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz/messages/2", "https://discord.com/api/webhooks/1/abc'def$ghijklmnopqrstuvwxyz"] {
            assert!(clean_hook(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn fast_download_problems_say_what_to_do() {
        let t = fastdl_fix("de_dust2", 404, false);
        assert!(t.starts_with("maps/de_dust2.bsp didn't download (HTTP 404). Press Save and update"), "{t}");
        assert!(fastdl_fix("x", 404, true).contains("Cloudflare"));
        for code in [403, 500, 502, 530] {
            assert!(fastdl_fix("x", code, false).contains("Save and update"), "{code}");
        }
    }

    #[test]
    fn discord_in_the_unit_and_script() {
        let u = status_unit_text("pub", 8090, 27015, &[], false, [true, false], "play.example.com", None);
        assert!(u.contains("LoadCredential=discord-live:/etc/lonerstrike-status/discord-live-pub.url\nExecStart="));
        assert!(!u.contains("discord-busy"));
        assert!(u.contains(" --discord-state /var/lib/lonerstrike-status/pub/discord.json --unit lonerstrike-pub --address play.example.com\n"));
        assert!(u.contains("RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX\n"));
        let none = status_unit_text("pub", 8090, 27015, &[], false, [false, false], "play.example.com", None);
        assert!(!none.contains("discord") && !none.contains("--address") && !none.contains("AF_UNIX"));
        // no sites: no --origins (an empty one would swallow the next option)
        assert!(u.contains("--game 27015 --discord-state ") && !u.contains("--origins"));
        // no address: the service alone, nothing in front of it
        let bare = Settings { enabled: true, mode: "tunnel".into(), own_tunnel: true, ..Settings::default() };
        let sh = install_sh("pub", &bare, 8090, 27015, Secret::Unknown, [Secret::Set("https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz"), Secret::Removed], "play.example.com", "cstrike");
        assert!(!sh.contains("apt_get install -y -qq caddy") && !sh.contains("pkg.cloudflare.com") && !sh.contains("is-active --quiet cloudflared") && !sh.contains("--dport"));
        assert!(sh.contains("sudo rm -f /etc/caddy/loner-strike.d/pub.caddy") && sh.contains("disable --now lonerstrike-pub-tunnel"), "a front from before goes");
        assert!(sh.contains("sudo systemctl restart lonerstrike-pub-status"));
        let s = Settings { enabled: true, domain: "status.example.com".into(), origins: vec![], counter: false, mode: "caddy".into(), port: None, own_tunnel: false, fastdl: false };
        let hook = "https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz";
        let sh = install_sh("pub", &s, 8090, 27015, Secret::Unknown, [Secret::Set(hook), Secret::Removed], "play.example.com", "cstrike");
        assert!(sh.contains(&format!("discord-live-pub.url' <<'LSHOOK'\n{hook}\nLSHOOK")));
        assert!(sh.contains("sudo rm -f /etc/lonerstrike-status/discord-busy-pub.url"));
        assert!(off_sh("pub").contains("discord-live-pub.url"));
    }

    #[test]
    fn fast_downloads() {
        let u = status_unit_text("pub", 8090, 27015, &[], false, [false, false], "", Some("@GAME_DIR@"));
        assert!(u.contains("BindReadOnlyPaths=-@GAME_DIR@:/var/lib/lonerstrike-status/pub/files\n"));
        assert!(u.contains(" --fastdl /var/lib/lonerstrike-status/pub/files"));
        assert!(!status_unit_text("pub", 8090, 27015, &[], false, [false, false], "", None).contains("fastdl"));
        let s = Settings { enabled: true, domain: "status.example.com".into(), fastdl: true, ..Settings::default() };
        let sh = install_sh("pub", &s, 8090, 27015, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "czero");
        assert!(sh.contains("sudo sed -i \"s|@GAME_DIR@|$HOME/loner-strike/servers/pub/czero|\" /etc/systemd/system/lonerstrike-pub-status.service"));
        assert!(sh.contains("urlopen(\"http://127.0.0.1:8090/status\", timeout=5)).get(\"fastdl\")"));
        assert!(caddy_site("status.example.com", 8090, true).contains("@status path /status /visit /fastdl/*\n"));
        assert!(caddy_site("status.example.com", 8090, false).contains("@status path /status /visit\n"));
        let off = install_sh("pub", &Settings { fastdl: false, ..s }, 8090, 27015, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "czero");
        assert!(!off.contains("get(\"fastdl\")"));
        assert_eq!(fastdl_url("status.example.com"), "https://status.example.com/fastdl");
    }

    #[test]
    fn status_unit() {
        let u = status_unit_text("pub", 8091, 27016, &["https://a.com".into(), "https://b.com".into()], true, [false, false], "", None);
        assert!(u.contains("User=lonerstrike-status\n") && u.contains("Group=lonerstrike-status\n"));
        assert!(u.contains("ExecStart=/usr/bin/python3 /opt/lonerstrike-status/status.py --listen 8091 --game 27016 --origins https://a.com,https://b.com --counter /var/lib/lonerstrike-status/pub/visits.txt\n"));
        for line in ["NoNewPrivileges=yes", "ProtectSystem=strict", "ProtectHome=yes", "PrivateTmp=yes", "ReadWritePaths=/var/lib/lonerstrike-status/pub", "RestrictAddressFamilies=AF_INET AF_INET6", "CapabilityBoundingSet=\n", "MemoryMax=64M"] {
            assert!(u.contains(line), "{line}");
        }
        assert!(!u.contains("$HOME") && !u.contains("sudo"));
        let u = status_unit_text("pub", 8090, 27015, &["https://a.com".into()], false, [false, false], "", None);
        assert!(!u.contains("--counter") && u.contains("--origins https://a.com\n"));
    }

    #[test]
    fn tunnel_units() {
        let f = tunnel_unit_text("pub", true);
        assert!(f.contains("LoadCredential=token:/etc/lonerstrike-status/tunnel-pub.token\n"));
        assert!(f.contains("ExecStart=/usr/bin/cloudflared tunnel --no-autoupdate run --token-file %d/token\n"));
        let e = tunnel_unit_text("pub", false);
        assert!(e.contains("EnvironmentFile=/etc/lonerstrike-status/tunnel-pub.env\n") && !e.contains("--token"));
        for u in [&f, &e] {
            assert!(u.contains("DynamicUser=yes") && u.contains("NoNewPrivileges=yes") && u.contains("ProtectHome=yes") && u.contains("CapabilityBoundingSet=\n"));
        }
    }

    #[test]
    fn caddy_block() {
        let c = caddy_site("status.example.com", 8091, false);
        assert!(c.contains("status.example.com {\n"));
        assert!(c.contains("\theader -Server\n") && c.contains("@status path /status /visit") && c.contains("reverse_proxy 127.0.0.1:8091") && c.contains("respond 404"));
        // helpers' apps reach the server's shared control service at /control/…
        assert!(c.contains("\thandle_path /control/* {\n") && c.contains("reverse_proxy 127.0.0.1:9091") && c.contains("max_size 64KB"));
        assert_eq!(c.matches('{').count(), c.matches('}').count());
    }

    #[test]
    fn scripts() {
        let s = Settings { enabled: true, domain: "status.example.com".into(), origins: vec!["https://example.com".into()], counter: true, mode: "caddy".into(), port: Some(8090), own_tunnel: false, fastdl: false };
        let sh = install_sh("pub", &s, 8090, 27016, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "cstrike");
        assert!(!sh.contains('@') || !sh.lines().any(|l| l.contains("@ID@") || l.contains("@UNIT") || l.contains("@PY@") || l.contains("@CADDY")), "every placeholder filled");
        assert!(sh.contains("useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin lonerstrike-status"));
        assert!(sh.contains("sudo tee /opt/lonerstrike-status/status.py >/dev/null <<'LSPY'\n#!/usr/bin/env python3"));
        assert!(sh.contains("def parse_info(data):") && sh.contains("\nLSPY\n"));
        assert!(sh.contains("sudo install -d -o lonerstrike-status -g lonerstrike-status -m 750 /var/lib/lonerstrike-status/pub"));
        assert!(sh.contains("sudo tee /etc/systemd/system/lonerstrike-pub-status.service"));
        assert!(sh.contains("apt_get install -y -qq caddy") && sh.contains("dl.cloudsmith.io/public/caddy/stable"));
        assert!(sh.contains("--dport $p -j ACCEPT") && sh.contains("ufw allow 443/tcp"));
        assert!(sh.contains("sudo tee /etc/caddy/loner-strike.d/pub.caddy") && sh.contains("reverse_proxy 127.0.0.1:8090"));
        assert!(sh.contains("import /etc/caddy/loner-strike.d/*.caddy") && sh.contains("caddy adapt"));
        assert!(sh.contains("sudo systemctl disable --now lonerstrike-pub-tunnel"), "a tunnel from before goes");
        assert!(!sh.contains("cloudflared tunnel run --help"), "no tunnel in Caddy mode");
        assert!(sh.contains("reload-or-restart caddy") && sh.contains("Is status.example.com already used"));

        let t = Settings { mode: "tunnel".into(), ..s };
        let token = "eyJhIjoiMTIzNDU2Nzg5MCIsInQiOiJhYmNkZWYifQ=="; // gitleaks:allow (made-up test token)
        let sh = install_sh("pub", &t, 8090, 27016, Secret::Set(token), [Secret::Removed, Secret::Removed], "", "cstrike");
        assert!(sh.contains("https://pkg.cloudflare.com/cloudflare-main.gpg") && sh.contains("https://pkg.cloudflare.com/cloudflared any main"));
        assert!(sh.contains(&format!("<<'LSTOKEN'\n{token}\nLSTOKEN\n")));
        assert_eq!(sh.matches(token).count(), 1, "the token only goes in the root-only file");
        assert!(sh.contains("LoadCredential=token:") && sh.contains("EnvironmentFile="));
        assert!(!sh.contains("apt_get install -y -qq caddy") && !sh.contains("--dport"), "no Caddy, no ports in tunnel mode");
        assert!(sh.contains("sudo rm -f /etc/caddy/loner-strike.d/pub.caddy"), "a Caddy site from before goes");
        assert!(sh.contains("sudo systemctl restart lonerstrike-pub-tunnel"));

        let off = off_sh("pub");
        assert!(off.contains("disable --now lonerstrike-pub-status") && off.contains("disable --now lonerstrike-pub-tunnel"));
        assert!(off.contains("/etc/lonerstrike-status/tunnel-pub.token") && off.contains("/etc/caddy/loner-strike.d/pub.caddy"));
        assert!(!off.contains("/var/lib/lonerstrike-status/pub"), "the count stays");
        assert!(remove_sh("pub").contains("sudo rm -rf /var/lib/lonerstrike-status/pub"));
    }

    /// Every generated script is valid shell (bash -n), in each mode.
    #[test]
    fn scripts_parse() {
        if cfg!(windows) || crate::sys::host_command("bash").arg("--version").output().is_err() {
            return;
        }
        let s = Settings { enabled: true, domain: "status.example.com".into(), origins: vec!["https://example.com".into()], counter: true, mode: "caddy".into(), port: Some(8090), own_tunnel: false, fastdl: false };
        let t = Settings { mode: "tunnel".into(), own_tunnel: true, ..s.clone() };
        let token = "eyJhIjoiMTIzNDU2Nzg5MCIsInQiOiJhYmNkZWYifQ=="; // gitleaks:allow (made-up test token)
        for sh in [install_sh("pub", &s, 8090, 27016, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "cstrike"), install_sh("pub", &t, 8090, 27016, Secret::Set(token), [Secret::Removed, Secret::Removed], "", "cstrike"), install_sh("pub", &t, 8090, 27016, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "cstrike"),
                   install_sh("pub", &Settings { fastdl: true, ..s.clone() }, 8090, 27016, Secret::Unknown, [Secret::Set("https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz"), Secret::Removed], "play.example.com", "czero"),
                   install_sh("pub", &Settings { domain: String::new(), origins: vec![], counter: false, ..s.clone() }, 8090, 27016, Secret::Unknown, [Secret::Set("https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz"), Secret::Removed], "", "cstrike"),
                   install_sh("pub", &s, 8090, 27016, Secret::Unknown, [Secret::Unknown, Secret::Unknown], "play.example.com", "cstrike"), install_sh("pub", &t, 8090, 27016, Secret::Unknown, [Secret::Set("https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz"), Secret::Unknown], "", "cstrike"), off_sh("pub"), remove_sh("pub")] {
            use std::io::Write;
            let mut c = crate::sys::host_command("bash").arg("-n").stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
            c.stdin.take().unwrap().write_all(sh.as_bytes()).unwrap();
            let out = c.wait_with_output().unwrap();
            assert!(out.status.success(), "{}\n{sh}", String::from_utf8_lossy(&out.stderr));
        }
        let existing = install_sh("pub", &Settings { own_tunnel: false, ..t.clone() }, 8090, 27016, Secret::Unknown, [Secret::Removed, Secret::Removed], "", "cstrike");
        assert!(existing.contains("systemctl is-active --quiet cloudflared ||") && !existing.contains("pkg.cloudflare.com") && !existing.contains("caddy adapt"));
        assert!(!existing.contains("disable --now cloudflared") && !off_sh("pub").contains("cloudflared.service"), "the machine's own tunnel is never touched");
    }

    /// A computer that doesn't have the Discord links or the tunnel's token (another computer
    /// set them up, or a move without the passwords and webhooks) leaves the server's alone: an
    /// update from one took the links off the server and froze the status messages (2.0.0).
    /// Only a link the host takes away on this computer goes from the server.
    #[test]
    fn secrets_this_computer_lacks_stay_on_the_server() {
        let s = Settings { enabled: true, domain: "status.example.com".into(), mode: "caddy".into(), port: Some(8090), ..Settings::default() };
        let hook = "https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz";
        let unknown = install_sh("pub", &s, 8090, 27015, Secret::Unknown, [Secret::Unknown, Secret::Unknown], "play.example.com", "cstrike");
        assert!(!unknown.contains("rm -f /etc/lonerstrike-status/discord-"), "a link this computer lacks isn't removed");
        assert!(!unknown.contains("LSHOOK"), "nor written");
        assert!(unknown.contains("lsd_live=0; if sudo test -s /etc/lonerstrike-status/discord-live-pub.url; then lsd_live=1; fi"));
        assert!(unknown.contains("lsd_busy=0; if sudo test -s /etc/lonerstrike-status/discord-busy-pub.url; then lsd_busy=1; fi"));
        assert_eq!(unknown.matches("<<'LSUNIT'").count(), 4, "a unit for each way the server can have them");
        // one known, one not: the known one's way only
        let mixed = install_sh("pub", &s, 8090, 27015, Secret::Unknown, [Secret::Set(hook), Secret::Unknown], "play.example.com", "cstrike");
        assert!(mixed.contains("lsd_live=1\n") && mixed.contains("case \"$lsd_live$lsd_busy\" in\n10)\n") && mixed.contains("\n11)\n") && !mixed.contains("\n00)\n"));
        assert!(!mixed.contains("rm -f /etc/lonerstrike-status/discord-busy-pub.url"));
        // taken away here: gone from the server, as before
        let removed = install_sh("pub", &s, 8090, 27015, Secret::Unknown, [Secret::Set(hook), Secret::Removed], "play.example.com", "cstrike");
        assert!(removed.contains("sudo rm -f /etc/lonerstrike-status/discord-busy-pub.url\n") && !removed.contains("lsd_") && removed.matches("<<'LSUNIT'").count() == 1);
        // the tunnel's token: the server's copy used, never removed or replaced
        let t = Settings { mode: "tunnel".into(), own_tunnel: true, ..s.clone() };
        let keep = install_sh("pub", &t, 8090, 27015, Secret::Unknown, [Secret::Unknown, Secret::Unknown], "", "cstrike");
        assert!(keep.contains("sudo test -s /etc/lonerstrike-status/tunnel-pub.token || fail ") && !keep.contains("LSTOKEN"));
        assert!(!keep.contains("rm -f /etc/systemd/system/lonerstrike-pub-tunnel.service"), "the app's tunnel stays");
        assert!(keep.contains("pkg.cloudflare.com") && keep.contains("sudo systemctl restart lonerstrike-pub-tunnel"));
        let own = install_sh("pub", &t, 8090, 27015, Secret::Set("eyJhIjoiMTIzNDU2Nzg5MCIsInQiOiJhYmNkZWYifQ=="), [Secret::Unknown, Secret::Unknown], "", "cstrike"); // gitleaks:allow (made-up test token)
        assert!(own.contains("<<'LSTOKEN'") && !own.contains("sudo test -s /etc/lonerstrike-status/tunnel-pub.token"));
        // turning it off on this computer still takes everything away
        assert!(off_sh("pub").contains("discord-live-pub.url") && off_sh("pub").contains("tunnel-pub.token"));
    }

    /// A link the host empties is taken off the server on every apply until one finishes: one
    /// that failed (the server unreachable) mustn't turn the removal into "this computer never
    /// had it", which leaves the link on the server for good.
    #[test]
    fn a_removal_that_didnt_reach_the_server_is_tried_again() {
        let id = format!("removal-{}", std::process::id());
        let hook = "https://discord.com/api/webhooks/1/abcdefghijklmnopqrstuvwxyz";
        let state = |id: &str| {
            let (urls, removed) = hooks_here(id);
            hook_secrets(&urls, removed).map(|h| match h {
                Secret::Set(_) => "set",
                Secret::Removed => "removed",
                Secret::Unknown => "unknown",
            })
        };
        assert_eq!(state(&id), ["unknown", "unknown"], "never had: the server's stays");
        save_hook("busy", &id, Some(hook)).unwrap();
        assert_eq!(state(&id), ["unknown", "set"]);
        save_hook("busy", &id, None).unwrap();
        assert_eq!(state(&id), ["unknown", "removed"]);
        // the apply failed (nothing marks it done): the next one, and a refresh, remove it again
        assert_eq!(state(&id), ["unknown", "removed"]);
        let (urls, removed) = hooks_here(&id);
        let s = Settings { enabled: true, domain: "status.example.com".into(), mode: "caddy".into(), port: Some(8090), ..Settings::default() };
        let sh = install_sh(&id, &s, 8090, 27015, Secret::Unknown, hook_secrets(&urls, removed), "", "cstrike");
        assert!(sh.contains(&format!("sudo rm -f /etc/lonerstrike-status/discord-busy-{id}.url\n")));
        // one that finished: nothing left to tell the server
        removals_done(&id, removed);
        assert_eq!(state(&id), ["unknown", "unknown"]);
        // a new link after a removal: that one, and no removal waiting
        save_hook("live", &id, None).unwrap();
        save_hook("live", &id, Some(hook)).unwrap();
        assert_eq!(state(&id), ["set", "unknown"]);
        forget_token(&id);
        assert_eq!(state(&id), ["unknown", "unknown"]);
    }

    /// The unit the server ends up with, run for real (bash, with sudo standing in and the
    /// server's folders in a temporary one): the links on the server decide its credential
    /// lines and Discord flags when this computer doesn't have them.
    #[test]
    fn unit_follows_the_servers_links() {
        if cfg!(windows) || crate::sys::host_command("bash").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("ls-webstatus-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("etc/lonerstrike-status")).unwrap();
        std::fs::create_dir_all(dir.join("etc/systemd/system")).unwrap();
        let root = dir.to_string_lossy().to_string();
        let unit_after = |hooks: [Secret; 2], on_server: [bool; 2]| -> String {
            for (kind, on) in HOOKS.iter().zip(on_server) {
                let f = dir.join(format!("etc/lonerstrike-status/discord-{kind}-pub.url"));
                if on { std::fs::write(&f, "https://discord.com/api/webhooks/1/x\n").unwrap() } else { let _ = std::fs::remove_file(&f); }
            }
            let sh = unit_write_sh("pub", hooks, |d| status_unit_text("pub", 8090, 27015, &[], false, d, "play.example.com", None)).replace("/etc/", &format!("{root}/etc/"));
            let out = crate::sys::host_command("bash").arg("-c").arg(format!("set -eu\nsudo() {{ \"$@\"; }}\n{sh}")).output().unwrap();
            assert!(out.status.success(), "{}\n{sh}", String::from_utf8_lossy(&out.stderr));
            std::fs::read_to_string(dir.join("etc/systemd/system/lonerstrike-pub-status.service")).unwrap()
        };
        let u = unit_after([Secret::Unknown, Secret::Unknown], [true, true]);
        assert!(u.contains("LoadCredential=discord-live:") && u.contains("LoadCredential=discord-busy:") && u.contains(" --discord-state ") && u.contains(" --address play.example.com"));
        let u = unit_after([Secret::Unknown, Secret::Unknown], [false, true]);
        assert!(!u.contains("discord-live") && u.contains("LoadCredential=discord-busy:") && u.contains(" --unit lonerstrike-pub"));
        let u = unit_after([Secret::Unknown, Secret::Unknown], [false, false]);
        assert!(!u.contains("discord") && !u.contains("--address"));
        // taken away here: off, whatever the server had
        let u = unit_after([Secret::Removed, Secret::Removed], [true, true]);
        assert!(!u.contains("discord"));
        let u = unit_after([Secret::Set("https://discord.com/api/webhooks/1/x"), Secret::Unknown], [false, false]);
        assert!(u.contains("LoadCredential=discord-live:") && !u.contains("discord-busy"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The service itself: Python's own syntax check, then its reply parser on sample bytes.
    #[test]
    fn python_service() {
        let py = if cfg!(windows) { "python" } else { "python3" };
        if crate::sys::host_command(py).arg("--version").output().is_err() {
            eprintln!("no {py} here: skipping the service's own checks");
            return;
        }
        let dir = std::env::temp_dir().join(format!("ls-webstatus-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("status.py");
        std::fs::write(&file, STATUS_PY).unwrap();
        let out = crate::sys::host_command(py).arg("-m").arg("py_compile").arg(&file).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let test = r#"
import importlib.util, json, sys
spec = importlib.util.spec_from_file_location("status", sys.argv[1])
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
new = b"I\x30My \xc3\xa9 server\x00de_dust2\x00cstrike\x00Counter-Strike\x00\x0a\x00\x05\x14\x03d\x6c\x00\x01"
old = b"m127.0.0.1:27015\x00Old \xe9 box\x00cs_office\x00cstrike\x00Counter-Strike\x00\x04\x10\x2fdl\x00\x00\x01\x02"
oldmod = b"m1.2.3.4:27015\x00Modded\x00de_aztec\x00czero\x00CZ\x00\x06\x20\x2fdw\x00\x01http://a\x00http://b\x00\x00\x01\x00\x00\x00\x02\x00\x00\x00\x00\x01\x01\x04"
al = {"https://lonerstrike.com", "https://*.loner-strike.pages.dev", "http://localhost:5173"}
ok = [m.origin_allowed(o, al) for o in ["https://lonerstrike.com", "https://abc123.loner-strike.pages.dev", "https://a.b.loner-strike.pages.dev", "http://localhost:5173"]]
no = [m.origin_allowed(o, al) for o in ["", "https://evil.com", "http://abc.loner-strike.pages.dev", "https://loner-strike.pages.dev", "https://xloner-strike.pages.dev", "https://abc.loner-strike.pages.dev:8443", "https://lonerstrike.com.evil.com"]]
assert all(ok) and not any(no), (ok, no)
# Discord: posted once then edited, posted again when deleted, people coming on said once an hour
import os, tempfile
calls = []
answers = {}
def fake(method, url, body=None):
    calls.append((method, url, body))
    return answers.get(method, (200, {"id": "42"}))
m._discord = fake
class St:
    info = {"online": True, "name": "Pub", "map": "de_dust2", "players": 9, "bots": 9, "max_players": 32}
    def get(self): return dict(self.info)
st = St()
state = os.path.join(tempfile.mkdtemp(), "discord.json")
d = m.DiscordStatus(st, "https://live", "https://busy", "play.example.com", state, 1)
d.tick(1000.0)
assert [c[:2] for c in calls] == [("POST", "https://live?wait=true")], calls
assert "Only bots right now" in calls[0][2]["embeds"][0]["description"]
calls.clear(); d.tick(1060.0)
assert [c[:2] for c in calls] == [("PATCH", "https://live/messages/42")], calls
st.info = dict(st.info, players=11)
calls.clear(); d.tick(1120.0)
said = [c for c in calls if c[1] == "https://busy"]
assert len(said) == 1 and said[0][2]["embeds"][0]["description"].startswith("**2 people** are playing **de_dust2** right now, with 9 bots."), calls
assert said[0][2]["embeds"][0]["title"] == "Pub" and [f["name"] for f in said[0][2]["embeds"][0]["fields"]] == ["Players", "Join"], calls
assert "**2 people** and 9 bots" in calls[0][2]["embeds"][0]["description"]
st.info = dict(st.info, players=9); d.tick(1180.0); st.info = dict(st.info, players=10)
calls.clear(); d.tick(1240.0)
assert not [c for c in calls if c[1] == "https://busy"], "at most once an hour"
st.info = dict(st.info, players=9); d.tick(5000.0); st.info = dict(st.info, players=10)
calls.clear(); d.tick(5060.0)
assert len([c for c in calls if c[1] == "https://busy"]) == 1
answers["PATCH"] = (404, {})
calls.clear(); d.tick(5120.0)
assert [c[:2] for c in calls] == [("PATCH", "https://live/messages/42"), ("POST", "https://live?wait=true")], calls
d2 = m.DiscordStatus(st, "https://live", "https://busy", "", state, 1)
calls.clear(); d2.tick(9000.0)
assert not [c for c in calls if c[1] == "https://busy"], "people already on when it starts aren't announced"
assert d2.saved.get("message") == "42"
assert [f["name"] for f in m.status_message(st.info, "")["embeds"][0]["fields"]] == ["Players"], "no Join without an address"
assert m.status_message({"online": False}, "x")["embeds"][0]["title"] == "Server offline"
# a server that answers only the engine's ping (an engine before ReHLDS ls11, off Steam's list): up,
# without details, never "down" in Discord; one that answers nothing is offline
import socket, threading
game = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); game.bind(("127.0.0.1", 0)); game.settimeout(10)
def answer():
    try:
        while True:
            q, a = game.recvfrom(100)
            if q == m.PING:
                game.sendto(m.HEADER + b"j\x00", a)
    except OSError:
        pass
threading.Thread(target=answer, daemon=True).start()
up = m.Status(game.getsockname()[1]).get()
assert up == {"name": "", "map": "", "players": 0, "bots": 0, "max_players": 0, "online": True, "details": False}, up
e = m.status_message(up, "play.example.com")["embeds"][0]
assert e["title"] == "Server online" and [f["name"] for f in e["fields"]] == ["Join"], e
calls.clear()
dd = m.DiscordStatus(st, "", "https://busy", "", os.path.join(tempfile.mkdtemp(), "d.json"), 1, unit="lonerstrike-x")
m.unit_state = lambda unit: "active"
for t in range(0, 600, 60):
    dd.watch_down(up, 20000.0 + t)
assert not calls, calls
closed = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); closed.bind(("127.0.0.1", 0)); port = closed.getsockname()[1]; closed.close()
assert m.Status(port).get() == {"online": False}
game.close()
# fast downloads: only what players may download
assert all(m.downloadable(p) for p in ["maps/de_x.bsp", "maps/de_x.res", "sound/zombie/a b.wav", "models/player/x/x.mdl", "gfx/env/skyup.tga", "custom.wad", "overviews/de_x.txt"])
assert not any(m.downloadable(p) for p in ["server.cfg", "addons/amxmodx/configs/users.ini", "maps/../server.cfg", "maps/.x.bsp", "dlls/mp.dll", "maps/x.nav", "sub/custom.wad", "", "maps/", "maps//x.bsp", "logs/L1.log", "sound/x.wav;rm"])
print(json.dumps([m.parse_info(new), m.parse_info(old), m.parse_info(oldmod), m.parse_info(b"I\x30cut"), m.parse_info(b"")]))
"#;
        let out = crate::sys::host_command(py).arg("-c").arg(test).arg(&file).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v[0], json!({"name": "My é server", "map": "de_dust2", "players": 5, "bots": 3, "max_players": 20, "online": true}));
        assert_eq!(v[1], json!({"name": "Old é box", "map": "cs_office", "players": 4, "bots": 2, "max_players": 16, "online": true}));
        assert_eq!(v[2], json!({"name": "Modded", "map": "de_aztec", "players": 6, "bots": 4, "max_players": 32, "online": true}));
        assert!(v[3].is_null() && v[4].is_null());
    }
}
