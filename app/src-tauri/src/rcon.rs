//! GoldSrc RCON over UDP: ask for a challenge, then send the command with it. The challenge is
//! kept and used again (the engine gives an address the same one until it restarts), so a command
//! is one packet, not two: at about 90 commands a minute the two packets each made the engine
//! drop some and the game looked offline. A kept challenge the game turns away (it restarted: the
//! engine answers "No challenge for your address", or "Bad rcon_password") is asked for again once
//! and the command sent again.

use std::net::UdpSocket;
use std::sync::Mutex;
use std::time::Duration;

const PREFIX: &[u8] = b"\xff\xff\xff\xff";

#[derive(Debug)]
pub enum RconError {
    /// The game isn't running, or no match is loaded.
    Offline,
    /// The game rejected the password (it changes when a map loads for the first time).
    BadPassword,
    /// The command has characters the game's console can't take as they are (control
    /// characters, or beyond Latin-1, which used to be cut to one byte and could turn into
    /// `"` or `;`): never sent.
    Refused,
}

/// What came back to a command: its text, or the game didn't know the challenge sent (as after a
/// restart: "No challenge for your address"), which is asked for again or taken as Offline
enum Answer {
    Text(String),
    NoChallenge,
}

/// Whether a command can go to the game byte for byte: Latin-1, no control characters.
pub fn wire_safe(command: &str) -> bool {
    command.chars().all(|c| (c as u32) <= 0xFF && !c.is_control())
}

/// The console commands that open the file they name (`mp3` names it after its first word)
const FILE_COMMANDS: &[&str] = &[
    "exec", "record", "playdemo", "viewdemo", "timedemo", "startmovie", "spk", "play", "playvol", "speak", "mp3", "writecfg", "motdfile", "mapcyclefile",
    "servercfgfile", "lservercfgfile", "logsdir", "map", "changelevel", "changelevel2",
];

/// Whether every file a command names is the game's own, by a name relative to its folders (the
/// mod folder, sound/ for a sound). A name with ':' in it (C:\..., a link) or from the root stops a
/// game that is its own server (a listen server: Career and local nights): Valve's
/// filesystem_stdio.dll asserts "!strchr(pFileName, ':')" (the 2.0 Career match end crash, there
/// from a plugin's show_motd; scripts/check-no-colon-paths.py checks the plugins and the app's
/// code). Such a command is never sent.
pub fn game_paths_only(command: &str) -> bool {
    // (the commands in it: split at ';' and line breaks outside quotes, as the console does)
    let mut parts = vec![String::new()];
    let mut quoted = false;
    for c in command.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                parts.last_mut().unwrap().push(c);
            }
            ';' | '\n' | '\r' if !quoted => parts.push(String::new()),
            _ => parts.last_mut().unwrap().push(c),
        }
    }
    parts.iter().all(|p| {
        let words = console_words(p);
        let Some(verb) = words.first().map(|w| w.trim_start_matches('+').to_ascii_lowercase()) else { return true };
        if !FILE_COMMANDS.contains(&verb.as_str()) {
            return true;
        }
        let file = if verb == "mp3" { words.get(2) } else { words.get(1) };
        file.is_none_or(|f| !f.contains(':') && !f.starts_with(['/', '\\']))
    })
}

/// A console command's words, as the game splits them ("a b" one word, its quotes gone)
fn console_words(line: &str) -> Vec<String> {
    let mut out = vec![];
    let mut it = line.chars().peekable();
    while let Some(&c) = it.peek() {
        if c.is_whitespace() {
            it.next();
            continue;
        }
        let mut w = String::new();
        if c == '"' {
            it.next();
            for c in it.by_ref() {
                if c == '"' {
                    break;
                }
                w.push(c);
            }
        } else {
            while let Some(&c) = it.peek() {
                if c.is_whitespace() {
                    break;
                }
                w.push(c);
                it.next();
            }
        }
        out.push(w);
    }
    out
}

