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
//! prompt when the machine has 8 or more logical cores. Small machines, where game servers share
//! the cores, get less (THREADS_SH), and the service a low CPUWeight.
//!
//! The on-step says ready only once llama-server answers /health; if it doesn't, it takes the
//! service off again and says why.

use super::catalog::{self, Model, PromptMode};
use crate::panel_api::from_panel;
use crate::remote;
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
    /// Light or Full ("light"/"full"); None: this computer's pick (a server here) or Light (a
    /// Linux server)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// llama.cpp's Linux CPU builds, same release as the app's (catalog::LLAMA_CPP_TAG): (uname -m, url,
/// sha256). x86_64's is the Linux app's own processor build (catalog::LINUX_X64_CPU), one pin for both.
const LINUX_RUNTIMES: &[(&str, &str, &str)] = &[
    ("x86_64", catalog::LINUX_X64_CPU.url, catalog::LINUX_X64_CPU.sha256),
    ("aarch64", "https://github.com/ggml-org/llama.cpp/releases/download/b12858/llama-b12858-bin-ubuntu-arm64.tar.gz", "634b54622a0e30adea1e1b602b8fadb5ef68f77b1a6e29c0d50f4f9db6d55e5c"),
];
/// On the machine (from the user's home), shared by its servers
const DIR: &str = "loner-strike/chatty";
/// llama-server listens this far above its server's port, on 127.0.0.1 (27016 -> 27716)
const PORT_OFFSET: u16 = 700;
/// Raised whenever the unit's text changes
const UNIT_REV: &str = "loner-strike chatty unit 2";

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}-chatty")
}

pub fn port(e: &Entry) -> u16 {
    e.port.saturating_add(PORT_OFFSET)
}

/// The model a Linux server runs: its pick (Light or Full) among the models on the mirror,
/// Light when nothing's picked.
pub fn model_for(e: &Entry) -> &'static Model {
    let t = catalog::tier_of(e.chatty.model.as_deref()).unwrap_or(catalog::Tier::Light);
    catalog::for_tier(t, true).or_else(|| catalog::for_tier(catalog::Tier::Light, true)).unwrap_or_else(catalog::trained)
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
            "{head}{off}\n\
             [ -e /etc/systemd/system/{u}.service ] && fail \"Its service couldn't be removed.\"\n\
             # (the model and llama.cpp go when no server on the machine uses them; a model only this one used, now)\n\
             if ls /etc/systemd/system/lonerstrike-*-chatty.service >/dev/null 2>&1; then\n{prune}else\n  rm -rf \"$HOME/{DIR}\"\nfi\necho \"@@STEP off\"\n",
            off = off_now_sh(&u, &cfg),
            prune = prune_sh()
        );
    }
    let m = model_for(e);
    let rt: String = LINUX_RUNTIMES.iter().map(|(arch, url, sha)| format!("  {arch}) RT_URL=\"{url}\"; RT_SHA=\"{sha}\" ;;\n")).collect();
    let server = remote::unit(&e.id);
    let slots = slots(e);
    let port = port(e);
    let off_now = off_now_sh(&u, &cfg);
    format!(
        r#"{head}umask 077
grep -qw avx2 /proc/cpuinfo || [ "$(uname -m)" = aarch64 ] || fail "AI Conversation needs a newer processor on this machine (AVX2)."
case "$(uname -m)" in
{rt}  *) fail "AI Conversation doesn't run on this kind of machine ($(uname -m))." ;;
esac
D="$HOME/{dir}"; mkdir -p "$D"
L="$D/llama-{tag}"
if [ ! -x "$L/llama-server" ]; then
  echo "@@STEP llama"
  curl -fsSL --retry 3 -o "$D/llama.part" "$RT_URL" || fail "Couldn't download the program AI Conversation runs on (llama.cpp)."
  [ "$(sha256sum "$D/llama.part" | cut -c1-64)" = "$RT_SHA" ] || {{ rm -f "$D/llama.part"; fail "The program AI Conversation runs on (llama.cpp) didn't download whole."; }}
  rm -rf "$L.tmp"; mkdir -p "$L.tmp"; tar xzf "$D/llama.part" -C "$L.tmp" --no-same-owner; rm -f "$D/llama.part"
  S="$(find "$L.tmp" -name llama-server -type f | head -1)"; [ -n "$S" ] || fail "The download of the program AI Conversation runs on (llama.cpp) has no server in it."
  rm -rf "$L"; mv "$(dirname "$S")" "$L"; rm -rf "$L.tmp"; chmod 755 "$L/llama-server"
  # (older builds of ours, now unused)
  find "$D" -maxdepth 1 -name 'llama-*' -type d ! -name "llama-{tag}" -exec rm -rf {{}} +
