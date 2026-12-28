//! Loner-Strike's own plugins, the Game Mode Menu configs, bot styles and keys,
//! and compiling plugins.

use super::botprofile;
use super::foundation::tree;
use super::record::Record;
use super::{splitlines, Ctx};
use regex::Regex;
use std::collections::BTreeSet;
use std::time::Duration;

/// Modes that need nothing beyond Loner-Strike's own plugins
// (Practice: Play > Practice starts it; its plugin gm_practice is always on. P1, c13 Arch bench: it was
// left out when Practice came in, so a fresh setup had no practice.cfg, practice.plugins.ini or modes.ini line)
pub const CORE_MODES: &[&str] = &["classic", "csdm", "csdm_ffa", "knife", "grenadewar", "fun", "race", "jailbreak", "pistols", "deagle", "awp", "scoutz", "surf", "match", "laststand", "br", "br_duo", "br_squads", "practice"];
/// miscstats.amxx comes with AMX Mod X
pub const CORE_ADDONS: &[&str] = &["quakesounds"];
pub const OUR_PLUGINS: &[&str] = &["gamemodes", "gm_people", "gm_atmosphere", "gm_humanbots", "gm_botfun", "gm_pubserver", "gm_deathmatch", "gm_botnav", "gm_botsurf", "gm_botbuild", "gm_vip", "gm_extras", "gm_community", "gm_scrim", "gm_botchat", "gm_botping", "gm_content", "gm_components", "gm_laststand", "gm_battleroyale", "gm_botapi", "gm_zpbots", "gm_fun", "gm_ze", "gm_zchase", "gm_race", "gm_jail", "gm_customweapons", "gm_lswzp", "gm_classes", "gm_lsczp", "gm_tactics", "gm_trail", "gm_careerfeel", "gm_botvoice", "gm_practice"];
/// listed in plugins.ini. restmenu is AMX Mod X's own (amx_restrict), which its plugins.ini
/// ships switched off: the weapon modes (knife, pistols, deagle, awp, scoutz, gm_weapons)
/// restrict buying with it, so without it they restrict nothing.
pub const ALWAYS_ON: &[&str] = &["gamemodes", "gm_people", "gm_atmosphere", "gm_humanbots", "gm_botfun", "gm_pubserver", "gm_vip", "gm_extras", "gm_community", "gm_botchat", "gm_botping", "restmenu", "gm_content", "gm_botapi", "gm_customweapons", "gm_classes", "gm_tactics", "gm_trail", "gm_botvoice"];
pub const BINDS: &[&str] = &["bind \"F3\" \"gamemenu\"", "bind \"F4\" \"gamequick\""];

const CROSSOVER_WINE: &str = "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine";

/// A command that runs the game's own tool (the plugin compiler) for this install:
/// through CrossOver's wine on a Mac, directly on Windows and on Linux (the Linux build, made
/// runnable first: unpacking doesn't keep that).
pub fn windows_command(install: &crate::steam::Install, exe: &std::path::Path) -> std::process::Command {
    #[cfg(target_os = "linux")]
    if install.kind == "linux" {
        return linux_tool_command(exe);
    }
    if install.kind == "crossover" {
        let mut c = crate::sys::command(CROSSOVER_WINE);
        c.arg("--bottle").arg(install.bottle.as_deref().unwrap_or("Steam")).arg("--wait-children").arg(exe);
        c
    } else {
        crate::sys::command(exe)
    }
}

/// The Linux amxxpc: a 32-bit program that loads amxxpc32.so from the folder it's run in and
/// needs the 32-bit C++ library, which Steam's own runtime has (the system may not). Made
/// runnable first: unpacking doesn't keep that.
#[cfg(target_os = "linux")]
fn linux_tool_command(exe: &std::path::Path) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(exe) {
        if m.permissions().mode() & 0o111 == 0 {
            let _ = std::fs::set_permissions(exe, std::fs::Permissions::from_mode(m.permissions().mode() | 0o755));
        }
    }
    let dir = exe.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let mut libs = vec![dir.clone()];
    for root in crate::steam::linux_steam_roots() {
        // Steam's own 32-bit libraries: the scout runtime is now a Steam "game"
        // (steamapps/common/SteamLinuxRuntime, seen 2026-11 with an empty i386 half left in
        // ubuntu12_32); older clients kept it under ubuntu12_32/steam-runtime/i386
        let scout = root.join("steamapps/common/SteamLinuxRuntime/steam-runtime");
        let old = root.join("ubuntu12_32/steam-runtime/i386");
        for rt in [scout, old] {
            libs.extend(["lib/i386-linux-gnu", "usr/lib/i386-linux-gnu"].map(|l| rt.join(l)).into_iter().filter(|p| p.is_dir()));
        }
    }
    // (the person's own, never the AppImage's: sys::host_var)
    if let Some(old) = crate::sys::host_var("LD_LIBRARY_PATH") {
        libs.extend(std::env::split_paths(&old));
    }
    let mut c = crate::sys::command(exe);
    c.current_dir(&dir);
    if let Ok(joined) = std::env::join_paths(libs) {
        c.env("LD_LIBRARY_PATH", joined);
    }
    c
}

/// What to tell a Linux player whose plugin compiler couldn't start for a missing library
/// (a Msg, so it's translated; `.into()` gives the English String as before).
pub const LINUX_32BIT_LIBS: crate::i18n::Msg = crate::i18n::Msg::new(
    "setup.core.linux32BitLibs",
    "The plugin compiler needs your system's 32-bit C++ library. Ubuntu or Debian: sudo apt install libstdc++6:i386. Fedora: sudo dnf install libstdc++.i686. Arch: sudo pacman -S lib32-gcc-libs (with the multilib repository turned on). SteamOS comes with it; if it's missing, update SteamOS. Then try again."
);

/// The compiler's output says a library was missing (Linux).
pub fn missing_library(output: &str) -> bool {
    crate::gamebin::LINUX && output.contains("error while loading shared libraries")
}

