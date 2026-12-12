use super::*;
use std::io::Read;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ls-export-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put(dir: &Path, rel: &str, body: &[u8]) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, body).unwrap();
}

/// A player's game with Loner-Strike's runtime built, a custom weapon (the launcher example,
/// own model and sound), a class (the scout example) and a custom creature type.
fn game(name: &str) -> PathBuf {
    let root = tmp(name);
    let g = root.join("cstrike");
    for r in RUNTIME {
        put(&g, &format!("addons/amxmodx/plugins/{r}.amxx"), b"AMXX");
        put(&g, &format!("addons/amxmodx/scripting/{r}.sma"), b"// source");
    }
    for inc in ["loner.inc", "ls_fx.inc", "ls_lang.inc", "amxmodx.inc"] {
        put(&g, &format!("addons/amxmodx/scripting/include/{inc}"), b"// inc");
    }
    put(&g, "addons/amxmodx/data/lang/loner_en.txt", b"[en]\nX = x\n");
    put(&g, "addons/amxmodx/data/lang/loner_de.txt", b"[de]\nX = x\n");
    put(&g, "addons/amxmodx/data/lang/admin.txt", b"[en]\n");
    let mut w = super::super::weapons::templates().into_iter().find(|w| w.name == "launcher").unwrap();
    w.name = "plasma".into();
    w.display = "Plasma".into();
    w.model_v = "models/lsw/v_plasma.mdl".into();
    w.snd_fire = "lsw/plasma.wav".into();
    put(&g, super::super::weapons::FILE_REL, super::super::weapons::write("", &[w.clone()]).as_bytes());
    put(&g, "models/lsw/v_plasma.mdl", b"IDST");
    put(&g, "sound/lsw/plasma.wav", b"RIFF");
    put(&g, "sprites/weapon_lsw_plasma.txt", super::super::weapons::hud_txt(&w, None).as_bytes());
    let c = super::super::classes::templates().into_iter().find(|c| c.name == "scout").unwrap();
    put(&g, super::super::classes::FILE_REL, super::super::classes::write("", &[c]).as_bytes());
    put(&g, super::super::creatures::FILE_REL, b"[runner2]\nbase = zombie\nname = Runner\nmodel = models/lsc/runner2.mdl\n");
    put(&g, "models/lsc/runner2.mdl", b"IDST");
    root
}

fn src<'a>(g: &'a Path, graphs: &'a Path, work: &'a Path) -> Source<'a> {
    Source { game: g, game_name: "cstrike", graphs, compiler: None, work }
}

fn zip_names(p: &Path) -> Vec<String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(p).unwrap()).unwrap();
    (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect()
}

fn zip_text(p: &Path, name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::fs::File::open(p).unwrap()).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