pub struct Rcon {
    password: String,
    addr: String,
    lock: Mutex<()>,
    /// The challenge the game gave last (None: ask for one first)
    challenge: Mutex<Option<String>>,
    /// A server on another machine: commands go through the SSH session to a helper
    /// there (lsrcon) that talks to the game locally, so the password never crosses
    /// the internet. (machine, the password file there)
    via: Option<(crate::remote::RemoteInfo, String)>,
}

/// GoldSrc text is Latin-1: every byte is one character.
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

impl Rcon {
    pub fn new(password: String, port: u16) -> Self {
        Self::at(password, "127.0.0.1", port)
    }

    /// A game on this computer listening on one address of its own (a server's listen address).
    pub fn at(password: String, host: &str, port: u16) -> Self {
        Rcon { password, addr: format!("{host}:{port}"), lock: Mutex::new(()), challenge: Mutex::new(None), via: None }
    }

    /// A server on another machine, reached through SSH (`pw_file`: its password file there).
    pub fn over_ssh(r: crate::remote::RemoteInfo, pw_file: String, password: String, port: u16) -> Self {
        Rcon { password, addr: format!("127.0.0.1:{port}"), lock: Mutex::new(()), challenge: Mutex::new(None), via: Some((r, pw_file)) }
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    /// The same game reached the same way, with another password (its password file changed).
    pub fn with_password(&self, password: String) -> Self {
        Rcon { password, addr: self.addr.clone(), lock: Mutex::new(()), challenge: Mutex::new(None), via: self.via.clone() }
    }

    pub fn send(&self, command: &str) -> Result<String, RconError> {
        if !wire_safe(command) || !game_paths_only(command) {
            return Err(RconError::Refused);
        }
        let _guard = self.lock.lock().unwrap();
        if let Some((r, pw_file)) = &self.via {
            let sent = match self.lsrcon_cmd(r, pw_file, command)? {
                (cmd, true) => crate::remote::exec_quick_input(r, &cmd, command.as_bytes(), 15),
                (cmd, false) => crate::remote::exec_quick(r, &cmd),
            };
            return match sent {
                Ok((0, out)) if refusal(&out) == Some(Refusal::BadPassword) => Err(RconError::BadPassword),
                Ok((0, out)) if took_a_dash(&out) => Err(RconError::Offline),
                // (the game's NUL padding, as on this computer)
                Ok((0, out)) => Ok(out.replace('\0', "")),
                _ => Err(RconError::Offline),
            };
        }
        self.send_udp(command)
    }

    /// How a command goes to the machine's lsrcon: on its input ("-", true), once the machine's lsrcon
    /// is this version's (remote::ensure_lsrcon). Until it can be (1.1's took "-" for the command
    /// itself: 2.0 review R-013), as 1.1 sent them, in its arguments (false), but never one with a
    /// password in it: every program of the account can read those in /proc
    fn lsrcon_cmd(&self, r: &crate::remote::RemoteInfo, pw_file: &str, command: &str) -> Result<(String, bool), RconError> {
        match crate::remote::ensure_lsrcon(r) {
            Ok(()) => Ok((self.lsrcon(pw_file), true)),
            Err(why) if may_go_as_argument(command) => {
                crate::diagnostics::log_error("rcon", &why);
                Ok((self.lsrcon_argument(pw_file, command), false))
            }
            Err(why) => {
                crate::diagnostics::log_error("rcon", &why);
                Err(RconError::Offline)
            }
        }
    }

    /// Sends a command, then (on another machine, in the same SSH command) reads a file
    /// there it has just written: (reply, the file). On this computer the file is None.
    pub fn send_then_cat(&self, command: &str, file: &str, mark: &str) -> Result<(String, Option<Vec<u8>>), RconError> {
        let Some((r, pw_file)) = &self.via else { return self.send(command).map(|o| (o, None)) };
        if !wire_safe(command) || !game_paths_only(command) {
            return Err(RconError::Refused);
        }
        let _guard = self.lock.lock().unwrap();
        let printf_mark = mark.replace('\n', "\\n");
        let (lsrcon, input) = self.lsrcon_cmd(r, pw_file, command)?;
        // (the file as remote::plain_read_sh reads it: never through a link the game made of it, SEC-H1)
        let cmd = format!("{{ {} && {{ printf {}; ( cd \"$HOME\" && {} ); true; }}; }}", lsrcon, crate::remote::shell_quote(&printf_mark), crate::remote::plain_read_sh(file, 0));
        let sent = if input { crate::remote::exec_quick_input(r, &cmd, command.as_bytes(), 15) } else { crate::remote::exec_quick(r, &cmd) };
        match sent {
            Ok((0, out)) => {
                let (reply, rest) = out.split_once(mark).unwrap_or((&out, ""));
                if refusal(reply) == Some(Refusal::BadPassword) {
                    return Err(RconError::BadPassword);
                }
                if took_a_dash(reply) {
                    return Err(RconError::Offline);
                }
                // exec's text is Latin-1, one character per byte: back to the bytes
                Ok((reply.to_string(), Some(rest.chars().map(|c| c as u8).collect())))
            }
            _ => Err(RconError::Offline),
        }
    }

    /// lsrcon on the machine, the command on its input ("-"): never in a program's arguments, which
    /// every program of the account (a game in its sandbox too) can read in /proc
    fn lsrcon(&self, pw_file: &str) -> String {
        let port = self.addr.rsplit(':').next().unwrap_or("27015");
        format!("lsrcon {port} {} -", crate::remote::shell_quote(pw_file))
    }

    /// lsrcon as 1.1 ran it: the command in its arguments (lsrcon_cmd says when)
    fn lsrcon_argument(&self, pw_file: &str, command: &str) -> String {
        let port = self.addr.rsplit(':').next().unwrap_or("27015");
        format!("lsrcon {port} {} {}", crate::remote::shell_quote(pw_file), crate::remote::shell_quote(command))
    }

    fn send_udp(&self, command: &str) -> Result<String, RconError> {
        const MAX_REPLY: usize = 4 << 20; // [Caps]
        const MAX_REPLY_TIME: Duration = Duration::from_secs(20); // [Caps]
        let sock = UdpSocket::bind(local_end(&self.addr)).map_err(|_| RconError::Offline)?;
        sock.set_read_timeout(Some(Duration::from_millis(1500))).ok();
        sock.connect(&self.addr).map_err(|_| RconError::Offline)?;
        let mut buf = vec![0u8; 65535];
        // the kept challenge first. Turned away (the game restarted: "No challenge for your address"
        // or "Bad rcon_password", and nothing run), a new one and the command again; no answer at
        // all, the game's gone (never sent twice: it may have run it)
        let kept = self.challenge.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(ch) = kept {
            match self.exchange(&sock, &mut buf, &ch, command) {
                Ok(Answer::Text(t)) => return Ok(t),
                Ok(Answer::NoChallenge) | Err(RconError::BadPassword) => *self.challenge.lock().unwrap_or_else(|e| e.into_inner()) = None,
                Err(e) => {
                    *self.challenge.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    return Err(e);
                }
            }
        }
        let ch = challenge(&sock, &mut buf)?;
        match self.exchange(&sock, &mut buf, &ch, command)? {
            Answer::Text(t) => {
                *self.challenge.lock().unwrap_or_else(|e| e.into_inner()) = Some(ch);
                Ok(t)
            }
            // (a challenge refused straight after it was given: as if the game weren't there)
            Answer::NoChallenge => Err(RconError::Offline),
        }
    }

    /// The command with a challenge, and the game's answer
    fn exchange(&self, sock: &UdpSocket, buf: &mut [u8], challenge: &str, command: &str) -> Result<Answer, RconError> {
        const MAX_REPLY: usize = 4 << 20; // [Caps]
        const MAX_REPLY_TIME: Duration = Duration::from_secs(20); // [Caps]
        sock.set_read_timeout(Some(Duration::from_millis(1500))).ok();
        let mut msg = PREFIX.to_vec();
        msg.extend(format!("rcon {} \"{}\" {}\n", challenge, self.password, command).chars().map(|c| c as u8));
        sock.send(&msg).map_err(|_| RconError::Offline)?;

        // The first packet may take a while (still 1.5 s); after it the rest of the answer
        // follows right away, so a short quiet spell ends it. Only a split answer still
        // missing parts is waited for longer. (The lock is held all the while.)
        let mut got = Packets::default();
        // [Caps] a server that never stops sending can't hold the lock or fill memory: the
        // longest real answer (cvarlist, a full status) is well under 1 MB
        let (started, mut total) = (std::time::Instant::now(), 0usize);
        // (nothing at all back: the game isn't there, or it ignored the challenge)
        let first = sock.recv(buf).map_err(|_| RconError::Offline)?;
        got.add(&buf[..first]);
        total += first;
        sock.set_read_timeout(Some(if got.missing_parts() { MISSING_PART_WAIT } else { QUIET_WAIT })).ok();
        while let Ok(n) = sock.recv(buf) {
            total += n;
            if total > MAX_REPLY || started.elapsed() > MAX_REPLY_TIME {
                break;
            }
            got.add(&buf[..n]);
            let wait = if got.missing_parts() { MISSING_PART_WAIT } else { QUIET_WAIT };
            sock.set_read_timeout(Some(wait)).ok();
        }
        let text = got.text();
        match refusal(&text) {
            Some(Refusal::BadPassword) => Err(RconError::BadPassword),
            Some(Refusal::NoChallenge) => Ok(Answer::NoChallenge),
            None => Ok(Answer::Text(text)),
        }
    }
}

/// Whether a command may go in lsrcon's arguments (an older lsrcon's way): none with a password in
/// it (rcon_password, sv_password, a plugin's), which every program of the account could read in /proc
fn may_go_as_argument(command: &str) -> bool {
    !command.to_ascii_lowercase().contains("password")
}

/// The game's whole answer was that it doesn't know the command "-": an lsrcon from before 2.0 sent
/// the "-" that asks it to read the command from its input as the command itself. Nothing ran.
fn took_a_dash(out: &str) -> bool {
    out.replace('\0', "").trim() == "Unknown command: -"
}

#[derive(Debug, PartialEq)]
pub(crate) enum Refusal {
    BadPassword,
    NoChallenge,
}

/// The engine turning a command away: only when the whole answer (each line trimmed) is its own
/// message and nothing else. A command whose output has those words in it (an echo, a say, a
/// plugin's text) ran, and is never taken for one (it would be sent again).
pub(crate) fn refusal(text: &str) -> Option<Refusal> {
    let whole = text.trim().lines().map(str::trim).collect::<Vec<_>>().join("\n");
    match whole.as_str() {
        "Bad rcon_password." | "Bad rcon_password.\nNo password set for this server." => Some(Refusal::BadPassword),
        "No challenge for your address." | "Bad challenge." => Some(Refusal::NoChallenge),
        _ => None,
    }
}

/// Asks the game for its RCON challenge
fn challenge(sock: &UdpSocket, buf: &mut [u8]) -> Result<String, RconError> {
    let mut msg = PREFIX.to_vec();
    msg.extend_from_slice(b"challenge rcon\n");
    sock.send(&msg).map_err(|_| RconError::Offline)?;
    let n = sock.recv(buf).map_err(|_| RconError::Offline)?;
    parse_challenge(&latin1(&buf[4.min(n)..n])).ok_or(RconError::Offline)
}

/// "challenge rcon 123456" -> "123456"
fn parse_challenge(reply: &str) -> Option<String> {
    let parts: Vec<&str> = reply.split_whitespace().collect();
    (parts.len() >= 3 && parts[0] == "challenge" && parts[2].chars().all(|c| c.is_ascii_digit() || c == '-')).then(|| parts[2].to_string())
}

/// Where the app's end of the connection is: 127.0.0.1 for a server there, and the server's
/// own address for one started on this computer's network address (a server bound to
/// 192.168.x.x never gets packets sent from 127.0.0.1). Anything else: left to the system.
fn local_end(addr: &str) -> String {
    match addr.parse::<std::net::SocketAddr>().map(|a| a.ip()) {
        Ok(ip) if ip.is_loopback() => "127.0.0.1:0".into(),
        Ok(ip) if UdpSocket::bind((ip, 0)).is_ok() => std::net::SocketAddr::new(ip, 0).to_string(),
        _ => "0.0.0.0:0".into(),
    }
}

/// After the answer's first packet: this long without another ends it
const QUIET_WAIT: Duration = Duration::from_millis(40);
/// ...unless a split answer is still missing parts
const MISSING_PART_WAIT: Duration = Duration::from_millis(400);

/// An answer's packets: whole ones, and long answers split into numbered parts
/// (0xFE header; byte 8 is the part's number << 4 | how many parts there are). A long
/// answer (cvarlist) mixes both, so they're kept in the order they came in.
#[derive(Default)]
struct Packets {
    /// whole packets, and split answers as (id, how many parts, the parts so far)
    got: Vec<Got>,
}

enum Got {
    Whole(Vec<u8>),
    Split(Vec<u8>, u8, Vec<(u8, Vec<u8>)>),
}

impl Packets {
    fn add(&mut self, d: &[u8]) {
        if d.len() > 9 && d[..4] == [0xfe, 0xff, 0xff, 0xff] {
            let id = d[4..8].to_vec();
            let (num, total) = (d[8] >> 4, d[8] & 0x0f);
            // the latest answer with this id, while it still has parts to come (a part sent
            // twice is dropped); once it's whole, the id may be used again for a new one
            let open = self.got.iter_mut().rev().find_map(|g| match g {
                Got::Split(k, t, v) if *k == id => Some((t, v)),
                _ => None,
            });
            match open {
                Some((t, v)) if v.len() < *t as usize => {
                    if !v.iter().any(|p| p.0 == num) {
                        v.push((num, d[9..].to_vec()));
                    }
                }
                _ => self.got.push(Got::Split(id, total, vec![(num, d[9..].to_vec())])),
            }
        } else {
            self.got.push(Got::Whole(d.to_vec()));
        }
    }