/// Compiles addons/amxmodx/scripting/<src_rel> into plugins/<out_name>.amxx.
/// Ok(true) when it compiled; Ok(false) (with the reason shown) when it didn't.
pub fn compile_plugin(rec: &mut Record, ctx: &Ctx, src_rel: &str, out_name: &str, include_rel: Option<&str>) -> Result<bool, String> {
    let am = rec.game.join("addons").join("amxmodx");
    let exe = am.join("scripting").join(crate::gamebin::AMXXPC);
    // one folder at a time, so Windows gets backslashes throughout: amxxpc takes the
    // plugin's folder (where its own includes are) from the last backslash, and
    // scripting\basebuilder/basebuilder.sma sent it looking one folder too high
    let under = |rel: &str| rel.split('/').fold(am.join("scripting"), |p, part| p.join(part));
    let src = under(src_rel);
    let out_rel = format!("addons/amxmodx/plugins/{out_name}.amxx");
    let out_full = rec.prepare(&out_rel)?;
    if install_is_crossover(ctx) && !std::path::Path::new(CROSSOVER_WINE).is_file() {
        ctx.progress.note(&crate::i18n::Msg::new("setup.core.couldntCompileCrossoverIsntInstalled", "Couldn't compile {{path}}: CrossOver isn't installed in Applications.").arg("path", &src_rel).en());
        return Ok(false);
    }
    let compile = || {
        let mut cmd = windows_command(ctx.install, &exe);
        cmd.arg(&src).arg(format!("-o{}", out_full.display()));
        if let Some(inc) = include_rel {
            cmd.arg(format!("-i{}", under(inc).display()));
        }
        // the biggest plugins take about 10 seconds; the limit is only for a real hang, with
        // room for a slow machine
        crate::sys::run_output(cmd, Duration::from_secs(300))
    };
    // a compiler that crashed or hung (no "Done." and no errors of the code's own) gets
    // one more go: under Wine that's usually a one-off
    let mut ran = compile();
    let crashed = |r: &Option<(bool, String, String)>| match r {
        None => true,
        Some((_, out, err)) => {
            let all = format!("{out}{err}");
            !all.contains("Done.") && !all.to_lowercase().contains("error")
        }
    };
    if crashed(&ran) {
        ctx.progress.note(&crate::i18n::Msg::new("setup.core.theCompilerStoppedPartWay", "The compiler stopped part way through {{path}}; trying it once more.").arg("path", &src_rel).en());
        ran = compile();
    }
    let Some((_, out, err)) = ran else {
        ctx.progress.note(&crate::i18n::Msg::new("setup.core.couldntCompileTheCompilerDidnt", "Couldn't compile {{path}}: the compiler didn't run or took too long.").arg("path", &src_rel).en());
        return Ok(false);
    };
    // (Linux: the 32-bit libraries it needs aren't there; every plugin would fail the same way)
    if missing_library(&format!("{out}{err}")) {
        return Err(LINUX_32BIT_LIBS.into());
    }
    // CrossOver's own chatter (graphics setup, "fixme" notes) isn't the compiler's
    let all: String = format!("{out}{err}").lines().filter(|l| !is_wine_noise(l)).collect::<Vec<_>>().join("\n");
    if !all.contains("Done.") {
        // the compiler's whole say, for Copy diagnostics (the note below is short)
        let tail: String = all.chars().rev().take(3000).collect::<Vec<_>>().into_iter().rev().collect();
        crate::diagnostics::log_error(&format!("compile {src_rel}"), &tail);
    }
    if crashed(&Some((false, all.clone(), String::new()))) {
        ctx.progress.note(&if install_is_crossover(ctx) {
            crate::i18n::Msg::new("setup.core.compilerCrashedCrossover", "Couldn't compile {{path}}: the compiler crashed (this happens now and then under CrossOver). Run full setup again to try it once more.").arg("path", &src_rel).en()
        } else {
            crate::i18n::Msg::new("setup.core.compilerCrashed", "Couldn't compile {{path}}: the compiler crashed. Run full setup again to try it once more.").arg("path", &src_rel).en()
        });
        return Ok(false);
    }
    if !all.contains("Done.") {
        let errors: Vec<&str> = all.lines().filter(|l| l.to_lowercase().contains("error")).take(5).collect();
        let why = if errors.is_empty() {
            let t = all.trim();
            // the last 300 characters (not bytes: the output can hold any character)
            let from = t.char_indices().rev().nth(299).map(|(i, _)| i).unwrap_or(0);
            t[from..].to_string()
        } else {
            errors.join(" / ")
        };
        ctx.progress.note(&crate::i18n::Msg::new("setup.core.couldntCompile", "Couldn't compile {{path}}: {{reason}}").arg("path", &src_rel).arg("reason", &why.trim()).en());
        return Ok(false);
    }
    Ok(true)
}

/// A line Wine or CrossOver printed while running the compiler, not the compiler itself.
fn is_wine_noise(line: &str) -> bool {
    let l = line.trim();
    l.is_empty()
        || l.contains("fixme:")
        || l.contains("err:")
        || l.contains("warn:")
        || l.contains("[mvk-")
        || l.contains("MoltenVK")
        || l.contains("Vulkan")
        || l.starts_with("VK_")
        || l.contains("macOS GPU Family")
        || l.starts_with("wine:")
}

fn install_is_crossover(ctx: &Ctx) -> bool {
    ctx.install.kind == "crossover"
}

/// Our own includes (loner.inc, ls_lang.inc, ls_cmd.inc, ...) into scripting/include. Every .inc in
/// plugins/scripting/include goes, so a new one can't be left out (bot-lang's ls_botlang.inc was, and
/// gm_botchat then didn't compile on servers: the old one stayed). Setup puts them in before ANY
/// plugin compiles - the modes' sources (Base Builder, Gun Game, Hide and Seek, SuperHero...)
/// #include them too, and a mode compiled before a new include was in failed and kept its old
/// build (1.2's ls_cmd.inc: the old builds still ran the command queue, the map change crash).
pub fn includes(rec: &mut Record, ctx: &Ctx) -> Result<(), String> {
    let src = ctx.res.join("plugins").join("scripting");
    let mut incs: Vec<String> = std::fs::read_dir(src.join("include"))
        .map_err(|e| crate::i18n::Msg::new("setup.couldntReadLonerStrikes", "Couldn't read Loner-Strike's plugin includes ({{reason}}).").arg("reason", &e).en())?
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(String::from))
        .filter(|n| n.ends_with(".inc"))
        .collect();
    incs.sort();
    for inc in incs {
        rec.copy(&src.join("include").join(&inc), &format!("addons/amxmodx/scripting/include/{inc}"))?;
    }
    Ok(())
}