#[test]
fn a_weapon_with_its_files_runtime_and_lists() {
    let root = game("weapon");
    let (g, work, out) = (root.join("cstrike"), root.join("work"), root.join("out"));
    let s = src(&g, &root, &work);
    let (st, p) = stage(&s, "weapon", "plasma").unwrap();
    assert!(p.blockers.is_empty(), "{:?}", p.blockers);
    assert_eq!(p.runtime, vec!["gm_customweapons"]);
    assert_eq!(p.weapons, vec!["plasma"]);
    assert!(p.files.contains(&"models/lsw/v_plasma.mdl".to_string()) && p.files.contains(&"sound/lsw/plasma.wav".to_string()) && p.files.contains(&"sprites/weapon_lsw_plasma.txt".to_string()), "{:?}", p.files);
    assert!(p.fastdl.contains(&"models/lsw/v_plasma.mdl".to_string()));
    for m in [super::super::weapons::FILE_REL, "addons/amxmodx/configs/gamemodes/classic.weapons.ini", RUNTIME_INI] {
        assert!(p.merge.contains(&m.to_string()), "{m}: {:?}", p.merge);
    }
    assert!(p.lang.contains(&"addons/amxmodx/data/lang/loner_de.txt".to_string()) && !p.lang.iter().any(|l| l.ends_with("admin.txt")));
    assert!(p.configs.contains(&"addons/amxmodx/configs/plugins-lsx-plasma.ini".to_string()));
    assert!(p.plugins.contains(&"lsx_plasma.amxx".to_string()) && p.plugins.contains(&"gm_customweapons.amxx".to_string()));
    // (the default mode offers it, as a block)
    let offer = std::fs::read_to_string(st.game.join("addons/amxmodx/configs/gamemodes/classic.weapons.ini")).unwrap();
    assert_eq!(offer, "; >>> from export.plasma\nplasma - - buy\n; <<< end export.plasma\n");
    // (the weapon goes as its own block, named for the export)
    let ini = std::fs::read_to_string(st.game.join(super::super::weapons::FILE_REL)).unwrap();
    assert!(ini.contains("; >>> from export.plasma") && ini.contains("[plasma]"), "{ini}");
    // only our includes, never AMX Mod X's
    assert!(st.game.join("addons/amxmodx/scripting/include/loner.inc").is_file() && !st.game.join("addons/amxmodx/scripting/include/amxmodx.inc").exists());
    write_zip(&st, &p, "cstrike", &out).unwrap();
    let z = out.join("plasma-weapon-standalone.zip");
    let names = zip_names(&z);
    let top = "plasma-weapon-standalone";
    for n in ["README.txt", "install.sh", "install.bat", "install.ps1", "fastdl.txt", "plasma.res", "loner-strike-export.json", "cstrike/models/lsw/v_plasma.mdl", "merge/cstrike/addons/amxmodx/configs/gamemodes/weapons.ini", "cstrike/addons/amxmodx/plugins/gm_customweapons.amxx", "cstrike/addons/amxmodx/scripting/lsx_plasma.sma"] {
        assert!(names.contains(&format!("{top}/{n}")), "{n}: {names:?}");
    }
    // the shared lists are never in the copied folder
    assert!(!names.iter().any(|n| n.starts_with(&format!("{top}/cstrike/")) && n.ends_with("gamemodes/weapons.ini")));
    let readme = zip_text(&z, &format!("{top}/README.txt"));
    assert!(readme.contains("install.sh") && readme.contains("install.bat") && readme.contains("lsw_buy plasma") && readme.contains("AMX Mod X 1.9 or 1.10"), "{readme}");
    assert!(readme.contains("\r\n") && !readme.replace("\r\n", "").contains('\n'));
    let sh = zip_text(&z, &format!("{top}/install.sh"));
    assert!(sh.starts_with("#!/bin/sh") && !sh.contains('\r') && sh.contains("cstrike"));
    drop(st);
    assert!(std::fs::read_dir(&work).map(|d| d.count()).unwrap_or(0) == 0, "the work folder is cleaned up");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_class_brings_its_runtime_and_the_default_modes_list() {
    let root = game("class");
    let (g, work) = (root.join("cstrike"), root.join("work"));
    let (st, p) = stage(&src(&g, &root, &work), "class", "scout").unwrap();
    assert!(p.runtime.contains(&"gm_classes".to_string()), "{:?}", p.runtime);
    assert_eq!(p.classes, vec!["scout"]);
    let list = std::fs::read_to_string(st.game.join("addons/amxmodx/configs/gamemodes/classic.classes.ini")).unwrap();
    assert!(list.contains("; >>> from export.scout") && list.contains("scout any") && list.contains("pick"), "{list}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_creature_needs_the_brain_and_spawns_by_command() {
    let root = game("creature");
    let (g, work) = (root.join("cstrike"), root.join("work"));
    let (st, p) = stage(&src(&g, &root, &work), "creature", "runner2").unwrap();
    assert!(p.blockers.is_empty(), "{:?}", p.blockers);
    assert!(p.files.contains(&"models/lsc/runner2.mdl".to_string()));
    assert_eq!(p.title, "Runner");
    let brain = p.needs.iter().find(|n| n.what.contains("ReGameDLL")).unwrap();
    assert_eq!(brain.level, "required");
    assert!(p.merge.contains(&super::super::creatures::FILE_REL.to_string()));
    let helper = std::fs::read_to_string(st.game.join("addons/amxmodx/scripting/lsx_runner2.sma")).unwrap();
    assert!(helper.contains("lsx_spawn") && helper.contains("\"runner2\"") && helper.contains("ls_creature_precache") && helper.contains(BRAIN_URL));
    // a built-in type: nothing to carry but the brain and the helper
    let (_, b) = stage(&src(&g, &root, &work), "creature", "zombie").unwrap();
    assert!(b.blockers.is_empty() && b.files.is_empty() && b.creatures == vec!["zombie"]);
    assert!(stage(&src(&g, &root, &work), "creature", "nope").is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn missing_files_and_runtime_stop_it() {
    let root = game("missing");
    let (g, work) = (root.join("cstrike"), root.join("work"));
    std::fs::remove_file(g.join("sound/lsw/plasma.wav")).unwrap();
    std::fs::remove_file(g.join("addons/amxmodx/plugins/gm_customweapons.amxx")).unwrap();
    let (_, p) = stage(&src(&g, &root, &work), "weapon", "plasma").unwrap();
    assert!(p.blockers.iter().any(|b| b.contains("sound/lsw/plasma.wav")), "{:?}", p.blockers);
    assert!(p.blockers.iter().any(|b| b.contains("gm_customweapons.amxx")), "{:?}", p.blockers);
    // (and an export without a compiler is refused before anything is made)
    assert!(export(&src(&g, &root, &work), "weapon", "plasma", &root.join("out")).is_err());
    assert!(!root.join("out").exists());
    // hostile names
    for bad in ["../x", "a/b", "", "A", "x\\y"] {
        assert!(stage(&src(&g, &root, &work), "weapon", bad).is_err(), "{bad}");
    }
    assert!(stage(&src(&g, &root, &work), "map", "plasma").is_err());
    for bad in ["../x.mdl", "/etc/passwd", "C:/x", "a/../../b", "a\\b", "", "a//b"] {
        assert!(inside(&g, bad).is_none(), "{bad}");
    }
    assert!(inside(&g, "addons/amxmodx/plugins/gm_classes.amxx").is_some());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_mode_with_components_settings_and_translations() {
    let root = game("mode");
    let (g, work) = (root.join("cstrike"), root.join("work"));
    let graph = json!({
        "schema": "loner-strike/graph", "version": 3,
        "mode": {"id": "hill", "name": "The Hill", "description": "", "settings": [{"cvar": "mp_roundtime", "value": 3}]},
        "nodes": [
            {"id": "e", "type": "event.round_started", "pos": {"x": 0, "y": 0}, "params": {}},
            {"id": "c", "type": "msg.chat", "pos": {"x": 0, "y": 0}, "params": {"text": "Take the hill!"}},
            {"id": "p", "type": "comp.create", "pos": {"x": 0, "y": 0}, "params": {"kind": "ls_capture_point"}}
        ],
        "edges": [
            {"id": "w1", "from": {"node": "e", "pin": "then"}, "to": {"node": "c", "pin": "exec"}},
            {"id": "w2", "from": {"node": "c", "pin": "then"}, "to": {"node": "p", "pin": "exec"}}
        ],
        "weapons": [{"weapon": "plasma", "price": 1000, "team": null, "give": "buy"}],
        "translations": {"de": {"Take the hill!": "Nehmt den Hügel!"}, "ru": {"Take the hill!": "Захватите холм!"}}
    });
    put(&root, "hill.graph.json", graph.to_string().as_bytes());
    let (st, p) = stage(&src(&g, &root, &work), "mode", "hill").unwrap();
    assert!(p.blockers.is_empty(), "{:?}", p.blockers);
    assert!(p.runtime.contains(&"gm_components".to_string()) && p.runtime.contains(&"gm_customweapons".to_string()), "{:?}", p.runtime);
    assert_eq!(p.languages, vec!["de", "ru"]);
    assert!(p.lang.contains(&"addons/amxmodx/data/lang/studio_hill.txt".to_string()), "{:?}", p.lang);
    let dict = std::fs::read_to_string(st.game.join("addons/amxmodx/data/lang/studio_hill.txt")).unwrap();
    assert!(dict.contains("[de]") && dict.contains("Nehmt den Hügel!") && dict.contains("[ru]") && dict.contains("[en]"));
    let cfg = std::fs::read_to_string(st.game.join("addons/amxmodx/configs/lsx/hill.cfg")).unwrap();
    assert!(cfg.contains("mp_roundtime \"3\""), "{cfg}");
    let list = std::fs::read_to_string(st.game.join("addons/amxmodx/configs/plugins-lsx-hill.ini")).unwrap();
    assert!(list.contains("studio_hill.amxx") && list.contains("lsx_hill.amxx"));
    let offers = std::fs::read_to_string(st.game.join("addons/amxmodx/configs/gamemodes/hill.weapons.ini")).unwrap();
    assert!(offers.contains("plasma 1000"));
    assert_eq!(std::fs::read_to_string(st.game.join("addons/amxmodx/data/gamemodes/current.txt")).unwrap(), "hill\n");
    // the plugin: standalone (its own settings file), its dictionary, each player in their language
    let sma = std::fs::read_to_string(st.game.join("addons/amxmodx/scripting/studio_hill.sma")).unwrap();
    assert!(sma.contains("exec addons/amxmodx/configs/lsx/%s.cfg") && sma.contains("register_dictionary(\"studio_hill.txt\")") && sma.contains("lsg_tr(lsgP"), "{sma}");
    assert!(st.game.join("addons/amxmodx/scripting/include/ls_components.inc").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

/// The plugin a mode installs in the player's game is as it was (no standalone settings file),
/// and a graph without translations has no dictionary code at all.
#[test]
fn standalone_only_changes_the_export() {
    let g = super::super::studio::graph::parse(&json!({
        "schema": "loner-strike/graph", "version": 3, "mode": {"id": "plain", "name": "Plain", "description": ""},
        "nodes": [{"id": "e", "type": "event.round_started", "pos": {"x": 0, "y": 0}, "params": {}}, {"id": "c", "type": "msg.chat", "pos": {"x": 0, "y": 0}, "params": {"text": "Hi"}}],
        "edges": [{"id": "w1", "from": {"node": "e", "pin": "then"}, "to": {"node": "c", "pin": "exec"}}]
    }).to_string()).unwrap();
    let local = super::super::studio::gen::generate(&g, false).source;
    let alone = super::super::studio::gen::generate_with(&g, false, true).source;
    assert!(!local.contains("configs/lsx/") && alone.contains("configs/lsx/"));
    assert!(!local.contains("lsg_tr(") && !local.contains("register_dictionary"));
    assert!(!local.contains("public plugin_cfg()") && alone.contains("public plugin_cfg()"));
}

/// Exports the Studios' examples from a real game folder, compiled with its amxxpc, for the
/// clean-server check (HANDOVER-studio-export.md): `LS_EXPORT_GAME=<game folder>
/// LS_EXPORT_GRAPHS=<graphs> LS_EXPORT_OUT=<folder> LS_EXPORT_ITEMS="mode:x weapon:y class:z creature:w"
/// cargo test standalone_export_real -- --ignored --nocapture`
#[test]
#[ignore]
fn standalone_export_real() {
    let game = PathBuf::from(std::env::var("LS_EXPORT_GAME").unwrap());
    let graphs = PathBuf::from(std::env::var("LS_EXPORT_GRAPHS").unwrap());
    let out = PathBuf::from(std::env::var("LS_EXPORT_OUT").unwrap());
    let work = out.join("work");
    let kind = if cfg!(target_os = "linux") { "linux" } else { "windows" };
    let install = crate::steam::Install { hl: game.parent().unwrap().to_path_buf(), kind: kind.into(), bottle: None, games: vec![], dedicated: false };
    let name = game.file_name().unwrap().to_string_lossy().to_string();
    for item in std::env::var("LS_EXPORT_ITEMS").unwrap().split_whitespace() {
        let (k, n) = item.split_once(':').unwrap();
        let s = Source { game: &game, game_name: &name, graphs: &graphs, compiler: Some(&install), work: &work };
        match export(&s, k, n, &out) {
            Ok(p) => println!("EXPORTED {item}: {}\n{}", p.file, serde_json::to_string_pretty(&p).unwrap()),
            Err(e) => panic!("{item}: {e}"),
        }
    }
}

/// Puts the Studios' examples into a game folder (as the Studios save them) for
/// `standalone_export_real`: the Plasma launcher weapon (launcher, with its own fire sound), the
/// Scout class, a creature type made from the built-in runner (its own model), King of the Hill
/// with German and Russian text, and a small language test mode (lsx_langtest).
/// `LS_EXPORT_GAME=<game folder> LS_EXPORT_GRAPHS=<graphs> cargo test standalone_fixture -- --ignored`
#[test]
#[ignore]
fn standalone_fixture() {
    let g = PathBuf::from(std::env::var("LS_EXPORT_GAME").unwrap());
    let graphs = PathBuf::from(std::env::var("LS_EXPORT_GRAPHS").unwrap());
    std::fs::create_dir_all(&graphs).unwrap();
    let mut w = super::super::weapons::templates().into_iter().find(|w| w.name == "launcher").unwrap();
    w.snd_fire = "lsw/launcher_fire.wav".into();
    assert!(g.join("sound/lsw/launcher_fire.wav").is_file(), "the fixture's fire sound");
    put(&g, super::super::weapons::FILE_REL, super::super::weapons::write("", &[w.clone()]).as_bytes());
    put(&g, "sprites/weapon_lsw_launcher.txt", super::super::weapons::hud_txt(&w, None).as_bytes());
    let c = super::super::classes::templates().into_iter().find(|c| c.name == "scout").unwrap();
    put(&g, super::super::classes::FILE_REL, super::super::classes::write("", &[c]).as_bytes());
    assert!(g.join("models/lsc/runner_x.mdl").is_file(), "the fixture's creature model");
    put(&g, super::super::creatures::FILE_REL, b"[runner_x]\nbase = runner\nname = Runner X\nmodel = models/lsc/runner_x.mdl\nhp = 80\n");
    // King of the Hill (the Studio's example), its texts in German and Russian
    let mut koth: Value = serde_json::from_str(include_str!("../../../../ui/src/views/tools/studio/templates/king-of-the-hill.graph.json")).unwrap();
    koth["translations"] = json!({
        "de": {"This map has no hill. Add a Hill marker in the map editor.": "Diese Karte hat keinen Hügel. Setz im Karteneditor einen Hügel-Marker.", "The hill has a new king!": "Der Hügel hat einen neuen König!", "King of the Hill! The round is won.": "König des Hügels! Die Runde ist gewonnen."},
        "ru": {"This map has no hill. Add a Hill marker in the map editor.": "На этой карте нет холма. Поставь маркер холма в редакторе карт.", "The hill has a new king!": "У холма новый король!"}
    });
    put(&graphs, "king_of_the_hill.graph.json", serde_json::to_string_pretty(&koth).unwrap().as_bytes());
    // the language test: team chat each round, the T line in German and Russian, the CT line only in German
    let lt = json!({
        "schema": "loner-strike/graph", "version": 3,
        "mode": {"id": "lsx_langtest", "name": "Language test", "description": "Team chat in each player's language"},
        "nodes": [
            {"id": "e", "type": "event.round_started", "pos": {"x": 0, "y": 0}, "params": {}},
            {"id": "t", "type": "msg.team_chat", "pos": {"x": 300, "y": 0}, "params": {"team": "t", "text": "Hold the bombsite"}},
            {"id": "c", "type": "msg.team_chat", "pos": {"x": 600, "y": 0}, "params": {"team": "ct", "text": "Retake the bombsite"}},
            {"id": "a", "type": "msg.chat", "pos": {"x": 900, "y": 0}, "params": {"text": "Round on"}},
            {"id": "f", "type": "flow.for_each_player", "pos": {"x": 1200, "y": 0}, "params": {"which": "all"}},
            {"id": "k", "type": "player.kick", "pos": {"x": 1500, "y": 0}, "params": {"reason": "Language check"}}
        ],
        "edges": [
            {"id": "w1", "from": {"node": "e", "pin": "then"}, "to": {"node": "t", "pin": "exec"}},
            {"id": "w2", "from": {"node": "t", "pin": "then"}, "to": {"node": "c", "pin": "exec"}},
            {"id": "w3", "from": {"node": "c", "pin": "then"}, "to": {"node": "a", "pin": "exec"}},
            {"id": "w4", "from": {"node": "a", "pin": "then"}, "to": {"node": "f", "pin": "exec"}},
            {"id": "w5", "from": {"node": "f", "pin": "each"}, "to": {"node": "k", "pin": "exec"}},
            {"id": "w6", "from": {"node": "f", "pin": "player"}, "to": {"node": "k", "pin": "player"}}
        ],
        "translations": {"de": {"Hold the bombsite": "Haltet den Bombenplatz", "Retake the bombsite": "Holt den Bombenplatz zurück", "Round on": "Runde läuft", "Language check": "Sprachprüfung"}, "ru": {"Hold the bombsite": "Держите точку", "Round on": "Раунд пошёл", "Language check": "Проверка языка"}}
    });
    put(&graphs, "lsx_langtest.graph.json", serde_json::to_string_pretty(&lt).unwrap().as_bytes());
    println!("fixture in {} and {}", g.display(), graphs.display());
}
