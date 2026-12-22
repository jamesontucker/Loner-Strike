//! Windows' firewall and the game servers the player hosts (r62 Windows bench, finding 3).
//!
//! A program that waits for other computers (a dedicated server on 0.0.0.0) is blocked until a
//! firewall rule lets it in. Without one, Windows asks on its own the first time the server starts,
//! naming the program by its version resource (ReHLDS ls12's: "Loner-Strike game server"; before
//! it, "The Half-Life Dedicated Server, Commit: 3d97bc…", which read like malware to a new player),
//! and with no word from the app.
//!
//! So the app asks first, when the player starts a server of theirs that other computers join
//! (Host › the server › Start, the first time): it says what's about to happen and adds one rule
//! named "Loner-Strike game server" for that server's program, inbound, through one administrator
//! prompt from Windows. Adding a rule needs an administrator (the app itself runs as the player);
//! the prompt is Windows PowerShell's, signed by Microsoft. With the rule there Windows has nothing
//! to ask. The player can say no: the server still starts, and if Windows then asks itself, the app
//! has said beforehand which program that is.
//!
//! The servers behind Career, map learning and Studio's test runs listen on 127.0.0.1 only, which
//! the firewall never asks about (the app's own port checks for them don't bind other addresses
//! either: sys::udp_port_free). The uninstaller removes every rule in the "Loner-Strike" group, and
//! the rules Windows made for programs in the app's folders (nsis/hooks.nsh).

use std::path::Path;

/// The rules' name in Windows Defender Firewall (wf.msc) and their group
pub const RULE_NAME: &str = "Loner-Strike game server";
pub const RULE_GROUP: &str = "Loner-Strike";

/// A text in a PowerShell script, whatever it holds: never spliced in as itself (a server's name
/// or a folder can have ' and the Unicode quotes PowerShell also ends strings at, $, ` or ;), but
/// as base64 (letters, digits, + / =) decoded inside the script.
#[cfg_attr(not(windows), allow(dead_code))]
fn ps_text(s: &str) -> String {
    use base64::Engine;
    format!("([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{}')))", base64::engine::general_purpose::STANDARD.encode(s.as_bytes()))
}

/// The PowerShell that adds the rules: the old ones for these programs (in Loner-Strike's group)
/// first removed, so starting a server twice never makes two. Each rule is for one program, any
/// port (the server's port can change in its settings), every network profile (a home network
/// Windows calls Public is common): what Windows' own Allow makes, under a name that says what it
/// is. Exits 0 when they're all there.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn add_script(programs: &[(&Path, &str)]) -> String {
    let mut s = String::from("$ErrorActionPreference = 'Stop'\n");
    for (exe, what) in programs {
        let p = ps_text(&exe.to_string_lossy());
        s.push_str(&format!(
            "Get-NetFirewallApplicationFilter -Program {p} -ErrorAction SilentlyContinue | Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object {{ $_.Group -eq {g} }} | Remove-NetFirewallRule\n\
             New-NetFirewallRule -DisplayName {n} -Group {g} -Description {d} -Direction Inbound -Action Allow -Program {p} -Profile Any | Out-Null\n",
            g = ps_text(RULE_GROUP),
            n = ps_text(RULE_NAME),
            d = ps_text(&format!("{what}: lets other computers join this game server. Loner-Strike added it when you started the server; uninstalling Loner-Strike removes it.")),
        ));
    }
    s.push_str("exit 0\n");
    s
}

/// Whether the firewall has a rule letting this program in (one of ours, or one the player or
/// Windows made). None: it couldn't be told (PowerShell didn't answer).
#[cfg(windows)]
pub fn has_rule(exe: &Path) -> Option<bool> {
    let script = format!(
        "$r = Get-NetFirewallApplicationFilter -Program {} -ErrorAction SilentlyContinue | Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object {{ $_.Direction -eq 'Inbound' -and $_.Action -eq 'Allow' -and $_.Enabled -eq 'True' }}\nif ($r) {{ 'yes' }} else {{ 'no' }}\n",
        ps_text(&exe.to_string_lossy())
    );
    let (ok, out, _) = crate::sys::run_output(powershell(&script), std::time::Duration::from_secs(30))?;
    match out.trim() {
        "yes" if ok => Some(true),
        "no" if ok => Some(false),
        _ => None,
    }
}

#[cfg(not(windows))]
pub fn has_rule(_exe: &Path) -> Option<bool> {
    Some(true)
}

