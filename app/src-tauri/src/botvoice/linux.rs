//! Bot voices on a Linux server (a VPS or another machine the app runs over SSH): per server, both off
//! by default, like AI Conversation there (smartchat/linux.rs, the same pattern).
//!
//! - **The voice pack**: the machine downloads it itself (pack.rs's PACK, checked by sha256), unpacks it
//!   into loner-strike/botvoice/pack-<version> (shared by its servers) and copies it into the server's
//!   game (addons/amxmodx/data/gm_botvoice). The game's assigned.ini (each bot's voice for good) and live/
//!   stay, also when the pack is turned off, so bots get their own voices back. Bots then say the pack's
//!   lines on the game's voice chat.
//! - **Live lines**: ls-tts (shipped with the app, like ls-voice, sent over SSH and checked by sha256) and
//!   the voice model (live.rs's two GGUF files, downloaded by the machine from the pinned Hugging Face
//!   revision, checked by sha256), run by a systemd service started and stopped with the server, on
//!   127.0.0.1 only, sandboxed like ls-voice and lower than the game (CPUWeight=20, Nice=10; ggml uses half
//!   the logical cores). The graphics card (the Vulkan build) where the machine has one, else the processor.
//!   **Tested before it's turned on**: the service starts, the test lines are made (ls-tts --measure) while a
//!   game-like frame loop runs beside them. Only where the middle line takes 3 s or less (USABLE_MS) and the
//!   frames don't clearly slow down does the switch turn on; otherwise it stays off, the service and the
//!   model go, and the owner sees why ("This server made a line in 9.2 s …"), with Test again. Most VPSes
//!   have no graphics card and are too slow: that's said, honestly.
//! - **Later**: the setting never flips by itself. When the server gets busy, gm_botvoice pauses live lines
//!   (gm_botvoice_live_state "paused <frame ms>", a line in the server's log) and resumes once it's calm; the
//!   app shows "Paused: server busy". After an app update (a new ls-tts, model or pack), the next start sets
//!   it up again and tests again: a different result is said the same way ("Re-tested after the update: …"),
//!   and a failed one pauses live lines (still on, Test again), never turns them off.
//!
//! The game is told by data/gamemodes/botvoice.cfg, which gm_botvoice runs at every map start:
//! gm_botvoice, gm_botvoice_live "127.0.0.1:<port>" (or ""), gm_botvoice_live_wait. Files go once no server
//! on the machine uses them (the pack: loner-strike/botvoice/uses/<id>.pack; live: the units).

use super::live::{self as local, CODEC, TALKER};
use super::pack::PACK;
use crate::panel_api::from_panel;
use crate::remote::{self, RemoteInfo};
use crate::servers::{self, Entry};
use axum::extract::Path as UrlPath;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get as route_get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Settings {
    /// The voice pack is on this server (its bots say the pack's lines)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pack: bool,
    /// Live lines: the owner's switch. Turned on only by a test that passed; never turned off but by them.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub live: bool,
    /// "cpu": never the graphics card
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The last speed test on this server
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<Test>,
    /// What it was set up with (applied_key): an app update changes it, and the next start sets it up again
    #[serde(skip_serializing_if = "String::is_empty")]
    pub applied: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Test {
    /// "ok", "slow" (a line took over USABLE_MS), "frames" (making lines slowed the frames), "failed"
    pub verdict: String,
    /// the middle test line's time (ms)
    pub ms: u32,
    /// lines that came back at all
    pub lines_ok: u32,
    /// where it ran: "cpu" or "gpu: <card>, N MB free"
    pub place: String,
    /// a game-like frame loop's p99 frame time (ms): alone, and while lines were made
    pub frames: (f32, f32),
    /// unix seconds
    pub at: u64,
    /// made by the set-up after an app update (not by the owner's switch)
    pub after_update: bool,
    /// the test before this one, when it came out differently (after an update)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<Box<Test>>,
}

impl Test {
    pub fn passed(&self) -> bool {
        self.verdict == "ok"
    }
}

/// On the machine, from the user's home: shared by its servers
const DIR: &str = "loner-strike/botvoice";
/// ls-tts listens this far above its server's port, on 127.0.0.1 (27015 -> 27915; voice 600, AI
/// Conversation 700, orders 800)
const PORT_OFFSET: u16 = 900;
/// Raised whenever the unit's text changes (2: --wait 6500, gm_botvoice's longer chat-line wait). The
/// unit's text is in applied_key() as well (unit_key), so a change reaches servers set up before even
/// when this isn't raised.
const UNIT_REV: &str = "loner-strike tts unit 2";
/// The programs in the app's resources (their sha256 files beside them), and on the machine
const RES: &str = "linux/ls-tts/ls-tts";
const RES_VK: &str = "linux/ls-tts/ls-tts-vk";
const BIN: &str = "loner-strike/bin/ls-tts";
const BIN_VK: &str = "loner-strike/bin/ls-tts-vk";
/// Free memory live lines need on the machine (the Q8 model, 2.3 GB, and its working memory)
const MEM_KB: u64 = 3_200_000;
/// The service's memory cap
const MEM_MAX_MB: u64 = 4096;
/// Free disk kept besides the model when it downloads
const DISK_SPARE: u64 = 512 << 20;
/// How long the service may take to load the model and listen (a slow disk and processor)
const READY_WAIT_S: u32 = 600;
/// A frame loop's p99 while lines are made counts as slowed when it's this much over the one alone (ms),
/// and half again as long
const FRAMES_WORSE_MS: f32 = 2.0;

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}-tts")
}

pub fn port(e: &Entry) -> u16 {
    e.port.saturating_add(PORT_OFFSET)
}

/// The game folder's data, from the machine's home
fn data_dir(e: &Entry) -> String {
    format!("{}/{}/addons/amxmodx/data", remote::server_dir(&e.id), e.game)
}

/// The pack's, the model's, ls-tts's and the service unit's checksums together: a new app with any of
/// them new sets the server up again (and tests again)
pub fn applied_key() -> String {
    let sha = |rel: &str| shipped_sha(rel).unwrap_or_else(|| "none".into());
    format!(
        "pack {} {}|tts {} {}|model {} {}|unit {}",
        PACK.version,
        &PACK.sha256[..12],
        &sha(RES)[..sha(RES).len().min(12)],
        &sha(RES_VK)[..sha(RES_VK).len().min(12)],
        &TALKER.sha256[..12],
        &CODEC.sha256[..12],
        unit_key()
    )
}

/// The service's unit as every server gets it alike: its rev, its text and the settings filled into it
/// (SC-5, 2.0 review: applied_key had only the programs and models, so a change to the unit alone, like
/// this cut's --wait 6500, never reached servers set up before; UNIT_REV was written but never compared)
fn unit_key() -> String {
    unit_key_of(local::TTS_CEILING_MS)
}

fn unit_key_of(wait_ms: u32) -> String {
    use sha2::{Digest, Sha256};
    let text = format!("{UNIT_REV}\n{LIVE_ON}\n{SOCKETS}\nwait {wait_ms} usable {} memmax {MEM_MAX_MB} memkb {MEM_KB} ready {READY_WAIT_S} worse {FRAMES_WORSE_MS}", local::USABLE_MS);
    Sha256::digest(text.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}

/// A program's sha256 as the app ships it (its .sha256 file), without reading the program (voice.rs
/// too, for ls-voice and ls-intent)
pub(crate) fn shipped_sha(rel: &str) -> Option<String> {
    let mut places: Vec<std::path::PathBuf> = super::pack::res().map(|r| vec![r.join(rel)]).unwrap_or_default();
    if cfg!(debug_assertions) {
        places.push(crate::setup::repo_root().join("app/src-tauri/resources").join(rel));
    }
    places.into_iter().find_map(|p| std::fs::read_to_string(format!("{}.sha256", p.display())).ok()).and_then(|t| t.split_whitespace().next().map(str::to_ascii_lowercase)).filter(|s| s.len() == 64)
}

// ---- the scripts --------------------------------------------------------------------------------

/// What a setup is to leave on the server
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want {
    pub pack: bool,
    pub live: bool,
    /// the graphics card when there is one ("auto"), or never ("cpu")
    pub card: bool,
}

/// Fills a script's __NAME__ places
fn fill(t: &str, vals: &[(&str, String)]) -> String {
    let mut s = t.to_string();
    for (k, v) in vals {
        s = s.replace(&format!("__{k}__"), v);
    }
    debug_assert!(!s.contains("__ID__") && !s.contains("__UNIT__"), "unfilled: {s}");
    s
}

const HEAD: &str = r#"set -eu
fail() { echo "@@FAIL $*"; exit 3; }
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ "$1" = -n ] && shift; "$@"; }
B="$HOME/loner-strike/botvoice"
"#;

