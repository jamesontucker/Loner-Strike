use super::*;

/// A game with AMX Mod X, and the folder all of a test's files are in.
fn game(tag: &str) -> (PathBuf, Game) {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), tag).unwrap();
    let hl = root.join("Half-Life");
    std::fs::create_dir_all(hl.join("valve")).unwrap();
    put(&hl, "cstrike/addons/amxmodx/configs/plugins.ini", "admin.amxx\r\n");
    put(&hl, "cstrike/addons/amxmodx/plugins/admin.amxx", "XXMA admin");
    std::fs::create_dir_all(hl.join("cstrike/addons/amxmodx/data/gamemodes")).unwrap();
    let g = Game::with_app_dir(&hl, "cstrike", &root.join("app"));
    (root, g)
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn pack(root: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = root.join("downloads").join(name);
    std::fs::create_dir_all(&d).unwrap();
    files.iter().for_each(|(rel, text)| put(&d, rel, text));
    d
}

fn zip_of(path: &Path, files: &[(&str, &str)]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (n, t) in files {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(t.as_bytes()).unwrap();
    }
    z.finish().unwrap();
}

fn all(s: &Stage) -> Vec<String> {
    s.plugs.iter().map(|p| p.name.clone()).collect()
}

fn add(g: &Game, d: &Path) -> Value {
    let s = stage(g, d).unwrap();
    install(g, &s, &all(&s)).unwrap()
}

fn text(g: &Game, rel: &str) -> Option<String> {
    std::fs::read_to_string(g.dir.join(rel)).ok()
}

/// Every file in the game folder and what's in it.
fn tree(g: &Game) -> BTreeMap<PathBuf, Vec<u8>> {
    crate::archive::walk(&g.dir).into_iter().map(|p| (p.clone(), std::fs::read(p).unwrap())).collect()
}

fn slots(rels: &[&str], game: &str) -> Vec<Slot> {
    layout(&rels.iter().map(|r| r.split('/').map(String::from).collect()).collect::<Vec<_>>(), game)
}

fn file(dest: &str, k: Kind) -> Slot {
    Slot::File(dest.into(), k)
}

const FILES: &[(&str, &str)] = &[
    ("wrap/cstrike/addons/amxmodx/plugins/zed.amxx", "XXMA zed"),
    ("wrap/cstrike/addons/amxmodx/plugins/alpha.amxx", "XXMA alpha"),
    ("wrap/cstrike/addons/amxmodx/configs/zed.cfg", "zed_on 1"),
    ("wrap/cstrike/models/zed/z.mdl", "IDST z"),
    ("wrap/cstrike/sound/zed/z.wav", "RIFF z"),
    ("wrap/readme.txt", "hello"),
];

#[test]
fn layouts() {
    // a wrapper folder, then the game's
    assert_eq!(
        slots(&["Pack v2/cstrike/addons/amxmodx/plugins/a.amxx", "Pack v2/cstrike/models/x/a.mdl", "Pack v2/cstrike/a.wad", "Pack v2/readme.txt"], "cstrike"),
        [file("addons/amxmodx/plugins/a.amxx", Kind::Plugin), file("models/x/a.mdl", Kind::Model), file("a.wad", Kind::Other), Slot::Out("doc")]
    );
    // from addons/, and the game's own folder names in lower case
    assert_eq!(slots(&["Addons/AmxModX/Plugins/A.AMXX", "Sound/Misc/B.wav"], "cstrike"), [file("addons/amxmodx/plugins/A.amxx", Kind::Plugin), file("sound/Misc/B.wav", Kind::Sound)]);
    // AMX Mod X's folders alone
    assert_eq!(
        slots(&["plugins/a.amxx", "scripting/a.sma", "scripting/include/a.inc", "configs/a.ini", "data/lang/a.txt", "configs/plugins.ini"], "cstrike"),
        [
            file("addons/amxmodx/plugins/a.amxx", Kind::Plugin),
            Slot::Source("a.sma".into()),
            Slot::Include("include/a.inc".into()),
            file("addons/amxmodx/configs/a.ini", Kind::Config),
            file("addons/amxmodx/data/lang/a.txt", Kind::Config),
            Slot::List
        ]
    );
    // no folders at all: the plugin is plain, a model isn't guessed
    assert_eq!(
        slots(&["x/a.amxx", "x/a.sma", "x/b.inc", "x/v_ak47.mdl", "x/readme.txt", "x/more.zip"], "cstrike"),
        [file("addons/amxmodx/plugins/a.amxx", Kind::Plugin), Slot::Source("a.sma".into()), Slot::Include("b.inc".into()), Slot::Out("loose"), Slot::Out("doc"), Slot::Out("archive")]
    );
    // the same kind of folder further in is something else of the author's
    assert_eq!(slots(&["addons/amxmodx/plugins/a.amxx", "optional/models/a.mdl"], "cstrike"), [file("addons/amxmodx/plugins/a.amxx", Kind::Plugin), Slot::Out("deeper")]);
    // both games: this one's
    assert_eq!(slots(&["cstrike/addons/amxmodx/plugins/a.amxx", "czero/addons/amxmodx/plugins/a.amxx"], "czero"), [Slot::Out("game"), file("addons/amxmodx/plugins/a.amxx", Kind::Plugin)]);
    // only Counter-Strike's, put in Condition Zero
    assert_eq!(slots(&["cstrike/addons/amxmodx/plugins/a.amxx"], "czero"), [file("addons/amxmodx/plugins/a.amxx", Kind::Plugin)]);
}

