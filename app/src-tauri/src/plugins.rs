//! The player's own AMX Mod X plugins: a compiled .amxx, or a .sma source that's
//! compiled with the game's own compiler. They go in addons/amxmodx/plugins, load in
//! every mode (a marked block in plugins.ini), and are listed in
//! data/gamemodes/my_plugins.json so they can be taken out again. A whole download (plugins with
//! their models, sounds and settings) goes through pluginpack.rs.

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

const BEGIN: &str = "; ---- Loner-Strike: your own plugins (Mods page). Edit them there. ----";
const END: &str = "; ---- end of your own plugins ----";

type Reply = (StatusCode, Json<Value>);

pub(crate) fn safe_name(stem: &str) -> bool {
    !stem.is_empty() && stem.len() <= 48 && stem.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) && !stem.starts_with('.')
}

pub(crate) fn list_path(g: &crate::game::Game) -> std::path::PathBuf {
    g.data.join("my_plugins.json")
}

/// The player's own plugins, in order: only plain names, each once (the list can come from a
/// backup or be edited by hand, and its names become lines of plugins.ini and files to delete).
pub fn load(g: &crate::game::Game) -> Vec<String> {
    std::fs::read_to_string(list_path(g)).map(|t| parse(&t)).unwrap_or_default()
}

fn parse(text: &str) -> Vec<String> {
    let all: Vec<Value> = serde_json::from_str(text).unwrap_or_default();
    let mut out: Vec<String> = vec![];
    for n in all.iter().filter_map(Value::as_str).filter(|n| safe_name(n)) {
        if !out.iter().any(|o| o == n) {
            out.push(n.to_string());
        }
    }
    out
}

/// plugins.ini with our block listing `names` (replaced in place, or added at the end).
pub fn rewrite_ini(text: &str, names: &[String]) -> String {
    let nl = if text.contains("\r\n") || text.is_empty() { "\r\n" } else { "\n" };
    let mut block = vec![BEGIN.to_string()];
    block.extend(names.iter().filter(|n| safe_name(n)).map(|n| format!("{n}.amxx")));
    block.push(END.to_string());
    let block = block.join(nl);
    if let (Some(s), Some(e)) = (text.find(BEGIN), text.find(END)) {
        if e > s {
            return format!("{}{block}{}", &text[..s], &text[e + END.len()..]);
        }
    }
    let base = text.trim_end_matches(['\r', '\n']);
    if base.is_empty() {
        format!("{block}{nl}")
    } else {
        format!("{base}{nl}{nl}{block}{nl}")
    }
}