const SUDO: &str = r#"sudo -n true 2>/dev/null || fail "The user $(whoami) can't use sudo without a password, which live lines need. Give it passwordless sudo, or connect as root."
"#;

/// The pack on the machine (downloaded once, unpacked, checked) and in the server's game
const PACK_ON: &str = r#"# ---- the voice pack
P="$B/pack-__VER__"
mkdir -p "$B/uses"
if [ ! -f "$P/gm_botvoice/complete" ]; then
  echo "@@STEP pack"
  FREE="$(df -Pk "$HOME" | awk 'NR==2 {print $4}')"
  [ "$(( ${FREE:-0} * 1024 ))" -ge __PACKNEED__ ] || fail "The voice pack needs __PACKMB__ MB on the server's disk, and it has $(( ${FREE:-0} / 1024 )) MB free."
  rm -f "$B/pack.part"; curl -fsSL --retry 3 -o "$B/pack.part" "__URL__" & CP=$!
  while kill -0 "$CP" 2>/dev/null; do echo "@@PCT $(( $(stat -c %s "$B/pack.part" 2>/dev/null || echo 0) * 100 / __BYTES__ ))"; sleep 1; done
  wait "$CP" || { rm -f "$B/pack.part"; fail "Couldn't download the voice pack."; }
  [ "$(sha256sum "$B/pack.part" | cut -c1-64)" = "__SHA__" ] || { rm -f "$B/pack.part"; fail "The voice pack didn't download whole."; }
  rm -rf "$P.unpacking"
  /usr/bin/python3 -I -S - "$B/pack.part" "$P.unpacking" <<'LSUNZIP' || { rm -rf "$P.unpacking" "$B/pack.part"; fail "The voice pack couldn't be unpacked."; }
import os, stat, sys, zipfile
src, dest = sys.argv[1], sys.argv[2]
total = 0
with zipfile.ZipFile(src) as z:
    for i in z.infolist():
        n = i.filename
        parts = n.replace("\\", "/").split("/")
        # (only plain names inside the folder: no absolute paths, no .., no links)
        if n.startswith("/") or ".." in parts or ":" in n or stat.S_ISLNK(i.external_attr >> 16):
            sys.exit("bad name: " + n)
        total += i.file_size
        if total > 2 << 30 or len(z.infolist()) > 100000:
            sys.exit("too big")
        p = os.path.join(dest, *[x for x in parts if x])
        if n.endswith("/"):
            os.makedirs(p, exist_ok=True)
            continue
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with z.open(i) as f, open(p, "xb") as o:
            while True:
                b = f.read(1 << 16)
                if not b:
                    break
                o.write(b)
LSUNZIP
  rm -f "$B/pack.part"
  [ -f "$P.unpacking/gm_botvoice/voices.ini" ] || { rm -rf "$P.unpacking"; fail "The voice pack download has no voices.ini."; }
  echo __VER__ > "$P.unpacking/gm_botvoice/complete"
  rm -rf "$P"; mv "$P.unpacking" "$P"
  # (an older pack, now unused)
  find "$B" -maxdepth 1 -name 'pack-*' ! -name "pack-__VER__" -exec rm -rf {} +