/// Our plugin sources, compiled. Ok(the plugins that didn't compile), each with a note giving
/// the compiler's reason.
pub fn plugins(rec: &mut Record, ctx: &Ctx) -> Result<Vec<String>, String> {
    let src = ctx.res.join("plugins").join("scripting");
    for name in OUR_PLUGINS {
        rec.copy(&src.join(format!("{name}.sma")), &format!("addons/amxmodx/scripting/{name}.sma"))?;
    }
    includes(rec, ctx)?;
    // files the plugins use in the game itself (the bots' spray), at the same place there
    for (full, rel) in tree(&ctx.res.join("plugins").join("game")) {
        // the hand-written mode map kits are the app's (the map editor and the Studio read them)
        if let Some(name) = rel.strip_prefix("kits/") {
            let dir = crate::sys::app_dir().join("kits");
            let _ = std::fs::create_dir_all(&dir);
            if let Err(e) = std::fs::copy(&full, dir.join(name)) {
                ctx.progress.note(&crate::i18n::Msg::new("setup.core.couldntCopyTheModeMap", "Couldn't copy the mode map kit {{name}} ({{reason}}).").arg("name", &name).arg("reason", &e).en());
            }
            continue;
        }
        if keeps_theirs(rec, &rel) {
            continue;
        }
        rec.copy(&full, &rel)?;
    }
    let mut failed = vec![];
    for (i, name) in OUR_PLUGINS.iter().enumerate() {
        ctx.progress.detail(&crate::i18n::Msg::new("setup.core.compiling", "Compiling {{name}} ({{number}} of {{total}})").arg("name", &name).arg("number", &(i + 1)).arg("total", &OUR_PLUGINS.len()).en());
        ctx.progress.fraction(i as f64 / OUR_PLUGINS.len() as f64);
        if !compile_plugin(rec, ctx, &format!("{name}.sma"), name, None)? {
            failed.push(name.to_string());
        }
    }
    let pl = rec.read("addons/amxmodx/configs/plugins.ini").unwrap_or_default();
    let mine: Vec<String> = rec.read(MY_PLUGINS).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let new = plugins_ini(&pl, &mine);
    if new != pl {
        rec.write("addons/amxmodx/configs/plugins.ini", &new)?;
    }
    Ok(failed)
}

/// A map's death memory (maps/<map>.lsdr, Death Race and deathrun) is the bots' own once the game
/// has one: the brain rewrites it as they play, so the shipped one goes in only where there's none
/// (an update never puts back what the bots learned).
fn keeps_theirs(rec: &Record, rel: &str) -> bool {
    rel.to_ascii_lowercase().ends_with(".lsdr") && rec.exists(rel)
}

/// The plugins that load in every mode among those that didn't compile (`failed`)
pub fn always_on_failed(failed: &[String]) -> Vec<String> {
    failed.iter().filter(|f| ALWAYS_ON.contains(&f.as_str())).cloned().collect()
}

/// Built-in modes that can't run: their <mode>.plugins.ini lists one of our plugins that
/// didn't compile and has no .amxx in the game (an update keeps the last good build).
/// (id, name) each, for leaving them out of the mode list.
pub fn unbuilt_modes(rec: &Record, ctx: &Ctx, failed: &[String]) -> Vec<(String, String)> {
    let gm = ctx.res.join("plugins").join("configs").join("gamemodes");
    let missing: Vec<&String> = failed.iter().filter(|p| !rec.exists(&format!("addons/amxmodx/plugins/{p}.amxx"))).collect();
    if missing.is_empty() {
        return vec![];
    }
    let names = crate::extras::parse_modes(&crate::sys::read_game_text(&gm.join("modes.ini")).unwrap_or_default());
    CORE_MODES
        .iter()
        .filter(|m| {
            let ini = crate::sys::read_latin1(&gm.join(format!("{m}.plugins.ini"))).unwrap_or_default();
            ini.lines().map(str::trim).filter(|l| !l.starts_with(';')).any(|l| missing.iter().any(|p| l.split_whitespace().next() == Some(&format!("{p}.amxx"))))
        })
        .map(|m| (m.to_string(), names.iter().find(|(id, _)| id == m).map(|(_, n)| n.clone()).unwrap_or(m.to_string())))
        .collect()
}

/// The Mods page's list of the player's own plugins (plugins.rs)
const MY_PLUGINS: &str = "addons/amxmodx/data/gamemodes/my_plugins.json";

/// plugins.ini with Loner-Strike's always-on plugins added if missing, and the player's own
/// plugins (`mine`, from the Mods page) in their block. Everything else in it stays as it is
/// (the player's own lines, plugins switched off with ;).
pub fn plugins_ini(pl: &str, mine: &[String]) -> String {
    let add: Vec<&str> = ALWAYS_ON
        .iter()
        .copied()
        .filter(|n| {
            // one the player switched off with ; stays off (not added again), except restmenu,
            // which AMX Mod X's own plugins.ini ships switched off (see ALWAYS_ON)
            let off = if *n == "restmenu" { "" } else { r"(?:;\s*)?" };
            !Regex::new(&format!(r"(?m)^\s*{off}{}\.amxx", regex::escape(n))).unwrap().is_match(pl)
        })
        .collect();
    let mut out = pl.to_string();
    if !add.is_empty() {
        let lines: String = add.iter().map(|n| format!("{n}.amxx\t\t; Loner-Strike\r\n")).collect();
        out = format!("{}\r\n{lines}", pl.trim_end_matches(['\r', '\n']));
    }
    // our plugins run without AMX Mod X's debug flag: it slows every plugin call, which showed
    // up as frame spikes (sims: frames over 8 ms halved without it). Older versions added it,
    // so a line of ours with just "debug" loses it; the Game Mode Studio's test runs still use it
    for n in ALWAYS_ON {
        let re = Regex::new(&format!(r"(?m)^(\s*{}\.amxx)[ \t]+debug([ \t]*;[^\r\n]*)?(\r?)$", regex::escape(n))).unwrap();
        out = re.replace_all(&out, "$1$2$3").into_owned();
    }
    // (a plugins.ini an older Loner-Strike put back to stock gets the block again)
    if !mine.is_empty() {
        out = crate::plugins::rewrite_ini(&out, mine);
    }
    out
}

/// Keeps comment lines and lines whose first word (an id) passes keep(id).
fn filter_lines(text: &str, keep: impl Fn(&str) -> bool) -> String {
    let mut out = Vec::new();
    for line in splitlines(text, false) {
        let s = line.trim();
        if s.is_empty() || s.starts_with(';') || s.starts_with("//") || keep(s.split_whitespace().next().unwrap_or("")) {
            out.push(line);
        }
    }
    out.join("\r\n") + "\r\n"
}