    /// A split answer that hasn't all its parts yet.
    fn missing_parts(&self) -> bool {
        self.got.iter().any(|g| matches!(g, Got::Split(_, total, parts) if parts.len() < *total as usize))
    }

    fn text(self) -> String {
        let all: Vec<Vec<u8>> = self
            .got
            .into_iter()
            .map(|g| match g {
                Got::Whole(d) => d,
                Got::Split(_, _, mut parts) => {
                    parts.sort_by_key(|p| p.0);
                    parts.into_iter().flat_map(|p| p.1).collect()
                }
            })
            .collect();
        // the game pads its answers with NULs ("\0\0" when a command prints nothing), which
        // aren't text: kept, they'd show as an empty message
        let text: String = all.iter().map(|d| latin1(if d.starts_with(PREFIX) && d.len() > 5 { &d[5..] } else { d })).collect();
        text.replace('\0', "")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn refuses_what_the_wire_would_mangle() {
        use super::*;
        for bad in ["playdemo \"x\u{122}; quit", "say \u{13B}", "a\u{FF02}b", "say hi\nquit", "say \u{1F600}", "a\0b"] {
            assert!(!wire_safe(bad), "{bad:?}");
            assert!(matches!(Rcon::new("pw".into(), 1).send(bad), Err(RconError::Refused)), "{bad:?}");
        }
        assert!(wire_safe("say caf\u{e9} \"ok\"; status"));
    }

    /// (2.0 Career match end crash) A command never names a file with ':' or from the root: a
    /// listen server's game stops on one (filesystem_stdio asserts !strchr(pFileName, ':'))
    #[test]
    fn never_sends_a_file_name_with_a_colon_or_from_the_root() {
        use super::*;
        for bad in [
            "exec C:\\Users\\x\\a.cfg",
            "exec \"C:/Program Files (x86)/Steam/x.cfg\"",
            "record /home/me/demo",
            "stop; record \"C:\\demos\\night\"",
            "spk \\sound\\x.wav",
            "mp3 play \"D:/music/a.mp3\"",
            "playdemo http://x/y",
            "say hi\nexec /etc/x.cfg",
            "+exec E:\\x.cfg",
        ] {
            assert!(!game_paths_only(bad), "{bad:?}");
            assert!(matches!(Rcon::new("pw".into(), 1).send(bad), Err(RconError::Refused)), "{bad:?}");
        }
        for ok in [
            "exec \"loner_start.cfg\"",
            "exec addons/amxmodx/configs/gamemodes/match.cfg",
            "record \"de_dust2_20261218_2007\"",
            "spk buttons/bell1",
            "mp3 play media/Half-Life01.mp3",
            "map de_dust2",
            "changelevel cs_siege",
            "gm_ai_model \"127.0.0.1:56886\"",
            "sv_downloadurl \"http://example.com/cstrike/\"",
            "say \"exec C:\\x is not run\"",
            "status",
            "",
            "stop",
        ] {
            assert!(game_paths_only(ok), "{ok:?}");
        }
    }

    /// (2.0 review R-013) A machine whose lsrcon is still 1.1's: a command never goes as the "-" it
    /// would take for the command itself. Until its lsrcon is this version's, commands go in its
    /// arguments as 1.1 sent them, never one with a password; a game that says it doesn't know
    /// "-" ran nothing, which is no success
    #[test]
    fn an_older_lsrcon_never_gets_a_dash_for_the_command() {
        use super::*;
        let r = Rcon::over_ssh(crate::remote::RemoteInfo { host: "h".into(), user: "u".into(), key: Default::default(), ssh_port: 22, host_key: None }, "loner-strike/servers/x/cstrike/pw.ini".into(), "pw".into(), 27016);
        assert_eq!(r.lsrcon("f"), "lsrcon 27016 'f' -");
        assert_eq!(r.lsrcon_argument("f", "kick \"a b\""), "lsrcon 27016 'f' 'kick \"a b\"'");
        for ok in ["status", "kick #3", "changelevel de_dust2", "say hi"] {
            assert!(may_go_as_argument(ok), "{ok}");
        }
        for secret in ["rcon_password abc", "sv_password x", "RCON_PASSWORD x", "ls_owner_password x"] {
            assert!(!may_go_as_argument(secret), "{secret}");
        }
        assert!(took_a_dash("Unknown command: -\n") && took_a_dash("Unknown command: -\0\0"));
        assert!(!took_a_dash("Unknown command: -x\n") && !took_a_dash("say Unknown command: -\nok\n") && !took_a_dash(""));
    }

    use super::*;

    fn part(id: u8, num: u8, total: u8, body: &[u8]) -> Vec<u8> {
        let mut d = vec![0xfe, 0xff, 0xff, 0xff, id, 0, 0, 0, num << 4 | total];
        d.extend_from_slice(body);
        d
    }

    #[test]
    fn only_the_whole_answer_is_a_refusal() {
        assert_eq!(refusal("No challenge for your address.\n"), Some(Refusal::NoChallenge));
        assert_eq!(refusal("  Bad challenge.  \n"), Some(Refusal::NoChallenge));
        assert_eq!(refusal("Bad rcon_password.\n"), Some(Refusal::BadPassword));
        assert_eq!(refusal("Bad rcon_password.\nNo password set for this server.\n"), Some(Refusal::BadPassword));
        for ran in ["No challenge for your address.\nhello\n", "\"No challenge for your address.\"", "say Bad rcon_password.", "Bad challenge. lol", "hostname: x\nBad rcon_password.\n", ""] {
            assert_eq!(refusal(ran), None, "{ran:?}");
        }
    }

    #[test]
    fn reads_the_challenge() {
        assert_eq!(parse_challenge("challenge rcon 1234567890\n").as_deref(), Some("1234567890"));
        assert_eq!(parse_challenge("challenge rcon -42").as_deref(), Some("-42"));
        assert!(parse_challenge("challenge rcon 12;quit").is_none());
        assert!(parse_challenge("lBad challenge.").is_none());
        assert!(parse_challenge("").is_none());
    }

    /// One packet a command once the challenge is known; a challenge the game turns away is asked
    /// for again (a stand-in game on a local port)
    #[test]
    fn keeps_the_challenge() {
        let game = UdpSocket::bind("127.0.0.1:0").unwrap();
        game.set_read_timeout(Some(Duration::from_secs(5))).ok();
        let port = game.local_addr().unwrap().port();
        let counts = std::sync::Arc::new(Mutex::new((0u32, 0u32)));
        let c2 = counts.clone();
        let t = std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            // the challenge changes after 3 commands, as after a restart
            let (mut ch, mut cmds) = ("111", 0);
            while let Ok((n, from)) = game.recv_from(&mut buf) {
                let text = latin1(&buf[4..n]);
                if text.starts_with("challenge rcon") {
                    c2.lock().unwrap().0 += 1;
                    game.send_to(format!("\u{ff}\u{ff}\u{ff}\u{ff}challenge rcon {ch}\n").chars().map(|c| c as u8).collect::<Vec<_>>().as_slice(), from).unwrap();
                } else if let Some(rest) = text.strip_prefix("rcon ") {
                    c2.lock().unwrap().1 += 1;
                    // (a challenge it didn't give: what ReHLDS says after a restart)
                    let reply = if rest.starts_with(&format!("{ch} ")) && rest.contains("say_refusals") {
                        "No challenge for your address.\nBad rcon_password.\nBad challenge.\nhello\n"
                    } else if rest.starts_with(&format!("{ch} ")) {
                        cmds += 1;
                        if cmds == 3 {
                            ch = "222";
                        }
                        "ok\n"
                    } else {
                        "No challenge for your address.\n"
                    };
                    let mut d = PREFIX.to_vec();
                    d.push(b'l');
                    d.extend_from_slice(reply.as_bytes());
                    game.send_to(&d, from).unwrap();
                    if rest.contains("stop") {
                        break;
                    }
                }
            }
        });
        let r = Rcon::new("pw".into(), port);
        for _ in 0..3 {
            assert_eq!(r.send("status").unwrap(), "ok\n");
        }
        // 3 commands, one challenge
        assert_eq!(*counts.lock().unwrap(), (1, 3));
        // the game's challenge changed: turned away once, asked again, sent again
        assert_eq!(r.send("status").unwrap(), "ok\n");
        assert_eq!(*counts.lock().unwrap(), (2, 5));
        // an answer that only has the refusals' words in it ran: given back, never sent again
        let said = r.send("say_refusals").unwrap();
        assert!(said.contains("No challenge for your address.") && said.contains("hello"), "{said}");
        assert_eq!(*counts.lock().unwrap(), (2, 6));
        let _ = r.send("stop");
        t.join().unwrap();
    }

