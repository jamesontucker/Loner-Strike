//! The trained chatty model on a Linux server (a VPS or a hosted server): per server, off by
//! default. The machine downloads llama.cpp's own CPU build and the model itself (both checked
//! by sha256), and a systemd service runs llama-server for that server's bots: started and
//! stopped with the server, on 127.0.0.1 only, sandboxed like ls-voice. The game is told where
//! it is through data/gamemodes/chatty.cfg, which gm_botchat runs at every map start:
//! gm_ai_model "127.0.0.1:<port>", gm_ai_model_slots <bots>, gm_ai_model_fmt 8. Turned off,
//! the service goes, chatty.cfg says gm_ai_model "" and the files go once no server on the
//! machine uses them.
//!
//! Same sizing as on this computer (runtime::server_args): one slot per bot (from the server's
//! max players, 4 to 12), -ctxcp 2, no RAM prompt cache, 2 threads generating and 4 reading the
//! prompt when the machine has 8 or more logical cores.

use super::catalog::{self, Model, PromptMode};
use crate::panel_api::from_panel;
use crate::remote::{self, shell_quote};
use crate::server::Shared;
use crate::servers::{self, Entry};
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get as route_get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Settings {
    /// The bots chat with Loner-Strike's trained model on this server's machine
    pub enabled: bool,
}

/// llama.cpp's Linux CPU builds, same release as the app's (catalog::LLAMA_CPP_TAG):
/// (uname -m, url, sha256)
const LINUX_RUNTIMES: &[(&str, &str, &str)] = &[
    ("x86_64", "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-ubuntu-x64.tar.gz", "ad3157ecc1cc5be078d3b3928b425bd57dfea1b180e5788cc11bf3571aa9ece6"),
    ("aarch64", "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-ubuntu-arm64.tar.gz", "634b54622a0e30adea1e1b602b8fadb5ef68f77b1a6e29c0d50f4f9db6d55e5c"),
];
/// On the machine (from the user's home), shared by its servers
const DIR: &str = "loner-strike/chatty";
/// llama-server listens this far above its server's port, on 127.0.0.1 (27016 -> 27716)
const PORT_OFFSET: u16 = 700;
/// Raised whenever the unit's text changes
const UNIT_REV: &str = "loner-strike chatty unit 1";

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}-chatty")
}

pub fn port(e: &Entry) -> u16 {
    e.port.saturating_add(PORT_OFFSET)
}

/// The model it runs: the catalog's trained one.
pub fn model() -> &'static Model {
    catalog::MODELS.iter().find(|m| m.mode == PromptMode::Trained).expect("a trained model in the catalog")
}

/// One slot per bot: everyone but one person, 4 to 12.
pub fn slots(e: &Entry) -> usize {
    super::runtime::trained_slots((e.maxplayers as usize).saturating_sub(1))
}

fn cfg_path(e: &Entry) -> String {
    format!("{}/{}/addons/amxmodx/data/gamemodes/chatty.cfg", remote::server_dir(&e.id), e.game)
}

