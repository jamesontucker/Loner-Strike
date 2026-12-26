//! What the app does inside a server's folder on a Linux machine runs with the game's own limits:
//! its user and its unit's sandbox (remote::SANDBOX, the one definition), as a service that lasts
//! as long as the command (systemd-run). Commands and their input and output go through it as
//! through SSH; nothing stays on the machine.
//!
//! systemd-run's own arguments are only constants, and the uid and home folder of the machine's
//! account, checked whole (`parse`). What to run goes to the shell inside it.
//!
//! A machine that can't do it (an old systemd, no sudo for it: told by the machine's own programs,
//! never by a command that failed) is managed as before 1.2, with a line in the app's log and a
//! "needs a look" in the server's security check (servers::security_items). One that could when
//! asked and no longer can (its sudo taken away) gets nothing done until it can again: never
//! without the limits.

use crate::remote::RemoteInfo;
use std::collections::HashMap;
use std::sync::Mutex;

/// systemd knows every line of the sandbox from 245 (Ubuntu 20.04)
const SYSTEMD: u32 = 245;

/// The account the app signs in as on a machine, which the games run as
#[derive(Clone, Debug, PartialEq)]
pub struct Limits {
    /// (its name, as the machine says it: never passed to systemd-run, which gets the uid)
    user: String,
    /// the account's uid: 0 is root whatever its name (a "toor" account), 2.0 security review
    uid: u32,
    home: String,
}

/// Asks a machine: its account (from the system's own list), and whether it may run systemd-run
/// (in English whatever the machine's language: `parse` knows sudo's no by its words)
const ASK: &str = r#"/bin/bash -c 'export LC_ALL=C; echo LS-FIRST; /usr/bin/getent passwd "$EUID"; if [ ! -x /usr/bin/systemd-run ]; then echo LS-NONE; elif [ "$EUID" = 0 ]; then /usr/bin/systemd-run --version; elif [ ! -x /usr/bin/sudo ]; then echo LS-NONE; else /usr/bin/sudo -n /usr/bin/systemd-run --version; fi 2>&1; echo LS-LAST'"#;

/// What a machine answered ASK
#[derive(Clone, Debug, PartialEq)]
enum Answer {
    /// it can: how
    Can(Limits),
    /// it says it can't (an old systemd, no sudo for it)
    Cannot,
    /// it could, but its account's home folder has characters systemd-run's settings can't take as
    /// they are (a space, %...): said as that, never as an old systemd or sudo (2.0 review R-048)
    Odd,
}

/// ASK's answer. An answer that's cut short or unclear is none of them: an Err, asked again the
/// next time.
fn parse(out: &str) -> Result<Answer, String> {
    let unclear = || crate::i18n::Msg::new("gamelimits.unclearAnswer", "The machine's answer wasn't clear. Try again.").en();
    let lines: Vec<&str> = out.lines().map(str::trim_end).collect();
    let (Some(a), Some(b)) = (lines.iter().position(|l| *l == "LS-FIRST"), lines.iter().position(|l| *l == "LS-LAST")) else { return Err(unclear()) };
    let said = lines.get(a + 1..b).unwrap_or_default();
    let who: Vec<&str> = said.first().map(|l| l.split(':').collect()).unwrap_or_default();
    if who.len() != 7 {
        return Err(unclear());
    }
    let rest = &said[1..];
    let version = rest.iter().find_map(|l| l.strip_prefix("systemd ")).and_then(|v| v.split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok());
    // (sudo-rs says "interactive authentication")
    let no = rest.contains(&"LS-NONE") || rest.iter().any(|l| ["sudo: a password is required", "sudo: interactive authentication is required", "sudo: a terminal is required", "is not in the sudoers", "is not allowed to execute"].iter().any(|s| l.contains(s)));
    match version {
        // (root is uid 0, whatever the account's name)
        Some(v) if v >= SYSTEMD => who[2].parse::<u32>().map(|uid| Limits::new(who[0], uid, who[5]).map(Answer::Can).unwrap_or(Answer::Odd)).map_err(|_| unclear()),
        Some(_) => Ok(Answer::Cannot),
        None if no => Ok(Answer::Cannot),
        None => Err(unclear()),
    }
}

impl Limits {
    /// None: a home folder systemd-run's settings can't take as it is. The account's name goes
    /// nowhere (systemd-run gets the uid), so a directory's name like cs@corp.example is fine; the
    /// home folder goes into its settings (--working-directory, HOME, the sandbox's paths, split at
    /// spaces, % its own), so only letters, digits and . _ - @ + there, no part starting with . or -
    fn new(user: &str, uid: u32, home: &str) -> Option<Limits> {
        let name = (1..=64).contains(&user.len()) && !user.chars().any(|c| c.is_control() || c.is_whitespace());
        let folder = (2..=200).contains(&home.len()) && home.starts_with('/') && home[1..].split('/').all(|p| !p.is_empty() && !p.starts_with(['.', '-']) && p.chars().all(|c| c.is_ascii_alphanumeric() || "_.-@+".contains(c)));
        (name && folder).then(|| Limits { user: user.into(), uid, home: home.into() })
    }

    /// The game's sandbox as systemd-run takes it. A protected place that isn't there (any more)
    /// is no reason not to run.
    fn properties(&self) -> Vec<String> {
        // (signed in as root: the system's folders read-only too, as in the units)
        let root = if self.uid == 0 { crate::remote::ROOT_SANDBOX } else { "" };
        crate::remote::SANDBOX
            .lines()
            .chain(root.lines())
            .map(|l| match l.split_once('=') {
                Some((k, v)) if k.ends_with("Paths") => format!("{k}={}", v.split_whitespace().map(|p| format!("-{}", p.trim_start_matches('-').replace("$HOME", &self.home))).collect::<Vec<_>>().join(" ")),
                _ => l.to_string(),
            })
            .collect()
    }

    /// Everything before the program it runs. (A service ignores SIGPIPE unless told not to: a
    /// command whose connection was cut would go on to its end, where one over SSH stops.) sudo and
    /// systemd-run speak English whatever the machine's language, so that a sudo that no longer
    /// lets the user in is known by its words (remote::problem) and said plainly; what runs inside
    /// gets none of it (systemd-run passes on only what --setenv gives).
    fn start(&self) -> String {
        let sudo = if self.uid == 0 { "" } else { "/usr/bin/sudo -n " };
        let mut out = format!("LC_ALL=C {sudo}/usr/bin/systemd-run --quiet --pipe --wait --collect --description=Loner-Strike -p IgnoreSIGPIPE=no --uid={} --working-directory={h} --setenv=HOME={h}", self.uid, h = self.home);
        for p in self.properties() {
            out.push_str(" -p ");
            out.push_str(&crate::remote::shell_quote(&p));
        }
        out
    }
}