fi
{libs}M="$D/{file}"
if [ "$(sha256sum "$M" 2>/dev/null | cut -c1-64)" != "{sha}" ]; then
  echo "@@STEP model"
  # (in the background, so the app can show how far it got: @@PCT every second)
  rm -f "$M.part"; curl -fsSL -C - --retry 8 --retry-all-errors -o "$M.part" "{url}" & CP=$!
  while kill -0 "$CP" 2>/dev/null; do echo "@@PCT $(( $(stat -c %s "$M.part" 2>/dev/null || echo 0) * 100 / {size} ))"; sleep 1; done
  wait "$CP" || fail "Couldn't download AI Conversation's model."
  [ "$(sha256sum "$M.part" | cut -c1-64)" = "{sha}" ] || {{ rm -f "$M.part"; fail "AI Conversation's model didn't download whole."; }}
  mv -f "$M.part" "$M"
fi
{threads}{full_threads}sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike AI Conversation model {id}
After={server}.service
PartOf={server}.service

[Service]
User=$(whoami)
Environment=LD_LIBRARY_PATH=$L
ExecStart=$L/llama-server -m $M --host 127.0.0.1 --port {port} {args} --no-webui --reasoning off --offline --no-slots
Restart=always
RestartSec=5
Nice=10
CPUWeight=20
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
sudo systemctl daemon-reload
sudo systemctl enable {u} >/dev/null 2>&1
{prune}# (started now either way, to see that it answers; stopped again below if the server isn't running)
echo "@@STEP start"
T0="$(date '+%Y-%m-%d %H:%M:%S')"
sudo systemctl restart {u} || true
R0="$(systemctl show -p NRestarts --value {u} 2>/dev/null || echo 0)"
UP=; i=0
while [ "$i" -lt {wait} ]; do
  curl -fs -m 2 -o /dev/null "http://127.0.0.1:{port}/health" && {{ UP=1; break; }}
  # (it exited and systemd is starting it again: it won't come up)
  [ "$(systemctl show -p NRestarts --value {u} 2>/dev/null || echo 0)" -gt "$R0" ] 2>/dev/null && break
  i=$((i + 1)); sleep 1
done
if [ -z "$UP" ]; then
  WHY="$(sudo -n journalctl _SYSTEMD_UNIT={u}.service --since "$T0" --no-pager -o cat 2>/dev/null | grep -iE 'error|fail|cannot|unable' | tail -1 | cut -c1-200 || true)"
{off_now}  ls /etc/systemd/system/lonerstrike-*-chatty.service >/dev/null 2>&1 || rm -rf "$D"
  fail "AI Conversation didn't start on the server${{WHY:+ ($WHY)}}, so it's off again."
fi
systemctl is-active --quiet {server} || sudo systemctl stop {u}
# (the game reads it at every map start)
@IN
umask 077
{threads}{full_threads}mkdir -p "$(dirname "$HOME/{cfg}")"
printf 'gm_ai_model_fmt {fmt}\ngm_ai_model_order_p {order_p}\ngm_ai_model_langs "{langs}"\ngm_ai_model_slots {slots}\ngm_ai_model_warm_gap %s\ngm_ai_model "127.0.0.1:{port}"\n' "$GAP" > "$HOME/{cfg}"
@OUT
echo "@@STEP ready"
"#,
        dir = DIR,
        tag = catalog::LLAMA_CPP_TAG,
        libs = LIBS_SH,
        prune = prune_sh(),
        threads = THREADS_SH,
        full_threads = if m.tier == catalog::Tier::Full { FULL_THREADS_SH } else { "" },
        fmt = m.fmt,
        order_p = m.order_p,
        langs = m.langs.join(" "),
        file = format!("{}.gguf", m.id),
        sha = m.sha256,
        url = m.url,
        size = m.size.max(1),
        rev = UNIT_REV,
        id = e.id,
        wait = HEALTH_WAIT_S,
        args = super::runtime::server_args(PromptMode::Trained, slots, 2, 0).join(" ").replace("-t 2 -tb 0", "-t $T -tb $TB"),
        // (Full's weights are 1.3 GB to Light's 0.55)
        mem = if m.tier == catalog::Tier::Full { 1700 } else { 900 } + 70 * slots,
    )
}

/// How long the on-step waits for llama-server's /health (it loads in about 2 s on a small VPS;
/// a slow disk reading the model the first time takes longer).
const HEALTH_WAIT_S: u32 = 120;