    #[test]
    fn split_answers() {
        let mut p = Packets::default();
        assert!(!p.missing_parts());
        p.add(&part(1, 1, 3, b"lo "));
        assert!(p.missing_parts());
        p.add(&part(1, 0, 3, b"\xff\xff\xff\xfflhel"));
        p.add(&part(1, 1, 3, b"lo ")); // sent twice
        assert!(p.missing_parts());
        p.add(&part(1, 2, 3, b"world"));
        assert!(!p.missing_parts());
        assert_eq!(p.text(), "hello world");

        // a long answer: whole packets and split ones mixed, kept in the order they came
        let mut p = Packets::default();
        p.add(b"\xff\xff\xff\xfflCVar List\n");
        p.add(&part(2, 0, 2, b"\xff\xff\xff\xfflaaa\n"));
        p.add(&part(2, 1, 2, b"bbb\n"));
        p.add(b"\xff\xff\xff\xfflccc\n");
        p.add(&part(2, 0, 1, b"\xff\xff\xff\xffldone\n")); // the id again, for a new answer
        assert_eq!(p.text(), "CVar List\naaa\nbbb\nccc\ndone\n");

        let mut p = Packets::default();
        p.add(b"\xff\xff\xff\xfflGM status written\n");
        assert!(!p.missing_parts());
        assert_eq!(p.text(), "GM status written\n");

        // a command that prints nothing answers with padding only
        let mut p = Packets::default();
        p.add(b"\xff\xff\xff\xffl\0\0");
        assert_eq!(p.text(), "");
    }
}