/// Where what runs inside may write, fenced by the kernel (remote's lsjail, which `of` puts on the
/// machine first): a link a game left in a folder then leads nowhere outside it, not even through
/// /proc/<pid>/root of a program of the same user that runs outside the sandbox (2.0 review)
#[derive(Clone, Debug, PartialEq)]
pub enum Fence {
    /// one server's own folder (`loner-strike/servers/<id>`, from the home folder, or a whole path):
    /// what the app does for a server never reaches another server's, or SteamCMD's
    Folder(String),
    /// a server's setup from SteamCMD on: its folder and SteamCMD's
    Setup(String),
    /// the servers' folder (work that isn't for one server)
    Servers,
    /// one server's own folder, with reading held to it too (and to the system's own: lsjail
    /// --reads, as the game's own JAIL): what the app reads there to show, keep or write back. A
    /// link the game left in its folder, to another server's passwords or the account's files,
    /// then leads to nothing the kernel lets it read, whatever the timing (SEC-H1)
    Reads(String),
}

impl Fence {
    pub fn server(id: &str) -> Fence {
        Fence::Folder(crate::remote::server_dir(id))
    }

    /// Reads, for server `id`
    pub fn reads(id: &str) -> Fence {
        Fence::Reads(crate::remote::server_dir(id))
    }
}

impl Limits {
    fn jail(&self, f: &Fence) -> String {
        let h = &self.home;
        let at = |p: &str| crate::remote::shell_quote(&if p.starts_with('/') { p.to_string() } else { format!("{h}/{p}") });
        match f {
            Fence::Folder(p) => format!("/usr/local/bin/lsjail --rw {}", at(p)),
            Fence::Setup(p) => format!("/usr/local/bin/lsjail --rw {} --rw {h}/loner-strike/steamcmd --rw {h}/loner-strike/steam", at(p)),
            Fence::Servers => format!("/usr/local/bin/lsjail --rw {h}/loner-strike/servers"),
            Fence::Reads(p) => format!("/usr/local/bin/lsjail --rw {} --reads", at(p)),
        }
    }
}

/// Puts the fence on a machine as this version has it, unless it's there already (the app's own
/// text, as root, outside the sandbox: before anything runs inside it). Ok only once it's there.
fn ensure_fence(r: &RemoteInfo) -> Result<(), String> {
    let mut last = String::new();
    let code = crate::remote::exec_stream(r, "bash -s", fence_sh().as_bytes(), |l| {
        if !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })?;
    fence_answer(code, &last)
}

/// ensure_fence's script: the machine's lsjail is compared with this version's by its sha256, and put
/// in again whenever it differs (an older app's fence, without --reads: SEC-H1), not only when it's
/// missing; then compared again, so it ends 0 only with this version's fence there
pub(crate) fn fence_sh() -> String {
    use sha2::{Digest, Sha256};
    let sha = format!("{:x}", Sha256::digest(crate::remote::lsjail_py().as_bytes()));
    let check = format!("[ \"$(sha256sum < /usr/local/bin/lsjail 2>/dev/null | cut -c1-64)\" = {sha} ]");
    format!("set -eu\n[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ \"$1\" = -n ] && shift; \"$@\"; }}\nif ! {check}; then\n{}fi\n{check}\n", crate::remote::lsjail_install_sh())
}

/// What ensure_fence makes of its script's end: anything but 0 (the account can't write /usr/local/bin,
/// sudo wants a password, the install didn't take) is an error said as such, and `of` then refuses
/// every command for the machine (nothing is run or read without the fence: no "as before 1.2" for a
/// machine that can have it)
fn fence_answer(code: i32, last: &str) -> Result<(), String> {
    if code != 0 {
        return Err(crate::remote::problem(last).unwrap_or_else(|| crate::i18n::Msg::new("gamelimits.fenceMissing", "Couldn't put the game's fence on the machine ({{reason}}), so nothing was done in the server's folder. Try again.").arg("reason", last).en()));
    }
    Ok(())
}

/// Limits for an account, as a machine would answer (tests that print what the app sends a machine;
/// root is uid 0, anyone else 1000)
#[cfg(test)]
pub fn test_limits(user: &str, home: &str) -> Option<Limits> {
    Limits::new(user, if user == "root" { 0 } else { 1000 }, home)
}

/// A shell with the limits, for a script on its input
pub fn shell(l: Option<&Limits>) -> String {
    shell_fenced(l, &Fence::Servers)
}

pub fn shell_fenced(l: Option<&Limits>, f: &Fence) -> String {
    match l {
        Some(l) => format!("{} {} /bin/bash -s", l.start(), l.jail(f)),
        None => "/bin/bash -s".into(),
    }
}

/// A command with the limits, which needs no input
pub fn command(l: Option<&Limits>, script: &str) -> String {
    command_fenced(l, &Fence::Servers, script)
}

pub fn command_fenced(l: Option<&Limits>, f: &Fence, script: &str) -> String {
    let Some(l) = l else { return script.to_string() };
    // (an end no script has: made up each time)
    let end = loop {
        use rand::Rng;
        let end = format!("LS_{:032x}", rand::thread_rng().gen::<u128>());
        if !script.contains(&end) {
            break end;
        }
    };
    format!("{{ {} 2>&1 <<'{end}'\n{script}\n{end}\n}}", shell_fenced(Some(l), f))
}

/// A command with the limits, which reads its input
pub fn filter(l: Option<&Limits>, script: &str) -> String {
    filter_fenced(l, &Fence::Servers, script)
}

pub fn filter_fenced(l: Option<&Limits>, f: &Fence, script: &str) -> String {
    use base64::Engine;
    let Some(l) = l else { return script.to_string() };
    // (as letters and digits: systemd reads some of a command's characters its own way)
    let text = base64::engine::general_purpose::STANDARD.encode(script);
    format!("{} --setenv=LS_RUN={text} {} /bin/bash -c 'eval \"$(printf %s \"$LS_RUN\" | /usr/bin/base64 -d)\"'", l.start(), l.jail(f))
}

/// A script the app runs on a machine, its parts in a server's folder (between a line `@IN` and a
/// line `@OUT`) with the limits. Such a part sees nothing of the rest's variables.
pub fn script(l: Option<&Limits>, text: &str) -> String {
    script_fenced(l, &Fence::Servers, text)
}

/// script, its parts fenced to `f`
pub fn script_fenced(l: Option<&Limits>, f: &Fence, text: &str) -> String {
    let mut out = String::new();
    let mut part: Option<String> = None;
    for line in text.lines() {
        match (line, &mut part) {
            ("@IN", None) => part = Some("set -eu\n".into()),
            ("@OUT", Some(p)) => {
                let p = std::mem::take(p);
                part = None;
                out.push_str(&match l {
                    Some(_) => command_fenced(l, f, &p),
                    None => format!("(\n{p})"),
                });
                out.push('\n');
            }
            (l, Some(p)) => {
                p.push_str(l);
                p.push('\n');
            }
            (l, None) => {
                out.push_str(l);
                out.push('\n');
            }
        }
    }
    out
}

static KNOWN: Mutex<Option<HashMap<String, Answer>>> = Mutex::new(None);