/// One change to the player's own plugins at a time (a plugin, or a whole pack: pluginpack.rs).
pub(crate) fn lock() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn save(g: &crate::game::Game, names: &[String]) -> Result<(), String> {
    crate::sys::write_atomic(&list_path(g), serde_json::to_string_pretty(names).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;
    let ini = g.dir.join("addons/amxmodx/configs/plugins.ini");
    let old = crate::sys::read_latin1(&ini).unwrap_or_default();
    crate::safety::before("Mods", &crate::i18n::Msg::new("plugins.history.changed", "Changed your plugins in plugins.ini").en(), &ini);
    crate::sys::write_latin1(&ini, &rewrite_ini(&old, names)).map_err(|e| crate::i18n::Msg::new("backup.couldntUpdatePluginsIni", "Couldn't update plugins.ini ({{reason}}).").arg("reason", &e).en())
}

const DATA: &str = "addons/amxmodx/data/gamemodes";

/// A server made as a copy of a game (servers.rs: the player's own game, or another server, as its
/// template) gets that game's own plugins as well: each plugin on its list with its .amxx (and its
/// .sma when it has one), the files its plugin packs put there, and both lists saying so in the
/// copy, so the copy's plugins.ini, updates and backups treat them as the player's there too.
/// Never written over in the copy: a file setup installed there (Loner-Strike's or AMX Mod X's
/// own) or one already there with other contents. A plugin whose .amxx doesn't come is left off
/// the list: a name with no file would be a plugins.ini line the server can't load. Safe to run
/// again (setup's Try again). Returns the plugins carried, in the list's order.
pub(crate) fn carry(src: &Path, dst: &Path) -> Result<Vec<String>, String> {
    let names = std::fs::read_to_string(src.join(DATA).join("my_plugins.json")).map(|t| parse(&t)).unwrap_or_default();
    let packs = crate::pluginpack::load(&src.join(DATA));
    if names.is_empty() && packs.is_empty() {
        return Ok(vec![]);
    }
    let setups: std::collections::HashSet<String> = crate::setup::record::Record::open(dst).data.files.keys().map(|k| k.replace('\\', "/").to_ascii_lowercase()).collect();
    let place = |rel: &str| place(src, dst, rel, &setups);
    let ours = |n: &str| crate::setup::core::OUR_PLUGINS.iter().chain(crate::setup::core::ALWAYS_ON).any(|p| p.eq_ignore_ascii_case(n));
    let mut carried = vec![];
    for n in names.iter().filter(|n| !ours(n)) {
        if place(&format!("addons/amxmodx/plugins/{n}.amxx"))? {
            place(&format!("addons/amxmodx/scripting/{n}.sma"))?;
            carried.push(n.clone());
        }
    }
    crate::pluginpack::carry(&packs, dst, &carried, &place)?;
    if carried.is_empty() {
        return Ok(carried);
    }
    let data = dst.join(DATA);
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&data.join("my_plugins.json"), serde_json::to_string_pretty(&carried).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;
    // they load in every mode there as they do here (setup wrote the copy's plugins.ini before them)
    let ini = dst.join("addons/amxmodx/configs/plugins.ini");
    if ini.parent().is_some_and(Path::is_dir) {
        let old = crate::sys::read_latin1(&ini).unwrap_or_default();
        crate::sys::write_latin1(&ini, &rewrite_ini(&old, &carried)).map_err(|e| crate::i18n::Msg::new("backup.couldntUpdatePluginsIni", "Couldn't update plugins.ini ({{reason}}).").arg("reason", &e).en())?;
    }
    Ok(carried)
}

/// One file of game folder `src` at the same place in `dst` (`rel`, "/"-separated): true when it's
/// there now as `src` has it. A file setup installed in `dst` (`setups`, lower case), or one already
/// there with other contents, stays as it is (false).
fn place(src: &Path, dst: &Path, rel: &str, setups: &std::collections::HashSet<String>) -> Result<bool, String> {
    let from = src.join(rel);
    if !from.is_file() {
        return Ok(false);
    }
    let to = dst.join(rel);
    if to.exists() {
        return Ok(to.is_file() && !setups.contains(&rel.to_ascii_lowercase()) && crate::archive::same_file(&from, &to));
    }
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("servers.couldntMake", "Couldn't make {{folder}} ({{reason}}).").arg("folder", &d.display()).arg("reason", &e).en())?;
    }
    crate::sys::retry_in_use(|| std::fs::copy(&from, &to)).map_err(|e| crate::i18n::Msg::new("servers.couldntCopy", "Couldn't copy {{rel}} ({{reason}}).").arg("rel", &rel).arg("reason", &e).en())?;
    Ok(true)
}

/// The install a game folder belongs to (for running the compiler in its bottle).
fn install_of(g: &crate::game::Game) -> Option<crate::steam::Install> {
    crate::steam::find_installs().into_iter().find(|i| i.hl == g.hl).or_else(|| crate::servers::find_install(&g.hl))
}