/// After llama.cpp is in place: the libraries it needs. b12858's Linux build links the system's
/// OpenMP runtime (libgomp.so.1), which a bare Ubuntu server doesn't have: installed from the
/// distribution's own package where apt is there (so it gets its security updates), otherwise a
/// clear message. Anything else missing fails here, not later in a restart loop.
const LIBS_SH: &str = r#"missing() { LD_LIBRARY_PATH="$L" ldd "$L/llama-server" 2>/dev/null | awk '/not found/ {print $1}' | tr '\n' ' ' | sed 's/ *$//'; }
if command -v ldd >/dev/null; then
  NF="$(missing)"
  case " $NF " in *" libgomp.so.1 "*)
    echo "@@STEP libs"
    command -v apt-get >/dev/null || fail "AI Conversation needs the system library libgomp.so.1 (OpenMP), which this machine doesn't have. Install it with the system's package manager (the package is usually called libgomp or libgomp1), then turn it on again."
    APT="sudo -n env DEBIAN_FRONTEND=noninteractive apt-get -q -o DPkg::Lock::Timeout=300"
    $APT install -y --no-install-recommends libgomp1 >/dev/null 2>&1 || { $APT update >/dev/null 2>&1; $APT install -y --no-install-recommends libgomp1 >/dev/null 2>&1; } || fail "Couldn't install libgomp1, which AI Conversation needs (sudo apt-get install libgomp1)."
    NF="$(missing)" ;;
  esac
  [ -z "$NF" ] || fail "AI Conversation can't run on this machine: it's missing $NF."
fi
"#;

/// Threads by the machine's size: 2 generating (1 with 4 cores or fewer, where game servers
/// share them), 2 reading the prompt (4 with 8 or more, 1 with 2 or fewer); and on 4 cores or
/// fewer the plugin warms the bots' prompts every 4 s instead of every second (GAP, in chatty.cfg).
const THREADS_SH: &str = r#"N="$(nproc)"; T=2; TB=2; GAP=1
[ "$N" -ge 8 ] && TB=4
[ "$N" -le 4 ] && { T=1; GAP=4; }
[ "$N" -le 2 ] && TB=1
"#;

/// Full (after THREADS_SH): twice Light's work per token, so 4 generating and 8 reading the
/// prompt on 16+ logical cores, less below (as on this computer, runtime::threads).
const FULL_THREADS_SH: &str = r#"if [ "$N" -ge 16 ]; then T=4; TB=8; elif [ "$N" -ge 12 ]; then T=4; TB=6; elif [ "$N" -ge 8 ]; then T=3; TB=4; fi
"#;

/// Takes the service off and tells the game (chatty.cfg) it's gone.
fn off_now_sh(u: &str, cfg: &str) -> String {
    format!(
        "sudo -n systemctl disable --now {u} >/dev/null 2>&1 || true; sudo -n rm -f /etc/systemd/system/{u}.service; sudo -n systemctl daemon-reload || true\n@IN\n\
         [ -d \"$(dirname \"$HOME/{cfg}\")\" ] && printf 'gm_ai_model \"\"\\n' > \"$HOME/{cfg}\" || true\n@OUT\n"
    )
}

/// The models no server's unit on the machine names any more (the other tier's, an older one's)
fn prune_sh() -> String {
    crate::downloads::prune_unnamed_sh(&format!("$HOME/{DIR}"), &["*.gguf"])
}

/// What takes its service off the machine when the server is removed or rebuilt (in
/// remote::remove's command; the shared files stay while another server uses them).
pub fn remove_sh(id: &str) -> String {
    let u = unit(id);
    format!("sudo systemctl disable --now {u} >/dev/null 2>&1; sudo rm -f /etc/systemd/system/{u}.service; ")
}

/// A Linux server's setup while it runs (the on- or off-step), for its Bots tab: the step the
/// script is on ("connect", "llama", "libs", "model", "start", "off") and the model download's
/// percent. When it failed, why (until the next try). Kept apart from the SSH status check,
/// which would wait for the setup's connection.
#[derive(Clone, Default)]
struct Setup {
    on: bool,
    step: String,
    percent: Option<u8>,
    done: bool,
    error: Option<String>,
}

static SETUP: std::sync::Mutex<Option<std::collections::HashMap<String, Setup>>> = std::sync::Mutex::new(None);

fn with_setup<T>(f: impl FnOnce(&mut std::collections::HashMap<String, Setup>) -> T) -> T {
    let mut g = SETUP.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Default::default))
}

fn setup_json(id: &str) -> Value {
    with_setup(|m| match m.get(id) {
        Some(s) if !s.done => json!({"on": s.on, "step": s.step, "percent": s.percent}),
        _ => Value::Null,
    })
}

fn setup_error(id: &str) -> Option<String> {
    with_setup(|m| m.get(id).and_then(|s| s.error.clone()))
}