#[test]
fn where_files_may_go() {
    for (good, kind) in [
        ("addons/amxmodx/plugins/my_plugin-2.amxx", Kind::Plugin),
        ("addons/amxmodx/configs/zp/zombies.ini", Kind::Config),
        ("addons/amxmodx/data/spawns/de_dust2.txt", Kind::Config),
        ("maps/bb_x.bsp", Kind::Map),
        ("models/player/zm/zm.mdl", Kind::Model),
        ("sprites/weapon_x.txt", Kind::Sprite),
        ("gfx/env/skyup.tga", Kind::Other),
        ("my.wad", Kind::Other),
    ] {
        assert_eq!(dest_ok(good), Ok(kind), "{good}");
    }
    for bad in [
        // paths
        "", "../x.mdl", "models/../../x.mdl", "/models/x.mdl", "C:/models/x.mdl", "models/x.mdl:s", "models\\x.mdl", "models//x.mdl", "models/./x.mdl", "models/con.mdl", "models/x.mdl.", "models/PROGRA~1.mdl", "models/a\u{202e}.mdl", "models/.x.mdl", "models/x\n.mdl",
        // programs
        "addons/amxmodx/modules/x_amxx.dll", "addons/amxmodx/modules/x_amxx_i386.so", "addons/metamod/plugins.ini", "addons/metamod/x.txt", "models/x.exe", "sound/x.bat", "sound/x.sh", "dlls/mp.dll", "models/x.so.1", "cl_dlls/client.dll",
        // what controls the server
        "server.cfg", "autoexec.cfg", "config.cfg", "liblist.gam", "mapcycle.txt", "addons/amxmodx/configs/plugins.ini", "addons/amxmodx/configs/Plugins-Extra.ini", "addons/amxmodx/configs/modules.ini", "addons/amxmodx/configs/core.ini",
        "addons/amxmodx/configs/USERS.INI", "addons/amxmodx/configs/amxx.cfg", "addons/amxmodx/configs/sql.cfg", "addons/amxmodx/configs/maps/de_dust2.cfg", "addons/amxmodx/data/gamedata/common.games/x.txt", "addons/amxmodx/data/vault/x.txt", "decals.wad",
        // Loner-Strike's own
        "addons/loner-strike/record.json", "addons/amxmodx/data/gamemodes/panel_rcon.txt", "addons/amxmodx/data/gamemodes/x.txt", "addons/amxmodx/data/gamemodes/plugin_packs.json", "addons/amxmodx/plugins/gm_people.amxx", "addons/amxmodx/plugins/gamemodes.amxx",
        "addons/amxmodx/configs/plugins/plugin-gm_vip.cfg", "addons/amxmodx/data/lang/loner_en.txt", "models/gb123/x.mdl",
        // anything else
        "addons/amxmodx/plugins/sub/x.amxx", "addons/amxmodx/scripting/x.sma", "addons/other/x.ini", "resource/x.txt", "models/x.txt", "maps/sub/x.bsp", "maps/a b.bsp", "x.txt", "sound/x.cfg",
    ] {
        assert!(dest_ok(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_pack_goes_in_and_out() {
    let (root, g) = game("pack-inout");
    let before = tree(&g);
    let d = pack(&root, "Zed pack", FILES);
    let s = stage(&g, &d).unwrap();
    let v = summary(&g, &s).unwrap();
    assert_eq!(v["plugins"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["alpha", "zed"]);
    assert_eq!((&v["counts"]["models"], &v["counts"]["sounds"], &v["counts"]["configs"], &v["updates"]), (&json!(1), &json!(1), &json!(1), &Value::Null));
    assert_eq!(tree(&g), before, "looking changes nothing");
    // the order chosen is the order they load in
    install(&g, &s, &["zed".into(), "alpha".into()]).unwrap();
    drop(s);
    assert_eq!(crate::plugins::load(&g), ["zed", "alpha"]);
    let ini = text(&g, "addons/amxmodx/configs/plugins.ini").unwrap();
    assert!(ini.starts_with("admin.amxx") && ini.find("zed.amxx").unwrap() < ini.find("alpha.amxx").unwrap());
    assert_eq!(text(&g, "sound/zed/z.wav").unwrap(), "RIFF z");
    // one plugin of it isn't taken out by itself
    assert!(crate::plugins::remove(&g, "zed").unwrap_err().contains("Zed pack"));
    let id = load(&g.data)[0].id.clone();
    assert!(remove(&g, &id).unwrap().is_empty());
    assert!(load(&g.data).is_empty() && crate::plugins::load(&g).is_empty());
    for gone in ["models/zed", "sound/zed", "addons/amxmodx/plugins/zed.amxx", "addons/amxmodx/configs/zed.cfg"] {
        assert!(!g.dir.join(gone).exists(), "{gone}");
    }
    assert!(g.dir.join("addons/amxmodx/plugins/admin.amxx").is_file());
    // nothing left in the app's folder
    assert_eq!(std::fs::read_dir(packs_dir(&g)).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn plugins_not_chosen_stay_out() {
    let (root, g) = game("pack-choose");
    let s = stage(&g, &pack(&root, "p", FILES)).unwrap();
    assert!(install(&g, &s, &[]).is_err());
    assert!(install(&g, &s, &["../admin".into()]).is_err());
    install(&g, &s, &["zed".into()]).unwrap();
    assert!(!g.dir.join("addons/amxmodx/plugins/alpha.amxx").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_packs_own_order() {
    let l = read_list("; my pack\r\nzed.amxx debug\r\n;off.amxx\r\n\r\nalpha.amxx ; comment\n../x.amxx\n");
    assert_eq!(l, [("zed".to_string(), true), ("off".to_string(), false), ("alpha".to_string(), true)]);
    let (root, g) = game("pack-order");
    let mut f = FILES.to_vec();
    f.push(("wrap/cstrike/addons/amxmodx/plugins/off.amxx", "XXMA off"));
    f.push(("wrap/cstrike/addons/amxmodx/configs/plugins.ini", "admin.amxx\nzed.amxx\n;off.amxx\nalpha.amxx\n"));
    let s = stage(&g, &pack(&root, "p", &f)).unwrap();
    assert!(s.ordered);
    assert_eq!(s.plugs.iter().map(|p| (p.name.as_str(), p.on)).collect::<Vec<_>>(), [("zed", true), ("off", false), ("alpha", true)]);
    // read, never installed
    install(&g, &s, &["zed".into()]).unwrap();
    assert!(text(&g, "addons/amxmodx/configs/plugins.ini").unwrap().starts_with("admin.amxx\r\n"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn sources_compile_outside_the_game() {
    let (root, g) = game("pack-sma");
    let d = pack(&root, "p", &[("addons/amxmodx/scripting/one.sma", "#include <orpheu>\n"), ("addons/amxmodx/scripting/include/one.inc", "x"), ("addons/amxmodx/scripting/two.sma", ""), ("addons/amxmodx/plugins/two.amxx", "XXMA two"), ("sound/a.wav", "RIFF")]);
    let s = stage(&g, &d).unwrap();
    assert_eq!(all(&s), ["one", "two"]);
    assert_eq!(s.modules, ["orpheu"]);
    let before = tree(&g);
    // one that doesn't compile: nothing at all goes in
    assert_eq!(install_with(&g, &s, &all(&s), &|_, _| Err("no".into())).unwrap_err(), "no");
    assert_eq!(tree(&g), before);
    let inc = s.dir.join("src/include/one.inc");
    install_with(&g, &s, &all(&s), &|src, out| {
        assert!(src.ends_with("one.sma") && inc.is_file());
        std::fs::write(out, "XXMA built").map_err(|e| e.to_string())
    })
    .unwrap();
    assert_eq!(text(&g, "addons/amxmodx/plugins/one.amxx").unwrap(), "XXMA built");
    assert!(!g.dir.join("addons/amxmodx/scripting").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unsafe_files_are_left_out() {
    let (root, g) = game("pack-unsafe");
    let z = root.join("downloads/bad.zip");
    zip_of(
        &z,
        &[
            ("cstrike/addons/amxmodx/plugins/ok.amxx", "XXMA ok"),
            ("cstrike/addons/amxmodx/plugins/fake.amxx", "not a plugin"),
            ("cstrike/addons/amxmodx/plugins/gm_people.amxx", "XXMA ours"),
            ("cstrike/addons/amxmodx/modules/hack_amxx.dll", "MZ"),
            ("cstrike/addons/amxmodx/configs/users.ini", "\"me\" \"\" \"abcdefghijklmnopqrstu\" \"ce\""),
            ("cstrike/addons/amxmodx/data/gamemodes/panel_rcon.txt", "x"),
            ("cstrike/server.cfg", "rcon_password x"),
            ("cstrike/models/program.mdl", "MZ program"),
            ("cstrike/models/good.mdl", "IDST"),
        ],
    );
    let s = stage(&g, &z).unwrap();
    assert_eq!(all(&s), ["ok"]);
    assert_eq!(s.modules, ["hack_amxx.dll"]);
    let before = tree(&g);
    install(&g, &s, &all(&s)).unwrap();
    let new: Vec<String> = tree(&g).keys().filter(|p| !before.contains_key(*p)).map(|p| p.strip_prefix(&g.dir).unwrap().to_string_lossy().replace('\\', "/")).collect();
    assert_eq!(new, ["addons/amxmodx/data/gamemodes/my_plugins.json", "addons/amxmodx/data/gamemodes/plugin_packs.json", "addons/amxmodx/plugins/ok.amxx", "models/good.mdl"]);
    for (p, why) in [("fake.amxx", "broken"), ("gm_people.amxx", "reserved"), ("hack_amxx.dll", "program"), ("users.ini", "control"), ("panel_rcon.txt", "control"), ("server.cfg", "control"), ("program.mdl", "program")] {
        assert!(s.left.iter().any(|(l, w)| l.ends_with(p) && *w == why), "{p}: {:?}", s.left);
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn bad_archives_are_refused() {
    let (root, g) = game("pack-refuse");
    let before = tree(&g);
    let z = root.join("downloads/x.zip");
    for files in [
        // out of the download, two that unpack as one, nothing to add
        &[("a.amxx", "XXMA"), ("../../evil.mdl", "x")][..],
        &[("plugins/a.amxx", "XXMA"), ("plugins/A.amxx", "XXMA 2")][..],
        &[("models/a.mdl", "IDST")][..],
        &[][..],
    ] {
        zip_of(&z, files);
        assert!(stage(&g, &z).is_err(), "{files:?}");
        std::fs::remove_file(&z).unwrap();
    }
    std::fs::write(&z, "not a zip").unwrap();
    assert!(stage(&g, &z).is_err());
    // the game's own folder, or one it's in
    assert!(stage(&g, &g.dir).is_err() && stage(&g, &root).is_err());
    // one file too big for its kind
    let big = "x".repeat(MAX_TEXT as usize + 1);
    let d = pack(&root, "big", &[("addons/amxmodx/plugins/a.amxx", "XXMA"), ("addons/amxmodx/configs/a.ini", big.as_str())]);
    let s = stage(&g, &d).unwrap();
    assert!(s.left.iter().any(|(p, w)| p.ends_with("a.ini") && *w == "big"));
    assert_eq!(tree(&g), before);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn too_many_files_stop() {
    let (root, g) = game("pack-many");
    let d = pack(&root, "many", &[("a.amxx", "XXMA")]);
    std::fs::create_dir_all(d.join("n")).unwrap();
    for i in 0..=MAX_FILES {
        std::fs::write(d.join(format!("n/{i}")), "").unwrap();
    }
    assert!(stage(&g, &d).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn links_are_never_followed() {
    let (root, g) = game("pack-links");
    put(&root, "secret/key.txt", "secret");
    let d = pack(&root, "p", &[("addons/amxmodx/plugins/a.amxx", "XXMA"), ("sound/a.wav", "RIFF"), ("models/a.mdl", "IDST")]);
    std::fs::create_dir_all(d.join("addons/amxmodx/configs")).unwrap();
    std::os::unix::fs::symlink(root.join("secret/key.txt"), d.join("addons/amxmodx/configs/key.txt")).unwrap();
    std::os::unix::fs::symlink(root.join("secret"), d.join("maps")).unwrap();
    // and a link in the game isn't written through
    std::fs::create_dir_all(root.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(root.join("elsewhere"), g.dir.join("sound")).unwrap();
    let s = stage(&g, &d).unwrap();
    assert_eq!(s.left.iter().filter(|(_, w)| *w == "link").count(), 2);
    install(&g, &s, &all(&s)).unwrap();
    assert!(!g.dir.join("addons/amxmodx/configs/key.txt").exists() && g.dir.join("models/a.mdl").is_file());
    assert_eq!(std::fs::read_dir(root.join("elsewhere")).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_games_files_are_never_written_over() {
    let (root, g) = game("pack-conflict");
    put(&g.dir, "models/zed/Z.mdl", "the game's"); // (another case is the same file)
    put(&g.dir, "sound/zed/z.wav", "RIFF z");
    let d = pack(&root, "p", FILES);
    let s = stage(&g, &d).unwrap();
    let v = summary(&g, &s).unwrap();
    assert_eq!(v["conflicts"], json!(["models/zed/z.mdl"]));
    assert_eq!(v["same"], 1);
    install(&g, &s, &all(&s)).unwrap();
    assert_eq!(text(&g, "models/zed/Z.mdl").unwrap(), "the game's");
    // neither is the pack's: removing it leaves both
    let id = load(&g.data)[0].id.clone();
    remove(&g, &id).unwrap();
    assert_eq!(text(&g, "models/zed/Z.mdl").unwrap(), "the game's");
    assert_eq!(text(&g, "sound/zed/z.wav").unwrap(), "RIFF z");
    // a file of the game's other folders counts too
    put(&g.hl, "valve/models/zed2.mdl", "valve's");
    let s = stage(&g, &pack(&root, "q", &[("addons/amxmodx/plugins/q.amxx", "XXMA"), ("models/zed2.mdl", "IDST")])).unwrap();
    assert_eq!(summary(&g, &s).unwrap()["conflicts"], json!(["models/zed2.mdl"]));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_name_thats_taken_says_by_what() {
    let (root, g) = game("pack-taken");
    put(&g.dir, "addons/amxmodx/plugins/basebuilder.amxx", "XXMA turbo");
    put(&g.dir, "addons/loner-strike/record.json", r#"{"files": {"addons/amxmodx/plugins/basebuilder.amxx": {"components": ["mode-basebuilder"]}}, "components": {"mode-basebuilder": {}}}"#);
    let d = pack(&root, "bb", &[("addons/amxmodx/plugins/basebuilder.amxx", "XXMA theirs"), ("addons/amxmodx/plugins/admin.amxx", "XXMA x"), ("addons/amxmodx/plugins/free.amxx", "XXMA f")]);
    let s = stage(&g, &d).unwrap();
    let v = summary(&g, &s).unwrap();
    let row = |n: &str| v["plugins"].as_array().unwrap().iter().find(|p| p["name"] == n).unwrap().clone();
    assert_eq!((&row("basebuilder")["can"], &row("admin")["can"], &row("free")["can"]), (&json!(false), &json!(false), &json!(true)));
    let why = row("basebuilder")["reason"].as_str().unwrap().to_lowercase().replace(' ', "");
    assert!(why.contains("basebuilder") && why.contains("inmods"), "{why}");
    let before = tree(&g);
    assert!(install(&g, &s, &all(&s)).is_err());
    assert_eq!(tree(&g), before);
    install(&g, &s, &["free".into()]).unwrap();
    assert_eq!(text(&g, "addons/amxmodx/plugins/basebuilder.amxx").unwrap(), "XXMA turbo");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_failure_leaves_nothing_behind() {
    let (root, g) = game("pack-fail");
    put(&g.dir, "addons/amxmodx/data/gamemodes/my_plugins.json", "[\"mine\"]");
    // a file where the pack needs a folder: the last file can't be written
    put(&g.dir, "sound", "in the way");
    let before = tree(&g);
    let s = stage(&g, &pack(&root, "p", FILES)).unwrap();
    assert!(install(&g, &s, &all(&s)).is_err());
    assert_eq!(tree(&g), before);
    assert!(!g.dir.join("models").exists(), "folders it made go too");
    // a newer version that fails: the old one is as it was
    std::fs::remove_file(g.dir.join("sound")).unwrap();
    add(&g, &pack(&root, "p", FILES));
    put(&g.dir, "sprites", "in the way");
    let before = tree(&g);
    let d = pack(&root, "p2", &[("addons/amxmodx/plugins/zed.amxx", "XXMA zed 2"), ("models/zed/z.mdl", "IDST z2"), ("sprites/z.spr", "IDSP")]);
    let s = stage(&g, &d).unwrap();
    assert!(install(&g, &s, &all(&s)).is_err());
    assert_eq!(tree(&g), before);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_newer_version() {
    let (root, g) = game("pack-update");
    add(&g, &pack(&root, "Zed 1.0", FILES));
    let id = load(&g.data)[0].id.clone();
    put(&g.dir, "addons/amxmodx/configs/zed.cfg", "zed_on 0 // mine");
    let mut mine = crate::plugins::load(&g);
    mine.push("after".into());
    crate::plugins::save(&g, &mine).unwrap();
    // alpha and the sound are gone, the model and zed are new, and so is the config
    let d = pack(
        &root,
        "Zed 2.0",
        &[
            ("addons/amxmodx/plugins/zed.amxx", "XXMA zed 2"),
            ("addons/amxmodx/plugins/beta.amxx", "XXMA beta"),
            ("addons/amxmodx/configs/zed.cfg", "zed_on 2"),
            ("models/zed/z.mdl", "IDST z2"),
        ],
    );
    let s = stage(&g, &d).unwrap();
    let v = summary(&g, &s).unwrap();
    assert_eq!((&v["updates"], &v["changed"]), (&json!("Zed 1.0"), &json!(["addons/amxmodx/configs/zed.cfg"])));
    install(&g, &s, &["zed".into(), "beta".into()]).unwrap();
    let packs = load(&g.data);
    assert_eq!((packs.len(), packs[0].id.as_str(), packs[0].name.as_str()), (1, id.as_str(), "Zed 2.0"));
    assert_eq!(text(&g, "models/zed/z.mdl").unwrap(), "IDST z2");
    assert_eq!(text(&g, "addons/amxmodx/plugins/zed.amxx").unwrap(), "XXMA zed 2");
    assert_eq!(text(&g, "addons/amxmodx/configs/zed.cfg").unwrap(), "zed_on 0 // mine");
    assert!(!g.dir.join("addons/amxmodx/plugins/alpha.amxx").exists() && !g.dir.join("sound/zed").exists());
    // in the place the old ones had
    assert_eq!(crate::plugins::load(&g), ["zed", "beta", "after"]);
    // removing it keeps the config they changed
    assert_eq!(remove(&g, &id).unwrap(), ["addons/amxmodx/configs/zed.cfg"]);
    assert!(g.dir.join("addons/amxmodx/configs/zed.cfg").is_file() && !g.dir.join("models/zed").exists());
    assert_eq!(crate::plugins::load(&g), ["after"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn files_two_packs_share() {
    let (root, g) = game("pack-share");
    add(&g, &pack(&root, "one", &[("addons/amxmodx/plugins/one.amxx", "XXMA 1"), ("models/s.mdl", "IDST s")]));
    add(&g, &pack(&root, "two", &[("addons/amxmodx/plugins/two.amxx", "XXMA 2"), ("models/s.mdl", "IDST s")]));
    let ids: Vec<String> = load(&g.data).into_iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 2);
    remove(&g, &ids[0]).unwrap();
    assert!(g.dir.join("models/s.mdl").is_file(), "the other pack uses it");
    remove(&g, &ids[1]).unwrap();
    assert!(!g.dir.join("models/s.mdl").exists());
    // a plugin both have is only added once
    add(&g, &pack(&root, "a", &[("addons/amxmodx/plugins/a.amxx", "XXMA a")]));
    add(&g, &pack(&root, "b", &[("addons/amxmodx/plugins/b.amxx", "XXMA b")]));
    let s = stage(&g, &pack(&root, "ab", &[("addons/amxmodx/plugins/a.amxx", "XXMA a2"), ("addons/amxmodx/plugins/b.amxx", "XXMA b2")])).unwrap();
    assert!(install(&g, &s, &all(&s)).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_mode_that_took_a_file_over_keeps_it() {
    let (root, g) = game("pack-mode");
    add(&g, &pack(&root, "p", FILES));
    put(&g.dir, "addons/loner-strike/record.json", r#"{"files": {"models/zed/z.mdl": {"components": ["mode-x"]}}, "components": {}}"#);
    let id = load(&g.data)[0].id.clone();
    assert_eq!(remove(&g, &id).unwrap(), ["models/zed/z.mdl"]);
    assert!(g.dir.join("models/zed/z.mdl").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

/// A list from before packs, and single plugins, work as they always did.
#[test]
fn lists_from_before_packs() {
    let (root, g) = game("pack-old");
    put(&g.dir, "addons/amxmodx/data/gamemodes/my_plugins.json", "[\"old\"]");
    put(&g.dir, "addons/amxmodx/plugins/old.amxx", "XXMA old");
    assert_eq!(crate::plugins::load(&g), ["old"]);
    let single = root.join("downloads/solo.amxx");
    put(&root, "downloads/solo.amxx", "anything");
    assert_eq!(crate::plugins::add(&g, &single).unwrap(), "solo");
    add(&g, &pack(&root, "p", FILES));
    assert_eq!(crate::plugins::load(&g), ["old", "solo", "alpha", "zed"]);
    // the list is still plain names (an older Loner-Strike reads it)
    assert!(serde_json::from_str::<Vec<String>>(&text(&g, "addons/amxmodx/data/gamemodes/my_plugins.json").unwrap()).is_ok());
    // a pack with a plugin added alone: that one stays the person's
    let s = stage(&g, &pack(&root, "q", &[("addons/amxmodx/plugins/solo.amxx", "XXMA other"), ("addons/amxmodx/plugins/q.amxx", "XXMA q")])).unwrap();
    let v = summary(&g, &s).unwrap();
    assert_eq!(v["plugins"][1]["can"], false);
    crate::plugins::remove(&g, "old").unwrap();
    crate::plugins::remove(&g, "solo").unwrap();
    assert_eq!(crate::plugins::load(&g), ["alpha", "zed"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// The list of packs is checked as it's read: it can't delete a file a pack couldn't have
/// installed, or one that isn't as the pack left it.
#[test]
fn a_made_up_list_deletes_nothing() {
    let (root, g) = game("pack-forged");
    put(&g.dir, "server.cfg", "x");
    put(&g.dir, "models/game.mdl", "the game's");
    put(&root, "Half-Life/valve/v.mdl", "x");
    let x = format!("{:x}", Sha256::digest(b"x"));
    let list = json!([{"id": "0", "name": "x", "plugins": ["../admin", "admin"], "files": {"server.cfg": x, "../valve/v.mdl": x, "models/game.mdl": x}}]);
    put(&g.dir, "addons/amxmodx/data/gamemodes/plugin_packs.json", &list.to_string());
    remove(&g, "0").unwrap();
    assert!(g.dir.join("server.cfg").is_file() && g.dir.join("models/game.mdl").is_file() && g.hl.join("valve/v.mdl").is_file());
    // one a backup claims, that the restore didn't bring, isn't the pack's
    put(&g.dir, "models/a.mdl", "x");
    let list = json!([{"id": "0", "name": "x", "files": {"models/a.mdl": x, "models/b.mdl": x}}]);
    put(&g.dir, "addons/amxmodx/data/gamemodes/plugin_packs.json", &list.to_string());
    trust_only(&g.data, &["models/b.mdl".to_string()].into_iter().collect()).unwrap();
    remove(&g, "0").unwrap();
    assert!(g.dir.join("models/a.mdl").is_file());
    // a list that can't be read isn't written over
    put(&g.dir, "addons/amxmodx/data/gamemodes/plugin_packs.json", "{oops");
    let s = stage(&g, &pack(&root, "p", FILES)).unwrap();
    assert!(install(&g, &s, &all(&s)).is_err());
    assert_eq!(text(&g, "addons/amxmodx/data/gamemodes/plugin_packs.json").unwrap(), "{oops");
    let _ = std::fs::remove_dir_all(&root);
}

/// Installing only ever takes what was picked, for the game it was picked for.
#[test]
fn only_the_pack_on_screen() {
    let (root, g) = game("pack-token");
    let v = offer(&g, &pack(&root, "p", FILES)).unwrap();
    let token = v["token"].as_str().unwrap().to_string();
    let chosen = vec!["zed".to_string()];
    assert!(accept(&g, "", &chosen).is_err() && accept(&g, "0", &chosen).is_err());
    let (other_root, other) = game("pack-token2");
    assert!(accept(&other, &token, &chosen).is_err());
    // a failed try can be tried again; once it's in, it's done
    assert!(accept(&g, &token, &[]).is_err());
    accept(&g, &token, &chosen).unwrap();
    assert!(accept(&g, &token, &chosen).is_err());
    let token = offer(&g, &pack(&root, "p", FILES)).unwrap()["token"].as_str().unwrap().to_string();
    cancel(&token);
    assert!(accept(&g, &token, &chosen).is_err());
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&other_root);
}

/// R-055: a pack picked while another installs doesn't clear away the folder that install is
/// reading; once the install is done, leavings are cleared as before.
#[test]
fn a_pack_picked_during_an_install_leaves_its_folder() {
    let (root, g) = game("pack-installing");
    let first = stage(&g, &pack(&root, "p1", FILES)).unwrap();
    let installing = Installing::new(&first.dir);
    let second = stage(&g, &pack(&root, "p2", FILES)).unwrap();
    assert!(first.dir.is_dir(), "the folder being installed from stays");
    assert!(second.dir.is_dir());
    drop(installing);
    let _third = stage(&g, &pack(&root, "p3", FILES)).unwrap();
    assert!(!first.dir.exists() && !second.dir.exists(), "leavings nobody holds are cleared");
    assert!(INSTALLING.lock().unwrap().iter().all(|d| *d != first.dir));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn names_are_shown_plain() {
    assert_eq!(shown("a\u{202e}b\nc\u{0}"), "abc");
    assert_eq!(shown(&"x".repeat(500)).len(), 160);
    assert_eq!(pack_name(Path::new("/x/My pack 1.2.zip"), true), "My pack 1.2");
}

/// The app closed (or killed) in the middle of adding a pack: what it changed is put back from the
/// journal before the next change to packs, and a finished one leaves nothing to put back
#[test]
fn a_change_cut_off_is_put_back() {
    let (root, g) = game("cutoff");
    let before = tree(&g);
    let src = root.join("new.amxx");
    std::fs::write(&src, "XXMA new").unwrap();
    {
        let mut txn = Txn::new(crate::sys::make_temp_dir(&packs_dir(&g), "undo-").unwrap()).unwrap();
        txn.create(&src, &g.dir.join("addons/amxmodx/plugins/sub/new.amxx")).unwrap();
        txn.replace(&src, &g.dir.join("addons/amxmodx/configs/plugins.ini")).unwrap();
        // (killed here: nothing put back by the program itself)
        std::mem::forget(txn);
    }
    assert_ne!(tree(&g), before);
    assert_eq!(recover(&g), 1);
    assert_eq!(tree(&g), before, "as it was");
    assert!(!g.dir.join("addons/amxmodx/plugins/sub").exists(), "the folder it made went too");
    assert_eq!(recover(&g), 0, "once");
    // a finished change stands
    let mut txn = Txn::new(crate::sys::make_temp_dir(&packs_dir(&g), "undo-").unwrap()).unwrap();
    txn.replace(&src, &g.dir.join("addons/amxmodx/configs/plugins.ini")).unwrap();
    txn.done();
    assert_eq!(recover(&g), 0);
    assert_eq!(text(&g, "addons/amxmodx/configs/plugins.ini").as_deref(), Some("XXMA new"));
    let _ = std::fs::remove_dir_all(&root);
}