/// The lines of a modes.ini for modes made in the Game Mode Studio: the mode's plugins.ini
/// lists its own `studio_<id>.amxx` (tools/studio). Setup keeps them when it rewrites modes.ini,
/// unless the new modes.ini (`shipped`) has a mode with the same id.
pub fn studio_mode_lines(current: &str, gamemodes_dir: &std::path::Path, shipped: &str) -> Vec<String> {
    let shipped_ids: BTreeSet<&str> = splitlines(shipped, false).into_iter().filter_map(|l| l.split_whitespace().next()).collect();
    splitlines(current, false)
        .into_iter()
        .filter(|l| {
            let t = l.trim();
            if t.is_empty() || t.starts_with(';') || t.starts_with("//") {
                return false;
            }
            let id = t.split_whitespace().next().unwrap_or("");
            if !crate::tools::studio::graph::valid_mode_id(id) || shipped_ids.contains(id) {
                return false;
            }
            let plugin = format!("{}.amxx", crate::tools::studio::gen::plugin_name(id));
            crate::sys::read_latin1(&gamemodes_dir.join(format!("{id}.plugins.ini"))).is_ok_and(|p| p.lines().any(|x| x.trim() == plugin))
        })
        .map(|l| l.trim_end().to_string())
        .collect()
}

/// Python's str.strip() / lstrip() whitespace test for one char.
fn is_comment_or_blank(l: &str) -> bool {
    l.trim().is_empty() || l.trim_start().starts_with(';')
}

/// The Game Mode Menu's settings, limited to the modes and add-ons installed.
/// Settings of modes that are no longer installed are taken out again.
/// The Quake sounds announcements miscstats plays, switched on in stats.ini: the sounds
/// and the HUD lines that go with them. (Bomb and grenade ones stay off: their sounds
/// aren't in the game.)
pub const QUAKE_ON: &[&str] = &[
    "MultiKill", "MultiKillSound", "KillingStreak", "KillingStreakSound", "DoubleKill", "DoubleKillSound", "FirstBloodSound",
    "HeadShotKill", "HeadShotKillSound", "KnifeKill", "KnifeKillSound", "LastMan", "LastManSound", "RoundCounter", "RoundCounterSound",
];

/// stats.ini with the Quake sounds announcements switched on, the rest kept as it is
/// (statscfg.amxx writes this file too: one setting per line, ; for comments).
pub fn stats_ini_with_quake(text: &str) -> String {
    let on: BTreeSet<String> = splitlines(text, false).iter().filter(|l| !is_comment_or_blank(l)).filter_map(|l| l.split_whitespace().next()).map(String::from).collect();
    let mut lines: Vec<String> = splitlines(text, false).iter().map(|l| l.to_string()).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    for name in QUAKE_ON.iter().filter(|n| !on.contains(**n)) {
        lines.push(name.to_string());
    }
    lines.join("\r\n") + "\r\n"
}

/// The announcers to choose from (per game or server, on the Sounds page): id, its
/// miscstats.ini in plugins/configs/quake.
pub const ANNOUNCERS: &[(&str, &str)] = &[("classic", "miscstats.ini"), ("alt", "miscstats-alt.ini")];

/// The announcer a game or server uses: data/gamemodes/announcer.txt, classic without it.
pub fn announcer_of(game_dir: &std::path::Path) -> &'static str {
    let saved = std::fs::read_to_string(game_dir.join("addons/amxmodx/data/gamemodes/announcer.txt")).unwrap_or_default();
    ANNOUNCERS.iter().map(|(id, _)| *id).find(|id| *id == saved.trim()).unwrap_or("classic")
}

/// An announcer's miscstats.ini, with Windows line ends (as AMX Mod X ships it).
pub fn announcer_ini(res: &std::path::Path, which: &str) -> Result<String, String> {
    let file = ANNOUNCERS.iter().find(|(id, _)| *id == which).map(|(_, f)| *f).ok_or_else(|| crate::i18n::Msg::new("setup.core.unknownAnnouncer", "Unknown announcer.").en())?;
    let text = crate::sys::read_latin1(&res.join("plugins").join("configs").join("quake").join(file)).map_err(|e| crate::i18n::Msg::new("setup.core.lonerStrikesFilesAreIncomplete", "Loner-Strike's files are incomplete ({{file}}: {{reason}}).").arg("file", &file).arg("reason", &e).en())?;
    Ok(text.replace("\r\n", "\n").replace('\n', "\r\n"))
}

/// Quake sounds (AMX Mod X's miscstats): the announcer's sounds, its miscstats.ini naming
/// them, and the announcements switched on. AMX Mod X ships all of them off and CS 1.6
/// without the sounds, so without this it says nothing. Servers get the sounds like any
/// mode's (players download them).
pub fn quake_sounds(rec: &mut Record, ctx: &Ctx) -> Result<(), String> {
    let dir = ctx.res.join("plugins").join("configs").join("quake");
    let list: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("sounds.json")).map_err(|e| crate::i18n::Msg::new("setup.core.lonerStrikesFilesIncomplete", "Loner-Strike's files are incomplete (quake sounds: {{reason}}).").arg("reason", &e).en())?)
        .map_err(|e| crate::i18n::Msg::new("setup.core.lonerStrikesFilesAreDamaged", "Loner-Strike's files are damaged (quake sounds: {{reason}}).").arg("reason", &e).en())?;
    let tmp = super::TempDir::new()?;
    super::components::fetch_all(rec, ctx, &serde_json::json!({"name": "Quake sounds", "fetch": list["fetch"]}), &tmp)?;
    let ini = announcer_ini(ctx.res, announcer_of(&rec.game))?;
    rec.write("addons/amxmodx/configs/miscstats.ini", &ini)?;
    let stats = rec.read("addons/amxmodx/configs/stats.ini").unwrap_or_default();
    rec.write("addons/amxmodx/configs/stats.ini", &stats_ini_with_quake(&stats))
}

/// Settings files the player is told to edit ("Edit freely" in their header). An update
/// doesn't write over their changes: Loner-Strike notes (in the install record) what it last
/// wrote to each, and only replaces one that's still that, or still what an earlier version
/// shipped. One the player changed stays; the new version goes beside it as <name>.new.
pub const EDITABLE: &[&str] = &["adverts.ini", "botchat.ini", "people.ini", "regular_names.ini"];

/// What Loner-Strike shipped of the editable files before it noted what it wrote (0.1.0 to
/// 0.1.2, the same in each; adverts.ini and people.ini are new in 0.1.3), as content_hash
/// gives it. Add a line here only for a release that didn't note what it wrote.
const SHIPPED_BEFORE: &[(&str, &str)] = &[
    ("botchat.ini", "6525f811c236ac3f47be247dd11132eb6682dd783ffc54bfdfd0e8a20c0ace69"),
    ("regular_names.ini", "cc8f3cf201af36d7441743d2e5b2577fbe0e8c6272b637e07c36f7954eb3182b"),
];

/// Where the install record keeps what Loner-Strike last wrote to each editable file
/// (path -> content_hash)
const WRITTEN: &str = "config_hashes";