fi
touch "$B/uses/__ID__.pack"
echo "@@STEP install"
@IN
P="$HOME/loner-strike/botvoice/pack-__VER__/gm_botvoice"
G="$HOME/__DATA__/gm_botvoice"
mkdir -p "$G"
if [ "$(cat "$G/pack.txt" 2>/dev/null)" != __VER__ ]; then
  # voices this pack doesn't have go (retired.ini sends their bots to the closest); the game's own
  # assigned.ini and live/ stay
  for d in "$G"/*/; do
    [ -d "$d" ] || continue
    n="$(basename "$d")"
    case "$n" in live|preview) continue ;; esac
    [ -d "$P/$n" ] || rm -rf "$G/$n"
  done
  tar -C "$P" --exclude=./assigned.ini --exclude=./complete --exclude=./pack.txt -cf - . | tar -C "$G" -xf - --no-same-owner --no-same-permissions
  echo __VER__ > "$G/pack.txt"
fi
@OUT
"#;

/// The pack out of the server's game (each bot's voice, assigned.ini, stays), and off the machine once
/// no server there uses it
const PACK_OFF: &str = r#"# ---- the voice pack off
@IN
G="$HOME/__DATA__/gm_botvoice"
[ -d "$G" ] && find "$G" -mindepth 1 -maxdepth 1 ! -name assigned.ini -exec rm -rf {} + || true
@OUT
rm -f "$B/uses/__ID__.pack"
ls "$B/uses/"*.pack >/dev/null 2>&1 || rm -rf "$B"/pack-* "$B/pack.part"
"#;

/// Live lines' service off, and its files once no server on the machine has it
const LIVE_OFF: &str = r#"# ---- live lines off
sudo -n systemctl disable --now __UNIT__ >/dev/null 2>&1 || true
sudo -n rm -f /etc/systemd/system/__UNIT__.service; sudo -n systemctl daemon-reload || true
[ -e /etc/systemd/system/__UNIT__.service ] && fail "Its service couldn't be removed."
if ! ls /etc/systemd/system/lonerstrike-*-tts.service >/dev/null 2>&1; then
  rm -rf "$B/model"; rm -f "$HOME/__BIN__" "$HOME/__BIN__-vk"
fi
"#;

/// Whether the machine has a graphics card ls-tts-vk could use: a render node or NVIDIA's device, and
/// Vulkan's loader (which comes with the card's driver)
pub const GPU_CHECK: &str = r#"if { [ -e /dev/nvidia0 ] || ls /dev/dri/renderD* >/dev/null 2>&1; } && /sbin/ldconfig -p 2>/dev/null | grep -q 'libvulkan\.so\.1 '; then echo gpu; else echo cpu; fi"#;

/// Live lines on: the model, the service, the test; then on, or off again with the reason. What can fail
/// without touching what runs (the processor, the pack, the program, the model's download) is checked
/// first; a test again stops the running one only then, and a failure after that puts it back as it was
/// (its service, and the game's address) until the new unit is written (__RESTORE__, __TELLOFF__).
const LIVE_ON: &str = r#"# ---- live lines: the model, the service, the test
grep -qw avx2 /proc/cpuinfo || fail "This server's processor is too old for live lines: they need AVX2."
P="$B/pack-__VER__/gm_botvoice"
[ -f "$P/voices.ini" ] || fail "The voice pack isn't on the server."
BIN="$HOME/__BIN__"; DEV=cpu; TAKES=1; GPU=
if [ "__CARD__" = 1 ] && [ -x "$BIN-vk" ] && { [ -e /dev/nvidia0 ] || ls /dev/dri/renderD* >/dev/null 2>&1; } && "$BIN-vk" --version >/dev/null 2>&1; then
  BIN="$BIN-vk"; DEV=auto; TAKES=2; GPU=1
fi
"$BIN" --version >/dev/null 2>&1 || fail "The live lines program can't run on this server: it needs Ubuntu 22.04, Debian 12 or newer."
M="$B/model"; mkdir -p "$M"
NEED=0
[ "$(sha256sum "$M/__TALKER__" 2>/dev/null | cut -c1-64)" = "__TALKERSHA__" ] || NEED=$(( NEED + __TALKERBYTES__ ))
[ "$(sha256sum "$M/__CODEC__" 2>/dev/null | cut -c1-64)" = "__CODECSHA__" ] || NEED=$(( NEED + __CODECBYTES__ ))
if [ "$NEED" -gt 0 ]; then
  FREE="$(df -Pk "$M" | awk 'NR==2 {print $4}')"
  [ "$(( ${FREE:-0} * 1024 ))" -ge "$(( NEED + __SPARE__ ))" ] || { rmdir "$M" 2>/dev/null || true; fail "Live lines need __MODELGB__ GB on the server's disk for the voice model, and it has $(( ${FREE:-0} / 1048576 )).$(( ${FREE:-0} % 1048576 * 10 / 1048576 )) GB free."; }
  echo "@@STEP model"
  DONE=0
  for f in "__TALKER__ __TALKERSHA__ __TALKERBYTES__ __TALKERURL__" "__CODEC__ __CODECSHA__ __CODECBYTES__ __CODECURL__"; do
    set -- $f
    if [ "$(sha256sum "$M/$1" 2>/dev/null | cut -c1-64)" != "$2" ]; then
      rm -f "$M/$1.part"; curl -fsSL -C - --retry 8 --retry-all-errors -o "$M/$1.part" "$4" & CP=$!
      while kill -0 "$CP" 2>/dev/null; do echo "@@PCT $(( (DONE + $(stat -c %s "$M/$1.part" 2>/dev/null || echo 0)) * 100 / __MODELBYTES__ ))"; sleep 1; done
      wait "$CP" || { rm -f "$M/$1.part"; fail "Couldn't download the voice model."; }
      [ "$(sha256sum "$M/$1.part" | cut -c1-64)" = "$2" ] || { rm -f "$M/$1.part"; fail "The voice model didn't download whole."; }
      mv -f "$M/$1.part" "$M/$1"
    fi
    DONE=$(( DONE + $3 ))
  done
fi
# (live lines as they were: put back when the test fails before the new unit is written)
UNIT_NEW=
__RESTORE__
fail() { restore; echo "@@FAIL $*"; exit 3; }
echo "@@STOPPING"
# (no live lines asked for while it's tested, so a test that fails part way leaves the game typing,
# never asking a service that's gone; a test again stops the running one, so its memory counts as free)
__TELLOFF__
sudo -n systemctl stop __UNIT__ >/dev/null 2>&1 || true
KB="$(awk '/^MemAvailable:/ {print $2}' /proc/meminfo)"
[ "${KB:-0}" -ge __MEMKB__ ] || fail "Live lines need about __MEMGB__ GB of free memory, and this server has $(( ${KB:-0} / 1048576 )).$(( ${KB:-0} % 1048576 * 10 / 1048576 )) GB free."
if [ -n "$GPU" ]; then
  DEVICES="PrivateDevices=no
DevicePolicy=closed
DeviceAllow=char-drm rw
DeviceAllow=/dev/nvidiactl rw
DeviceAllow=/dev/nvidia0 rw
DeviceAllow=/dev/nvidia-uvm rw
DeviceAllow=/dev/nvidia-uvm-tools rw
SupplementaryGroups=$(getent group render >/dev/null && echo render) $(getent group video >/dev/null && echo video)
RestrictAddressFamilies=AF_INET AF_UNIX AF_NETLINK"
else
  DEVICES="PrivateDevices=yes
RestrictAddressFamilies=AF_INET
MemoryDenyWriteExecute=yes"
fi
UNIT_NEW=1
sudo tee /etc/systemd/system/__UNIT__.service >/dev/null <<EOF
[Unit]
# __REV__
Description=Loner-Strike bot voice lines __ID__
After=__SERVER__.service
PartOf=__SERVER__.service

[Service]
User=$(whoami)
ExecStart=$BIN --talker $M/__TALKER__ --codec $M/__CODEC__ --voices $P --port __PORT__ --device $DEV --takes $TAKES --wait __WAITMS__
Restart=always
RestartSec=10
# (below the game: it gets the processor first, and ggml uses half the logical cores)
Nice=10
CPUWeight=20
IOWeight=20
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=read-only
PrivateTmp=yes
$DEVICES
InaccessiblePaths=__SOCKETS__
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
MemoryMax=__MEMMAX__M

[Install]
WantedBy=__SERVER__.service
EOF
sudo systemctl daemon-reload
echo "@@STEP start"
T0="$(date '+%Y-%m-%d %H:%M:%S')"
sudo systemctl restart __UNIT__ || true
R0="$(systemctl show -p NRestarts --value __UNIT__ 2>/dev/null || echo 0)"
UP=; i=0
while [ "$i" -lt __READY__ ]; do
  (exec 3<>/dev/tcp/127.0.0.1/__PORT__) 2>/dev/null && { UP=1; break; }
  # (it exited and systemd is starting it again: it won't come up)
  [ "$(systemctl show -p NRestarts --value __UNIT__ 2>/dev/null || echo 0)" -gt "$R0" ] 2>/dev/null && break
  i=$((i + 1)); sleep 1
done
JOURNAL() { sudo -n journalctl _SYSTEMD_UNIT=__UNIT__.service --since "$T0" --no-pager -o cat 2>/dev/null || true; }
if [ -z "$UP" ]; then
  WHY="$(JOURNAL | grep -iE "can't|error|fail|killed|memory" | tail -1 | sed 's/^ls-tts: //' | cut -c1-200)"
  echo "@@RESULT failed"
  __LIVEOFF__
  fail "The live lines program didn't start${WHY:+ ($WHY)}. Live lines stay off."
fi
echo "@@PLACE $(JOURNAL | sed -n 's/.*ready on [^ ]* (\(.*\)), [0-9]* voices.*/\1/p' | tail -1)"
echo "@@STEP test"
VOICE="$(awk '!/^[;#]/ && $4 == "English" {print $1; exit}' "$P/voices.ini")"
OUT="$("$BIN" --measure __PORT__ "${VOICE:-x}" 2>&1)" || true
echo "$OUT" | grep '^@@' || true
MS="$(echo "$OUT" | sed -n 's/^@@MS //p')"
set -- $(echo "$OUT" | sed -n 's/^@@FRAMES //p') 0 0
VERDICT=ok
echo "$OUT" | grep -q '^@@LINE [0-9]* ok' || VERDICT=failed
[ "$VERDICT" = ok ] && { [ -n "$MS" ] && [ "$MS" -le __USABLE__ ] || VERDICT=slow; }
[ "$VERDICT" = ok ] && awk -v a="$1" -v d="$2" 'BEGIN { exit !(d > a + __WORSE__ && d > a * 1.5) }' && VERDICT=frames
echo "@@RESULT $VERDICT"
if [ "$VERDICT" = ok ]; then
  sudo systemctl enable __UNIT__ >/dev/null 2>&1
  # (it starts with the server)
  systemctl is-active --quiet __SERVER__ || sudo systemctl stop __UNIT__
  WAIT="$(awk -v ms="$MS" 'BEGIN { w = ms * 1.4 / 1000; if (w < 2.5) w = 2.5; if (w > 4) w = 4; printf "%.1f", w }')"
  LIVE="127.0.0.1:__PORT__"
else
  __LIVEOFF__
  LIVE=""; WAIT=4
fi
"#;

/// botvoice.cfg in the game (run at every map start), and a running game told now
const CFG: &str = r#"# ---- the game told
# (what goes in it is made here and read in the game's limits: their shell has none of this one's)
mkdir -p "$B"
printf 'gm_botvoice __ON__\ngm_botvoice_live "%s"\ngm_botvoice_live_wait %s\n' "__LIVE__" "__WAIT__" > "$B/next-__ID__.cfg"
@IN
D="$HOME/__DATA__/gamemodes"
mkdir -p "$D"
cat "$HOME/loner-strike/botvoice/next-__ID__.cfg" > "$D/botvoice.cfg"
@OUT
rm -f "$B/next-__ID__.cfg"
if systemctl is-active --quiet __SERVER__ && [ -x /usr/local/bin/lsrcon ]; then
  PW="$HOME/__DATA__/gamemodes/panel_rcon.ini"; [ -f "$PW" ] || PW="$HOME/__DATA__/gamemodes/panel_rcon.txt"
  /usr/local/bin/lsrcon __GAMEPORT__ "$PW" exec addons/amxmodx/data/gamemodes/botvoice.cfg >/dev/null 2>&1 || true
  # (the pack's files again: bots keep their voices, assigned.ini)
  [ "__ON__" != 1 ] || /usr/local/bin/lsrcon __GAMEPORT__ "$PW" gm_botvoice_reload >/dev/null 2>&1 || true
fi
"#;

const END: &str = r#"# (nothing of it left: the shared folder goes too)
[ -n "$(ls -A "$B/uses" 2>/dev/null)" ] || [ -d "$B/model" ] || ls "$B"/pack-* >/dev/null 2>&1 || rm -rf "$B"
echo "@@STEP ready"
"#;

/// The local sockets a sandboxed program never needs (sec-120's list, remote::SANDBOX): the user's
/// systemd and bus, the system bus, systemd's own, snapd, docker, containerd, podman, udev, lxd
const SOCKETS: &str = "-/run/user -/run/dbus -/run/systemd/private -/run/systemd/userdb -/run/systemd/io.system.ManagedOOM -/run/snapd.socket -/run/snapd-snap.socket -/run/docker.sock -/run/containerd -/run/podman -/run/udev/control -/var/snap/lxd/common/lxd/unix.socket -/var/lib/lxd/unix.socket";