fn apply(e: &Entry, on: bool) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("smartchat.linuxOnlyRemote", "That server is on this computer: it uses this computer's AI Conversation.").en())?;
    let mut last = String::new();
    let id = e.id.clone();
    let code = remote::exec_script(r, &e.id, &remote_sh(e, on), |l| {
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            last = why.to_string();
        } else if let Some(step) = l.strip_prefix("@@STEP ") {
            let step = step.trim().to_string();
            with_setup(|m| {
                if let Some(s) = m.get_mut(&id) {
                    s.step = step;
                    s.percent = None;
                }
            });
        } else if let Some(pct) = l.strip_prefix("@@PCT ").and_then(|v| v.trim().parse::<u64>().ok()) {
            with_setup(|m| {
                if let Some(s) = m.get_mut(&id) {
                    s.percent = Some(pct.min(100) as u8);
                }
            });
        } else if !l.starts_with("@@") && !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })?;
    if code != 0 {
        if let Some(why) = known_failure(&last) {
            return Err(why);
        }
        return Err(if on {
            crate::i18n::Msg::new("smartchat.linuxSetUpFailed", "Couldn't set up AI Conversation on the server ({{reason}}). Try again.").arg("reason", &last).en()
        } else {
            crate::i18n::Msg::new("smartchat.linuxTurnOffFailed", "Couldn't turn off AI Conversation on the server ({{reason}}). Try again.").arg("reason", &last).en()
        });
    }
    // the order model comes with AI Conversation as it does on this computer (orders.rs), not only with
    // voice commands: typed orders reach it too. Without it orders go to the phrase matching, so a
    // failure here is logged and AI Conversation stays on.
    with_setup(|m| {
        if let Some(s) = m.get_mut(&id) {
            s.step = "orders".into();
            s.percent = None;
        }
    });
    if let Err(why) = crate::voice::orders_apply(e, on) {
        crate::diagnostics::log_error("orders", &why);
    }
    Ok(())
}

/// The script's own failure reasons (`fail "..."` in remote_sh) as translatable messages: the
/// English text is the same, so the panel finds the key by it (i18n::annotate). None for any
/// other line (a command's own output), which goes into linuxSetUpFailed as it is.
fn known_failure(why: &str) -> Option<String> {
    use crate::i18n::Msg;
    let fixed = [
        Msg::new("smartchat.linuxNoAvx2", "AI Conversation needs a newer processor on this machine (AVX2)."),
        Msg::new("smartchat.linuxRuntimeDownloadFailed", "Couldn't download the program AI Conversation runs on (llama.cpp)."),
        Msg::new("smartchat.linuxRuntimeNotWhole", "The program AI Conversation runs on (llama.cpp) didn't download whole."),
        Msg::new("smartchat.linuxRuntimeNoServer", "The download of the program AI Conversation runs on (llama.cpp) has no server in it."),
        Msg::new("smartchat.linuxModelDownloadFailed", "Couldn't download AI Conversation's model."),
        Msg::new("smartchat.linuxModelNotWhole", "AI Conversation's model didn't download whole."),
        Msg::new("smartchat.linuxDidntStart", "AI Conversation didn't start on the server, so it's off again."),
        Msg::new("smartchat.linuxNoLibgomp", "AI Conversation needs the system library libgomp.so.1 (OpenMP), which this machine doesn't have. Install it with the system's package manager (the package is usually called libgomp or libgomp1), then turn it on again."),
        Msg::new("smartchat.linuxLibgompInstallFailed", "Couldn't install libgomp1, which AI Conversation needs (sudo apt-get install libgomp1)."),
    ];
    if let Some(m) = fixed.iter().find(|m| m.en() == why) {
        return Some(m.en());
    }
    let between = |pre: &str, post: &str| why.strip_prefix(pre).and_then(|r| r.strip_suffix(post)).filter(|v| !v.is_empty()).map(str::to_string);
    if let Some(v) = between("AI Conversation doesn't run on this kind of machine (", ").") {
        return Some(Msg::new("smartchat.linuxWrongMachine", "AI Conversation doesn't run on this kind of machine ({{arch}}).").arg("arch", v).en());
    }
    if let Some(v) = between("AI Conversation didn't start on the server (", "), so it's off again.") {
        return Some(Msg::new("smartchat.linuxDidntStartWhy", "AI Conversation didn't start on the server ({{reason}}), so it's off again.").arg("reason", v).en());
    }
    if let Some(v) = between("AI Conversation can't run on this machine: it's missing ", ".") {
        return Some(Msg::new("smartchat.linuxMissingLibs", "AI Conversation can't run on this machine: it's missing {{libs}}.").arg("libs", v).en());
    }
    if let Some(v) = between("The user ", " can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root.") {
        return Some(Msg::new("smartchat.linuxNoSudo", "The user {{user}} can't use sudo without a password, which this needs. Give it passwordless sudo, or connect as root.").arg("user", v).en());
    }
    None
}