/// Copies (or compiles) a picked plugin into the game. Returns its name.
pub fn add(g: &crate::game::Game, file: &Path) -> Result<String, String> {
    let _one = lock();
    let am = g.dir.join("addons/amxmodx");
    if !am.join("configs").is_dir() {
        return Err(crate::i18n::Msg::new("plugins.amxModXIsntInstalled", "AMX Mod X isn't installed here yet. Install the basics first.").en().into());
    }
    let fname = file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let (stem, ext) = fname.rsplit_once('.').map(|(a, b)| (a.to_string(), b.to_lowercase())).unwrap_or_default();
    if !safe_name(&stem) {
        return Err(crate::i18n::Msg::new("plugins.renameTheFileToUse", "Rename the file to use only letters, numbers, - and _ first.").en().into());
    }
    let mine = load(g);
    let out = am.join("plugins").join(format!("{stem}.amxx"));
    if out.exists() && !mine.contains(&stem) {
        return Err(crate::i18n::Msg::new("plugins.theresAlreadyAPluginCalled", "There's already a plugin called {{name}}.amxx that you didn't add here. Rename yours to add it.").arg("name", &stem).en());
    }
    match ext.as_str() {
        "amxx" => {
            std::fs::copy(file, &out).map_err(|e| crate::i18n::Msg::new("hltv.couldntCopyWhy", "Couldn't copy it ({{reason}}).").arg("reason", &e).en())?;
        }
        "sma" => {
            let src = am.join("scripting").join(format!("{stem}.sma"));
            std::fs::copy(file, &src).map_err(|e| crate::i18n::Msg::new("hltv.couldntCopyWhy", "Couldn't copy it ({{reason}}).").arg("reason", &e).en())?;
            let install = install_of(g).ok_or_else(|| crate::i18n::Msg::new("plugins.couldntFindGamesInstall", "Couldn't find this game's install to compile with.").en())?;
            if install.kind == "crossover" && !Path::new("/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine").is_file() {
                return Err(crate::i18n::Msg::new("plugins.crossoverIsntInstalledInApplications", "CrossOver isn't installed in Applications, so the plugin can't be compiled. Add its .amxx instead.").en().into());
            }
            let mut cmd = crate::setup::core::windows_command(&install, &am.join("scripting").join(crate::gamebin::AMXXPC));
            cmd.arg(&src).arg(format!("-o{}", out.display()));
            let (_, o, e) = crate::sys::run_output(cmd, Duration::from_secs(120)).ok_or_else(|| crate::i18n::Msg::new("plugins.compilerDidntRun", "The compiler didn't run.").en())?;
            let all = format!("{o}{e}");
            if crate::setup::core::missing_library(&all) {
                return Err(crate::setup::core::LINUX_32BIT_LIBS.into());
            }
            if !all.contains("Done.") || !out.is_file() {
                let errors: Vec<&str> = all.lines().filter(|l| l.to_lowercase().contains("error")).take(4).collect();
                return Err(if errors.is_empty() {
                    crate::i18n::Msg::new("plugins.didntCompileNoReason", "It didn't compile: the compiler gave no reason").en()
                } else {
                    crate::i18n::Msg::new("plugins.didntCompile", "It didn't compile: {{errors}}").arg("errors", &errors.join(" / ")).en()
                });
            }
        }
        _ => return Err(crate::i18n::Msg::new("plugins.pickAnAmxModX", "Pick an AMX Mod X plugin: a .amxx file, or its .sma source.").en().into()),
    }
    let mut names = mine;
    if !names.contains(&stem) {
        names.push(stem.clone());
    }
    save(g, &names)?;
    Ok(stem)
}

pub fn remove(g: &crate::game::Game, name: &str) -> Result<(), String> {
    let _one = lock();
    if !safe_name(name) {
        return Err(crate::i18n::Msg::new("plugins.pluginIsntOneAdded", "That plugin isn't one you added.").en().into());
    }
    let mut names = load(g);
    if let Some(pack) = crate::pluginpack::pack_of(&g.data, name) {
        return Err(crate::i18n::Msg::new("plugins.partOfPack", "{{name}} came with {{pack}}. Remove {{pack}} to take it out.").arg("name", name).arg("pack", &pack).en());
    }
    if !names.iter().any(|n| n == name) {
        return Err(crate::i18n::Msg::new("plugins.pluginIsntOneAdded", "That plugin isn't one you added.").en().into());
    }
    names.retain(|n| n != name);
    save(g, &names)?;
    let am = g.dir.join("addons/amxmodx");
    for f in [am.join("plugins").join(format!("{name}.amxx")), am.join("scripting").join(format!("{name}.sma"))] {
        crate::safety::before("Mods", &crate::i18n::Msg::new("plugins.history.removed", "Removed your plugin {{name}}").arg("name", &name).en(), &f);
        let _ = std::fs::remove_file(f);
    }
    Ok(())
}

async fn api_list(State(st): State<Shared>) -> Json<Value> {
    Json(match st.game() {
        Some(g) => json!({"plugins": load(&g), "packs": crate::pluginpack::view(&g.data)}),
        None => json!({"plugins": [], "packs": []}),
    })
}