/// A settings file's content for comparing versions: sha256 with \r\n read as \n (a Windows
/// build or editor may have changed the line ends, not what's in it).
fn content_hash(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    let mut i = 0;
    while i < bytes.len() {
        if !(bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n')) {
            h.update([bytes[i]]);
        }
        i += 1;
    }
    format!("{:x}", h.finalize())
}

/// Where the install record keeps the hobbies Loner-Strike has offered in people.ini (ids): a new one is
/// added to a people.ini the person changed once, and one they took out after that stays out
const OFFERED_HOBBIES: &str = "hobbies_offered";

/// The hobbies offered before (an install from before the record kept them: Loner-Strike's 16)
fn offered_hobbies(rec: &Record) -> Vec<String> {
    match rec.data.extra.get(OFFERED_HOBBIES).and_then(|v| v.as_array()) {
        Some(a) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
        None => crate::tools::people::HOBBIES.iter().map(|s| s.to_string()).collect(),
    }
}

/// Notes the hobbies this version's people.ini (`shipped`) lists as offered, with the ones before
fn note_offered_hobbies(rec: &mut Record, shipped: &str) {
    let mut all = offered_hobbies(rec);
    for h in crate::tools::people::parse(shipped).people.hobbies.unwrap_or_default() {
        if !all.contains(&h.id) {
            all.push(h.id);
        }
    }
    rec.data.extra.insert(OFFERED_HOBBIES.to_string(), serde_json::json!(all));
}

/// Whether an editable file may be replaced: it isn't there, or it's what Loner-Strike last
/// wrote to it (`written`), or what a version before that shipped.
fn untouched(name: &str, current: Option<&[u8]>, written: Option<&str>) -> bool {
    let Some(current) = current else { return true };
    let h = content_hash(current);
    written == Some(h.as_str()) || SHIPPED_BEFORE.iter().any(|(n, s)| *n == name && *s == h)
}