fn status(e: &Entry) -> Value {
    if e.remote.is_none() {
        // on this computer: the app's own llama-server, with the model chosen on the Bots page
        // (the model and its download are /api/smartchat's: one copy on this computer, shared
        // with your game and the other local servers)
        // (the tier's newest model once it's downloaded, else the older one of the tier that is: `older`)
        let m = super::server_model(e, &crate::app_api::load_settings());
        let chosen = super::runnable(m);
        return json!({"enabled": e.chatty.enabled, "linux": false, "supported": catalog::runtime().is_some(),
                      "model": chosen.map(|m| m.name), "model_size": chosen.map(|m| m.size), "model_id": m.id, "older": super::older_json(m),
                      "choice": super::tiers_json(m, super::machine(), false),
                      "status": super::status_for(chosen.unwrap_or(m), e.chatty.enabled), "running": crate::servers::running(&e.id)});
    }
    let m = model_for(e);
    let base = json!({"enabled": e.chatty.enabled, "linux": true, "slots": slots(e), "port": port(e), "model": m.name, "model_size": m.size,
                      "credit": m.credit, "page": m.page, "choice": super::tiers_json(m, machine_of(e), true),
                      // (an object, so its "error" gets its translation key like any reply's)
                      "setup_failed": setup_error(&e.id).map(|why| json!({"error": why}))});
    // being set up: its step, without asking the machine (the setup holds its connection)
    let setup = setup_json(&e.id);
    let running = setup.is_null()
        && e.remote.as_ref().filter(|_| e.chatty.enabled).and_then(|r| remote::exec_quick(r, &format!("systemctl is-active {} 2>/dev/null", unit(&e.id))).ok()).is_some_and(|(_, o)| o.trim() == "active");
    let mut v = base;
    v["running"] = json!(running);
    v["setup"] = setup;
    v
}

/// A Linux server's machine (logical cores, memory), asked once per server for the Light/Full
/// recommendation; unknown (0 cores: Light) until it answers.
fn machine_of(e: &Entry) -> catalog::Machine {
    static SEEN: std::sync::Mutex<Option<std::collections::HashMap<String, catalog::Machine>>> = std::sync::Mutex::new(None);
    if let Some(m) = SEEN.lock().unwrap_or_else(|x| x.into_inner()).get_or_insert_with(Default::default).get(&e.id) {
        return *m;
    }
    let Some(r) = e.remote.as_ref() else { return catalog::Machine { cores: 0, ram: 0 } };
    let got = remote::exec_quick(r, "echo \"$(nproc) $(awk '/^MemTotal:/{print $2}' /proc/meminfo)\"").ok().and_then(|(code, out)| {
        let mut it = out.split_whitespace().map(|v| v.parse::<u64>().ok());
        match (code, it.next().flatten(), it.next().flatten()) {
            (0, Some(c), Some(kb)) => Some(catalog::Machine { cores: c as usize, ram: kb * 1024 }),
            _ => None,
        }
    });
    match got {
        Some(m) => {
            SEEN.lock().unwrap_or_else(|x| x.into_inner()).get_or_insert_with(Default::default).insert(e.id.clone(), m);
            m
        }
        None => catalog::Machine { cores: 0, ram: 0 },
    }
}

#[derive(Deserialize)]
struct SaveReq {
    enabled: bool,
    /// "light" or "full": a server on this computer downloads it first if it isn't here; a Linux
    /// server's machine gets it at the next setup (now, if it's on)
    #[serde(default)]
    model: Option<String>,
}