fn vals(e: &Entry, w: &Want) -> Vec<(&'static str, String)> {
    let model_bytes = TALKER.bytes + CODEC.bytes;
    let gb = |b: u64| format!("{:.1}", b as f64 / 1e9);
    vec![
        ("ID", e.id.clone()),
        ("UNIT", unit(&e.id)),
        ("SERVER", remote::unit(&e.id)),
        ("DATA", data_dir(e)),
        ("PORT", port(e).to_string()),
        ("GAMEPORT", e.port.to_string()),
        ("VER", PACK.version.to_string()),
        ("URL", PACK.url.to_string()),
        ("SHA", PACK.sha256.to_string()),
        ("BYTES", PACK.bytes.max(1).to_string()),
        // (the zip and what it unpacks to, at once, and a little over)
        ("PACKNEED", (PACK.bytes * 2 + (64 << 20)).to_string()),
        ("PACKMB", ((PACK.bytes * 2 + (64 << 20)) >> 20).to_string()),
        ("BIN", BIN.to_string()),
        ("CARD", if w.card { "1" } else { "0" }.to_string()),
        ("TALKER", TALKER.file.to_string()),
        ("TALKERSHA", TALKER.sha256.to_string()),
        ("TALKERBYTES", TALKER.bytes.to_string()),
        ("TALKERURL", TALKER.url.to_string()),
        ("CODEC", CODEC.file.to_string()),
        ("CODECSHA", CODEC.sha256.to_string()),
        ("CODECBYTES", CODEC.bytes.to_string()),
        ("CODECURL", CODEC.url.to_string()),
        ("MODELBYTES", model_bytes.to_string()),
        ("MODELGB", gb(model_bytes)),
        ("SPARE", DISK_SPARE.to_string()),
        ("MEMKB", MEM_KB.to_string()),
        ("MEMGB", format!("{:.1}", MEM_KB as f64 / 1_048_576.0)),
        ("MEMMAX", MEM_MAX_MB.to_string()),
        ("REV", UNIT_REV.to_string()),
        ("READY", READY_WAIT_S.to_string()),
        // (ls-tts's --wait, the ceiling: the game sends its own wait with each line, SAY@<ms>)
        ("WAITMS", local::TTS_CEILING_MS.to_string()),
        ("USABLE", local::USABLE_MS.to_string()),
        ("WORSE", format!("{FRAMES_WORSE_MS:.1}")),
        ("SOCKETS", SOCKETS.to_string()),
    ]
}

/// What sets a server up as `w` says (and tests live lines when they're wanted)
pub fn remote_sh(e: &Entry, w: &Want) -> String {
    let v = vals(e, w);
    let live_off = fill(LIVE_OFF, &v);
    let mut s = fill(HEAD, &v);
    let live_on = w.pack && w.live;
    // (the off-step only touches the service where one could be: a pack-only server needs no sudo)
    if live_on {
        s.push_str(SUDO);
    } else {
        s.push_str("if [ -e /etc/systemd/system/__UNIT__.service ]; then\n".replace("__UNIT__", &unit(&e.id)).as_str());
        s.push_str(SUDO);
        s.push_str(&live_off);
        s.push_str("fi\n");
    }
    s.push_str(&fill(if w.pack { PACK_ON } else { PACK_OFF }, &v));
    let tell = |on: &str, live: &str, wait: &str| {
        let mut cv = v.clone();
        cv.extend([("ON", on.to_string()), ("LIVE", live.to_string()), ("WAIT", wait.to_string())]);
        fill(CFG, &cv)
    };
    if live_on {
        // the test decides: LIVE and WAIT come from it. While it's tested the game is told no live
        // lines (TELLOFF); a failure before the new unit puts back what ran (RESTORE)
        let mut lv = v.clone();
        lv.push(("LIVEOFF", live_off.trim_end().replace('\n', "\n  ")));
        lv.push(("TELLOFF", tell("1", "", "4").trim_end().to_string()));
        lv.push(("RESTORE", restore_sh(e, &tell)));
        s.push_str(&fill(LIVE_ON, &lv));
        s.push_str(&tell("1", "$LIVE", "$WAIT"));
    } else {
        s.push_str(&tell(if w.pack { "1" } else { "0" }, "", "4"));
    }
    s.push_str(&fill(END, &v));
    s
}

/// What a test that fails part way puts back: live lines as they ran before it (an earlier test that
/// passed with the switch on): the service, when the server runs, and the game's address. Nothing
/// when they weren't on, or once the new unit is written (the test's own failure path turns them off).
fn restore_sh(e: &Entry, tell: &dyn Fn(&str, &str, &str) -> String) -> String {
    let before = e.botvoice.test.as_ref().filter(|t| e.botvoice.live && t.passed());
    let Some(t) = before else { return "restore() { :; }".to_string() };
    let live = format!("127.0.0.1:{}", port(e));
    format!(
        "restore() {{\n[ -z \"$UNIT_NEW\" ] || return 0\n{}\nsystemctl is-active --quiet __SERVER__ && sudo -n systemctl start __UNIT__ >/dev/null 2>&1 || true\necho \"@@RESTORED\"\n}}",
        tell("1", &live, &wait_of(t.ms)).trim_end()
    )
    .replace("__SERVER__", &remote::unit(&e.id))
    .replace("__UNIT__", &unit(&e.id))
}

/// How long the game waits for a line (s), from the test's middle time: as LIVE_ON works it out
fn wait_of(ms: u32) -> String {
    format!("{:.1}", (ms as f64 * 1.4 / 1000.0).clamp(2.5, 4.0))
}

/// What takes it off the machine when the server is removed or rebuilt (in remote::remove's command;
/// the shared files stay while another server uses them)
pub fn remove_sh(id: &str) -> String {
    let u = unit(id);
    format!(
        "sudo systemctl disable --now {u} >/dev/null 2>&1; sudo rm -f /etc/systemd/system/{u}.service; rm -f \"$HOME/{DIR}/uses/{id}.pack\"; \
         ls /etc/systemd/system/lonerstrike-*-tts.service >/dev/null 2>&1 || rm -rf \"$HOME/{DIR}/model\" \"$HOME/{BIN}\" \"$HOME/{BIN_VK}\"; \
         ls \"$HOME/{DIR}/uses/\"*.pack >/dev/null 2>&1 || rm -rf \"$HOME/{DIR}\"/pack-*; "
    )
}

// ---- running a setup ------------------------------------------------------------------------------

/// A server's setup while it runs, for its AI & voice tab: what it's doing ("connect", "program",
/// "pack", "install", "model", "start", "test", "ready") and a download's percent; its last error.
#[derive(Clone, Default)]
struct Setup {
    want: Option<Want>,
    step: String,
    percent: Option<u8>,
    done: bool,
    error: Option<String>,
    /// started by an app update's re-test, not the owner
    update: bool,
}

static SETUP: Mutex<Option<HashMap<String, Setup>>> = Mutex::new(None);

fn with_setup<T>(f: impl FnOnce(&mut HashMap<String, Setup>) -> T) -> T {
    let mut g = SETUP.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(Default::default))
}

fn set_step(id: &str, step: &str) {
    with_setup(|m| {
        if let Some(s) = m.get_mut(id) {
            s.step = step.to_string();
            s.percent = None;
        }
    });
}

/// What a setup's script said about the test
#[derive(Default, Debug, PartialEq)]
pub struct Said {
    pub verdict: Option<String>,
    pub ms: Option<u32>,
    pub lines_ok: u32,
    pub place: Option<String>,
    pub frames: Option<(f32, f32)>,
    /// the test went as far as stopping what ran (before that, a failure changed nothing)
    pub stopping: bool,
    /// a test that failed part way put back live lines as they ran before it
    pub restored: bool,
}

impl Said {
    fn line(&mut self, l: &str) {
        if let Some(v) = l.strip_prefix("@@RESULT ") {
            self.verdict = Some(v.trim().to_string());
        } else if let Some(v) = l.strip_prefix("@@MS ") {
            self.ms = v.trim().parse().ok();
        } else if let Some(v) = l.strip_prefix("@@LINE ") {
            if v.trim_end().ends_with(" ok") {
                self.lines_ok += 1;
            }
        } else if let Some(v) = l.strip_prefix("@@PLACE ") {
            let v = v.trim();
            self.place = Some(if v.is_empty() { "cpu".into() } else { v.chars().take(120).collect() });
        } else if l.trim() == "@@STOPPING" {
            self.stopping = true;
        } else if l.trim() == "@@RESTORED" {
            self.restored = true;
        } else if let Some(v) = l.strip_prefix("@@FRAMES ") {
            let n: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if n.len() >= 2 {
                self.frames = Some((n[0], n[1]));
            }
        }
    }

    fn test(&self, after_update: bool) -> Option<Test> {
        let verdict = self.verdict.clone()?;
        Some(Test {
            verdict,
            ms: self.ms.unwrap_or(0),
            lines_ok: self.lines_ok,
            place: self.place.clone().unwrap_or_else(|| "cpu".into()),
            frames: self.frames.unwrap_or((0.0, 0.0)),
            at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            after_update,
            before: None,
        })
    }
}