/// What sets it up (on) or takes it off a server on the machine.
pub fn remote_sh(e: &Entry, on: bool) -> String {
    let u = unit(&e.id);
    let cfg = cfg_path(e);
    let head = "set -eu\nfail() { echo \"@@FAIL $*\"; exit 3; }\n[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ \"$1\" = -n ] && shift; \"$@\"; }\n\
                sudo -n true 2>/dev/null || fail \"The user $(whoami) can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root.\"\n";
    if !on {
        return format!(
            "{head}sudo -n systemctl disable --now {u} >/dev/null 2>&1 || true; sudo -n rm -f /etc/systemd/system/{u}.service; sudo -n systemctl daemon-reload || true\n\
             [ -e /etc/systemd/system/{u}.service ] && fail \"Its service couldn't be removed.\"\n\
             [ -d \"$(dirname \"$HOME/{cfg}\")\" ] && printf 'gm_ai_model \"\"\\n' > \"$HOME/{cfg}\"\n\
             # (the model and llama.cpp go when no server on the machine uses them)\n\
             ls /etc/systemd/system/lonerstrike-*-chatty.service >/dev/null 2>&1 || rm -rf \"$HOME/{DIR}\"\necho \"@@STEP off\"\n"
        );
    }
    let m = model();
    let rt: String = LINUX_RUNTIMES.iter().map(|(arch, url, sha)| format!("  {arch}) RT_URL=\"{url}\"; RT_SHA=\"{sha}\" ;;\n")).collect();
    let server = remote::unit(&e.id);
    let slots = slots(e);
    format!(
        r#"{head}grep -qw avx2 /proc/cpuinfo || [ "$(uname -m)" = aarch64 ] || fail "This machine's processor is too old for the chat model: it needs AVX2."
case "$(uname -m)" in
{rt}  *) fail "The chat model doesn't run on this kind of machine ($(uname -m))." ;;
esac
D="$HOME/{dir}"; mkdir -p "$D"
L="$D/llama-{tag}"
if [ ! -x "$L/llama-server" ]; then
  echo "@@STEP llama"
  curl -fsSL --retry 3 -o "$D/llama.part" "$RT_URL" || fail "Couldn't download llama.cpp."
  [ "$(sha256sum "$D/llama.part" | cut -c1-64)" = "$RT_SHA" ] || {{ rm -f "$D/llama.part"; fail "llama.cpp didn't download whole."; }}
  rm -rf "$L.tmp"; mkdir -p "$L.tmp"; tar xzf "$D/llama.part" -C "$L.tmp"; rm -f "$D/llama.part"
  S="$(find "$L.tmp" -name llama-server -type f | head -1)"; [ -n "$S" ] || fail "llama.cpp's archive has no llama-server."
  rm -rf "$L"; mv "$(dirname "$S")" "$L"; rm -rf "$L.tmp"; chmod 755 "$L/llama-server"
  # (older builds of ours, now unused)
  find "$D" -maxdepth 1 -name 'llama-*' -type d ! -name "llama-{tag}" -exec rm -rf {{}} +
fi
M="$D/{file}"
if [ "$(sha256sum "$M" 2>/dev/null | cut -c1-64)" != "{sha}" ]; then
  echo "@@STEP model"
  curl -fsSL --retry 3 -o "$M.part" "{url}" || fail "Couldn't download the chat model."
  [ "$(sha256sum "$M.part" | cut -c1-64)" = "{sha}" ] || {{ rm -f "$M.part"; fail "The chat model didn't download whole."; }}
  mv -f "$M.part" "$M"
fi
TB=2; [ "$(nproc)" -ge 8 ] && TB=4
sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike chatty bots model {id}
After={server}.service
PartOf={server}.service

[Service]
User=$(whoami)
Environment=LD_LIBRARY_PATH=$L
ExecStart=$L/llama-server -m $M --host 127.0.0.1 --port {port} {args} --no-webui --reasoning off --offline --no-slots
Restart=always
RestartSec=5
Nice=10
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=read-only
PrivateTmp=yes
PrivateDevices=yes
RestrictAddressFamilies=AF_INET AF_UNIX
IPAddressDeny=any
IPAddressAllow=localhost
CapabilityBoundingSet=
AmbientCapabilities=
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
RestrictNamespaces=yes
RestrictSUIDSGID=yes
RestrictRealtime=yes
LockPersonality=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service
UMask=077
TasksMax=64
MemoryMax={mem}M

[Install]
WantedBy={server}.service
EOF
mkdir -p "$(dirname "$HOME/{cfg}")"
printf 'gm_ai_model_fmt 8\ngm_ai_model_slots {slots}\ngm_ai_model "127.0.0.1:{port}"\n' > "$HOME/{cfg}"
sudo systemctl daemon-reload
sudo systemctl enable {u} >/dev/null 2>&1
# (with the server running, now, and the game told at once; otherwise both at its start)
if systemctl is-active --quiet {server}; then sudo systemctl restart {u}; fi
echo "@@STEP ready"
"#,
        dir = DIR,
        tag = catalog::LLAMA_CPP_TAG,
        file = format!("{}.gguf", m.id),
        sha = m.sha256,
        url = m.url,
        rev = UNIT_REV,
        id = e.id,
        port = port(e),
        args = super::runtime::server_args(PromptMode::Trained, slots, 2, 0).join(" ").replace("-tb 0", "-tb $TB"),
        mem = 900 + 70 * slots,
    )
}

/// What takes its service off the machine when the server is removed or rebuilt (in
/// remote::remove's command; the shared files stay while another server uses them).
pub fn remove_sh(id: &str) -> String {
    let u = unit(id);
    format!("sudo systemctl disable --now {u} >/dev/null 2>&1; sudo rm -f /etc/systemd/system/{u}.service; ")
}

fn apply(e: &Entry, on: bool) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or("That server is on this computer: Smarter chat on the Bots page covers it.")?;
    let mut last = String::new();
    let code = remote::exec_stream(r, "bash -s", remote_sh(e, on).as_bytes(), |l| {
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            last = why.to_string();
        } else if !l.starts_with("@@") && !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })?;
    if code != 0 {
        return Err(if on {
            crate::i18n::Msg::new("smartchat.linuxSetUpFailed", "Couldn't set up the chat model on the server ({{reason}}). Try again.").arg("reason", &last).en()
        } else {
            crate::i18n::Msg::new("smartchat.linuxTurnOffFailed", "Couldn't turn off the chat model on the server ({{reason}}). Try again.").arg("reason", &last).en()
        });
    }
    Ok(())
}