fn entry(id: &str) -> Result<Entry, String> {
    servers::load().into_iter().find(|e| e.id == id).ok_or_else(|| crate::i18n::Msg::new("smartchat.noSuchServer", "No such server.").en())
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

async fn api_save(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    blocking(move || {
        let mut e = entry(&id)?;
        let pick = match req.model.as_deref() {
            Some(k) => Some(catalog::Tier::from_key(k).ok_or_else(|| crate::i18n::Msg::new("smartchat.modelIsntList", "That model isn't in the list.").en())?),
            None => None,
        };
        // a server on this computer: its pick, downloaded first if it isn't here yet
        if let (Some(t), None) = (pick, &e.remote) {
            super::pick_for_server(&id, t.key())?;
        }
        if let (Some(t), Some(_)) = (pick, &e.remote) {
            e.chatty.model = Some(t.key().to_string());
        }
        // (a Linux server's machine first: if it can't be reached nothing changes, and trying
        // again works; a server on this computer uses the app's own llama-server)
        if e.remote.is_some() {
            let busy = with_setup(|m| {
                if m.get(&id).is_some_and(|s| !s.done) {
                    return true;
                }
                m.insert(id.clone(), Setup { on: req.enabled, step: "connect".into(), ..Default::default() });
                false
            });
            if busy {
                return Err(crate::i18n::Msg::new("smartchat.linuxBusy", "It's still being set up on the server. Wait for that to finish.").en());
            }
            let res = apply(&e, req.enabled);
            with_setup(|m| {
                if let Some(s) = m.get_mut(&id) {
                    s.done = true;
                    s.error = res.as_ref().err().cloned();
                }
            });
            res?;
        }
        servers::edit(|l| {
            if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                x.chatty.enabled = req.enabled;
                if e.remote.is_some() && pick.is_some() {
                    x.chatty.model = e.chatty.model.clone();
                }
            }
        })?;
        if e.remote.is_none() {
            super::tick(&st);
        }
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
    fn failure_reasons_are_messages() {
        assert_eq!(known_failure("Couldn't download AI Conversation's model.").as_deref(), Some("Couldn't download AI Conversation's model."));
        assert_eq!(known_failure("AI Conversation doesn't run on this kind of machine (riscv64).").as_deref(), Some("AI Conversation doesn't run on this kind of machine (riscv64)."));
        assert_eq!(known_failure("AI Conversation can't run on this machine: it's missing libfoo.so.2.").as_deref(), Some("AI Conversation can't run on this machine: it's missing libfoo.so.2."));
        assert!(known_failure("tar: something odd").is_none());
        // every fail "..." in the script is one of them
        let sh = remote_sh(&server("a", 27016, 12), true);
        for line in sh.lines().filter(|l| l.contains("fail \"")) {
            let text = line.split("fail \"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("");
            let sample = text.replace("$(uname -m)", "x86_64").replace("$NF", "libx.so").replace("${WHY:+ ($WHY)}", "").replace("$(whoami)", "bob");
            assert!(known_failure(&sample).is_some(), "{text}");
        }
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
        assert!(on.contains("--host 127.0.0.1 --port 27717 -c 5120 -np 10 --cache-ram 0 -ctxcp 2 -t $T -tb $TB --no-webui"), "{on}");
        assert!(on.contains(THREADS_SH) && on.contains("CPUWeight=20"));
        assert!(on.contains(model_for(&e).sha256) && on.contains(model_for(&e).url) && on.contains("llama-b12858-bin-ubuntu-x64.tar.gz"));
        // the model download says how far it got, for the server's Bots tab
        assert!(on.contains(&format!("* 100 / {} ))\"; sleep 1; done", model_for(&e).size)) && on.contains("wait \"$CP\" || fail"), "{on}");
        assert!(on.contains("IPAddressAllow=localhost") && on.contains("IPAddressDeny=any") && on.contains("# loner-strike chatty unit 2"));
        assert!(on.contains("gm_ai_model_slots 10\\ngm_ai_model_warm_gap %s\\ngm_ai_model \"127.0.0.1:27717\"\\n' \"$GAP\""), "{on}");
        assert!(on.contains("loner-strike/servers/a/cstrike/addons/amxmodx/data/gamemodes/chatty.cfg"), "{on}");
        let off = remote_sh(&e, false);
        assert!(off.contains("systemctl disable --now lonerstrike-a-chatty") && off.contains("printf 'gm_ai_model \"\"\\n'") && off.contains("lonerstrike-*-chatty.service"), "{off}");
        // R-052: a model no server's unit names any more goes (the other tier's), on and off; all of it
        // once no server there has AI Conversation
        let prune = prune_sh();
        assert!(prune.contains("\"$HOME/loner-strike/chatty\"/*.gguf") && off.contains(&prune) && off.contains("else\n  rm -rf \"$HOME/loner-strike/chatty\"\nfi"), "{off}");
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?}"));
        assert!(at("sudo tee /etc/systemd/system/lonerstrike-a-chatty.service") < at(&prune) && at("sudo systemctl daemon-reload") < at(&prune));
        // a big server is capped; a tiny one still gets 4
        assert_eq!(slots(&server("b", 27015, 32)), 12);
        assert_eq!(slots(&server("c", 27015, 2)), 4);
        assert!(remove_sh("a").contains("lonerstrike-a-chatty"));
    }

    /// The on-step's order: llama.cpp, its libraries, the model, the unit, a start that has to
    /// answer /health, and only then chatty.cfg and "ready".
    #[test]
    fn on_step_order() {
        let e = server("a", 27017, 11);
        let on = remote_sh(&e, true);
        let fmt = format!("gm_ai_model_fmt {}", model_for(&e).fmt);
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?} in\n{on}"));
        assert!(at("umask 077") < at("@@STEP llama"));
        assert!(at("@@STEP llama") < at("missing() {") && at("missing() {") < at("@@STEP model"));
        assert!(at("@@STEP model") < at(THREADS_SH) && at(THREADS_SH) < at("sudo tee /etc/systemd/system/lonerstrike-a-chatty.service"));
        assert!(at("sudo systemctl enable lonerstrike-a-chatty") < at("sudo systemctl restart lonerstrike-a-chatty || true"));
        assert!(at("restart lonerstrike-a-chatty") < at("http://127.0.0.1:27717/health") && at("/health") < at("if [ -z \"$UP\" ]"));
        assert!(at("if [ -z \"$UP\" ]") < at(&fmt) && at(&fmt) < at("@@STEP ready"));
        // (the old ending started it and said ready whatever happened)
        assert!(!on.contains("then sudo systemctl restart"));
        assert!(on.contains("systemctl is-active --quiet lonerstrike-a || sudo systemctl stop lonerstrike-a-chatty"), "{on}");
    }

    /// No answer: it says why and takes the service and the game's setting off again.
    #[test]
    fn on_step_rolls_back() {
        let on = remote_sh(&server("a", 27017, 11), true);
        let fail = &on[on.find("if [ -z \"$UP\" ]").unwrap()..on.find("@@STEP ready").unwrap()];
        assert!(on.contains(&format!("while [ \"$i\" -lt {HEALTH_WAIT_S} ]")));
        assert!(fail.contains("journalctl _SYSTEMD_UNIT=lonerstrike-a-chatty.service --since \"$T0\""), "{fail}");
        assert!(fail.contains(&off_now_sh(&unit("a"), &cfg_path(&server("a", 27017, 11)))), "{fail}");
        assert!(fail.contains("disable --now lonerstrike-a-chatty") && fail.contains("rm -f /etc/systemd/system/lonerstrike-a-chatty.service"));
        assert!(fail.contains("printf 'gm_ai_model \"\"\\n'"));
        assert!(fail.contains("fail \"AI Conversation didn't start on the server${WHY:+ ($WHY)}, so it's off again.\""), "{fail}");
        // a restart loop ends the wait early
        assert!(on.contains("-p NRestarts --value lonerstrike-a-chatty"));
    }

    /// libgomp: installed with apt where there is apt, a clear message elsewhere; anything still
    /// missing fails before the service is written.
    #[test]
    fn on_step_libraries() {
        let on = remote_sh(&server("a", 27017, 11), true);
        assert!(on.contains(LIBS_SH));
        // (as root, tar would keep the archive's owner, uid 1001)
        assert!(on.contains("tar xzf \"$D/llama.part\" -C \"$L.tmp\" --no-same-owner"));
        assert!(LIBS_SH.contains("LD_LIBRARY_PATH=\"$L\" ldd \"$L/llama-server\""));
        assert!(LIBS_SH.contains("*\" libgomp.so.1 \"*)"));
        assert!(LIBS_SH.contains("DEBIAN_FRONTEND=noninteractive apt-get") && LIBS_SH.contains("install -y --no-install-recommends libgomp1"));
        assert!(LIBS_SH.contains("$APT update"), "a server that never ran apt update has no package lists");
        assert!(LIBS_SH.contains("command -v apt-get >/dev/null || fail \"AI Conversation needs the system library libgomp.so.1"));
        assert!(LIBS_SH.contains("[ -z \"$NF\" ] || fail \"AI Conversation can't run on this machine: it's missing $NF.\""));
    }

    /// Runs `sh` in bash (Git's on Windows) and gives what it wrote; None when there's no bash.
    fn bash_in(args: &[&str], stdin: &str) -> Option<String> {
        use std::io::Write;
        let exe = if cfg!(windows) { r"C:\Program Files\Git\bin\bash.exe" } else { "bash" };
        if cfg!(windows) && !std::path::Path::new(exe).exists() {
            return None;
        }
        let mut c = crate::sys::host_command(exe).args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().ok()?;
        c.stdin.take()?.write_all(stdin.as_bytes()).ok()?;
        let out = c.wait_with_output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
    }

    fn bash(sh: &str) -> Option<String> {
        bash_in(&["-s"], sh)
    }

    /// Threads and warm-up gap by core count, run through bash where there is one.
    #[test]
    fn threads_by_cores() {
        for (n, want) in [(1, "1 1 4"), (2, "1 1 4"), (3, "1 2 4"), (4, "1 2 4"), (6, "2 2 1"), (8, "2 4 1"), (16, "2 4 1")] {
            let Some(got) = bash(&format!("nproc() {{ echo {n}; }}\n{THREADS_SH}echo \"$T $TB $GAP\"")) else { return };
            assert_eq!(got.trim(), want, "{n} cores");
        }
    }

    /// Full's threads by core count (after Light's), run through bash where there is one.
    #[test]
    fn full_threads_by_cores() {
        for (n, want) in [(4, "1 2 4"), (8, "3 4 1"), (12, "4 6 1"), (16, "4 8 1"), (32, "4 8 1")] {
            let Some(got) = bash(&format!("nproc() {{ echo {n}; }}\n{THREADS_SH}{FULL_THREADS_SH}echo \"$T $TB $GAP\"")) else { return };
            assert_eq!(got.trim(), want, "{n} cores");
        }
    }

    /// A pick of Full on a Linux server: only once Full is on the mirror (Light until then); the
    /// script then carries Full's file, threads, memory cap, layout and order gate.
    #[test]
    fn linux_full_pick() {
        let mut e = server("a", 27017, 11);
        e.chatty.model = Some("full".into());
        let m = model_for(&e);
        let on = remote_sh(&e, true);
        assert!(on.contains(m.sha256) && on.contains(&format!("gm_ai_model_fmt {}\\ngm_ai_model_order_p {}\\ngm_ai_model_langs \"{}\"", m.fmt, m.order_p, m.langs.join(" "))), "{on}");
        if m.tier == catalog::Tier::Full {
            assert!(on.contains(FULL_THREADS_SH) && on.contains(&format!("MemoryMax={}M", 1700 + 70 * 10)));
        } else {
            assert!(!catalog::model("loner-chatty-full-v6").unwrap().uploaded());
            assert!(!on.contains(FULL_THREADS_SH) && on.contains(&format!("MemoryMax={}M", 900 + 70 * 10)));
        }
        // an old servers.json without the field still loads, and saves without it
        let v = serde_json::to_value(Settings { enabled: true, model: None }).unwrap();
        assert_eq!(v, json!({"enabled": true}));
    }

    /// The library check through bash with a fake ldd and apt-get: libgomp missing gets apt,
    /// something else missing fails, all there goes on.
    #[test]
    fn libraries_through_bash() {
        let run = |ldd: &str, apt: bool| {
            bash(&format!(
                "set -eu\nX=\"$(mktemp -d)\"; trap 'rm -rf \"$X\"' EXIT\nfail() {{ echo \"@@FAIL $*\"; exit 3; }}\nL=/x\nHAVE_APT={apt}\n\
                 ldd() {{ if [ -e \"$X/installed\" ]; then echo 'libc.so.6 => /lib/libc.so.6'; else printf '{ldd}'; fi; }}\n\
                 command() {{ case \"$2\" in ldd) return 0 ;; apt-get) [ \"$HAVE_APT\" = true ] ;; *) builtin command \"$@\" ;; esac; }}\n\
                 sudo() {{ [ \"$1\" = -n ] && shift; echo \"RAN $*\" >> \"$X/ran\"; touch \"$X/installed\"; }}\n\
                 {LIBS_SH}echo OK; cat \"$X/ran\" 2>/dev/null || true"
            ))
        };
        let Some(gomp) = run("\\tlibgomp.so.1 => not found\\n\\tlibc.so.6 => /lib/libc.so.6\\n", true) else { return };
        assert!(gomp.contains("@@STEP libs") && gomp.contains("OK\nRAN env DEBIAN_FRONTEND=noninteractive apt-get -q -o DPkg::Lock::Timeout=300 install -y --no-install-recommends libgomp1"), "{gomp}");
        let other = run("\\tlibfoo.so.2 => not found\\n", true).unwrap();
        assert!(other.contains("@@FAIL AI Conversation can't run on this machine: it's missing libfoo.so.2.") && !other.contains("OK"), "{other}");
        let no_apt = run("\\tlibgomp.so.1 => not found\\n", false).unwrap();
        assert!(no_apt.contains("@@FAIL AI Conversation needs the system library libgomp.so.1"), "{no_apt}");
        let fine = run("\\tlibc.so.6 => /lib/libc.so.6\\n", true).unwrap();
        assert!(!fine.contains("@@STEP libs") && !fine.contains("RAN") && fine.trim_end().ends_with("OK"), "{fine}");
    }

    /// Both steps are valid bash (where there is one).
    #[test]
    fn scripts_parse() {
        let e = server("a", 27017, 11);
        for on in [true, false] {
            let Some(out) = bash_in(&["-n"], &remote_sh(&e, on)) else { return };
            assert!(out.is_empty(), "on={on}: {out}");
        }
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