/// Adds the rules, through Windows' administrator prompt. Err: what to tell the player (they said
/// no, or it didn't work).
#[cfg(windows)]
pub fn add_rules(programs: &[(&Path, &str)]) -> Result<(), String> {
    // (the elevated PowerShell, hidden and waited for; the outer one says how it went)
    let outer = elevated_script(&encoded(&add_script(programs)), "added");
    let said = crate::sys::run_output(powershell(&outer), std::time::Duration::from_secs(300)).map(|(_, out, _)| out.trim().to_string()).unwrap_or_default();
    match said.as_str() {
        "added" => Ok(()),
        // (No, or not answered: Windows closes its prompt itself after two minutes)
        "cancelled" | "unanswered" => Err(crate::i18n::Msg::new("firewall.cancelled", "The firewall rule wasn't added: Windows' prompt was closed. The server still starts; if Windows asks about \"The Half-Life Dedicated Server\", that's this server.").en()),
        _ => Err(crate::i18n::Msg::new("firewall.addFailed", "Windows didn't add the firewall rule. The server still starts; if Windows asks about \"The Half-Life Dedicated Server\", that's this server: click Allow.").en()),
    }
}

#[cfg(not(windows))]
pub fn add_rules(_programs: &[(&Path, &str)]) -> Result<(), String> {
    Ok(())
}

/// The PowerShell lines that find the app's rules: Loner-Strike's group, and every rule for a
/// program in one of `folders` (what Windows made when Allow was clicked for loner-strike.exe or a
/// server's hlds.exe), into $names (and their names as wf.msc shows them, $shown).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn find_script(folders: &[std::path::PathBuf]) -> String {
    let dirs: Vec<String> = folders.iter().map(|d| ps_text(&d.to_string_lossy())).collect();
    format!(
        "$dirs = @({})\n\
         $r = @(Get-NetFirewallRule -Group {} -ErrorAction SilentlyContinue)\n\
         $r += @(Get-NetFirewallApplicationFilter -ErrorAction SilentlyContinue | Where-Object {{ $p = $_.Program; $dirs | Where-Object {{ $_ -and $p -like ([WildcardPattern]::Escape($_.TrimEnd('\\')) + '\\*') }} }} | Get-NetFirewallRule -ErrorAction SilentlyContinue)\n\
         $names = @($r | ForEach-Object {{ $_.Name }} | Sort-Object -Unique)\n\
         $shown = @($r | ForEach-Object {{ $_.DisplayName }} | Sort-Object -Unique)\n",
        if dirs.is_empty() { "''".to_string() } else { dirs.join(",") },
        ps_text(RULE_GROUP)
    )
}

/// Firewall rules of the app's that are still there, and why (remove_rules)
#[derive(Debug)]
pub struct NotRemoved {
    pub why: String,
    /// as Windows Defender Firewall (wf.msc) names them, for the player to find
    pub names: Vec<String>,
    /// Windows' prompt was answered No or not answered (else it didn't work)
    pub declined: bool,
}

/// Removes the app's firewall rules (find_script): found first without asking, then removed
/// through Windows' administrator prompt only when there are any (with none when this already
/// runs as an administrator). Ok: how many.
#[cfg(windows)]
pub fn remove_rules(folders: &[std::path::PathBuf]) -> Result<usize, NotRemoved> {
    let find = find_script(folders);
    let not = |why: &str, names: &[String], declined: bool| NotRemoved { why: why.into(), names: names.to_vec(), declined };
    let found = crate::sys::run_output(powershell(&format!("{find}$names.Count\n$shown\n")), std::time::Duration::from_secs(120))
        .and_then(|(ok, out, _)| if ok { found_rules(&out) } else { None })
        .ok_or_else(|| not("Windows' firewall couldn't be read", &[], false))?;
    let (count, names) = found;
    if count == 0 {
        return Ok(0);
    }
    let inner = encoded(&format!("$ErrorActionPreference = 'Stop'\n{find}if ($names.Count) {{ Remove-NetFirewallRule -Name $names }}\nexit 0\n"));
    match crate::sys::run_output(powershell(&elevated_script(&inner, "removed")), std::time::Duration::from_secs(300)).map(|(_, out, _)| out.trim().to_string()).as_deref() {
        Some("removed") => Ok(count),
        Some("cancelled") => Err(not("Windows' administrator prompt was answered No", &names, true)),
        Some("unanswered") => Err(not("Windows' administrator prompt wasn't answered (Windows closes it after two minutes)", &names, true)),
        _ => Err(not("Windows didn't remove them", &names, false)),
    }
}