/// The programs on the machine: ls-tts, and its graphics card build where the machine has a card
fn send_programs(r: &RemoteInfo, card: bool) -> Result<(), String> {
    let res = super::pack::res().ok_or_else(|| crate::i18n::Msg::new("botvoice.copyLonerStrikeDoesnt", "This copy of Loner-Strike doesn't include the live lines program for Linux servers. Reinstalling the app should fix it.").en())?;
    let (sha, bytes) = crate::voice::shipped(&res, RES)?;
    crate::voice::send_program(r, BIN, &sha, &bytes)?;
    if card {
        let gpu = remote::exec(r, GPU_CHECK).map(|(_, o)| o.trim() == "gpu").unwrap_or(false);
        // (only to a machine with a card: it's 40 MB; without the app's copy the processor build it is)
        if gpu {
            if let Ok((sha, bytes)) = crate::voice::shipped(&res, RES_VK) {
                crate::voice::send_program(r, BIN_VK, &sha, &bytes)?;
            }
        }
    }
    Ok(())
}

/// Runs the setup for `w`: what the script said, and why it failed if it did
fn apply(e: &Entry, w: Want) -> (Said, Result<(), String>) {
    let mut said = Said::default();
    let r = run(e, w, &mut said);
    (said, r)
}

fn run(e: &Entry, w: Want, said: &mut Said) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("botvoice.linuxOnlyRemote", "That server is on this computer: it uses this computer's bot voices.").en())?;
    let id = e.id.clone();
    if w.pack && w.live {
        set_step(&id, "program");
        send_programs(r, w.card)?;
    }
    let mut last = String::new();
    let code = remote::exec_script(r, &e.id, &remote_sh(e, &w), |l| {
        said.line(l);
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            last = why.to_string();
        } else if let Some(step) = l.strip_prefix("@@STEP ") {
            set_step(&id, step.trim());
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
        return Err(known_failure(&last).unwrap_or_else(|| {
            crate::i18n::Msg::new("botvoice.linuxSetUpFailed", "Couldn't set up bot voices on the server ({{reason}}). Try again.").arg("reason", &last).en()
        }));
    }
    Ok(())
}

/// The script's own failure reasons as translatable messages (the English text is the key's)
fn known_failure(why: &str) -> Option<String> {
    use crate::i18n::Msg;
    let fixed = [
        Msg::new("botvoice.linuxPackDownloadFailed", "Couldn't download the voice pack."),
        Msg::new("botvoice.linuxPackNotWhole", "The voice pack didn't download whole."),
        Msg::new("botvoice.linuxPackUnpack", "The voice pack couldn't be unpacked."),
        Msg::new("botvoice.linuxPackNoVoices", "The voice pack download has no voices.ini."),
        Msg::new("botvoice.linuxNoPack", "The voice pack isn't on the server."),
        Msg::new("botvoice.linuxNoAvx2", "This server's processor is too old for live lines: they need AVX2."),
        Msg::new("botvoice.linuxOldSystem", "The live lines program can't run on this server: it needs Ubuntu 22.04, Debian 12 or newer."),
        Msg::new("botvoice.linuxModelDownloadFailed", "Couldn't download the voice model."),
        Msg::new("botvoice.linuxModelNotWhole", "The voice model didn't download whole."),
        Msg::new("botvoice.linuxServiceStays", "Its service couldn't be removed."),
        Msg::new("botvoice.linuxDidntStart", "The live lines program didn't start. Live lines stay off."),
    ];
    if let Some(m) = fixed.iter().find(|m| m.en() == why) {
        return Some(m.en());
    }
    let between = |pre: &str, post: &str| why.strip_prefix(pre).and_then(|r| r.strip_suffix(post)).filter(|v| !v.is_empty()).map(str::to_string);
    if let Some(v) = between("The live lines program didn't start (", "). Live lines stay off.") {
        return Some(Msg::new("botvoice.linuxDidntStartWhy", "The live lines program didn't start ({{reason}}). Live lines stay off.").arg("reason", v).en());
    }
    if let Some(v) = between("The user ", " can't use sudo without a password, which live lines need. Give it passwordless sudo, or connect as root.") {
        return Some(Msg::new("botvoice.linuxNoSudo", "The user {{user}} can't use sudo without a password, which live lines need. Give it passwordless sudo, or connect as root.").arg("user", v).en());
    }
    // ("… needs N MB … and it has M MB free.", "… about N GB of free memory, and this server has M GB free.")
    for (m, pre, mid, post) in [
        (Msg::new("botvoice.linuxPackDisk", "The voice pack needs {{need}} MB on the server's disk, and it has {{have}} MB free."), "The voice pack needs ", " MB on the server's disk, and it has ", " MB free."),
        (Msg::new("botvoice.linuxModelDisk", "Live lines need {{need}} GB on the server's disk for the voice model, and it has {{have}} GB free."), "Live lines need ", " GB on the server's disk for the voice model, and it has ", " GB free."),
        (Msg::new("botvoice.linuxMemory", "Live lines need about {{need}} GB of free memory, and this server has {{have}} GB free."), "Live lines need about ", " GB of free memory, and this server has ", " GB free."),
    ] {
        if let Some((need, have)) = why.strip_prefix(pre).and_then(|r| r.strip_suffix(post)).and_then(|r| r.split_once(mid)) {
            return Some(m.arg("need", need).arg("have", have).en());
        }
    }
    None
}

/// One setup at a time per server: Err when one runs
fn begin(id: &str, w: Want, update: bool) -> Result<(), String> {
    with_setup(|m| {
        if m.get(id).is_some_and(|s| !s.done) {
            return Err(crate::i18n::Msg::new("botvoice.linuxBusy", "It's still being set up on the server. Wait for that to finish.").en());
        }
        m.insert(id.to_string(), Setup { want: Some(w), step: "connect".into(), update, ..Default::default() });
        Ok(())
    })
}

fn end(id: &str, err: Option<String>) {
    with_setup(|m| {
        if let Some(s) = m.get_mut(id) {
            s.done = true;
            s.error = err;
        }
    });
}

/// Sets a server up as `w` says, and keeps what came of it. `update`: an app update's set-up again (the
/// owner's live switch stays on whatever the test says; a different result is kept beside the old one).
pub fn set_up(id: &str, w: Want, update: bool) -> Result<(), String> {
    let e = entry(id)?;
    begin(id, w, update)?;
    let (said, res) = apply(&e, w);
    end(id, res.as_ref().err().cloned());
    if let Err(why) = res {
        // live lines asked for and the setup stopped part way: what runs now is kept, so the tab
        // never says Ready while they're off
        if w.pack && w.live {
            servers::edit(|l| {
                if let Some(x) = l.iter_mut().find(|x| x.id == id) {
                    after_failed_setup(&mut x.botvoice, &said, update);
                }
            })?;
        }
        return Err(why);
    }
    let test = (w.pack && w.live).then(|| said.test(update)).flatten();
    servers::edit(|l| {
        if let Some(x) = l.iter_mut().find(|x| x.id == id) {
            let b = &mut x.botvoice;
            b.pack = w.pack;
            b.device = (!w.card).then(|| "cpu".to_string());
            b.applied = if w.pack { applied_key() } else { String::new() };
            match &test {
                // the owner's switch: on only when it passed
                Some(t) if !update => {
                    b.live = t.passed();
                    b.test = Some(t.clone());
                }
                // after an update: the switch stays; a result that changed is said
                Some(t) => {
                    let mut t = t.clone();
                    if let Some(old) = b.test.take() {
                        if old.passed() != t.passed() || old.verdict != t.verdict {
                            t.before = Some(Box::new(Test { before: None, ..old }));
                        }
                    }
                    b.test = Some(t);
                }
                None => {
                    if !(w.pack && w.live) {
                        b.live = false;
                        b.test = None;
                    }
                }
            }
        }
    })?;
    Ok(())
}

/// A live lines setup that failed part way: before it stopped what ran, or put back as it ran
/// (`said.restored`), nothing changes (the error is shown; live lines run as before). Otherwise they're
/// off now: the owner's switch goes off with the failed test, or, after an app update, stays on with
/// the failed re-test beside the old one (paused until it's tested again).
fn after_failed_setup(b: &mut Settings, said: &Said, update: bool) {
    if !said.stopping || said.restored {
        return;
    }
    let mut t = Test {
        verdict: "failed".into(),
        ms: said.ms.unwrap_or(0),
        lines_ok: said.lines_ok,
        place: said.place.clone().unwrap_or_else(|| "cpu".into()),
        frames: said.frames.unwrap_or((0.0, 0.0)),
        at: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
        after_update: update,
        before: None,
    };
    if update {
        if let Some(old) = b.test.take() {
            t.before = Some(Box::new(Test { before: None, ..old }));
        }
    } else {
        b.live = false;
    }
    b.test = Some(t);
}