/// A shipped Game Mode Menu settings file as setup writes it: the lists of modes and add-ons
/// (modes.ini, addons.ini, mappresets.ini, presets.ini) cut down to the ones installed, with
/// the Game Mode Studio's modes kept in modes.ini (`current` is the modes.ini there now).
/// Every other file is written as shipped. Also what "Restore Loner-Strike's default" puts back.
pub fn shape_config(base: &str, text: String, mode_ok: &dyn Fn(&str) -> bool, addon_ok: &dyn Fn(&str) -> bool, current: &str, gamemodes_dir: &std::path::Path) -> String {
    let quoted = Regex::new(r#""([^"]*)""#).unwrap();
    match base {
        "modes.ini" => {
            // modes made in the Game Mode Studio aren't shipped: their lines stay
            let mut t = filter_lines(&text, mode_ok);
            for line in studio_mode_lines(current, gamemodes_dir, &t) {
                t.push_str(&line);
                t.push_str("\r\n");
            }
            t
        }
        "addons.ini" => filter_lines(&text, addon_ok),
        "mappresets.ini" => {
            let keep: Vec<&str> = splitlines(&text, false)
                .into_iter()
                .filter(|l| is_comment_or_blank(l) || mode_ok(l.split_whitespace().last().unwrap_or("")))
                .collect();
            keep.join("\r\n") + "\r\n"
        }
        "presets.ini" => {
            let keep: Vec<&str> = splitlines(&text, false)
                .into_iter()
                .filter(|l| {
                    if is_comment_or_blank(l) {
                        return true;
                    }
                    let m: Vec<&str> = quoted.captures_iter(l).map(|c| c.get(1).unwrap().as_str()).collect();
                    m.len() < 3 || mode_ok(m[2])
                })
                .collect();
            keep.join("\r\n") + "\r\n"
        }
        _ => text,
    }
}

// The game config files this build ships (build.rs lists plugins/configs/gamemodes as the bundle copies it)
include!(concat!(env!("OUT_DIR"), "/shipped_configs.rs"));

/// A file under the bundled plugins/configs/gamemodes this build doesn't ship: one an older version had, left
/// in the install folder by an upgrade (the Windows installer doesn't remove what a newer version dropped, like
/// 1.1.0's help.txt). Not laid into a game, so the stale-file step below takes it out of a game that has it.
/// (Only the installed app: dev and the tests read the repo, or a test's own folder.)
pub fn left_over_config(rel: &str) -> bool {
    !cfg!(debug_assertions) && !SHIPPED_CONFIGS.contains(&rel)
}

pub fn configs(rec: &mut Record, ctx: &Ctx, modes: &BTreeSet<String>, addons: &BTreeSet<String>) -> Result<(), String> {
    // (the Game Mode Menu's data folder: its plugins write in it while the game runs, so it's
    // Loner-Strike's as a whole and goes with a full uninstall; record.rs OWNED)
    rec.own(super::GAMEMODES_DATA);
    let cfg_src = ctx.res.join("plugins").join("configs").join("gamemodes");
    let mode_ok = |m: &str| modes.contains(m);
    let mut wanted = BTreeSet::new();
    for (full, rel) in tree(&cfg_src) {
        if left_over_config(&rel) {
            continue;
        }
        let dest = format!("addons/amxmodx/configs/gamemodes/{rel}");
        let base = rel.rsplit('/').next().unwrap_or(&rel).to_string();
        let mode_id = base.split('.').next().unwrap_or("").to_string();
        if rel.starts_with("maps/") && base != "README.txt" && !mode_ok(&mode_id) {
            continue;
        }
        if rel.starts_with("addons/") && !addons.contains(&mode_id) {
            continue;
        }
        if (base.ends_with(".plugins.ini") || (base.ends_with(".cfg") && !rel.contains('/') && base != "base.cfg")) && !mode_ok(&mode_id) {
            continue;
        }
        // (modes.ini has the names of people's own modes, in any alphabet)
        let modes_ini = base == "modes.ini";
        let text = if modes_ini { crate::sys::read_game_text(&full) } else { crate::sys::read_latin1(&full) }.map_err(|e| crate::i18n::Msg::new("setup.core.couldntReadFromLonerStrikes", "Couldn't read {{path}} from Loner-Strike's files ({{reason}}).").arg("path", &rel).arg("reason", &e).en())?;
        let current = if modes_ini { crate::sys::read_game_text(&rec.full(&dest)?).unwrap_or_default() } else { String::new() };
        let text = shape_config(&base, text, &mode_ok, &|a| addons.contains(a), &current, &rec.full("addons/amxmodx/configs/gamemodes")?);
        if EDITABLE.contains(&rel.as_str()) {
            // as it'll be on disk (written as Latin-1)
            let bytes: Vec<u8> = text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect();
            let current = std::fs::read(rec.full(&dest)?).ok();
            let written = rec.data.extra.get(WRITTEN).and_then(|w| w.get(&dest)).and_then(|h| h.as_str()).map(String::from);
            let same = current.as_deref().map(content_hash) == Some(content_hash(&bytes));
            if !same && !untouched(&rel, current.as_deref(), written.as_deref()) {
                // the player's changes stay; this version's goes beside it, to compare or take
                let beside = format!("{dest}.new");
                rec.write(&beside, &text)?;
                wanted.insert(beside);
                ctx.progress.note(&crate::i18n::Msg::new("setup.core.keptChangesVersionsBeside", "Kept your changes to {{path}}. This version's is beside it as {{path}}.new.").arg("path", &rel).en());
                // (people.ini: Loner-Strike's new hobbies join their list, once)
                if rel == "people.ini" {
                    let mine: String = current.as_deref().unwrap_or_default().iter().map(|&b| b as char).collect();
                    let hobbies = crate::tools::people::add_new_hobbies(&mine, &text, &offered_hobbies(rec));
                    // (2.0.1's countries join a region line they never changed: the line every file had before)
                    let regions = crate::tools::people::add_new_regions(hobbies.as_deref().unwrap_or(&mine), &text);
                    if let Some(merged) = regions.as_ref().or(hobbies.as_ref()) {
                        crate::safety::before("Setup", &crate::i18n::Msg::new("setup.history.updated", "Updated by Loner-Strike's setup").en(), &rec.full(&dest)?);
                        rec.write(&dest, merged)?;
                    }
                    if hobbies.is_some() {
                        ctx.progress.note(&crate::i18n::Msg::new("setup.core.addedNewHobbies", "Added Loner-Strike's new hobbies to your people.ini. The rest of your changes stay as they were.").en());
                    }
                    note_offered_hobbies(rec, &text);
                }
                wanted.insert(dest);
                continue;
            }
            if rel == "people.ini" {
                note_offered_hobbies(rec, &text);
            }
            let notes = rec.data.extra.entry(WRITTEN.to_string()).or_insert_with(|| serde_json::json!({}));
            if !notes.is_object() {
                *notes = serde_json::json!({});
            }
            notes[dest.as_str()] = serde_json::json!(content_hash(&bytes));
        } else {
            // a shipped file the player edited by hand (laststand.cfg, mappresets.ini, ...) is
            // replaced: their version is kept first (Settings, Backups & defaults) and they're told
            let bytes: Vec<u8> = if modes_ini { crate::sys::game_bytes(&text) } else { text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect() };
            let full = rec.full(&dest)?;
            if let Some(current) = std::fs::read(&full).ok().filter(|c| content_hash(c) != content_hash(&bytes)) {
                let written = rec.data.extra.get(WRITTEN).and_then(|w| w.get(&dest)).and_then(|h| h.as_str()).map(String::from);
                crate::safety::before("Setup", &crate::i18n::Msg::new("setup.history.updated", "Updated by Loner-Strike's setup").en(), &full);
                // (modes.ini: the Game Mode Studio's lines in it stay, see shape_config)
                if base != "modes.ini" && written.is_some_and(|w| w != content_hash(&current)) {
                    ctx.progress.note(&crate::i18n::Msg::new("setup.core.yourChangesToWereReplaced", "Your changes to {{path}} were replaced by this version's; yours is kept under Settings, Backups & defaults.").arg("path", &rel).en());
                }
            }
            let notes = rec.data.extra.entry(WRITTEN.to_string()).or_insert_with(|| serde_json::json!({}));
            if !notes.is_object() {
                *notes = serde_json::json!({});
            }
            notes[dest.as_str()] = serde_json::json!(content_hash(&bytes));
        }
        if modes_ini {
            rec.write_game_text(&dest, &text)?;
        } else {
            rec.write(&dest, &text)?;
        }
        wanted.insert(dest);
    }
    // a mode or add-on that was removed: its settings go too
    let stale: Vec<String> = rec
        .data
        .files
        .iter()
        .filter(|(rel, info)| rel.starts_with("addons/amxmodx/configs/gamemodes/") && !wanted.contains(*rel) && info.owners().iter().any(|o| o == "core"))
        .map(|(rel, _)| rel.clone())
        .collect();
    for rel in stale {
        rec.release(&rel)?;
    }
    // the era playbooks beside the maps (tools/tactics/era.rs): the top bot styles play them where the person has no
    // Tactics of their own; one only rewritten when it changed
    // (two levels: pro for Locked In and Gods, Main for Matchmaking and LAN party - gm_humanbots picks)
    // (only the maps and sides whose books passed their A/B: era::PROVEN; in Condition Zero its own versions of them
    // too, with the 1.6 map's book on the CZ map: era::CZ_MAPS)
    let game_id = rec.game.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    for map in crate::tools::tactics::era::proven_maps(&game_id) {
        let map = &map;
        for (suffix, level) in crate::tools::tactics::era::LEVELS {
            let Some(text) = crate::tools::tactics::era::proven_text(map, *level) else { continue };
            let rel = crate::tools::tactics::era::file_name_for(map, suffix);
            if std::fs::read(rec.full(&rel)?).ok().as_deref() != Some(text.as_bytes()) {
                rec.write(&rel, &text)?;
            }
        }
    }
    // the mode plan books beside the maps (tools/tactics/modebooks.rs): bots in Hide and Seek, Jailbreak, Base Builder
    // and Battle Royale play them where the person has no Tactics of their own; one only rewritten when it changed,
    // and one this version no longer ships goes
    let mut books = BTreeSet::new();
    for (map, text) in crate::tools::tactics::modebooks::BOOKS {
        let rel = crate::tools::tactics::modebooks::file_name(map);
        if std::fs::read(rec.full(&rel)?).ok().as_deref() != Some(text.as_bytes()) {
            rec.write(&rel, text)?;
        }
        books.insert(rel);
    }
    let gone: Vec<String> = rec
        .data
        .files
        .iter()
        .filter(|(rel, info)| crate::tools::tactics::modebooks::is_book_file(rel) && !books.contains(*rel) && info.owners().iter().any(|o| o == "core"))
        .map(|(rel, _)| rel.clone())
        .collect();
    for rel in gone {
        rec.release(&rel)?;
    }
    Ok(())
}

/// game_init.cfg with bot_enable set to 1, or None if it already is.
pub fn enable_bots(cfg: &str) -> Option<String> {
    set_cfg_cvar(cfg, "bot_enable", "1")
}

/// A config file with `name` set to `value` (a number), or None if it already is. Added at
/// the end when the file doesn't set it.
pub fn set_cfg_cvar(cfg: &str, name: &str, value: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"(?m)^[ \t]*{}[ \t]+"?(\d+)"?[ \t]*\r?$"#, regex::escape(name))).unwrap();
    match re.captures(cfg) {
        Some(c) if &c[1] == value => None,
        Some(c) => {
            let m = c.get(0).unwrap();
            let eol = if m.as_str().ends_with('\r') { "\r" } else { "" };
            Some(format!("{}{name} \"{value}\"{eol}{}", &cfg[..m.start()], &cfg[m.end()..]))
        }
        None => Some(format!("{}\r\n{name} \"{value}\"\r\n", cfg.trim_end_matches(['\r', '\n']))),
    }
}

/// BotChatter.db for CS 1.6 without Condition Zero (see bot_styles).
const BOT_CHATTER: &str = include_str!("botchatter.db");

/// Bot styles: personality files made from the game's bot profile. CS 1.6 gets
/// Loner-Strike's own BotProfile.db first if it has none.
pub fn bot_styles(rec: &mut Record, ctx: &Ctx, game: &str) -> Result<(), String> {
    if game == "cstrike" && !rec.exists("BotProfile.db") {
        rec.write("BotProfile.db", &botprofile::generate())?;
    }
    // CS 1.6 has no BotChatter.db (the bots' place names and chatter phrases). Without one,
    // ReGameDLL's bots crash hl.exe on real Windows soon after they join (Wine on the Mac
    // happens to survive it). Condition Zero's when that's installed, else Loner-Strike's
    // own: the same place and phrase names with no voice lines. CS 1.6 has none of CZ's
    // radio\bot sounds, so both sound the same (the bots use the normal radio).
    // (CrossOver runs the same Windows game: it gets one too. So does Linux, the game and its
    // servers: no crash there, but "Cannot access bot phrase database" as every map loads, and the
    // nav's place names dropped, as the game only keeps the ones BotChatter.db lists: B13 on the
    // c12 Linux build)
    if game == "cstrike" && !rec.exists("BotChatter.db") {
        let cz = rec.game.parent().map(|hl| hl.join("czero").join("BotChatter.db"));
        match cz.filter(|p| p.is_file()) {
            Some(p) => rec.copy(&p, "BotChatter.db")?,
            None => rec.write("BotChatter.db", BOT_CHATTER)?,
        }
    }
    // ReGameDLL only lets bots into a CS 1.6 dedicated server with bot_enable 1 in
    // game_init.cfg, read once as the server starts (a listen server always has them)
    if game == "cstrike" {
        if let Some(cfg) = rec.read("game_init.cfg") {
            if let Some(on) = enable_bots(&cfg) {
                rec.write("game_init.cfg", &on)?;
            }
        }
    }
    // ReGameDLL ships hostage_ai_enable 0, which gave Condition Zero CS 1.6's hostages. CZ's
    // own (they follow, crouch, flee and talk) from the first map on; after that the Game Mode
    // Menu sets it each map from Rules > Hostage AI (gm_hostage_ai).
    if game == "czero" {
        if let Some(cfg) = rec.read("game_init.cfg") {
            if let Some(on) = set_cfg_cvar(&cfg, "hostage_ai_enable", "1") {
                rec.write("game_init.cfg", &on)?;
            }
        }
    }
    let Some(base) = rec.read("BotProfileEnhanced.db").or_else(|| rec.read("BotProfile.db")) else {
        ctx.progress.note(&crate::i18n::Msg::new("setup.core.noBotProfile", "No bot profile found, so the bot styles keep the game's own personalities.").en());
        return Ok(());
    };
    // one file per style and way of playing together (configs/gamemodes/botplay.ini picks)
    for style in botprofile::styles(ctx.res) {
        for flavour in botprofile::Flavour::ALL {
            let text = format!(
                "// Made by Loner-Strike for the {} bot style ({:?} play)\r\n{}",
                style.name,
                flavour,
                botprofile::reshape(&base, &style, flavour, 27015)
            );
            rec.write(&botprofile::style_file(&style.name, flavour), &text)?;
        }
    }
    Ok(())
}

/// CS 1.6 gets Loner-Strike's own BotProfile.db and BotChatter.db in place of the ones a bot
/// pack put in (foundation::foreign_bots; the Play and Mods warning's button). The pack's files
/// are backed up first, like every file setup replaces (removing Loner-Strike puts them back),
/// and the bot styles are made again from the new profile.
pub fn use_our_bot_files(rec: &mut Record, ctx: &Ctx, game: &str) -> Result<(), String> {
    if game != "cstrike" {
        return Ok(());
    }
    let theirs: Vec<&str> = super::foundation::OUR_BOT_FILES.iter().copied().filter(|f| rec.exists(f) && !rec.ours(f)).collect();
    if theirs.is_empty() {
        return Ok(());
    }
    rec.begin("core");
    for f in &theirs {
        match *f {
            "BotProfile.db" => rec.write(f, &botprofile::generate())?,
            _ => {
                let cz = rec.game.parent().map(|hl| hl.join("czero").join("BotChatter.db"));
                match cz.filter(|p| p.is_file()) {
                    Some(p) => rec.copy(&p, f)?,
                    None => rec.write(f, BOT_CHATTER)?,
                }
            }
        }
    }
    rec.save()?;
    bot_styles(rec, ctx, game)?;
    rec.save()
}

/// F3 opens the Game Mode Menu, F4 the quick menu.
pub fn binds(rec: &mut Record) -> Result<(), String> {
    let cfg = rec.read("config.cfg").unwrap_or_default();
    let add: Vec<&str> = BINDS.iter().copied().filter(|b| !cfg.contains(b.split('"').nth(3).unwrap_or(""))).collect();
    if !add.is_empty() {
        rec.write("config.cfg", &format!("{}\r\n{}\r\n", cfg.trim_end_matches(['\r', '\n']), add.join("\r\n")))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn shipped_configs_list_what_the_bundle_copies() {
        // (build.rs's list = the repo's plugins/configs/gamemodes, as setup walks it)
        let root = crate::setup::repo_root().join("plugins").join("configs").join("gamemodes");
        let mut walked: Vec<String> = crate::setup::foundation::tree(&root).into_iter().map(|(_, r)| r).collect();
        walked.sort();
        let listed: Vec<String> = super::SHIPPED_CONFIGS.iter().map(|s| s.to_string()).collect();
        assert_eq!(listed, walked);
        assert!(super::SHIPPED_CONFIGS.contains(&"modes.ini"));
        // 1.1.0's help.txt (gone since the help pages) isn't shipped: an installed app leaves it out
        assert!(!super::SHIPPED_CONFIGS.contains(&"help.txt"));
    }

    use super::*;

    /// The editable files as 0.1.2 shipped them count as Loner-Strike's (its history needed:
    /// skipped without it), whatever their line ends; anything else is the player's
    #[test]
    fn editable_files_before_notes() {
        for (name, hash) in SHIPPED_BEFORE {
            let out = crate::sys::host_command("git")
                .args(["show", &format!("v0.1.2:plugins/configs/gamemodes/{name}")])
                .current_dir(super::super::repo_root())
                .output();
            let Some(old) = out.ok().filter(|o| o.status.success()).map(|o| o.stdout) else { return };
            assert_eq!(content_hash(&old), *hash, "{name}");
            assert!(untouched(name, Some(&old), None));
            let crlf = String::from_utf8_lossy(&old).replace('\n', "\r\n");
            assert!(untouched(name, Some(crlf.as_bytes()), None));
            assert!(!untouched(name, Some(b"; mine\n"), None));
        }
        assert!(untouched("botchat.ini", None, None));
        assert!(untouched("people.ini", Some(b"x\r\n"), Some(&content_hash(b"x\n"))));
        assert!(!untouched("people.ini", Some(b"x"), None));
        assert!(!untouched("people.ini", Some(b"y"), Some(&content_hash(b"x"))));
    }

    #[test]
    fn a_learned_death_memory_is_never_put_back() {
        let root = std::env::temp_dir().join(format!("ls-lsdr-{}", std::process::id()));
        let game = root.join("cstrike");
        std::fs::create_dir_all(game.join("maps")).unwrap();
        let rec = Record::open(&game);
        assert!(!keeps_theirs(&rec, "maps/deathrace_seaside.lsdr"), "none yet: ours goes in");
        std::fs::write(game.join("maps/deathrace_seaside.lsdr"), "LSDR 1\n1 2 3 4 0\n").unwrap();
        std::fs::write(game.join("maps/deathrace_seaside.nav"), "x").unwrap();
        assert!(keeps_theirs(&rec, "maps/deathrace_seaside.lsdr"), "the bots' own stays");
        assert!(!keeps_theirs(&rec, "maps/deathrace_seaside.nav"), "the nav is ours to update");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn plugins_ini_keeps_the_players_lines() {
        let stock = "; AMX Mod X plugins\r\nadmin.amxx\r\n;restmenu.amxx\r\n";
        let first = plugins_ini(stock, &[]);
        assert!(first.starts_with(stock.trim_end()) && first.contains("\r\ngamemodes.amxx\t\t; Loner-Strike\r\n"));
        assert!(!first.contains(" debug"));
        // an older line with the debug flag loses it; the same twice
        let old = format!("{}\r\ngamemodes.amxx debug\t\t; Loner-Strike\r\n", stock.trim_end());
        assert!(plugins_ini(&old, &[]).contains("\r\ngamemodes.amxx\t\t; Loner-Strike\r\n"));
        assert_eq!(plugins_ini(&first, &[]), first);
        // their own line, a Loner-Strike plugin they moved, and the Mods page's block all stay
        let theirs = format!("{first}myline.amxx debug\r\n");
        let with_block = crate::plugins::rewrite_ini(&theirs, &["mine".into()]);
        let again = plugins_ini(&with_block, &["mine".into()]);
        assert_eq!(again, with_block);
        assert!(again.contains("myline.amxx debug") && again.contains("\r\nmine.amxx\r\n"));
        // a stock plugins.ini (what an older repair left) gets the block back
        let back = plugins_ini(stock, &["mine".into()]);
        assert!(back.contains("\r\nmine.amxx\r\n") && back.contains("gm_people.amxx"));
        assert_eq!(plugins_ini(&back, &["mine".into()]), back);
        // an always-on plugin they switched off stays off; restmenu (stock: off) is switched on
        assert!(first.contains("\r\nrestmenu.amxx\t\t; Loner-Strike\r\n"));
        let off = first.replace("\r\ngm_botping.amxx", "\r\n;gm_botping.amxx");
        assert_eq!(plugins_ini(&off, &[]), off);
        assert!(!plugins_ini(&off, &[]).contains("\r\ngm_botping.amxx"));
    }

    /// Class Studio: gm_classes is always on in plugins.ini, which AMX Mod X loads before the mode's
    /// plugins (configs/plugins-gamemode.ini), so a mode plugin's lsc_* forwards and callfunc
    /// calls find it; gm_lsczp (the zombie modes' class bridge) is built with the others.
    #[test]
    fn classes_load_before_mode_plugins() {
        assert!(ALWAYS_ON.contains(&"gm_classes") && OUR_PLUGINS.contains(&"gm_classes") && OUR_PLUGINS.contains(&"gm_lsczp"));
        // (Career's game feel: compiled with the rest, loaded only for a Career night's start)
        assert!(OUR_PLUGINS.contains(&"gm_careerfeel") && !ALWAYS_ON.contains(&"gm_careerfeel"));
        assert!(!ALWAYS_ON.contains(&"gm_lsczp"), "only the zombie modes list it");
        let ini = plugins_ini("; AMX Mod X plugins\r\nadmin.amxx\r\n", &[]);
        assert!(ini.contains("\r\ngm_classes.amxx\t\t; Loner-Strike\r\n"));
        // (it comes after the custom weapons it gives)
        assert!(ini.find("gm_customweapons.amxx").unwrap() < ini.find("gm_classes.amxx").unwrap());
        for m in ["zombie", "zp5", "ze"] {
            let t = std::fs::read_to_string(super::super::repo_root().join(format!("plugins/configs/gamemodes/{m}.plugins.ini"))).unwrap();
            assert!(t.lines().any(|l| l.trim() == "gm_lsczp.amxx"), "{m}");
        }
    }

    #[test]
    fn filters_like_python() {
        let t = "; comment\r\n\r\nclassic \"C\"\r\nzombie \"Z\"\r\n";
        assert_eq!(filter_lines(t, |m| m == "classic"), "; comment\r\n\r\nclassic \"C\"\r\n");
    }
}

#[cfg(test)]
mod noise_tests {
    #[test]
    fn wine_chatter_is_not_the_compilers() {
        for l in ["103c:fixme:thread:get_thread_times not implemented", "[mvk-info] Created VkInstance for Vulkan version 1.0.0", "VK_KHR_external_memory_capabilities v1", "macOS GPU Family 1 v1"] {
            assert!(super::is_wine_noise(l), "{l}");
        }
        for l in ["basebuilder.sma(120) : error 017: undefined symbol", "Done."] {
            assert!(!super::is_wine_noise(l), "{l}");
        }
    }
}