fn status(e: &Entry) -> Value {
    let running = e.remote.as_ref().filter(|_| e.chatty.enabled).and_then(|r| remote::exec_quick(r, &format!("systemctl is-active {} 2>/dev/null", unit(&e.id))).ok()).is_some_and(|(_, o)| o.trim() == "active");
    json!({"enabled": e.chatty.enabled, "linux": e.remote.is_some(), "running": running, "slots": slots(e), "port": port(e), "model": model().name})
}

#[derive(Deserialize)]
struct SaveReq {
    enabled: bool,
}

fn entry(id: &str) -> Result<Entry, String> {
    servers::load().into_iter().find(|e| e.id == id).ok_or_else(|| "No such server.".to_string())
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> (StatusCode, Json<Value>) {
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(v)) => (StatusCode::OK, Json(v)),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"error": e}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "failed"}))),
    }
}

async fn api_status(UrlPath(id): UrlPath<String>) -> (StatusCode, Json<Value>) {
    blocking(move || entry(&id).map(|e| status(&e))).await
}

async fn api_save(State(_st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    blocking(move || {
        let e = entry(&id)?;
        // (the machine first: if it can't be reached nothing changes, and trying again works)
        apply(&e, req.enabled)?;
        servers::edit(|l| {
            if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                x.chatty.enabled = req.enabled;
            }
        })?;
        Ok(status(&entry(&id)?))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/servers/:id/chatty", route_get(api_status).post(api_save))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(id: &str, port: u16, maxplayers: u32) -> Entry {
        let mut e: Entry = serde_json::from_value(json!({"id": id, "name": format!("Server {id}"), "game": "cstrike", "port": port, "dir": "/tmp/x",
            "kind": "crossover", "ready": true, "maxplayers": maxplayers}))
        .unwrap();
        e.remote = serde_json::from_value(json!({"host": "203.0.113.5", "key": "/k"})).unwrap();
        e
    }

    #[test]
    fn old_servers_have_it_off() {
        let e = server("a", 27016, 16);
        assert!(!e.chatty.enabled);
    }

    #[test]
    fn linux_service() {
        let e = server("a", 27017, 11);
        let on = remote_sh(&e, true);
        assert_eq!(slots(&e), 10);
        assert!(on.contains("lonerstrike-a-chatty.service") && on.contains("PartOf=lonerstrike-a.service"));
        assert!(on.contains("--host 127.0.0.1 --port 27717 -c 5120 -np 10 --cache-ram 0 -ctxcp 2 -t 2 -tb $TB --no-webui"), "{on}");
        assert!(on.contains("TB=2; [ \"$(nproc)\" -ge 8 ] && TB=4"));
        assert!(on.contains(model().sha256) && on.contains(model().url) && on.contains("llama-b12858-bin-ubuntu-x64.tar.gz"));
        assert!(on.contains("IPAddressAllow=localhost") && on.contains("IPAddressDeny=any") && on.contains("# loner-strike chatty unit 1"));
        assert!(on.contains("gm_ai_model_slots 10\\ngm_ai_model \"127.0.0.1:27717\""), "{on}");
        assert!(on.contains("loner-strike/servers/a/cstrike/addons/amxmodx/data/gamemodes/chatty.cfg"), "{on}");
        let off = remote_sh(&e, false);
        assert!(off.contains("systemctl disable --now lonerstrike-a-chatty") && off.contains("printf 'gm_ai_model \"\"\\n'") && off.contains("lonerstrike-*-chatty.service"), "{off}");
        // a big server is capped; a tiny one still gets 4
        assert_eq!(slots(&server("b", 27015, 32)), 12);
        assert_eq!(slots(&server("c", 27015, 2)), 4);
        assert!(remove_sh("a").contains("lonerstrike-a-chatty"));
    }

    /// For a hands-on check on a Linux box: LS_CHATTY_SH=<file> cargo test print_linux_script -- --ignored
    /// writes the setup script for server "t" (port 27230, 11 players) there, and the one that turns it off to <file>.off.
    #[test]
    #[ignore]
    fn print_linux_script() {
        if let Some(p) = std::env::var_os("LS_CHATTY_SH") {
            std::fs::write(&p, remote_sh(&server("t", 27230, 11), true)).unwrap();
            let mut off = p.clone();
            off.push(".off");
            std::fs::write(off, remote_sh(&server("t", 27230, 11), false)).unwrap();
        }
    }
}