async fn api_add(State(st): State<Shared>, headers: HeaderMap) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let (Some(g), Some(app)) = (st.game(), st.app.get().cloned()) else {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("admins.noGameFound", "No game found.").en()})));
    };
    let r = tokio::task::spawn_blocking(move || {
        let Some(path) = app.dialog().file().set_title("Add an AMX Mod X plugin").add_filter("AMX Mod X plugin", &["amxx", "sma"]).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        add(&g, &path).map(|name| json!({"ok": true, "name": name, "plugins": load(&g)}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

const INTERNAL: fn() -> String = || crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en();

/// What's installed now, with a reply.
fn with_lists(g: &crate::game::Game, mut v: Value) -> Value {
    v["plugins"] = json!(load(g));
    v["packs"] = json!(crate::pluginpack::view(&g.data));
    v
}

#[derive(Deserialize)]
struct PickReq {
    #[serde(default)]
    folder: bool,
}

/// Picks a plugin or a whole download in the computer's own dialog. A single plugin goes
/// straight in; a pack is looked through first, and its summary answered (`pack`).
async fn api_pick(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<PickReq>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let (Some(g), Some(app)) = (st.game(), st.app.get().cloned()) else {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("admins.noGameFound", "No game found.").en()})));
    };
    crate::tools::plugins::remember_resources(&st); // (the modes' names, from the catalog)
    let r = tokio::task::spawn_blocking(move || {
        let dialog = app.dialog().file();
        let picked = if req.folder {
            dialog.set_title("Add a plugin's folder").blocking_pick_folder()
        } else {
            dialog.set_title("Add an AMX Mod X plugin").add_filter("AMX Mod X plugin or download", &["amxx", "sma", "zip", "rar", "7z"]).blocking_pick_file()
        };
        let Some(path) = picked else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let archive = path.extension().is_some_and(|x| ["zip", "rar", "7z"].iter().any(|e| x.eq_ignore_ascii_case(e)));
        if req.folder || archive {
            return crate::pluginpack::offer(&g, &path).map(|p| json!({"ok": true, "pack": p}));
        }
        add(&g, &path).map(|name| with_lists(&g, json!({"ok": true, "name": name})))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

#[derive(Deserialize)]
struct InstallReq {
    token: String,
    /// the plugins to load, in order
    plugins: Vec<String>,
}

/// Installs the pack whose summary is on screen.
async fn api_install(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<InstallReq>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("admins.noGameFound", "No game found.").en()}))) };
    let r = tokio::task::spawn_blocking(move || crate::pluginpack::accept(&g, &req.token, &req.plugins).map(|v| with_lists(&g, v))).await.unwrap_or_else(|_| Err(INTERNAL()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

#[derive(Deserialize)]
struct CancelReq {
    token: String,
}

async fn api_cancel(headers: HeaderMap, Json(req): Json<CancelReq>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let _ = tokio::task::spawn_blocking(move || crate::pluginpack::cancel(&req.token)).await;
    (StatusCode::OK, Json(json!({"ok": true})))
}

#[derive(Deserialize)]
struct RemoveReq {
    #[serde(default)]
    name: String,
    /// a whole pack, by its id
    #[serde(default)]
    pack: String,
}

async fn api_remove(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<RemoveReq>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("admins.noGameFound", "No game found.").en()}))) };
    let r = tokio::task::spawn_blocking(move || {
        let v = match req.pack.trim() {
            "" => remove(&g, req.name.trim()).map(|_| json!({"ok": true})),
            id => crate::pluginpack::remove(&g, id).map(|kept| json!({"ok": true, "kept": kept})),
        };
        v.map(|v| with_lists(&g, v))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL()));
    (StatusCode::OK, Json(r.unwrap_or_else(|e| json!({"error": e}))))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/mods/plugins", get(api_list))
}

/// The app window only: adding opens a file picker, and the rest changes the game's files.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/mods/plugins/add", post(api_add))
        .route("/api/mods/plugins/pick", post(api_pick))
        .route("/api/mods/plugins/install", post(api_install))
        .route("/api/mods/plugins/cancel", post(api_cancel))
        .route("/api/mods/plugins/remove", post(api_remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_block() {
        let ini = "; AMX Mod X plugins\r\nadmin.amxx\r\n";
        let once = rewrite_ini(ini, &["myplugin".into()]);
        assert!(once.contains("admin.amxx") && once.contains("\r\nmyplugin.amxx\r\n"));
        let twice = rewrite_ini(&once, &["a".into(), "b".into()]);
        assert_eq!(twice.matches(BEGIN).count(), 1);
        assert!(!twice.contains("myplugin") && twice.contains("a.amxx") && twice.contains("b.amxx"));
        assert!(safe_name("my_plugin-2") && !safe_name("../x") && !safe_name("a b") && !safe_name(""));
    }

    #[test]
    fn a_list_with_other_than_plain_names() {
        let bad = r#"["ok", "x.amxx\nevil", "../../x", "a b", "", ".x", "c:x", 5, null, "ok", "two", "x;y", "x\\y"]"#;
        assert_eq!(parse(bad), ["ok", "two"]);
        for t in ["", "{}", "null", "\"x\"", "[[\"x\"]]", "[", "5"] {
            assert!(parse(t).is_empty(), "{t}");
        }
        // what's handed to plugins.ini is checked there too
        let ini = rewrite_ini("", &["ok".into(), "x.amxx\r\nevil".into(), "../x".into()]);
        assert!(ini.contains("ok.amxx") && !ini.contains("evil") && !ini.contains("../x"), "{ini}");
    }
}