/// The finding script's answer: how many rules, then their names one a line
#[cfg_attr(not(windows), allow(dead_code))]
fn found_rules(out: &str) -> Option<(usize, Vec<String>)> {
    let mut lines = out.lines().map(str::trim).filter(|l| !l.is_empty());
    let count = lines.next()?.parse().ok()?;
    Some((count, lines.map(String::from).collect()))
}

/// The PowerShell that runs `inner` (an -EncodedCommand) as an administrator and says `ok`, or
/// cancelled (Windows' prompt answered No), unanswered (Windows closed it: it does after two
/// minutes), failed. Already an administrator (an elevated uninstaller, the app run as one): no
/// prompt. Not one: Windows' prompt, for Windows PowerShell. Process.Start rather than Start-Process,
/// for the Win32 error's code (1223, ERROR_CANCELLED) rather than its message, which is in
/// Windows' language. (r65 Windows bench: an uninstall's prompt left unanswered cancelled itself
/// after two minutes, said as "Windows' prompt was closed", and the rules stayed with no word on
/// screen.)
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn elevated_script(inner: &str, ok: &str) -> String {
    format!(
        "$t = [Diagnostics.Stopwatch]::StartNew()\n\
         $si = New-Object Diagnostics.ProcessStartInfo 'powershell.exe'\n\
         $si.Arguments = '-NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {inner}'\n\
         $si.UseShellExecute = $true\n\
         $si.WindowStyle = 'Hidden'\n\
         $admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)\n\
         if (-not $admin) {{ $si.Verb = 'runas' }}\n\
         try {{ $p = [Diagnostics.Process]::Start($si); $p.WaitForExit(); if ($p.ExitCode -eq 0) {{ '{ok}' }} else {{ 'failed' }} }}\n\
         catch {{\n\
           $e = $_.Exception; while ($e -and -not ($e -is [ComponentModel.Win32Exception])) {{ $e = $e.InnerException }}\n\
           if ($e -and $e.NativeErrorCode -eq 1223) {{ if ($t.Elapsed.TotalSeconds -ge 100) {{ 'unanswered' }} else {{ 'cancelled' }} }} else {{ 'failed' }}\n\
         }}\n"
    )
}

#[cfg(not(windows))]
pub fn remove_rules(_folders: &[std::path::PathBuf]) -> Result<usize, NotRemoved> {
    Ok(0)
}

#[cfg(windows)]
fn encoded(script: &str) -> String {
    use base64::Engine;
    let utf16: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    base64::engine::general_purpose::STANDARD.encode(utf16)
}

