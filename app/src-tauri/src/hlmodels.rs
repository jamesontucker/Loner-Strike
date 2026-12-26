//! Half-Life's own monster models on our servers, kept the same as the game on this computer.
//!
//! Creatures (the fork's ls_creature, docs/CREATURES.md) and the Last Stand shopkeeper use
//! Half-Life's models from `valve/models`. The server picks a sequence by its number in the
//! server's copy of the file, and every player's game draws that number from its own copy. The
//! Half-Life 25th anniversary update changed some of them (zombie.mdl gained a sequence near the
//! start, so the server's "walk" was the game's "attack2" and its "attack1" the game's
//! "falling"). Servers made with SteamCMD before that update (and HLDS in general, which Valve
//! hasn't updated) still have the old files.
//!
//! So at each start, a server gets this computer's copy of those few files when its own differ.
//! Both copies are Valve's, on the player's own computers and servers; nothing is downloaded
//! from us or sent to anyone else. A server on another machine gets them over its SSH link.

use crate::servers::Entry;
use std::path::{Path, PathBuf};

/// The models creatures and the shopkeeper use (creatures.ini's built-in types, gm_laststand).
pub const MODELS: [&str; 18] = [
    "zombie", "bullsquid", "houndeye", "agrunt", "garg", "headcrab", "sentry", "barney", "gman", "islave", "hassassin", "hgrunt", "big_mom", "w_squeak",
    "controller", "barnacle", "baby_headcrab", "miniturret",
];

/// This computer's game's copy of a model (the current Steam one), if it has it.
fn client_model(hl: &Path, name: &str) -> Option<PathBuf> {
    let p = hl.join("valve").join("models").join(format!("{name}.mdl"));
    p.is_file().then_some(p)
}

fn sha256(p: &Path) -> Option<String> {
    crate::setup::fetch::sha256(p).ok()
}

/// Puts this computer's copies of MODELS into the server where its own differ. Returns the
/// names replaced. Quiet: a model the game here doesn't have is left as the server has it.
///
/// Build-aware: a server on another machine is played on by others too, and most of them have
/// the anniversary update, so it only ever gets an anniversary copy: a game here from before it
/// (an older build, whose models are HLDS's) leaves that server as it is. A server on this
/// computer always matches the game here.
pub fn copy_to_server(e: &Entry) -> Vec<String> {
    let Some(hl) = crate::navs::local_hl() else { return Vec::new() };
    if e.remote.is_some() && !sync_to_remote(crate::steam::via_steam(&hl), crate::steam::is_hl25(&hl)) {
        return Vec::new();
    }
    let mut done = Vec::new();
    for name in MODELS {
        let Some(src) = client_model(&hl, name) else { continue };
        let Some(want) = sha256(&src) else { continue };
        let ok = match &e.remote {
            Some(r) => copy_remote(r, &e.id, name, &src, &want),
            None => copy_local(&e.dir, name, &src, &want),
        };
        match ok {
            Ok(true) => done.push(name.to_string()),
            Ok(false) => {}
            Err(why) => crate::diagnostics::log_error("half-life models", &why),
        }
    }
    done
}

/// Whether a server on another machine gets this computer's models: only from a copy Steam
/// keeps (the one others play with too; never the player's own copy, whatever its build), and
/// only the anniversary update's (None: its build couldn't be read; as before builds were read).
fn sync_to_remote(steam: bool, hl25: Option<bool>) -> bool {
    steam && hl25 != Some(false)
}

fn copy_local(server: &Path, name: &str, src: &Path, want: &str) -> Result<bool, String> {
    let dest = server.join("valve").join("models").join(format!("{name}.mdl"));
    // (a server folder without valve/models isn't one HLDS made: left alone)
    if !dest.parent().is_some_and(|d| d.is_dir()) {
        return Ok(false);
    }
    if sha256(&dest).as_deref() == Some(want) {
        return Ok(false);
    }
    let tmp = dest.with_file_name(format!(".{name}.mdl.part"));
    std::fs::copy(src, &tmp).and_then(|_| std::fs::rename(&tmp, &dest)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        crate::i18n::Msg::new("hlmodels.couldntUpdate", "Couldn't update {{name}}.mdl in {{path}} ({{reason}}).").arg("name", &name).arg("path", server.display()).arg("reason", &e).en()
    })?;
    Ok(true)
}

fn copy_remote(r: &crate::remote::RemoteInfo, id: &str, name: &str, src: &Path, want: &str) -> Result<bool, String> {
    use crate::remote::{exec_quick_in, exec_quick_reading, shell_quote, write_in};
    let rel = format!("{}/valve/models/{name}.mdl", crate::remote::server_dir(id));
    let q = shell_quote(&rel);
    let (_, out) = exec_quick_reading(r, &rel, &format!("cd \"$HOME\" && if [ -f {q} ]; then sha256sum {q} | cut -c1-64; else echo none; fi"), 15)?;
    let have = out.trim();
    // (no valve/models there: not an HLDS folder we know; left alone)
    if have == want || have == "none" {
        return Ok(false);
    }
    let data = std::fs::read(src).map_err(|e| crate::i18n::Msg::new("hlmodels.couldntReadMdl", "Couldn't read {{name}}.mdl ({{reason}}).").arg("name", &name).arg("reason", &e).en())?;
    let new = format!("{rel}.new");
    write_in(r, &new, &data)?;
    let (code, out) = exec_quick_in(r, &format!("cd \"$HOME\" && mv -f {} {q}", shell_quote(&new)), 15)?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("hlmodels.couldntPutMdlInPlace", "Couldn't put {{name}}.mdl in place ({{details}}).").arg("name", &name).arg("details", &out.trim()).en());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_copy_only_when_different() {
        let base = std::env::temp_dir().join(format!("ls-hlmodels-{}", std::process::id()));
        let server = base.join("server");
        let models = server.join("valve/models");
        std::fs::create_dir_all(&models).unwrap();
        let src = base.join("zombie.mdl");
        std::fs::write(&src, b"new").unwrap();
        std::fs::write(models.join("zombie.mdl"), b"old").unwrap();
        let want = sha256(&src).unwrap();
        assert!(copy_local(&server, "zombie", &src, &want).unwrap());
        assert_eq!(std::fs::read(models.join("zombie.mdl")).unwrap(), b"new");
        // (the same now: nothing to do)
        assert!(!copy_local(&server, "zombie", &src, &want).unwrap());
        // (no valve/models: not touched)
        assert!(!copy_local(&base.join("nothing"), "zombie", &src, &want).unwrap());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn remote_servers_only_get_anniversary_models() {
        assert!(sync_to_remote(true, Some(true)));
        assert!(!sync_to_remote(true, Some(false)), "an older build here: a shared server keeps its models");
        assert!(sync_to_remote(true, None));
        assert!(!sync_to_remote(false, Some(true)) && !sync_to_remote(false, None), "the player's own copy: never sent up");
    }
}