/// The owner's switches as a Want
fn want_of(e: &Entry) -> Want {
    Want { pack: e.botvoice.pack, live: e.botvoice.live, card: e.botvoice.device.as_deref() != Some("cpu") }
}

/// Before a Linux server starts (servers.rs, in the background): set up again when the app changed
/// the pack, ls-tts or the model since. A new test after an update never turns live lines off.
pub fn after_update(id: &str) {
    let Some(e) = servers::get(id).filter(|e| e.remote.is_some() && e.botvoice.pack) else { return };
    if e.botvoice.applied == applied_key() || with_setup(|m| m.get(id).is_some_and(|s| !s.done)) {
        return;
    }
    let id = id.to_string();
    std::thread::spawn(move || {
        if let Err(why) = set_up(&id, want_of(&e), true) {
            crate::diagnostics::log_error("bot voices", &format!("{id}: set up again after the update: {why}"));
        }
    });
}

// ---- the runtime pause, as the game says it --------------------------------------------------------

/// Each server's live lines state as its game last said it (gm_botvoice_live_state): "on", "paused <ms>"
static STATE: Mutex<Option<HashMap<String, (String, Instant)>>> = Mutex::new(None);

fn with_state<T>(f: impl FnOnce(&mut HashMap<String, (String, Instant)>) -> T) -> T {
    f(STATE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default))
}

/// The frame time live lines paused at, while they are (as last asked, within 2 minutes)
pub fn paused(id: &str) -> Option<f32> {
    with_state(|m| m.get(id).filter(|(_, at)| at.elapsed() < Duration::from_secs(120)).and_then(|(s, _)| paused_ms(s)))
}

pub fn paused_ms(state: &str) -> Option<f32> {
    state.strip_prefix("paused").map(|v| v.trim().parse().unwrap_or(0.0))
}

/// Asks the game (over the machine's RCON helper); kept for the list and the status
fn ask_game(e: &Entry) -> Option<String> {
    let g = servers::game_for(&e.id, || None)?;
    let s = crate::smartchat::read_cvar(&g, "gm_botvoice_live_state")?;
    with_state(|m| m.insert(e.id.clone(), (s.clone(), Instant::now())));
    Some(s)
}

/// Every 30 s: servers with live lines on and running, their game's state (for the server's chip)
pub fn watch() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(30));
        for e in servers::load().into_iter().filter(|e| e.remote.is_some() && e.ready && e.botvoice.live) {
            if servers::running(&e.id) {
                let _ = ask_game(&e);
            } else {
                with_state(|m| m.remove(&e.id));
            }
        }
    });
}

// ---- the server's AI & voice tab ------------------------------------------------------------------

fn test_json(t: &Test) -> Value {
    json!({"verdict": t.verdict, "ms": t.ms, "linesOk": t.lines_ok, "place": t.place, "framesAlone": t.frames.0, "framesWhile": t.frames.1,
           "at": t.at, "afterUpdate": t.after_update, "before": t.before.as_deref().map(test_json)})
}

/// The live lines' state: off, testing, ready, paused (the game is busy), paused-update (an update's
/// test failed: still on), stopped (on; the server isn't running), or the owner's last test that failed
/// (slow, frames, failed: off)
fn live_state(b: &Settings, testing: bool, running: Option<bool>, game: Option<&str>) -> &'static str {
    if testing {
        return "testing";
    }
    if !b.live {
        return match b.test.as_ref().map(|t| t.verdict.as_str()) {
            Some("slow") => "slow",
            Some("frames") => "frames",
            Some("failed") => "failed",
            _ => "off",
        };
    }
    if b.test.as_ref().is_some_and(|t| !t.passed()) {
        return "paused-update";
    }
    match (running, game) {
        (Some(false), _) => "stopped",
        (_, Some(s)) if paused_ms(s).is_some() => "paused",
        _ => "ready",
    }
}

fn status(e: &Entry) -> Value {
    if e.remote.is_none() {
        // (a server on this computer: the Bots page's bot voices, put into every game hosted here)
        return json!({"linux": false});
    }
    let b = &e.botvoice;
    let setup = with_setup(|m| m.get(&e.id).cloned());
    let going = setup.as_ref().filter(|s| !s.done);
    let testing = going.is_some_and(|s| s.want.is_some_and(|w| w.pack && w.live));
    let running = (b.live && going.is_none()).then(|| servers::running(&e.id));
    let game = if running == Some(true) { ask_game(e) } else { None };
    let state = live_state(b, testing, running, game.as_deref());
    json!({
        "linux": true,
        "pack": {"on": b.pack, "voices": PACK.voices, "bytes": PACK.bytes},
        "live": {
            "on": b.live,
            "state": state,
            "bytes": TALKER.bytes + CODEC.bytes,
            "device": if b.device.as_deref() == Some("cpu") { "cpu" } else { "auto" },
            "usableMs": local::USABLE_MS,
            "pausedMs": game.as_deref().and_then(paused_ms),
            "test": b.test.as_ref().map(test_json),
            "page": local::MODEL_PAGE,
        },
        "setup": going.map(|s| json!({"pack": s.want.map(|w| w.pack), "live": s.want.map(|w| w.pack && w.live), "step": s.step, "percent": s.percent, "update": s.update})),
        // (an object, so its "error" gets its translation key like any reply's)
        "setup_failed": setup.as_ref().filter(|s| s.done).and_then(|s| s.error.clone()).map(|why| json!({"error": why})),
    })
}

fn entry(id: &str) -> Result<Entry, String> {
    servers::load().into_iter().find(|e| e.id == id).ok_or_else(|| crate::i18n::Msg::new("smartchat.noSuchServer", "No such server.").en())
}

#[derive(Deserialize)]
struct SaveReq {
    /// the voice pack on the server
    pack: Option<bool>,
    /// live lines: on tests first (and turns the pack on); off takes the service and the model off
    live: Option<bool>,
    /// "auto" (the graphics card when there is one) or "cpu"
    device: Option<String>,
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

async fn api_save(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SaveReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    if req.device.as_deref().is_some_and(|d| d != "auto" && d != "cpu") {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "device is auto or cpu"})));
    }
    blocking(move || {
        let e = entry(&id)?;
        if e.remote.is_none() {
            return Err(crate::i18n::Msg::new("botvoice.linuxOnlyRemote", "That server is on this computer: it uses this computer's bot voices.").en());
        }
        let now = want_of(&e);
        let card = req.device.as_deref().map(|d| d == "auto").unwrap_or(now.card);
        let live = req.live.unwrap_or(now.live && e.botvoice.test.as_ref().is_none_or(Test::passed));
        // (live lines need the pack: on turns it on, and the pack off takes them off)
        let pack = req.pack.unwrap_or(now.pack) || req.live == Some(true);
        let w = Want { pack, live: pack && live, card };
        set_up(&id, w, false)?;
        Ok(status(&entry(&id)?))
    })
    .await
}