#[cfg(windows)]
fn powershell(script: &str) -> std::process::Command {
    let mut c = crate::sys::command("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &encoded(script)]);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The base64 texts in a script, decoded
    fn texts(script: &str) -> Vec<String> {
        use base64::Engine;
        script.split("FromBase64String('").skip(1).map(|r| String::from_utf8(base64::engine::general_purpose::STANDARD.decode(&r[..r.find('\'').unwrap()]).unwrap()).unwrap()).collect()
    }

    #[test]
    fn the_rule_script_names_the_rule_and_carries_paths_as_data() {
        let p = Path::new(r"C:\Users\O'Neil\AppData\Local\Loner-Strike\Servers\abc\hlds-windowless.exe");
        let s = add_script(&[(p, "Bench LAN")]);
        let t = texts(&s);
        assert!(t.contains(&p.to_string_lossy().to_string()), "{t:?}");
        assert!(t.contains(&RULE_NAME.to_string()) && t.contains(&RULE_GROUP.to_string()));
        assert!(t.iter().any(|x| x.starts_with("Bench LAN: lets other computers join")));
        assert!(s.contains("-Direction Inbound -Action Allow"));
        // the old rule for the same program goes first, only Loner-Strike's own
        assert!(s.find("Remove-NetFirewallRule").unwrap() < s.find("New-NetFirewallRule").unwrap());
        assert!(s.trim_end().ends_with("exit 0"));
    }

    /// r65 Windows bench: the uninstall's prompt, left unanswered, cancelled itself after two
    /// minutes and the rules stayed. The elevation: no prompt when already an administrator, the
    /// prompt's No and Windows closing it told apart by time, by the Win32 code (1223), never by
    /// the message (it's in Windows' language).
    #[test]
    fn the_elevated_step_asks_only_when_needed_and_tells_no_from_unanswered() {
        let s = elevated_script("QUJD", "removed");
        let runas = s.lines().filter(|l| l.contains("runas")).collect::<Vec<_>>();
        assert_eq!(runas, ["if (-not $admin) { $si.Verb = 'runas' }"], "{s}");
        assert!(s.contains("IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)"));
        assert!(s.contains("-EncodedCommand QUJD'") && s.contains("$si.WindowStyle = 'Hidden'"));
        assert!(s.contains("NativeErrorCode -eq 1223") && !s.contains("-match 'cancel'"), "{s}");
        assert!(s.contains("{ 'removed' } else { 'failed' }"));
        assert!(s.contains("if ($t.Elapsed.TotalSeconds -ge 100) { 'unanswered' } else { 'cancelled' }"));
        // (braces balance: the format! escapes)
        assert_eq!(s.matches('{').count(), s.matches('}').count());
        assert_eq!(found_rules("2\r\nhlds-windowless.exe\r\nLoner-Strike game server\r\n"), Some((2, vec!["hlds-windowless.exe".to_string(), "Loner-Strike game server".to_string()])));
        assert_eq!(found_rules("0\n"), Some((0, vec![])));
        assert_eq!(found_rules("oops"), None);
        assert!(find_script(&[]).contains("$shown = @($r | ForEach-Object { $_.DisplayName } | Sort-Object -Unique)"));
    }

    #[test]
    fn the_uninstall_finds_the_groups_rules_and_ones_for_programs_in_the_apps_folders() {
        let s = find_script(&[std::path::PathBuf::from(r"C:\Users\x\AppData\Local\Loner-Strike"), std::path::PathBuf::from(r"C:\Users\x\AppData\Local\Loner-Strike\Servers\abc")]);
        let t = texts(&s);
        assert!(t.contains(&r"C:\Users\x\AppData\Local\Loner-Strike".to_string()) && t.contains(&RULE_GROUP.to_string()), "{t:?}");
        assert!(s.contains("Get-NetFirewallRule -Group ([Text.Encoding]"));
        assert!(s.contains("[WildcardPattern]::Escape($_.TrimEnd('\\')) + '\\*'"), "{s}");
        // (no folder: nothing matches a program, only the group)
        assert!(find_script(&[]).starts_with("$dirs = @('')"));
    }

    /// Security review (winfix): a server's name or folder with any of PowerShell's quotes ('
    /// and U+2018..U+201B, which end a single-quoted string too, and " U+201C..U+201E) or its
    /// other metacharacters can't change the elevated script: none of it is in the script's text,
    /// which is the same for every name apart from the base64 between fixed quotes.
    #[test]
    fn a_name_or_folder_cant_break_out_of_the_elevated_script() {
        let nasty = ["'; Remove-Item C:\\ -Recurse; '", "\u{2018}; calc; \u{2018}", "\u{2019}+$(calc)+\u{2019}", "\u{201A}`n calc", "\u{201B}$env:USERPROFILE", "\"; calc; \u{201C}\u{201D}\u{201E}", "a`b$c;d|e&f(g)@{h}", "line\nbreak\r\u{0}"];
        let plain = add_script(&[(Path::new(r"C:\S\x\hlds-windowless.exe"), "x")]);
        let shape = |s: &str| s.split("FromBase64String('").map(|r| r.split_once('\'').map(|(_, rest)| rest).unwrap_or(r)).collect::<Vec<_>>().join("<data>");
        for n in nasty {
            let dir = format!(r"C:\S\{n}\hlds-windowless.exe");
            let s = add_script(&[(Path::new(&dir), n)]);
            assert_eq!(shape(&s), shape(&plain), "{n:?} changed the script's code");
            for c in ['\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}', '\u{201C}', '\u{201D}', '\u{201E}', '`', '$', ';', '\n'] {
                if n.contains(c) {
                    assert!(!s.contains(n), "{n:?} is in the script as itself");
                }
            }
            let t = texts(&s);
            assert!(t.contains(&dir), "the folder reads back exactly");
            assert!(t.iter().any(|x| x.starts_with(&format!("{n}: lets"))), "the name reads back exactly");
            // only base64's own letters between the quotes
            for r in s.split("FromBase64String('").skip(1) {
                assert!(r[..r.find('\'').unwrap()].chars().all(|c| c.is_ascii_alphanumeric() || "+/=".contains(c)));
            }
        }
    }
}