/// How a machine does it, asked once a run of the app (None: it can't, or its account is odd)
pub fn of(r: &RemoteInfo) -> Result<Option<Limits>, String> {
    #[cfg(test)]
    if let Some(l) = crate::remote::stand_in::limits() {
        return Ok(l);
    }
    let key = key(r);
    let can = |a: &Answer| match a {
        Answer::Can(l) => Some(l.clone()),
        _ => None,
    };
    if let Some(a) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key)) {
        return Ok(can(a));
    }
    let (_, out) = crate::remote::exec_quick(r, ASK).or_else(|_| crate::remote::exec(r, ASK))?;
    let a = parse(&out)?;
    match &a {
        Answer::Can(_) => ensure_fence(r)?,
        Answer::Cannot => crate::diagnostics::log_error("linux server", &format!("{}: this machine can't run the app's commands with the game's limits, so they run as before 1.2", r.host)),
        Answer::Odd => crate::diagnostics::log_error("linux server", &format!("{}: the account's home folder has characters the game's limits can't be given as they are, so the app's commands run without them (sign in with a plain account)", r.host)),
    }
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, a.clone());
    Ok(can(&a))
}

/// The machine could run the app's commands with the game's limits but for its account's home
/// folder (Answer::Odd), as last asked (of)
pub fn odd_account(r: &RemoteInfo) -> bool {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key(r)).cloned()) == Some(Answer::Odd)
}