pub fn routes() -> Router<crate::server::Shared> {
    Router::new().route("/api/servers/:id/botvoice", route_get(api_status).post(api_save))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SC-5: a change to the service's unit alone (this cut: --wait 4000 -> 6500) changes what a server
    /// was set up with, so the next start sets it up again
    #[test]
    fn a_unit_change_alone_sets_servers_up_again() {
        let k = applied_key();
        assert!(k.ends_with(&format!("|unit {}", unit_key_of(local::TTS_CEILING_MS))), "{k}");
        assert_ne!(unit_key_of(4000), unit_key_of(6500));
        assert!(!k.contains(&unit_key_of(4000)));
        // (what a server set up by 2.0's earlier cuts recorded: no unit in it)
        let before = k.rsplit_once("|unit ").unwrap().0;
        assert_ne!(before, k);
        assert!(LIVE_ON.contains("--wait __WAITMS__"), "the wait is filled into the unit");
    }

    fn server(id: &str, port: u16) -> Entry {
        let mut e: Entry = serde_json::from_value(json!({"id": id, "name": format!("Server {id}"), "game": "cstrike", "port": port, "dir": "/tmp/x",
            "kind": "linux", "ready": true, "maxplayers": 12}))
        .unwrap();
        e.remote = serde_json::from_value(json!({"host": "203.0.113.5", "key": "/k"})).unwrap();
        e
    }

    const ON: Want = Want { pack: true, live: true, card: true };
    const PACK_ONLY: Want = Want { pack: true, live: false, card: true };
    const OFF: Want = Want { pack: false, live: false, card: true };

    #[test]
    fn old_servers_have_it_off() {
        let e = server("a", 27015);
        assert_eq!(e.botvoice, Settings::default());
        // and an old servers.json saves without it
        assert_eq!(serde_json::to_value(Settings::default()).unwrap(), json!({}));
    }

    #[test]
    fn every_place_is_filled() {
        let e = server("a", 27015);
        for w in [ON, PACK_ONLY, OFF, Want { card: false, ..ON }] {
            let s = remote_sh(&e, &w);
            let left: Vec<&str> = s.match_indices("__").map(|(i, _)| &s[i..(i + 20).min(s.len())]).collect();
            assert!(left.is_empty(), "{w:?}: {left:?}");
        }
    }

    #[test]
    fn the_pack() {
        let e = server("a", 27015);
        let on = remote_sh(&e, &PACK_ONLY);
        assert!(on.contains(PACK.url) && on.contains(PACK.sha256) && on.contains(&format!("pack-{}", PACK.version)), "{on}");
        assert!(on.contains("loner-strike/servers/a/cstrike/addons/amxmodx/data/gm_botvoice"));
        // the game's own files stay: each bot's voice, and the live clips
        assert!(on.contains("--exclude=./assigned.ini") && on.contains("case \"$n\" in live|preview) continue"));
        // into the game inside the game's limits, and nothing of the server's needs sudo
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?}"));
        assert!(at("@IN") < at("tar -C \"$P\"") && at("tar -C \"$P\"") < at("@OUT"));
        assert!(!on.contains("sudo -n true 2>/dev/null ||\n") && on.contains("if [ -e /etc/systemd/system/lonerstrike-a-tts.service ]; then"));
        assert!(on.contains("gm_botvoice 1\\ngm_botvoice_live \"%s\"\\ngm_botvoice_live_wait %s\\n' \"\" \"4\" > \"$B/next-a.cfg\""), "{on}");
        // (the game's file is written in its limits, from what the machine's part made)
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?}"));
        assert!(at("> \"$B/next-a.cfg\"") < at("cat \"$HOME/loner-strike/botvoice/next-a.cfg\" > \"$D/botvoice.cfg\""));
        assert!(on.contains("touch \"$B/uses/a.pack\"") && on.contains("gm_botvoice_reload"));
        let off = remote_sh(&e, &OFF);
        assert!(off.contains("! -name assigned.ini -exec rm -rf") && off.contains("rm -f \"$B/uses/a.pack\""), "{off}");
        assert!(off.contains("ls \"$B/uses/\"*.pack >/dev/null 2>&1 || rm -rf \"$B\"/pack-*"));
        assert!(off.contains("printf 'gm_botvoice 0\\n"));
    }

    #[test]
    fn live_lines_are_tested_before_they_go_on() {
        let e = server("a", 27015);
        let on = remote_sh(&e, &ON);
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?} in\n{on}"));
        assert!(at("sudo -n true") < at("@@STEP pack") && at("@@STEP pack") < at("@@STEP model"));
        assert!(at(TALKER.sha256) < at("sudo tee /etc/systemd/system/lonerstrike-a-tts.service") && on.contains(CODEC.url));
        assert!(at("@@STEP start") < at("--measure 27915") && at("--measure 27915") < at("@@RESULT $VERDICT"));
        // only a test that passed enables it and tells the game; otherwise it all goes again
        let pass = &on[at("if [ \"$VERDICT\" = ok ]; then")..at("LIVE=\"\"; WAIT=4")];
        assert!(pass.contains("systemctl enable lonerstrike-a-tts") && pass.contains("LIVE=\"127.0.0.1:27915\""), "{pass}");
        assert!(pass.contains("disable --now lonerstrike-a-tts") && pass.contains("rm -rf \"$B/model\""), "{pass}");
        assert!(on.contains(&format!("[ \"$MS\" -le {} ]", local::USABLE_MS)) && on.contains("d > a + 2.0 && d > a * 1.5"));
        // (the game asks for no live lines during the test, from when the running one stops; after it,
        // what the test decided)
        let off_now = at("' \"\" \"4\" > \"$B/next-a.cfg\"");
        assert!(at("@@STEP model") < off_now && off_now < at("sudo -n systemctl stop lonerstrike-a-tts"), "{on}");
        assert!(at("@@RESULT $VERDICT") < on.rfind("' \"$LIVE\" \"$WAIT\" > \"$B/next-a.cfg\"").unwrap());
        // sandboxed like ls-voice, below the game, with sec-120's socket list
        for l in ["CPUWeight=20", "Nice=10", "ProtectSystem=strict", "ProtectHome=read-only", "IPAddressAllow=localhost", "PartOf=lonerstrike-a.service", "InaccessiblePaths=-/run/user -/run/dbus", "NoNewPrivileges=yes"] {
            assert!(on.contains(l), "{l}");
        }
        assert!(on.contains(&format!("# {UNIT_REV}\n")));
        // (ls-tts's ceiling: a chat line may wait up to 6 s while the model is slow)
        assert!(on.contains(&format!("--port 27915 --device $DEV --takes $TAKES --wait {}", local::TTS_CEILING_MS)));
        // the card only when asked and there
        assert!(on.contains("if [ \"1\" = 1 ] && [ -x \"$BIN-vk\" ]"));
        assert!(remote_sh(&e, &Want { card: false, ..ON }).contains("if [ \"0\" = 1 ]"));
        // a program that never listened: it's all taken off again, and why is said
        assert!(on.contains("fail \"The live lines program didn't start${WHY:+ ($WHY)}. Live lines stay off.\""));
    }

    /// R-050: a test again (an owner's re-test, a device change, an update's) checks what can fail before
    /// it stops what runs, puts live lines back as they ran when it fails after that (until the new unit
    /// is written), and the tab says what's true after a failure: never Ready while they're off
    #[test]
    fn a_test_that_fails_part_way_puts_back_what_ran() {
        let mut e = server("a", 27015);
        let ok = Test { verdict: "ok".into(), ms: 2000, ..Default::default() };
        e.botvoice = Settings { pack: true, live: true, test: Some(ok.clone()), ..Default::default() };
        let on = remote_sh(&e, &ON);
        let left: Vec<&str> = on.match_indices("__").map(|(i, _)| &on[i..(i + 20).min(on.len())]).collect();
        assert!(left.is_empty(), "{left:?}");
        let at = |s: &str| on.find(s).unwrap_or_else(|| panic!("no {s:?} in\n{on}"));
        let stop = at("sudo -n systemctl stop lonerstrike-a-tts");
        for first in ["grep -qw avx2", "The voice pack isn't on the server.", "--version >/dev/null 2>&1 || fail", "@@STEP model", "fail() { restore;", "@@STOPPING"] {
            assert!(at(first) < stop, "{first} comes before the running one stops");
        }
        assert!(stop < at("MemAvailable") && at("MemAvailable") < at("UNIT_NEW=1\nsudo tee"));
        // (what ran: its service when the server runs, and the game's address and wait from its test)
        let restore = &on[at("restore() {")..at("fail() { restore;")];
        assert!(restore.contains("[ -z \"$UNIT_NEW\" ] || return 0") && restore.contains("' \"127.0.0.1:27915\" \"2.8\" > \"$B/next-a.cfg\""), "{restore}");
        assert!(restore.contains("systemctl is-active --quiet lonerstrike-a && sudo -n systemctl start lonerstrike-a-tts") && restore.contains("@@RESTORED"));
        // (nothing to put back when they weren't on)
        assert!(remote_sh(&server("b", 27016), &ON).contains("restore() { :; }"));
        assert_eq!((wait_of(1000), wait_of(2000), wait_of(9000)), ("2.5".to_string(), "2.8".to_string(), "4.0".to_string()));
        if let Ok(mut c) = crate::sys::host_command(if cfg!(windows) { r"C:\Program Files\Git\bin\bash.exe" } else { "bash" }).arg("-n").stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn() {
            use std::io::Write;
            c.stdin.take().unwrap().write_all(crate::gamelimits::script(None, &on).as_bytes()).unwrap();
            let out = c.wait_with_output().unwrap();
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        }
        // what the tab keeps after a setup that failed
        let said = |lines: &[&str]| {
            let mut s = Said::default();
            for l in lines {
                s.line(l);
            }
            s
        };
        let before = e.botvoice.clone();
        for (lines, update) in [(&["@@STEP model"][..], false), (&["@@STOPPING", "@@RESTORED"][..], false), (&["@@STOPPING", "@@RESTORED"][..], true)] {
            let mut b = before.clone();
            after_failed_setup(&mut b, &said(lines), update);
            assert_eq!(b, before, "{lines:?}: nothing changed on the server, nor here");
        }
        // (off now: the owner's switch goes off with why)
        let mut b = before.clone();
        after_failed_setup(&mut b, &said(&["@@STOPPING", "@@STEP start"]), false);
        assert!(!b.live && b.test.as_ref().is_some_and(|t| t.verdict == "failed"));
        assert_eq!(live_state(&b, false, Some(true), None), "failed");
        // (after an update: the switch stays, paused with the failed re-test beside the old one)
        let mut b = before.clone();
        after_failed_setup(&mut b, &said(&["@@STOPPING"]), true);
        assert!(b.live && b.test.as_ref().is_some_and(|t| t.after_update && t.before.as_deref() == Some(&ok)));
        assert_eq!(live_state(&b, false, Some(true), Some("on")), "paused-update");
    }

    #[test]
    fn taking_it_off() {
        let e = server("a", 27015);
        let off = remote_sh(&e, &PACK_ONLY);
        assert!(off.contains("disable --now lonerstrike-a-tts") && off.contains("lonerstrike-*-tts.service >/dev/null 2>&1; then\n  rm -rf \"$B/model\"; rm -f \"$HOME/loner-strike/bin/ls-tts\" \"$HOME/loner-strike/bin/ls-tts-vk\""), "{off}");
        assert!(off.contains("gm_botvoice_live \"%s\"") && off.contains("' \"\" \"4\""));
        let rm = remove_sh("a");
        assert!(rm.contains("lonerstrike-a-tts") && rm.contains("uses/a.pack") && rm.contains("loner-strike/botvoice/model"));
    }

    #[test]
    fn failure_reasons_are_messages() {
        for (w, e) in [(ON, server("a", 27015)), (OFF, server("b", 27016))] {
            let sh = remote_sh(&e, &w);
            for line in sh.lines().filter(|l| l.contains("fail \"")) {
                for text in line.split("fail \"").skip(1).map(|r| r.split("\";").next().unwrap_or(r).trim_end_matches('"')) {
                    let sample = text
                        .replace("${WHY:+ ($WHY)}", "")
                        .replace("$(whoami)", "bob")
                        .replace("$(( ${FREE:-0} / 1024 ))", "100")
                        .replace("$(( ${FREE:-0} / 1048576 )).$(( ${FREE:-0} % 1048576 * 10 / 1048576 ))", "1.2")
                        .replace("$(( ${KB:-0} / 1048576 )).$(( ${KB:-0} % 1048576 * 10 / 1048576 ))", "1.9");
                    assert!(known_failure(&sample).is_some(), "{sample}");
                }
            }
        }
        assert_eq!(known_failure("Live lines need about 3.1 GB of free memory, and this server has 1.9 GB free.").as_deref(), Some("Live lines need about 3.1 GB of free memory, and this server has 1.9 GB free."));
        assert!(known_failure("tar: something odd").is_none());
    }

    #[test]
    fn what_the_test_says() {
        let mut s = Said::default();
        for l in ["@@PLACE cpu", "@@LINE 9120 ok", "@@LINE 9480 ok", "@@MS 9120", "@@FRAMES 3.41 3.90 3.34 3.36", "@@RESULT slow"] {
            s.line(l);
        }
        let t = s.test(false).unwrap();
        assert_eq!((t.verdict.as_str(), t.ms, t.lines_ok, t.place.as_str(), t.frames), ("slow", 9120, 2, "cpu", (3.41, 3.90)));
        let mut g = Said::default();
        g.line("@@PLACE gpu: NVIDIA GeForce RTX 2080 Ti, 9000 MB free");
        g.line("@@RESULT ok");
        assert!(g.test(true).unwrap().passed() && g.test(true).unwrap().after_update);
        // no result: no test (pack only)
        assert!(Said::default().test(false).is_none());
    }

    #[test]
    fn the_switch_never_flips_by_itself() {
        let slow = Test { verdict: "slow".into(), ms: 9200, ..Default::default() };
        let ok = Test { verdict: "ok".into(), ms: 800, ..Default::default() };
        let mut b = Settings { pack: true, live: false, test: Some(slow.clone()), ..Default::default() };
        // the owner's test that failed: off, and why
        assert_eq!(live_state(&b, false, None, None), "slow");
        assert_eq!(live_state(&b, true, None, None), "testing");
        b.test = Some(Test { verdict: "frames".into(), ..Default::default() });
        assert_eq!(live_state(&b, false, None, None), "frames");
        // on: running, stopped, paused by the game while busy
        b.live = true;
        b.test = Some(ok.clone());
        assert_eq!(live_state(&b, false, Some(true), Some("on")), "ready");
        assert_eq!(live_state(&b, false, Some(false), None), "stopped");
        assert_eq!(live_state(&b, false, Some(true), Some("paused 14.2")), "paused");
        // an update's test that failed pauses; the switch is still on
        b.test = Some(Test { after_update: true, before: Some(Box::new(ok)), ..slow });
        assert_eq!(live_state(&b, false, Some(true), Some("")), "paused-update");
        assert!(b.live);
        assert_eq!(paused_ms("paused 14.2"), Some(14.2));
        assert_eq!(paused_ms("on"), None);
    }

    #[test]
    fn its_port() {
        assert_eq!(port(&server("a", 27015)), 27915);
        assert_eq!(unit("a"), "lonerstrike-a-tts");
    }

    /// Both scripts are valid bash (where there is one)
    #[test]
    fn scripts_parse() {
        let e = server("a", 27015);
        for w in [ON, PACK_ONLY, OFF] {
            let text = crate::gamelimits::script(None, &remote_sh(&e, &w));
            let Ok(mut c) = crate::sys::host_command(if cfg!(windows) { r"C:\Program Files\Git\bin\bash.exe" } else { "bash" }).arg("-n").stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn() else { return };
            use std::io::Write;
            c.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
            let out = c.wait_with_output().unwrap();
            assert!(out.status.success(), "{w:?}: {}", String::from_utf8_lossy(&out.stderr));
        }
    }

    /// For the bench: LS_BOTVOICE_SH=<folder> LS_BENCH_USER=<user> LS_BENCH_HOME=<home> cargo test
    /// print_linux_scripts -- --ignored writes each step for server "lvx" (port 27480) as the app sends
    /// it (with the game's limits for that account), to pipe into `ssh <bench> bash -s`
    #[test]
    #[ignore]
    fn print_linux_scripts() {
        let Some(dir) = std::env::var_os("LS_BOTVOICE_SH").map(std::path::PathBuf::from) else { return };
        let (user, home) = (std::env::var("LS_BENCH_USER").unwrap_or_default(), std::env::var("LS_BENCH_HOME").unwrap_or_default());
        let l = crate::gamelimits::test_limits(&user, &home);
        let mut e = server("lvx", 27480);
        e.maxplayers = 12;
        e.dir = std::env::temp_dir().join("ls-lvx-none");
        std::fs::create_dir_all(&dir).unwrap();
        for (name, w) in [("pack-on", PACK_ONLY), ("live-on", Want { card: true, ..ON }), ("pack-off", OFF)] {
            std::fs::write(dir.join(format!("{name}.sh")), crate::gamelimits::script(l.as_ref(), &remote_sh(&e, &w))).unwrap();
        }
        std::fs::write(dir.join("remove.sh"), remove_sh("lvx")).unwrap();
        std::fs::write(dir.join("gpu-check.sh"), GPU_CHECK).unwrap();
        // and the server itself, as the app's own setup sets one up (servers::machine_setup and
        // write_service): the machine's part, the server's part in the game's limits, its service
        e.visibility = "lan".into();
        e.listen_ip = "127.0.0.1".into();
        let env = remote::setup_env(&e.id, &e.game);
        std::fs::write(dir.join("run-machine.sh"), format!("{env} {} bash -s <<'LSEOF'\n{}\nLSEOF\n", remote::ONE_AT_A_TIME, remote::setup_machine_sh())).unwrap();
        // (as servers::machine_setup runs it: SteamCMD's part fenced to the server and SteamCMD, the rest to the server)
        use crate::gamelimits::Fence;
        let steam = format!("{} <<'LSEOF'\n{}\nLSEOF\n", crate::gamelimits::shell_fenced(l.as_ref(), &Fence::Setup(remote::server_dir(&e.id))), remote::setup_steam_sh(&e.id, &e.game));
        let rest = format!("{} <<'LSEOF'\n{}\nLSEOF\n", crate::gamelimits::shell_fenced(l.as_ref(), &Fence::server(&e.id)), remote::setup_foundation_sh(&e.id, &e.game, &[]));
        std::fs::write(dir.join("run-server.sh"), format!("{steam}{rest}")).unwrap();
        let args = servers::launch_args(&e);
        std::fs::write(dir.join("service.sh"), crate::gamelimits::script_fenced(l.as_ref(), &Fence::server(&e.id), &remote::service_sh(&e.id, &e.game, &args, ""))).unwrap();
        std::fs::write(dir.join("remove-server.sh"), format!("{}{}", crate::smartchat::linux::remove_sh("lvx"), remove_sh("lvx"))).unwrap();
    }
}