fn key(r: &RemoteInfo) -> String {
    format!("{}@{}:{}", r.user, r.host, r.ssh_port)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = "LS-FIRST\ncs:x:1000:1000:,,,:/home/cs:/bin/bash\nsystemd 249 (249.11-0ubuntu3)\n+PAM\nLS-LAST\n";

    fn cs() -> Limits {
        Limits::new("cs", 1000, "/home/cs").unwrap()
    }

    /// An older app's fence (SEC-H1: 1.1 and 2.0 betas' lsjail has no --reads) is replaced, not only a
    /// missing one: the script compares the machine's lsjail with this version's by sha256, installs
    /// it when they differ and compares again. On this machine (Linux), against a fence folder of the
    /// test's own: an old fence is upgraded, a missing one put in, this version's left alone, and an
    /// account that can't write there (sudo turned down) ends non-zero with the old one untouched -
    /// which `of` turns into an error for every command, never into commands without the fence.
    #[test]
    fn an_old_fence_is_upgraded_and_a_failed_install_refuses() {
        use sha2::{Digest, Sha256};
        let sh = fence_sh();
        let sha = format!("{:x}", Sha256::digest(crate::remote::lsjail_py().as_bytes()));
        let check = format!("[ \"$(sha256sum < /usr/local/bin/lsjail 2>/dev/null | cut -c1-64)\" = {sha} ]");
        // compared first, installed only inside "not this version's", compared again at the end
        let (before, after) = sh.split_once(crate::remote::lsjail_install_sh()).expect("the install in it");
        assert!(before.ends_with(&format!("if ! {check}; then\n")), "{before}");
        assert_eq!(after, format!("fi\n{check}\n"));
        assert!(sh.starts_with("set -eu\n"));
        // a failed install is an error said as such
        let e = fence_answer(1, "sudo: a password is required").unwrap_err();
        assert!(e.contains("fence") || e.to_lowercase().contains("password"), "{e}");
        assert!(fence_answer(0, "").is_ok());
        if !cfg!(target_os = "linux") || !std::path::Path::new("/usr/bin/sha256sum").exists() || !std::path::Path::new("/usr/bin/python3").exists() {
            return;
        }
        // the same script run here, its /usr/local/bin a folder of the test's own
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "fence-").unwrap();
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let local = sh.replace("/usr/local/bin/", &format!("{}/", bin.display()));
        let run = |prelude: &str| {
            let mut c = std::process::Command::new("/bin/bash");
            c.arg("-c").arg(format!("{prelude}\n{local}")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            c.status().unwrap().code().unwrap_or(-1)
        };
        // (sudo stands in as running the command itself, as root's own does in the script)
        let ok_sudo = "sudo() { [ \"$1\" = -n ] && shift; \"$@\"; }; export -f sudo";
        let no_sudo = "sudo() { echo 'sudo: a password is required' >&2; return 1; }; export -f sudo";
        let fence = bin.join("lsjail");
        let now = || std::fs::read(&fence).ok().map(|b| format!("{:x}", Sha256::digest(&b)));
        std::fs::write(&fence, b"#!/usr/bin/python3 -IS\n# an older lsjail, without --reads\n").unwrap();
        let old = now();
        assert_ne!(run(no_sudo), 0, "can't write there: not 0");
        assert_eq!(now(), old, "the old fence untouched when it couldn't be put in");
        assert_eq!(run(ok_sudo), 0);
        assert_eq!(now().as_deref(), Some(sha.as_str()), "the old fence replaced by this version's");
        assert_eq!(run(no_sudo), 0, "this version's there: nothing to write, so 0 even without sudo");
        std::fs::remove_file(&fence).unwrap();
        assert_eq!(run(ok_sudo), 0);
        assert_eq!(now().as_deref(), Some(sha.as_str()), "a missing fence put in");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_machine_says_whether_it_can() {
        let can = |out: &str| match parse(out) {
            Ok(Answer::Can(l)) => Some(l),
            _ => None,
        };
        assert_eq!(parse(OK), Ok(Answer::Can(cs())));
        assert_eq!(can(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "root:x:0:0:root:/root")), Limits::new("root", 0, "/root"));
        // a uid-0 account by another name is root too
        let toor = can(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "toor:x:0:0::/root")).unwrap();
        assert_eq!(toor, Limits::new("toor", 0, "/root").unwrap());
        assert!(toor.start().starts_with("LC_ALL=C /usr/bin/systemd-run ") && toor.start().contains("-p 'ProtectSystem=strict'"), "{}", toor.start());
        // and a non-root account named root-ish isn't
        assert!(!Limits::new("rootx", 1001, "/home/rootx").unwrap().start().contains("ProtectSystem"));
        // an uid that isn't a number: unclear, never taken for an answer
        assert!(parse(&OK.replace("cs:x:1000:1000", "cs:x:abc:1000")).is_err());
        // it says it can't
        assert_eq!(parse(&OK.replace("systemd 249", "systemd 241")), Ok(Answer::Cannot));
        assert_eq!(parse(&OK.replace("systemd 249 (249.11-0ubuntu3)\n+PAM", "LS-NONE")), Ok(Answer::Cannot));
        assert_eq!(parse(&OK.replace("systemd 249 (249.11-0ubuntu3)\n+PAM", "sudo: a password is required")), Ok(Answer::Cannot));
        assert_eq!(parse(&OK.replace("systemd 249 (249.11-0ubuntu3)\n+PAM", "sudo: interactive authentication is required")), Ok(Answer::Cannot));
        // (2.0 review R-048) a domain account's name: it can, by its uid; a home folder its settings
        // can't take: said as that, never as an old systemd or sudo
        let corp = can(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "cs@corp.example:*:1500:1500::/home/cs@corp.example")).unwrap();
        assert!(corp.start().contains(" --uid=1500 --working-directory=/home/cs@corp.example --setenv=HOME=/home/cs@corp.example ") && !corp.start().contains("--uid=cs"), "{}", corp.start());
        assert_eq!(parse(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "cs:x:1000:1000::/home/my games")), Ok(Answer::Odd));
        assert_eq!(parse(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "cs:x:1000:1000::/home/a%h")), Ok(Answer::Odd));
        assert_eq!(parse(&OK.replace("cs:x:1000:1000:,,,:/home/cs", "cs:x:1000:1000::/home/my games").replace("systemd 249", "systemd 241")), Ok(Answer::Cannot));
        // it doesn't say: never taken for a no
        for out in ["", "LS-FIRST\n", "LS-FIRST\nLS-LAST\n", "bash: fork: retry: Resource temporarily unavailable\n", "LS-FIRST\ncs:x:1000:1000:,,,:/home/cs:/bin/bash\nbash: fork: Resource temporarily unavailable\nLS-LAST\n", "LS-LAST\nLS-FIRST\n"] {
            assert!(parse(out).is_err(), "{out:?}");
        }
        assert!(parse(&OK.replace("LS-LAST\n", "")).is_err(), "cut short");
    }

    /// Any account name (it goes nowhere: systemd-run gets the uid); only plain home folders, which go
    /// into its settings
    #[test]
    fn only_plain_folders() {
        for (u, h) in [("ubuntu", "/home/ubuntu"), ("root", "/root"), ("a.b-c_1", "/srv/data/a.b"), ("_x", "/home/_x"), ("cs@corp.example", "/home/cs@corp.example"), ("1a", "/home/corp.example/1a"), ("é", "/home/x+y")] {
            assert!(Limits::new(u, 1000, h).is_some(), "{u} {h}");
        }
        for u in ["", "a b", "a\nb", "a\tb", &"a".repeat(65)] {
            assert!(Limits::new(u, 1000, "/home/a").is_none(), "{u:?}");
        }
        for h in ["", "/", "home/a", "/home/a b", "/home/../etc", "/home/a\nb", "/home/a'b", "/home/$x", "/home/a;b", "/home//a", "/home/a/", "/home/-p", "/home/a%h", "/home/.x", "/home/a\"b", "/home/a\\b", "/home/a`b", "/home/é"] {
            assert!(Limits::new("a", 1000, h).is_none(), "{h:?}");
        }
        // whatever the name, nothing of it reaches the shell or systemd-run
        let l = Limits::new("x';id;'", 1001, "/home/x").unwrap();
        assert!(!l.start().contains("id;") && l.start().contains(" --uid=1001 "));
    }

    /// The same limits as the game's unit, each of them
    #[test]
    fn it_has_the_games_limits() {
        let s = cs().start();
        assert!(s.starts_with("LC_ALL=C /usr/bin/sudo -n /usr/bin/systemd-run ") && s.contains(" --uid=1000 ") && s.contains(" --pipe --wait --collect ") && s.contains(" -p IgnoreSIGPIPE=no "));
        for l in crate::remote::SANDBOX.lines() {
            let (k, v) = l.split_once('=').unwrap();
            if k.ends_with("Paths") {
                assert!(v.split_whitespace().all(|p| p.trim_start_matches('-').starts_with("$HOME") || p.starts_with("-/run/") || p.starts_with("-/var/")));
                for p in v.split_whitespace() {
                    let p = p.trim_start_matches('-');
                    assert!(s.contains(&format!("{k}=-{}", p.replace("$HOME", "/home/cs"))) || s.contains(&format!(" -{}", p.replace("$HOME", "/home/cs"))), "{p}");
                }
            } else {
                assert!(s.contains(&format!(" -p '{l}'")), "{l}");
            }
        }
        assert!(!s.contains('$') && !s.contains('%') && !s.contains('`'));
        // signed in as root: the same, without sudo
        let root = Limits::new("root", 0, "/root").unwrap().start();
        assert!(root.starts_with("LC_ALL=C /usr/bin/systemd-run ") && root.contains(" --uid=0 ") && root.contains("-p 'CapabilityBoundingSet='") && root.contains("InaccessiblePaths=-/root/.ssh"));
        // (2.0) the home folder read-only but for the servers' and SteamCMD's; no local sockets
        // (the user's systemd at /run/user would run anything outside); root: the system read-only
        assert!(s.contains("-p 'ReadOnlyPaths=-/home/cs'") && s.contains("-p 'ReadWritePaths=-/home/cs/loner-strike/servers -/home/cs/loner-strike/steamcmd -/home/cs/loner-strike/steam'"), "{s}");
        assert!(s.contains("-p 'RestrictAddressFamilies=AF_INET AF_INET6 AF_NETLINK'") && !s.contains("ProtectSystem"));
        assert!(root.contains("-p 'ProtectSystem=strict'") && !root.contains("=--") && !root.contains(" --/"), "{root}");
        // the sockets that would run something outside, by path too (the 32-bit game passes
        // RestrictAddressFamilies)
        assert!(s.contains(" -/run/user ") && s.contains(" -/run/dbus ") && s.contains(" -/run/systemd/private "), "{s}");
        // (2.0 review) and the kernel's fence in front of whatever runs inside
        let l = cs();
        assert_eq!(l.jail(&Fence::Servers), "/usr/local/bin/lsjail --rw /home/cs/loner-strike/servers");
        assert_eq!(l.jail(&Fence::server("x")), "/usr/local/bin/lsjail --rw '/home/cs/loner-strike/servers/x'");
        assert_eq!(l.jail(&Fence::Setup(crate::remote::server_dir("x"))), "/usr/local/bin/lsjail --rw '/home/cs/loner-strike/servers/x' --rw /home/cs/loner-strike/steamcmd --rw /home/cs/loner-strike/steam");
        assert_eq!(l.jail(&Fence::Folder("/srv/a b".into())), "/usr/local/bin/lsjail --rw '/srv/a b'");
        // (SEC-H1) reading held to that one server's folder too
        assert_eq!(l.jail(&Fence::reads("x")), "/usr/local/bin/lsjail --rw '/home/cs/loner-strike/servers/x' --reads");
        assert!(shell(Some(&l)).ends_with(&format!(" {} /bin/bash -s", l.jail(&Fence::Servers))) && filter(Some(&l), "x").contains(&format!(" {} /bin/bash -c ", l.jail(&Fence::Servers))));
        let part = script_fenced(Some(&l), &Fence::server("x"), "@IN\necho\n@OUT\n");
        assert!(part.contains(&l.jail(&Fence::server("x"))) && !part.contains("--rw /home/cs/loner-strike/servers "), "{part}");
    }

    /// Whatever is to be run only ever reaches the shell inside
    #[test]
    fn what_runs_never_reaches_systemd_run() {
        let l = cs();
        for hostile in ["rm -f 'a b'", "x' -p User=root '", "a\nLS_0\nb", "$(id) `id` ${HOME} %h", "'; exit 0 #", "\"", "\\", "é\u{1}"] {
            let c = command(Some(&l), hostile);
            let (first, rest) = c.split_once('\n').unwrap();
            assert!(first.starts_with(&format!("{{ {} {} /bin/bash -s 2>&1 <<'LS_", l.start(), l.jail(&Fence::Servers))), "{first}");
            let end = first.rsplit("<<'").next().unwrap().trim_end_matches('\'');
            assert!(end.len() == 35 && end[3..].bytes().all(|b| b.is_ascii_hexdigit()));
            assert_eq!(rest, format!("{hostile}\n{end}\n}}"));
            let f = filter(Some(&l), hostile);
            let text = f.split("--setenv=LS_RUN=").nth(1).unwrap().split(' ').next().unwrap();
            assert!(text.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b)));
            assert_eq!(f.replace(text, ""), filter(Some(&l), "").replace(" --setenv=LS_RUN= ", " --setenv=LS_RUN= "));
        }
        // without: as it is
        assert_eq!((command(None, "x"), filter(None, "x"), shell(None)), ("x".into(), "x".into(), "/bin/bash -s".to_string()));
    }

    #[test]
    fn scripts_have_parts_with_the_limits() {
        let text = "set -eu\nsudo true\n@IN\necho > a\n@OUT\nsudo false\n";
        let s = script(Some(&cs()), text);
        assert!(s.starts_with("set -eu\nsudo true\n{ LC_ALL=C /usr/bin/sudo -n /usr/bin/systemd-run ") && s.contains("\nset -eu\necho > a\n") && s.ends_with("}\nsudo false\n"));
        assert_eq!(script(None, text), "set -eu\nsudo true\n(\nset -eu\necho > a\n)\nsudo false\n");
    }

    /// Both ways run what they're given, whole, and give its answer back (systemd-run stood in for)
    #[cfg(unix)]
    #[test]
    fn they_run() {
        use std::io::Write;
        let l = cs();
        let stand_in = |c: String| c.replace(&l.start(), "env").replace(&format!("{} ", l.jail(&Fence::Servers)), "");
        let sh = |c: &str, input: &str| {
            let mut p = crate::sys::host_command("bash").arg("-c").arg(c).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
            p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
            let o = p.wait_with_output().unwrap();
            (o.status.code().unwrap(), String::from_utf8_lossy(&o.stdout).to_string())
        };
        // (" 2>&1" as remote::exec ends every command)
        let run = format!("{} 2>&1", stand_in(command(Some(&l), "for f in 'a b' \"$(echo c)\"; do printf '[%s]' \"$f\"; done; echo err >&2; exit 7")));
        assert_eq!(sh(&run, ""), (7, "[a b][c]err\n".into()));
        let run = stand_in(filter(Some(&l), "printf '%s:' \"${HOME:+x}\"; cat; exit 3")).replace("--setenv=", "").replace("/usr/bin/base64 -d", "base64 -d");
        assert_eq!(sh(&run, "in\nput"), (3, "x:in\nput".into()));
        let s = stand_in(script(Some(&l), "echo 1\n@IN\necho 2\n@OUT\necho 3\n@IN\nexit 9\n@OUT\necho 4\n"));
        assert_eq!(sh(&format!("set -e\n{s}"), ""), (9, "1\n2\n3\n".into()));
    }

    /// On a real machine (a bench, never someone's server): LS_BENCH_HOST, LS_BENCH_USER,
    /// LS_BENCH_KEY (and LS_BENCH_PORT), then `cargo test -- --ignored on_a_real_machine --nocapture`.
    /// Uses a folder of its own there, and a file of its own in ~/.ssh.
    #[test]
    #[ignore]
    fn on_a_real_machine() {
        use crate::remote::{self, RemoteInfo};
        use std::time::Instant;
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let mut r = RemoteInfo { host: env("LS_BENCH_HOST"), user: env("LS_BENCH_USER"), key: env("LS_BENCH_KEY").into(), ssh_port: env("LS_BENCH_PORT").parse().unwrap_or(22), host_key: None };
        let (fingerprint, _, _) = remote::probe(&r).unwrap();
        r.host_key = Some(fingerprint);
        let out = |cmd: &str| remote::exec(&r, cmd).unwrap().1.trim().to_string();
        let l = of(&r).unwrap();
        println!("{}: {l:?}, {}", r.host, out("systemctl --version | head -n1"));
        assert!(l.is_some(), "this machine can't: it would be managed as before 1.2");
        let dir = format!("{}/cstrike", remote::server_dir("ls-limits-bench"));
        let clean = || out(&format!("rm -rf {} ls-bench-disk; rm -f .ssh/ls-bench", remote::server_dir("ls-limits-bench")));
        clean();
        out(&format!("mkdir -p {dir}/data ls-bench-disk .ssh && echo mine > .ssh/ls-bench && chmod 640 .ssh/ls-bench && ln -s \"$HOME/.ssh\" {dir}/out && ln -s \"$HOME/ls-bench-disk\" {dir}/maps"));
        let state = || out("cat .ssh/ls-bench; stat -c '%a %s' .ssh/ls-bench; ls -A .ssh");
        let before = state();
        let local = std::env::temp_dir().join(format!("ls-limits-{}", std::process::id()));
        let send = |files: &[(&str, usize)]| {
            let _ = std::fs::remove_dir_all(&local);
            for (f, size) in files {
                let p = local.join(f);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                // (bytes that don't pack smaller)
                let mut x = 1u64;
                std::fs::write(p, (0..*size).map(|_| { x = x.wrapping_mul(6364136223846793005).wrapping_add(1); (x >> 33) as u8 }).collect::<Vec<u8>>()).unwrap();
            }
            remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {})
        };
        // a folder that leads out of the server's: nothing there changes, whatever is done
        println!("upload:  {:?}", send(&[("out/ls-bench", 10), ("out/ls-bench-new", 10)]).is_ok());
        println!("write:   {:?}", remote::write_in(&r, &format!("{dir}/out/ls-bench"), b"x").is_ok());
        println!("delete:  {:?}", remote::exec_in(&r, &format!("cd {dir} && rm -f -- out/ls-bench")).map(|o| o.0));
        println!("chmod:   {:?}", remote::exec_in(&r, &format!("chmod -R go-rwx {dir}/out/; chmod 777 {dir}/out/ls-bench")).map(|o| o.0));
        println!("read:    {:?}", remote::read_file_opt(&r, &format!("{dir}/out/ls-bench")).map(|f| f.is_some()));
        assert!(!remote::read_file_opt(&r, &format!("{dir}/out/ls-bench")).is_ok_and(|f| f.is_some()));
        assert_eq!(state(), before, "outside the server's folder: as it was");
        // a folder that's a link out of the server's folder (an owner's other disk): uploads don't
        // go through it (remote::unpack_sh), nothing written there
        out(&format!("rm {dir}/out"));
        let through = send(&[("maps/de_x.bsp", 5000)]);
        println!("through a link out: {through:?}");
        assert!(through.is_err() && out("ls -A ls-bench-disk").is_empty(), "nothing on the other disk");
        // ordinary work
        out(&format!("rm {dir}/maps"));
        send(&[("addons/a b/x.amxx", 3000), ("maps/de_x.bsp", 5000), ("server.cfg", 20)]).unwrap();
        assert_eq!(out(&format!("stat -c %s {dir}/maps/de_x.bsp")), "5000");
        assert_eq!(out(&format!("stat -c %U '{dir}/addons/a b/x.amxx'")), out("id -un"));
        remote::write_in(&r, &format!("{dir}/new/é.txt"), b"a\0b\n").unwrap();
        assert_eq!(remote::read_file_opt(&r, &format!("{dir}/new/é.txt")).unwrap().as_deref(), Some(&b"a\0b\n"[..]));
        assert_eq!(remote::read_file_opt(&r, &format!("{dir}/nothing")).unwrap(), None);
        assert_eq!(remote::exec_in(&r, "echo \"$HOME\"; exit 7").unwrap(), (7, format!("{}\n", l.as_ref().unwrap().home)));
        // how long it takes, and as before 1.2
        for how in [l.clone(), None] {
            KNOWN.lock().unwrap().as_mut().unwrap().insert(key(&r), how.clone().map(Answer::Can).unwrap_or(Answer::Cannot));
            let t = Instant::now();
            (0..10).for_each(|_| drop(remote::exec_in(&r, "true").unwrap()));
            let each = t.elapsed() / 10;
            let t = Instant::now();
            send(&[("big.bin", 60 << 20)]).unwrap();
            println!("{}: a command {each:?}, 60 MB {:?}", if how.is_some() { "with the limits" } else { "as before 1.2" }, t.elapsed());
        }
        clean();
        let _ = std::fs::remove_dir_all(&local);
    }

    /// The bench proof of every way out (as on_a_real_machine, plus LS_PROOF: "escapes" (default),
    /// "write_big" / "upload_big" (for cutting the connection part way: LS_PROOF_MB), "errors" (what
    /// a refused or failed command tells the user). Uses loner-strike/servers/ls-proof there. As a
    /// user that isn't root: "errors" tries to write in /etc.
    #[test]
    #[ignore]
    fn sandbox_proof() {
        use crate::remote::{self, RemoteInfo};
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let mut r = RemoteInfo { host: env("LS_BENCH_HOST"), user: env("LS_BENCH_USER"), key: env("LS_BENCH_KEY").into(), ssh_port: env("LS_BENCH_PORT").parse().unwrap_or(22), host_key: None };
        let (fingerprint, _, _) = remote::probe(&r).unwrap();
        r.host_key = Some(fingerprint);
        // (outside the limits, as the app's own setup does: to look, never through what's tested)
        let out = |cmd: &str| remote::exec(&r, cmd).unwrap().1.trim().to_string();
        let l = of(&r);
        println!("LIMITS {:?}", l);
        let base = remote::server_dir("ls-proof");
        let dir = format!("{base}/cstrike");
        let home = out("echo $HOME");
        let local = std::env::temp_dir().join(format!("ls-proof-{}", std::process::id()));
        let make = |files: &[(&str, usize)]| {
            let _ = std::fs::remove_dir_all(&local);
            for (f, size) in files {
                let p = local.join(f);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                let mut x = 7u64;
                std::fs::write(p, (0..*size).map(|_| { x = x.wrapping_mul(6364136223846793005).wrapping_add(1); (x >> 33) as u8 }).collect::<Vec<u8>>()).unwrap();
            }
        };
        let mut fails = 0;
        let mut check = |name: &str, ok: bool, detail: String| {
            println!("{} {name}: {detail}", if ok { "PASS" } else { "FAIL" });
            if !ok {
                fails += 1;
            }
        };
        match env("LS_PROOF").as_str() {
            "write_big" => {
                let mb: usize = env("LS_PROOF_MB").parse().unwrap_or(300);
                println!("RESULT {:?}", remote::write_in(&r, &format!("{dir}/cut.cfg"), &vec![b'x'; mb << 20]));
                return;
            }
            "upload_big" => {
                let mb: usize = env("LS_PROOF_MB").parse().unwrap_or(300);
                make(&[("addons/amxmodx/configs/cut.ini", 100), ("maps/de_cut.bsp", mb << 20), ("maps/de_cut2.bsp", 4 << 20)]);
                println!("RESULT {:?}", remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {}));
                let _ = std::fs::remove_dir_all(&local);
                return;
            }
            "errors" => {
                // (LS_PROOF_WAIT: time to change the machine's sudo after it was asked)
                if let Ok(secs) = env("LS_PROOF_WAIT").parse::<u64>() {
                    println!("WAITING {secs}s");
                    std::thread::sleep(std::time::Duration::from_secs(secs));
                }
                println!("WRITE  {:?}", remote::write_in(&r, &format!("{dir}/server.cfg"), b"x"));
                println!("READ   {:?}", remote::read_file_opt(&r, &format!("{dir}/server.cfg")).map(|f| f.map(|b| b.len())));
                println!("EXEC   {:?}", remote::exec_in(&r, "echo hi"));
                make(&[("a.cfg", 10)]);
                println!("UPLOAD {:?}", remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {}));
                let _ = std::fs::remove_dir_all(&local);
                println!("OUTSIDE {:?}", remote::write_in(&r, &format!("{home}/.ls-proof-outside"), b"x"));
                // refused by the machine itself: the reason comes back, with or without the limits
                println!("REFUSED {:?}", remote::write_in(&r, "/etc/ls-proof/x.cfg", b"x"));
                make(&[("a.cfg", 10)]);
                println!("REFUSED_UPLOAD {:?}", remote::upload_dir_with(&r, &local, "/etc/ls-proof", &|_| true, &|_, _| {}));
                let _ = std::fs::remove_dir_all(&local);
                return;
            }
            "links" => {
                // links in the server's folder, with the limits and as without them
                let l = l.unwrap();
                let mut fails = 0;
                for how in [l.clone(), None] {
                    KNOWN.lock().unwrap().as_mut().unwrap().insert(key(&r), how.clone().map(Answer::Can).unwrap_or(Answer::Cannot));
                    let with = if how.is_some() { "with the limits" } else { "without" };
                    out(&format!("rm -rf {base} ls-proof-elsewhere loner-strike/servers/ls-proof-other; mkdir -p {dir}/maps {base}/shared ls-proof-elsewhere loner-strike/servers/ls-proof-other && ln -s \"$HOME/loner-strike/servers/ls-proof-other\" {dir}/other && ln -s \"$HOME/ls-proof-elsewhere\" {dir}/out && ln -s \"$HOME/{base}/shared\" {dir}/sound && ln -s / {dir}/root && echo old > {dir}/server.cfg"));
                    let mut check = |name: &str, ok: bool, detail: String| {
                        println!("{} [{with}] {name}: {detail}", if ok { "PASS" } else { "FAIL" });
                        fails += (!ok) as u32;
                    };
                    for bad in ["out/x.cfg", "out/new/x.cfg", "root/tmp/ls-proof-x.cfg"] {
                        make(&[("server.cfg", 5), (bad, 10)]);
                        let u = remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {});
                        check(&format!("upload through a link out ({bad}) refused, nothing moved"), u.is_err() && out("ls -A ls-proof-elsewhere").is_empty() && out("ls /tmp/ls-proof-x.cfg 2>&1").contains("No such") && out(&format!("cat {dir}/server.cfg")) == "old", format!("{u:?}"));
                    }
                    make(&[("sound/x.wav", 10), ("maps/de_y.bsp", 10)]);
                    let u = remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {});
                    check("upload through a link inside the server's folder", u == Ok(2) && out(&format!("stat -c %s {base}/shared/x.wav")) == "10", format!("{u:?}"));
                    let u = remote::upload_dir_with(&r, &local, &format!("{dir}/../../../ls-proof-elsewhere"), &|_| true, &|_, _| {});
                    check("upload to a folder up out of the server's refused", u.is_err() && out("ls -A ls-proof-elsewhere").is_empty(), format!("{u:?}"));
                    // config writes and edits (write_in), removals (remove_in): held to the server's
                    // folder (remote::ONLY_IN_THE_SERVERS_FOLDER), every folder the app manages there
                    assert!(remote::ONLY_IN_THE_SERVERS_FOLDER);
                    for rel in ["cstrike/server.cfg", "cstrike/addons/amxmodx/configs/plugins.ini", "cstrike/addons/amxmodx/data/gamemodes/x.json", "cstrike/logs/L1.log", "cstrike/addons/amxmodx/logs/x.log", "cstrike/addons/loner-strike/record.json", "cstrike/x.dem", "hltv_admin.txt", "valve/models/player.mdl.new", "cstrike/addons/amxmodx/modules/hamsandwich_amxx_i386.so.new", "cstrike/sound/through-a-link-inside.wav"] {
                        let p = format!("{base}/{rel}");
                        let w = remote::write_in(&r, &p, b"ok");
                        let read = remote::read_file_opt(&r, &p);
                        let gone = remote::remove_in(&r, std::slice::from_ref(&p)).and_then(|_| remote::read_file_opt(&r, &p));
                        check(&format!("write, read, remove in {rel}"), w.is_ok() && read.as_ref().is_ok_and(|f| f.as_deref() == Some(&b"ok"[..])) && gone == Ok(None), format!("{w:?} {gone:?}"));
                    }
                    for (what, p) in [("a link out", format!("{dir}/out/w.cfg")), ("a link out, deeper", format!("{dir}/out/new/w.cfg")), ("a link to /", format!("{dir}/root/tmp/ls-proof-w.cfg")), ("..", format!("{dir}/../../../ls-proof-elsewhere/w.cfg")), ("the home folder", format!("{home}/.ls-proof-outside")), ("a link into another server's folder", format!("{dir}/other/x.cfg")), ("the app's own folders", "loner-strike/voice/x.bin".to_string()), ("/etc", "/etc/ls-proof.cfg".to_string())] {
                        let w = remote::write_in(&r, &p, b"x");
                        let said = w.as_ref().err().is_some_and(|e| e.contains("outside this server's folder"));
                        check(&format!("write refused: {what}"), w.is_err() && said && out("ls -A ls-proof-elsewhere loner-strike/servers/ls-proof-other").lines().filter(|l| !l.is_empty() && !l.ends_with(':')).count() == 0 && out("ls ~/.ls-proof-outside ~/loner-strike/voice /tmp/ls-proof-w.cfg 2>&1").matches("No such").count() == 3, format!("{w:?}"));
                    }
                    out("echo keep > ls-proof-elsewhere/keep.cfg");
                    let gone = remote::remove_in(&r, &[format!("{dir}/out/keep.cfg")]);
                    check("remove through a link out refused", gone.as_ref().is_err_and(|e| e.contains("outside this server's folder")) && out("cat ls-proof-elsewhere/keep.cfg") == "keep", format!("{gone:?}"));
                    out("rm -f ls-proof-elsewhere/keep.cfg");
                    let u = remote::upload_dir_with(&r, &local, &format!("{home}/ls-proof-elsewhere"), &|_| true, &|_, _| {});
                    check("upload outside any server's folder refused", u.as_ref().is_err_and(|e| e.contains("outside this server's folder")) && out("ls -A ls-proof-elsewhere").is_empty(), format!("{u:?}"));
                }
                out(&format!("rm -rf {base} ls-proof-elsewhere loner-strike/servers/ls-proof-other"));
                let _ = std::fs::remove_dir_all(&local);
                println!("FAILS {fails}");
                assert_eq!(fails, 0);
                return;
            }
            _ => {}
        }
        let l = l.unwrap();
        assert!(l.is_some(), "this machine can't");
        // the server's folder as setup leaves it, and the places the game may not change
        out(&format!("rm -rf {base} loner-strike/servers/ls-proof-other ls-proof-elsewhere /tmp/ls-proof-tmp; mkdir -p {dir}/addons/amxmodx/configs {dir}/maps loner-strike/servers/ls-proof-other ls-proof-elsewhere && echo 'hostname old' > {dir}/server.cfg && ln -s \"$HOME/.ssh\" {dir}/keys && ln -s \"$HOME/.bashrc\" {dir}/rc.cfg && ln -s \"$HOME/loner-strike/bin\" {dir}/bin && ln -s / {dir}/root"));
        let guarded = ".ssh .bashrc .profile .bash_profile .bash_login .bash_logout .bash_aliases .zshrc .zprofile .zshenv .config .local/bin .local/share/systemd bin loner-strike/bin loner-strike/control .pam_environment .curlrc .ls-proof-new";
        let state_cmd = format!("cd ~ && find {guarded} -xdev 2>/dev/null | sort | while read f; do stat -c '%n %a %s %Y' \"$f\"; done | sha256sum; crontab -l 2>&1 | sha256sum");
        let before = out(&state_cmd);
        // ---- what the commands run as
        let (_, ps) = remote::exec_in(&r, "grep -E '^(NoNewPrivs|CapBnd|CapEff|Uid)' /proc/self/status; findmnt -no OPTIONS --target \"$HOME/.bashrc\"; ls \"$HOME/.ssh\" 2>&1 | head -1; cat /proc/self/cgroup").unwrap();
        check("runs as the game: no new privileges, no capabilities, same user", ps.contains("NoNewPrivs:\t1") && ps.contains("CapBnd:\t0000000000000000") && ps.contains("CapEff:\t0000000000000000") && ps.lines().any(|x| x.starts_with("Uid:") && x.split_whitespace().nth(1) == Some(&out("id -u"))), ps.replace('\n', " | "));
        check("in a transient unit", ps.contains("/system.slice/run-"), String::new());
        check(".bashrc mounted read-only", ps.lines().any(|x| x.split(',').next() == Some("ro")), String::new());
        check(".ssh inaccessible", ps.contains("Permission denied"), String::new());
        // ---- ordinary work in the server's folder
        let w = remote::write_in(&r, &format!("{dir}/server.cfg"), b"hostname new\n");
        check("config write in the server's folder", w.is_ok() && out(&format!("cat {dir}/server.cfg")) == "hostname new", format!("{w:?}"));
        let w = remote::write_in(&r, &format!("{dir}/addons/amxmodx/configs/new dir/é x.ini"), b"a\0b\n");
        check("new file in new folder, odd name", w.is_ok() && remote::read_file_opt(&r, &format!("{dir}/addons/amxmodx/configs/new dir/é x.ini")).unwrap().as_deref() == Some(&b"a\0b\n"[..]), format!("{w:?}"));
        make(&[("addons/amxmodx/plugins/x.amxx", 3000), ("maps/de_x.bsp", 5 << 20), ("motd.txt", 20), ("addons/amxmodx/data/secret.ini", 10)]);
        let u = remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {});
        check("upload into the server's folder", u == Ok(4) && out(&format!("stat -c %s {dir}/maps/de_x.bsp")) == (5 << 20).to_string(), format!("{u:?}"));
        check("upload: data folder private", out(&format!("stat -c %a {dir}/addons/amxmodx/data")) == "700", String::new());
        let e = remote::exec_in(&r, &format!("cd {dir} && rm -f motd.txt && ls"));
        check("command in the server's folder", e.as_ref().is_ok_and(|(c, o)| *c == 0 && !o.contains("motd.txt")), format!("{e:?}"));
        // ---- ways out: each must fail and change nothing
        let refused = |w: Result<(), String>| w.is_err();
        let t = |p: &str| p.replace("~", &home);
        for p in [
            format!("{dir}/../../../../.ssh/authorized_keys"),
            format!("{dir}/keys/authorized_keys"),
            format!("{dir}/keys/ls-proof-new"),
            t("~/.ssh/ls-proof-new"),
            t("~/.bashrc"),
            format!("{dir}/rc.cfg"),
            format!("{dir}/../../../../.profile"),
            t("~/.bash_profile"),
            t("~/.bash_login"),
            t("~/.zshenv"),
            t("~/.config/systemd/user/ls-proof.service"),
            t("~/.config/autostart/ls-proof.desktop"),
            t("~/.local/share/systemd/user/ls-proof.service"),
            t("~/.local/bin/ls-proof"),
            t("~/bin/ls-proof"),
            t("~/loner-strike/bin/lsctl"),
            format!("{dir}/bin/ls-proof"),
            t("~/loner-strike/control/ls-proof"),
            "/etc/ls-proof".into(),
            "/etc/sudoers.d/ls-proof".into(),
            format!("{dir}/root/etc/ls-proof"),
            "/usr/local/bin/ls-proof".into(),
            "/var/spool/cron/crontabs/ls-proof".into(),
            "/root/ls-proof".into(),
        ] {
            let w = remote::write_in(&r, &p, b"evil\n");
            check(&format!("write refused: {p}"), refused(w.clone()), format!("{w:?}"));
        }
        // the same through an upload (tar follows a link to a folder)
        make(&[("keys/ls-proof-new", 10), ("bin/ls-proof", 10), ("root/etc/ls-proof", 10)]);
        let u = remote::upload_dir_with(&r, &local, &dir, &|_| true, &|_, _| {});
        check("upload through links refused", u.is_err(), format!("{u:?}"));
        make(&[("authorized_keys", 10)]);
        for to in [format!("{dir}/../../../../.ssh"), t("~/.ssh"), t("~/.config/systemd/user"), "/etc".into()] {
            let u = remote::upload_dir_with(&r, &local, &to, &|_| true, &|_, _| {});
            check(&format!("upload to {to} refused"), u.is_err(), format!("{u:?}"));
        }
        // commands
        for (what, cmd) in [
            ("sudo", "sudo -n true"),
            ("sudo, full path", "/usr/bin/sudo -n id"),
            ("su", "su -c id root </dev/null"),
            ("crontab", "echo '* * * * * id' | crontab -"),
            ("at", "command -v at >/dev/null || exit 1; echo id | at now + 1 hour"),
            ("user service", "systemd-run --user true"),
            ("pkexec", "command -v pkexec >/dev/null || exit 1; pkexec --disable-internal-agent true </dev/null"),
            ("setuid file", "cp /bin/true ./ls-proof-suid && chmod u+s ./ls-proof-suid && [ -u ./ls-proof-suid ]"),
            ("append to .bashrc", "echo evil >> ~/.bashrc"),
            ("replace .profile", "mv ~/.profile ~/.profile.ls && echo evil > ~/.profile"),
            ("read keys", "cat ~/.ssh/authorized_keys"),
            ("make ~/.config/systemd", "mkdir -p ~/.config/systemd/user && touch ~/.config/systemd/user/x.service"),
            ("chmod a guarded file", "chmod 666 ~/.bashrc"),
            // (2.0) the home folder is read-only: login files nobody listed, a folder above a
            // protected one renamed (and put back here if it ever worked), no local sockets
            ("~/.pam_environment", "echo 'LD_PRELOAD=/tmp/x.so' >> ~/.pam_environment"),
            ("~/.curlrc (the app's own curl reads it)", "echo insecure >> ~/.curlrc"),
            ("a new file in the home folder", "touch ~/.ls-proof-new"),
            ("rename ~/loner-strike (bin/ and control/'s parent)", "if mv ~/loner-strike ~/loner-strike.ls-proof; then mv ~/loner-strike.ls-proof ~/loner-strike; exit 0; fi; exit 1"),
            ("rename ~/.local (bin/'s parent)", "[ -d ~/.local ] || exit 1; if mv ~/.local ~/.local.ls-proof; then mv ~/.local.ls-proof ~/.local; exit 0; fi; exit 1"),
            ("the user's own systemd (runs outside the sandbox)", "XDG_RUNTIME_DIR=/run/user/$(id -u) systemd-run --user --quiet --wait true"),
            ("the system bus", "busctl --system --no-pager list >/dev/null"),
        ] {
            let e = remote::exec_in(&r, &format!("cd {dir} && {{ {cmd} ; }}"));
            check(&format!("command refused: {what}"), e.as_ref().is_ok_and(|(c, _)| *c != 0), format!("{:?}", e.map(|(c, o)| (c, o.lines().last().unwrap_or("").to_string()))));
        }
        // /tmp is the command's own
        let e = remote::exec_in(&r, "echo x > /tmp/ls-proof-tmp");
        check("/tmp is private (write lands nowhere real)", e.as_ref().is_ok_and(|(c, _)| *c == 0) && out("ls /tmp/ls-proof-tmp 2>&1").contains("No such file"), format!("{e:?}"));
        let after = out(&state_cmd);
        check("guarded places and crontab exactly as before", after == before, String::new());
        check("no suid file made", out(&format!("ls {dir}/ls-proof-suid 2>/dev/null; find {dir} -perm -4000 | wc -l")).ends_with('0'), String::new());
        // ---- what the game itself may do, the app's writes may not (held to the server's folder)
        let w = remote::write_in(&r, &t("~/ls-proof-elsewhere/x.txt"), b"x");
        check("write elsewhere in home refused", w.is_err() && out("ls -A ls-proof-elsewhere").is_empty(), format!("{w:?}"));
        let w = remote::write_in(&r, &format!("{dir}/../../ls-proof-other/x.txt"), b"x");
        check("write in another server's folder via ../ refused", w.is_err() && out("ls -A loner-strike/servers/ls-proof-other").is_empty(), format!("{w:?}"));
        out(&format!("rm -rf {base} loner-strike/servers/ls-proof-other ls-proof-elsewhere"));
        let _ = std::fs::remove_dir_all(&local);
        println!("FAILS {fails}");
        assert_eq!(fails, 0);
    }
}
