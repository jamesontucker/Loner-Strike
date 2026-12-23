//! Setup tests on throwaway game folders.
//!
//! The full install (downloads + compiling with CrossOver's wine) is ignored by
//! default; run it with a scratch Half-Life folder:
//!   LS_SETUP_TEST_HL=/path/to/fake/Half-Life cargo test setup_end_to_end -- --ignored --nocapture

use super::*;
use std::collections::BTreeMap;

fn snapshot(root: &Path) -> BTreeMap<String, String> {
    crate::archive::walk(root)
        .into_iter()
        .map(|p| (p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), fetch::sha256(&p).unwrap()))
        .collect()
}

fn fake_game(root: &Path, game: &str) {
    let g = root.join(game);
    std::fs::create_dir_all(g.join("dlls")).unwrap();
    std::fs::write(g.join("liblist.gam"), "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n").unwrap();
    std::fs::write(g.join("config.cfg"), "bind \"w\" \"+forward\"\r\nname \"Player\"\r\n").unwrap();
    std::fs::write(g.join(crate::gamebin::MP), b"MZ original server code").unwrap();
    if game == "czero" {
        std::fs::write(g.join("BotProfile.db"), "Default\r\n\tSkill = 50\r\n\tAggression = 50\r\nEnd\r\n\r\nTemplate Expert\r\n\tSkill = 90\r\n\tReactionTime = 0.3\r\nEnd\r\n").unwrap();
    }
}

fn install_at(hl: &Path) -> Install {
    let games = GAMES.iter().map(|(g, _)| g.to_string()).filter(|g| hl.join(g).join("liblist.gam").is_file()).collect();
    if crate::gamebin::LINUX {
        return Install { hl: hl.to_path_buf(), kind: "linux".into(), bottle: None, games, dedicated: false };
    }
    Install { hl: hl.to_path_buf(), kind: "crossover".into(), bottle: Some("Steam".into()), games, dedicated: false }
}

/// The parts that need no downloads: core settings, bot styles, keys, liblist;
/// then a full uninstall gives back exactly the original files.
#[test]
fn core_parts_install_and_undo() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "setup-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    fake_game(&hl, "czero");
    // (a person's own Tactics for a map the app has a mode book for)
    std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
    std::fs::write(hl.join("cstrike/maps/hns_2k12.lsp"), "lsp 1\nplan seekers modes=hns name=Mine\ngroup 1\nstop 1 2 3\n").unwrap();
    let before = snapshot(&hl);
    let install = install_at(&hl);
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    for g in ["cstrike", "czero"] {
        let mut rec = Record::open(&hl.join(g));
        rec.begin("foundation");
        foundation::liblist(&mut rec).unwrap();
        rec.done("foundation", json!(1)).unwrap();
        rec.begin("core");
        let modes: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
        let addons: BTreeSet<String> = ["quakesounds".to_string()].into();
        core::configs(&mut rec, &ctx, &modes, &addons).unwrap();
        // (the Game Mode Menu's data folder is Loner-Strike's as a whole: record.rs OWNED)
        assert!(rec.owned().contains(&GAMEMODES_DATA.to_string()));
        core::bot_styles(&mut rec, &ctx, g).unwrap();
        core::binds(&mut rec).unwrap();
        rec.done("core", json!(1)).unwrap();

        let dir = hl.join(g);
        let lib = std::fs::read_to_string(dir.join("liblist.gam")).unwrap();
        assert!(lib.contains(&format!("{} \"{}\"", crate::gamebin::LIBLIST_KEY, crate::gamebin::METAMOD_LIBLIST)));
        let cfg = std::fs::read_to_string(dir.join("config.cfg")).unwrap();
        assert!(cfg.ends_with("bind \"F3\" \"gamemenu\"\r\nbind \"F4\" \"gamequick\"\r\n"), "{cfg:?}");
        let modes_ini = std::fs::read_to_string(dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap();
        assert!(modes_ini.contains("classic") && !modes_ini.contains("\nzombie "));
        assert!(!dir.join("addons/amxmodx/configs/gamemodes/zombie.cfg").exists());
        assert!(!dir.join("addons/amxmodx/configs/gamemodes/addons/dice.ini").exists());
        assert!(dir.join("BotProfile_Gods.db").is_file());
        assert!(dir.join("BotProfile_Pub_Solo.db").is_file() && dir.join("BotProfile_Pub_Hold.db").is_file());
        assert!(dir.join("addons/amxmodx/configs/gamemodes/botplay.ini").is_file());
        // CS 1.6 gets Loner-Strike's own bot profile; CZ keeps its own
        let bp = std::fs::read_to_string(dir.join("BotProfile.db")).unwrap();
        assert_eq!(g == "cstrike", bp.starts_with("// BotProfile.db written by Loner-Strike"));
        // and its bot phrases (place names, chatter) on every platform, Linux too (B13)
        assert_eq!(g == "cstrike", dir.join("BotChatter.db").is_file());
        // the mode plan books beside the maps (the brain plays one with bot_ls_plans_fallback mode); the person's own
        // maps/<map>.lsp stays as it was
        for (map, text) in crate::tools::tactics::modebooks::BOOKS {
            assert_eq!(std::fs::read_to_string(dir.join(format!("maps/{map}.mode.lsp"))).unwrap(), *text, "{g} {map}");
        }
        if g == "cstrike" {
            assert!(std::fs::read_to_string(dir.join("maps/hns_2k12.lsp")).unwrap().contains("name=Mine"));
        }

        // adding a mode later puts its settings in; removing it takes them out again
        let mut more = modes.clone();
        more.insert("paintball".into());
        rec.begin("core");
        // (and a mode book an older version wrote that this one no longer ships goes)
        rec.write("maps/hns_gone.mode.lsp", "lsp 1\n").unwrap();
        core::configs(&mut rec, &ctx, &more, &addons).unwrap();
        assert!(dir.join("addons/amxmodx/configs/gamemodes/paintball.cfg").is_file());
        assert!(!dir.join("maps/hns_gone.mode.lsp").exists() && dir.join("maps/hns_2k12.mode.lsp").is_file());
        core::configs(&mut rec, &ctx, &modes, &addons).unwrap();
        assert!(!dir.join("addons/amxmodx/configs/gamemodes/paintball.cfg").exists());
        rec.done("core", json!(1)).unwrap();
    }
    for g in ["cstrike", "czero"] {
        Record::open(&hl.join(g)).uninstall(None).unwrap();
    }
    assert_eq!(snapshot(&hl), before);
    // no folders left behind either
    assert!(!hl.join("cstrike/addons").exists() && !hl.join("czero/addons").exists());
    let _ = std::fs::remove_dir_all(root);
}

/// Modes made in the Game Mode Studio survive setup rewriting modes.ini; a line that only
/// looks like one (no plugins.ini naming its studio_ plugin) doesn't.
#[test]
fn studio_modes_survive_setup() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "studio-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    let install = install_at(&hl);
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    let modes: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
    let addons = BTreeSet::new();
    let configs = || {
        let mut rec = Record::open(&hl.join("cstrike"));
        rec.begin("core");
        core::configs(&mut rec, &ctx, &modes, &addons).unwrap();
        rec.done("core", json!(1)).unwrap();
    };
    configs();
    let dir = hl.join("cstrike/addons/amxmodx/configs/gamemodes");
    let ini = dir.join("modes.ini");
    // the Studio installs a mode (tools/studio::register_mode); someone adds a stray line too
    let g = crate::tools::studio::graph::parse(include_str!("../../../ui/src/views/tools/studio/templates/team-dm.graph.json")).unwrap();
    crate::tools::studio::register_mode(&hl.join("cstrike/addons/amxmodx/configs"), &g, "studio_rifle_reward").unwrap();
    let mut text = std::fs::read_to_string(&ini).unwrap();
    text.push_str("fakemode  \"Fake\"  \"\"  \"\"  \"\"\r\n");
    std::fs::write(&ini, text).unwrap();
    // setup runs again (an update)
    configs();
    let after = std::fs::read_to_string(&ini).unwrap();
    assert!(after.contains("rifle_reward  \"Rifle Reward\""), "{after}");
    assert_eq!(after.matches("rifle_reward ").count(), 1);
    assert!(!after.contains("fakemode"));
    assert!(after.contains("classic"));
    assert!(dir.join("rifle_reward.plugins.ini").is_file() && dir.join("rifle_reward.cfg").is_file());
    // and again: still once
    configs();
    assert_eq!(std::fs::read_to_string(&ini).unwrap().matches("rifle_reward ").count(), 1);
    let _ = std::fs::remove_dir_all(root);
}

/// Settings files the player is told to edit: an update keeps their changes (the new version
/// beside them as .new), and replaces them when they're still what Loner-Strike put there,
/// also for a 0.1.2 install that has no note of what it wrote.
#[test]
fn edited_configs_are_kept() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "edits-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    let install = install_at(&hl);
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    let modes: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
    let addons = BTreeSet::new();
    let dir = hl.join("cstrike/addons/amxmodx/configs/gamemodes");
    let shipped = |f: &str| std::fs::read(res.join("plugins/configs/gamemodes").join(f)).unwrap();
    let configs = || {
        let mut rec = Record::open(&hl.join("cstrike"));
        rec.begin("core");
        core::configs(&mut rec, &ctx, &modes, &addons).unwrap();
        rec.done("core", json!(1)).unwrap();
    };
    configs();
    for f in core::EDITABLE {
        assert_eq!(std::fs::read(dir.join(f)).unwrap(), shipped(f), "{f}");
    }
    // edited: kept, with this version's beside it
    std::fs::write(dir.join("botchat.ini"), "; mine\r\n[kill]\r\nmy line\r\n").unwrap();
    // left as it was, but as a Windows editor saves it: still Loner-Strike's
    std::fs::write(dir.join("adverts.ini"), String::from_utf8(shipped("adverts.ini")).unwrap().replace('\n', "\r\n")).unwrap();
    configs();
    assert_eq!(std::fs::read_to_string(dir.join("botchat.ini")).unwrap(), "; mine\r\n[kill]\r\nmy line\r\n");
    assert_eq!(std::fs::read(dir.join("botchat.ini.new")).unwrap(), shipped("botchat.ini"));
    assert_eq!(std::fs::read(dir.join("adverts.ini")).unwrap(), shipped("adverts.ini"));
    assert!(!dir.join("adverts.ini.new").exists());
    // their edits taken back out: replaced again, and the .new goes
    std::fs::write(dir.join("botchat.ini"), shipped("botchat.ini")).unwrap();
    configs();
    assert!(!dir.join("botchat.ini.new").exists());
    // a 0.1.2 install (no note of what it wrote): 0.1.2's own text is replaced, an edited one kept
    let mut rec = Record::open(&hl.join("cstrike"));
    rec.data.extra.remove("config_hashes");
    rec.save().unwrap();
    // (0.1.2's own file from the repo's history, when it's there)
    let old_botchat = crate::sys::host_command("git")
        .args(["show", "v0.1.2:plugins/configs/gamemodes/botchat.ini"])
        .current_dir(&res)
        .output()
        .ok()
        .filter(|o| o.status.success() && !o.stdout.is_empty())
        .map(|o| o.stdout);
    if let Some(old) = &old_botchat {
        std::fs::write(dir.join("botchat.ini"), old).unwrap();
    }
    std::fs::write(dir.join("regular_names.ini"), "; mine\n").unwrap();
    configs();
    assert_eq!(std::fs::read(dir.join("botchat.ini")).unwrap(), shipped("botchat.ini"));
    assert!(!dir.join("botchat.ini.new").exists());
    assert_eq!(std::fs::read_to_string(dir.join("regular_names.ini")).unwrap(), "; mine\n");
    assert_eq!(std::fs::read(dir.join("regular_names.ini.new")).unwrap(), shipped("regular_names.ini"));
    // people.ini they changed before 2.0 (no [hobbies]: the game's 16): kept, and Loner-Strike's new hobbies
    // join it once, after the 16; one they take out after that isn't put back by the next update
    let ship = String::from_utf8(shipped("people.ini")).unwrap();
    let a = ship.find("[hobbies]\n").unwrap();
    let b = a + ship[a..].find("\n\n").unwrap() + 2;
    let mine = format!("{}{}", &ship[..a], &ship[b..]).replace("just_plays|60|", "just_plays|99|");
    std::fs::write(dir.join("people.ini"), &mine).unwrap();
    let mut rec = Record::open(&hl.join("cstrike"));
    rec.data.extra.remove("hobbies_offered");
    rec.save().unwrap();
    configs();
    let got = std::fs::read_to_string(dir.join("people.ini")).unwrap();
    assert!(got.contains("\njust_plays|99|") && got.contains("\n[hobbies]\nwc3|10\n") && got.contains("\nmetal|10\nstarcraft|6|region=kr:16\n") && got.contains("\ndog|5\n"), "{got}");
    assert_eq!(std::fs::read(dir.join("people.ini.new")).unwrap(), shipped("people.ini"));
    std::fs::write(dir.join("people.ini"), got.replace("gym|4|age=adult:7 age=kid:1\n", "")).unwrap();
    configs();
    let again = std::fs::read_to_string(dir.join("people.ini")).unwrap();
    assert!(!again.contains("gym|") && again.contains("\ndog|5\n") && again.contains("\njust_plays|99|"), "{again}");
    let _ = std::fs::remove_dir_all(root);
}

/// An always-on plugin that didn't build leaves "core" outdated (offered again); a mode's own
/// plugin doesn't, and a build that works clears it
#[test]
fn core_is_outdated_until_its_plugins_build() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "corever-").unwrap();
    let mut rec = Record::open(&root);
    let failed = super::core::always_on_failed(&["gm_race".to_string(), "gamemodes".to_string()]);
    assert_eq!(failed, vec!["gamemodes".to_string()]);
    rec.done("core", core_version(&repo_root(), &failed)).unwrap();
    assert!(rec.installed("core"));
    assert_eq!(outdated(&repo_root(), &rec), vec!["core".to_string()]);
    rec.done("core", core_version(&repo_root(), &super::core::always_on_failed(&["gm_race".to_string()]))).unwrap();
    assert!(outdated(&repo_root(), &rec).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

/// A part that compiles its plugins in the game is outdated when what they're built with changes, not
/// only its own folder: the shared includes (plugins/scripting/include) and every mod's include folder
/// (install 4: Hide and Seek stayed built against an ls_cmd.inc from before 97d85998d). A part that
/// compiles nothing isn't; the compiler's pin is in both the core's and a compiling part's fingerprint.
#[test]
fn a_compiled_part_is_outdated_when_a_shared_include_changes() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "incver-").unwrap();
    // (each variant its own resource folder: shipped_version is worked out once per folder and part)
    let res = |name: &str, ls_cmd: &str, zombie_inc: &str, own: &str| {
        let r = root.join(name);
        let w = |rel: &str, text: &str| {
            let p = r.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        w("catalog/components.json", r#"{"components": [{"id": "mode-hns", "kind": "mode"}, {"id": "mode-maps", "kind": "mode"}]}"#);
        w("catalog/parts/mode-hns.json", r#"{"id": "mode-hns", "kind": "mode", "vendor": "mods/hns", "compile": [{"src": "hns/hidenseek.sma", "out": "hidenseek"}]}"#);
        w("catalog/parts/mode-maps.json", r#"{"id": "mode-maps", "kind": "mode", "vendor": "mods/maps"}"#);
        w("mods/hns/addons/amxmodx/scripting/hns/hidenseek.sma", own);
        w("mods/maps/maps/x.txt", "a map list");
        w("mods/zombie/addons/amxmodx/scripting/include/zombieplague.inc", zombie_inc);
        w("plugins/scripting/include/ls_cmd.inc", ls_cmd);
        r
    };
    let v = |r: &std::path::Path, id: &str| shipped_version(r, id);
    let base = res("a", "stock ls_brain_now() {}", "native zp_get();", "#include <ls_cmd>");
    let same = res("b", "stock ls_brain_now() {}", "native zp_get();", "#include <ls_cmd>");
    let inc = res("c", "stock ls_brain_now() { ls_cmd_said(); }", "native zp_get();", "#include <ls_cmd>");
    let modinc = res("d", "stock ls_brain_now() {}", "native zp_get(); native zp_set();", "#include <ls_cmd>");
    let own = res("e", "stock ls_brain_now() {}", "native zp_get();", "#include <ls_cmd> // changed");
    assert_eq!(v(&base, "mode-hns"), v(&same, "mode-hns"), "the same files, the same fingerprint");
    assert_ne!(v(&base, "mode-hns"), v(&inc, "mode-hns"), "a shared include changed");
    assert_ne!(v(&base, "mode-hns"), v(&modinc, "mode-hns"), "a mod's include folder changed");
    assert_ne!(v(&base, "mode-hns"), v(&own, "mode-hns"), "its own source changed");
    // a part that compiles nothing doesn't change with the includes
    assert_eq!(v(&base, "mode-maps"), v(&inc, "mode-maps"));
    assert_eq!(v(&base, "mode-maps"), v(&modinc, "mode-maps"));
    // the core: its plugins/ tree has the shared includes; a mod's include folder is in it too
    assert_ne!(v(&base, "core"), v(&modinc, "core"));
    // so a game whose mode was set up before the include changed is offered it again
    let game = root.join("game");
    let mut rec = Record::open(&game);
    rec.done("mode-hns", json!(v(&base, "mode-hns"))).unwrap();
    assert!(outdated(&base, &rec).is_empty());
    assert_eq!(outdated(&inc, &rec), vec!["mode-hns".to_string()]);
    assert!(compile_inputs(&base).iter().any(|p| p.ends_with("mods/zombie/addons/amxmodx/scripting/include")));
    assert!(compiler_version().len() == 16);
    let _ = std::fs::remove_dir_all(root);
}

/// A 0.1.2 game (foundation noted as 1, the original ReGameDLL) is offered the forked one
/// once; after that the foundation isn't flagged again
#[test]
fn foundation_from_0_1_2_is_updated_once() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "fver-").unwrap();
    let mut rec = Record::open(&root);
    rec.done("foundation", json!(1)).unwrap();
    assert_eq!(outdated(&repo_root(), &rec), vec!["foundation".to_string()]);
    rec.done("foundation", json!(foundation_version())).unwrap();
    assert!(outdated(&repo_root(), &rec).is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn quake_sounds_switched_on() {
    let shipped = ";Generated by Stats Configuration Plugin. Do not modify!\r\nShowAttackers            ;Show Attackers\r\nShowStats\r\n;MultiKill\r\n";
    let out = core::stats_ini_with_quake(shipped);
    assert!(out.starts_with(";Generated by Stats Configuration Plugin. Do not modify!\r\nShowAttackers            ;Show Attackers\r\nShowStats\r\n"), "what was there stays");
    for name in core::QUAKE_ON {
        assert_eq!(out.lines().filter(|l| l.trim() == *name).count(), 1, "{name} on once");
    }
    assert_eq!(core::stats_ini_with_quake(&out), out, "the same twice");
    // one already on (from AMX Mod X's own menu) isn't added again
    let out = core::stats_ini_with_quake("MultiKill  ;Multi kill\r\n");
    assert_eq!(out.lines().filter(|l| l.split_whitespace().next() == Some("MultiKill")).count(), 1);
}

/// Every sound miscstats.ini names for an announcement setup switches on is downloaded,
/// pinned and checked.
#[test]
fn quake_sounds_files_are_listed() {
    let dir = repo_root().join("plugins/configs/quake");
    let list: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("sounds.json")).unwrap()).unwrap();
    let fetched: Vec<String> = list["fetch"].as_array().unwrap().iter().map(|i| {
        assert!(i["url"].as_str().unwrap().starts_with("https://raw.githubusercontent.com/ClaudiuHKS/AdvancedQuakeSounds/"));
        assert_eq!(i["sha256"].as_str().unwrap().len(), 64);
        i["to"].as_str().unwrap().to_string()
    }).collect();
    for (_, file) in core::ANNOUNCERS {
    let ini = std::fs::read_to_string(dir.join(file)).unwrap();
    for line in ini.lines().filter(|l| !l.starts_with(';') && !l.trim().is_empty()) {
        let mut w = line.split_whitespace();
        let (key, sound) = (w.next().unwrap(), w.next().unwrap());
        if sound.starts_with("AQS/") {
            assert!(fetched.contains(&format!("sound/{sound}.wav")), "{key}: {sound} isn't downloaded");
        } else {
            // the bomb and grenade ones (no sounds in the game) stay switched off
            assert!(!["GrenadeKill", "GrenadeSuicide", "BombPlanted", "BombDefused", "BombFailed"].iter().any(|k| key.starts_with(k) && core::QUAKE_ON.contains(&format!("{k}Sound").as_str())), "{key}");
        }
    }
    }
    assert_eq!(core::announcer_of(&dir), "classic", "without a choice saved");
}

#[test]
fn plan_checks_requests() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "plan-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "czero");
    let res = repo_root();
    let install = install_at(&hl);
    assert!(plan_install(install.clone(), &["cstrike".into()], &[], &res, false).is_err());
    assert!(plan_install(install.clone(), &["czero".into()], &["mode-nope".into()], &res, false).is_err());
    assert!(plan_install(install.clone(), &["czero".into()], &["foundation".into()], &res, false).is_err());
    let plan = plan_install(install.clone(), &["czero".into()], &["mode-paintball".into()], &res, false).unwrap();
    let ids: Vec<&str> = plan.steps().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["czero/metamod", "czero/amxmodx", "czero/regamedll", "czero/liblist", "czero/mode-paintball", "czero/core-plugins", "czero/core-configs", "czero/core-quake", "czero/core-bots", "czero/core-keys", "czero/core-funmaps"]
    );
    // QA4-CORE: the fun maps' share of the bar is sized by the maps still to download (the bar
    // sat at 99% for minutes with a share of 1), and shrinks to almost nothing once they're in
    let funmaps: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(res.join("catalog/funmaps.json")).unwrap()).unwrap();
    let all = funmaps["maps"].as_array().unwrap().len();
    let share = |plan: &InstallPlan| {
        let total: f64 = plan.steps().iter().map(|s| s.weight).sum();
        plan.steps().iter().find(|s| s.id.ends_with("core-funmaps")).unwrap().weight / total
    };
    assert_eq!(super::components::maps_to_get(&funmaps, &hl.join("cstrike/maps")), all);
    assert!(share(&plan) > 0.5, "the maps are most of a basics install: {}", share(&plan));
    std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
    for m in funmaps["maps"].as_array().unwrap() {
        for n in m["maps"].as_array().unwrap() {
            std::fs::write(hl.join(format!("cstrike/maps/{}.bsp", n.as_str().unwrap())), b"").unwrap();
        }
    }
    // (an entry that picks single files out of a download is still to get till they're there too)
    let picks: Vec<String> = funmaps["maps"].as_array().unwrap().iter().flat_map(|m| super::components::strs(&m["files"])).collect();
    assert_eq!(super::components::maps_to_get(&funmaps, &hl.join("cstrike/maps")), usize::from(!picks.is_empty()));
    for f in &picks {
        let p = hl.join("cstrike").join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"RIFF").unwrap();
    }
    assert_eq!(super::components::maps_to_get(&funmaps, &hl.join("cstrike/maps")), 0);
    let plan = plan_install(install.clone(), &["czero".into()], &["mode-paintball".into()], &res, false).unwrap();
    assert!(share(&plan) < 0.02, "{}", share(&plan));
    // a dedicated server doesn't get the fun maps
    let mut dedicated = install.clone();
    dedicated.dedicated = true;
    let plan = plan_install(dedicated, &["czero".into()], &["mode-paintball".into()], &res, false).unwrap();
    assert!(!plan.steps().iter().any(|s| s.id.ends_with("core-funmaps")));
    // a damaged record stops everything
    std::fs::create_dir_all(hl.join("czero/addons/loner-strike")).unwrap();
    std::fs::write(hl.join("czero/addons/loner-strike/record.json"), "{not json").unwrap();
    assert!(plan_install(install.clone(), &["czero".into()], &[], &res, false).err().unwrap().contains("damaged"));
    assert!(plan_uninstall(install, &["czero".into()], None, &res).is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn catalog_lists_installable_components() {
    let cat = catalog_summary(&repo_root()).unwrap();
    let ids: Vec<&str> = cat.iter().filter_map(|c| c["id"].as_str()).collect();
    assert!(ids.contains(&"mode-paintball") && ids.contains(&"addon-dice"));
    assert!(!ids.contains(&"foundation") && !ids.contains(&"mode-classic"));
    for c in &cat {
        assert_eq!(c["games"], json!(["cstrike", "czero"]), "{}", c["id"]);
    }
    let kz = cat.iter().find(|c| c["id"] == "mode-kreedz").unwrap();
    assert_eq!(kz["bots"], "none");
    let dice = cat.iter().find(|c| c["id"] == "addon-dice").unwrap();
    assert_eq!(dice["bots"], "great");
}

#[test]
fn splitlines_like_python() {
    assert_eq!(splitlines("a\r\nb\rc\nd", false), ["a", "b", "c", "d"]);
    assert_eq!(splitlines("a\r\nb\n", true), ["a\r\n", "b\n"]);
    assert_eq!(splitlines("", false), Vec::<&str>::new());
    assert_eq!(splitlines("x\x0cy", false), ["x", "y"]);
}

/// Full install into a scratch Half-Life folder (downloads, CrossOver compile),
/// a component removed on its own, then everything removed: the folder must end
/// up exactly as it started.
#[test]
#[ignore]
fn setup_end_to_end() {
    let Some(hl) = std::env::var_os("LS_SETUP_TEST_HL").map(PathBuf::from) else {
        panic!("set LS_SETUP_TEST_HL to a scratch Half-Life folder");
    };
    assert!(!hl.to_string_lossy().contains("/steamapps/common/"), "use a scratch copy, not the real game");
    let before = snapshot(&hl);
    let install = install_at(&hl);
    let res = repo_root();
    let games: Vec<String> = install.games.clone();
    let comps = vec!["mode-paintball".to_string(), "addon-dice".to_string()];

    let plan = plan_install(install.clone(), &games, &comps, &res, false).unwrap();
    let job = job_for_test("install", plan.steps());
    let t = std::time::Instant::now();
    run_install(&job, &plan, &res, None);
    let v = job.view();
    println!("install took {:?}", t.elapsed());
    for s in &v.steps {
        println!("  [{}] {} {} {}", s.state, s.id, s.label, s.detail);
    }
    println!("notes: {:?}", v.notes);
    assert_eq!(v.state, "done", "{:?}", v.error);
    assert!(v.failed_compiles.is_empty(), "{:?} {:?}", v.failed_compiles, v.notes);
    assert_eq!(v.progress, 1.0);

    for g in &games {
        let dir = hl.join(g);
        let rec = Record::open(&dir);
        for c in ["foundation", "core", "mode-paintball", "addon-dice"] {
            assert!(rec.installed(c), "{g}: {c}");
        }
        for p in ["gamemodes", "gm_humanbots", "gm_pubserver", "gm_deathmatch", "gm_botnav", "pb_gameplay", "pb_weapons", "dice_main", "dice_items_cstrike"] {
            assert!(dir.join(format!("addons/amxmodx/plugins/{p}.amxx")).is_file(), "{g}: {p}.amxx");
        }
        let lib = std::fs::read_to_string(dir.join("liblist.gam")).unwrap();
        // every set of the game's binaries (on Linux the native and Proton's Windows ones)
        for f in crate::gamebin::FLAVORS {
            for rel in [f.metamod, f.amxx_mm, f.ham, f.mp] {
                assert!(dir.join(rel).is_file(), "{g}: {rel}");
            }
            assert!(lib.contains(&format!("{} \"{}\"", f.liblist_key, f.metamod_liblist)), "{g}: {lib}");
        }
        assert!(dir.join("sound/DICE/zeus.wav").is_file());
        assert!(dir.join("models/paintballR/v_marker_b.mdl").is_file());
        assert!(lib.contains(foundation::METAMOD_DLL));
        let modes = std::fs::read_to_string(dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap();
        assert!(modes.contains("paintball"));
        let addons = std::fs::read_to_string(dir.join("addons/amxmodx/configs/gamemodes/addons.ini")).unwrap();
        assert!(addons.contains("dice "));
        // the DICE patches went in
        let ini = std::fs::read_to_string(dir.join("addons/amxmodx/scripting/dice/dice_main.sma")).unwrap();
        assert!(ini.to_lowercase().contains("bot"));
        assert!(rec.data.files[crate::gamebin::MP].backup.is_some());

        // the same as the Python installer made from the same starting files
        if let Some(py) = std::env::var_os("LS_SETUP_TEST_PYTHON_HL").map(PathBuf::from) {
            // amxxpc's output isn't reproducible (it embeds the source path and stray
            // memory that changes with the environment), so plugins only need to exist
            let skip = |root: &Path, m: BTreeMap<String, String>| -> BTreeMap<String, String> {
                m.into_iter()
                    .filter(|(k, _)| k != "addons/loner-strike/record.json")
                    .map(|(k, v)| if k.ends_with(".amxx") { (k.clone(), format!("compiled: {}", root.join(&k).metadata().unwrap().len() > 0)) } else { (k, v) })
                    .collect()
            };
            let mine = skip(&dir, snapshot(&dir));
            let theirs = skip(&py.join(g), snapshot(&py.join(g)));
            let differ: Vec<&String> = mine.keys().chain(theirs.keys()).filter(|k| mine.get(*k) != theirs.get(*k)).collect();
            assert!(differ.is_empty(), "{g}: differs from the Python install: {differ:?}");
            let py_rec = Record::open(&py.join(g));
            assert_eq!(serde_json::to_value(&rec.data.files).unwrap(), serde_json::to_value(&py_rec.data.files).unwrap());
            let keys = |r: &Record| r.data.components.keys().cloned().collect::<BTreeSet<_>>();
            assert_eq!(keys(&rec), keys(&py_rec));
            println!("{g}: {} files identical to the Python install", mine.len());
        }
    }

    // installing again changes nothing that's installed (only core runs)
    let again = plan_install(install.clone(), &games, &comps, &res, false).unwrap();
    assert!(again.steps().iter().all(|s| s.id.contains("/core-")), "{:?}", again.steps().iter().map(|s| &s.id).collect::<Vec<_>>());

    // remove Paintball on its own
    let plan = plan_uninstall(install.clone(), &games, Some(vec!["mode-paintball".into()]), &res).unwrap();
    let job = job_for_test("uninstall", plan.steps());
    run_uninstall(&job, &plan, &res, None);
    assert_eq!(job.view().state, "done", "{:?}", job.view().error);
    for g in &games {
        let dir = hl.join(g);
        let rec = Record::open(&dir);
        assert!(!rec.installed("mode-paintball") && rec.installed("addon-dice"));
        assert!(!dir.join("addons/amxmodx/plugins/pb_gameplay.amxx").exists());
        assert!(!dir.join("models/paintballR").exists());
        assert!(!dir.join("addons/amxmodx/configs/gamemodes/paintball.cfg").exists());
        let modes = std::fs::read_to_string(dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap();
        assert!(!modes.contains("paintball"));
        assert!(dir.join("addons/amxmodx/plugins/dice_main.amxx").is_file());
    }

    // and then everything
    let plan = plan_uninstall(install, &games, None, &res).unwrap();
    let job = job_for_test("uninstall", plan.steps());
    run_uninstall(&job, &plan, &res, None);
    assert_eq!(job.view().state, "done", "{:?}", job.view().error);
    assert_eq!(snapshot(&hl), before);
    for g in &games {
        assert!(!hl.join(g).join("addons").exists(), "{g}/addons left behind");
    }
}

/// Removing an install the Python installer made (same record format).
///   LS_SETUP_TEST_PY_HL=/path/to/scratch/Half-Life cargo test uninstall_python_install -- --ignored
#[test]
#[ignore]
fn uninstall_python_install() {
    let hl = PathBuf::from(std::env::var_os("LS_SETUP_TEST_PY_HL").expect("set LS_SETUP_TEST_PY_HL"));
    assert!(!hl.to_string_lossy().contains("/steamapps/common/"), "use a scratch copy, not the real game");
    let install = install_at(&hl);
    let games = install.games.clone();
    let plan = plan_uninstall(install, &games, None, &repo_root()).unwrap();
    let job = job_for_test("uninstall", plan.steps());
    run_uninstall(&job, &plan, &repo_root(), None);
    assert_eq!(job.view().state, "done", "{:?}", job.view().error);
    for g in &games {
        let dir = hl.join(g);
        assert!(!dir.join("addons").exists());
        let lib = std::fs::read_to_string(dir.join("liblist.gam")).unwrap();
        assert!(lib.contains("gamedll \"dlls\\mp.dll\""));
        let files: Vec<_> = crate::archive::walk(&dir).into_iter().map(|p| p.strip_prefix(&dir).unwrap().to_string_lossy().to_string()).collect();
        println!("{g}: {files:?}");
    }
}

/// A mode that comes with GameBanana maps: they're installed through the map store
/// and removed again with the mode.
///   LS_SETUP_TEST_HL=<scratch Half-Life> LS_SETUP_TEST_APP=<scratch app folder> cargo test mode_with_maps -- --ignored
#[test]
#[ignore]
fn mode_with_maps() {
    let hl = PathBuf::from(std::env::var_os("LS_SETUP_TEST_HL").expect("set LS_SETUP_TEST_HL"));
    let app = PathBuf::from(std::env::var_os("LS_SETUP_TEST_APP").expect("set LS_SETUP_TEST_APP"));
    assert!(!hl.to_string_lossy().contains("/steamapps/common/"), "use a scratch copy, not the real game");
    let before = snapshot(&hl);
    let install = install_at(&hl);
    let res = repo_root();
    let store = Arc::new(MapStore::new(&hl, &hl.join("cstrike"), &app, Arc::new(Mutex::new(None))));
    let games = vec!["cstrike".to_string()];
    let plan = plan_install(install.clone(), &games, &["mode-hns".into()], &res, false).unwrap();
    let job = job_for_test("install", plan.steps());
    run_install(&job, &plan, &res, Some(store.clone()));
    let v = job.view();
    println!("{:?} notes {:?}", v.error, v.notes);
    assert_eq!(v.state, "done");
    let rec = Record::open(&hl.join("cstrike"));
    let mods = rec.map_mods("mode-hns");
    assert_eq!(mods.len(), 2, "{mods:?}");
    for m in ["hns_floppytown", "hns_2k12"] {
        assert!(hl.join(format!("cstrike/maps/{m}.bsp")).is_file(), "{m}");
    }
    assert!(store.records().contains_key(&mods[0].to_string()));

    let plan = plan_uninstall(install.clone(), &games, Some(vec!["mode-hns".into()]), &res).unwrap();
    let job = job_for_test("uninstall", plan.steps());
    run_uninstall(&job, &plan, &res, Some(store.clone()));
    assert_eq!(job.view().state, "done", "{:?}", job.view().error);
    assert!(!hl.join("cstrike/maps/hns_2k12.bsp").exists());
    assert!(store.records().is_empty());
    assert!(Record::open(&hl.join("cstrike")).data.maps.is_empty());

    let plan = plan_uninstall(install, &games, None, &res).unwrap();
    let job = job_for_test("uninstall", plan.steps());
    run_uninstall(&job, &plan, &res, Some(store));
    assert_eq!(snapshot(&hl), before);
}

#[test]
fn bots_enabled_in_game_init() {
    use crate::setup::core::enable_bots;
    assert_eq!(enable_bots("// x\r\nbot_enable \"0\"\r\nhostage_ai_enable \"0\"\r\n").unwrap(), "// x\r\nbot_enable \"1\"\r\nhostage_ai_enable \"0\"\r\n");
    assert_eq!(enable_bots("bot_enable 1\n"), None);
    assert_eq!(enable_bots("sv_x 1").unwrap(), "sv_x 1\r\nbot_enable \"1\"\r\n");
}

#[test]
fn condition_zero_gets_its_hostages() {
    use crate::setup::core::set_cfg_cvar;
    let cfg = "// Enables the improve AI for hostages from CS:CZ\r\nhostage_ai_enable \"0\"\r\nmp_hullbounds_sets \"1\"\r\n";
    assert_eq!(set_cfg_cvar(cfg, "hostage_ai_enable", "1").unwrap(), "// Enables the improve AI for hostages from CS:CZ\r\nhostage_ai_enable \"1\"\r\nmp_hullbounds_sets \"1\"\r\n");
    assert_eq!(set_cfg_cvar("hostage_ai_enable 1\n", "hostage_ai_enable", "1"), None);
    assert_eq!(set_cfg_cvar("x 1", "hostage_ai_enable", "1").unwrap(), "x 1\r\nhostage_ai_enable \"1\"\r\n");
    assert_eq!(set_cfg_cvar("bot_enable 0\n", "hostage_ai_enable", "1").unwrap(), "bot_enable 0\r\nhostage_ai_enable \"1\"\r\n", "another cvar is left alone");
}


/// A full uninstall's cleanup of what the app and the bot brain write outside the record
#[test]
fn uninstall_removes_leftovers() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "leftovers-").unwrap();
    let g = root.as_path();
    for f in ["liblist.gam.steam-20261124-203912", "ls_crash.log", "ls_watchdog.log", "liblist.gam", "liblist.gam.steam-", "liblist.gam.steam-mine", "config.cfg"] {
        std::fs::write(g.join(f), "x").unwrap();
    }
    assert_eq!(super::remove_leftovers(g), 3);
    let mut left: Vec<String> = std::fs::read_dir(g).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    left.sort();
    assert_eq!(left, ["config.cfg", "liblist.gam", "liblist.gam.steam-", "liblist.gam.steam-mine"]);
    let _ = std::fs::remove_dir_all(&root);
}

/// linuxfix2-120 (the Ubuntu bench: Remove everything left csstats.dat, the gm_people, gm_botmemory and
/// gm_trail vaults, AMX Mod X's logs, cmdaccess.ini and a Ham Sandwich copy kept aside). The owner's
/// rule: only what Loner-Strike put in the game goes. Run as Remove everything runs it: each game's
/// removal (which keeps stats and the plugins' data on purpose, as its question says), then
/// app_api::clear_game_leftovers.
/// - AMX Mod X put in fresh (the record's AMXX_BEFORE: its folder had nothing): the folder is
///   Loner-Strike's, so what it and its plugins wrote as they ran goes with it; a plugin the player
///   added since, and its source, stay.
/// - AMX Mod X the player had: their plugin, config, data and vaults stay untouched, their module
///   comes back, only what the record lists goes; Loner-Strike's own vaults there are left in
///   place and named in the summary (maybe_yours), as is a Ham copy kept aside.
/// On both games' modules (the Windows/CrossOver .dll and the Linux _i386.so).
#[test]
fn a_full_removal_takes_only_what_loner_strike_put_in() {
    use crate::setup::record::{maybe_yours, Record, AMXX_MODULES, AMXX_RUNTIME};
    let runtime = [
        "addons/amxmodx/data/csstats.dat",
        "addons/amxmodx/data/vault/gm_people.vault",
        "addons/amxmodx/data/vault/gm_botmemory.vault",
        "addons/amxmodx/data/vault/gm_trail.vault",
        "addons/amxmodx/data/leaderboard/top.txt",
        "addons/amxmodx/logs/L1221000.log",
        "addons/amxmodx/configs/cmdaccess.ini",
        "addons/amxmodx/modules/hamsandwich_amxx_i386.so.replaced-20261125",
    ];
    // the player's, from before setup (their own AMX Mod X) or added since (into ours)
    let players = [
        ("addons/amxmodx/plugins/my_plugin.amxx", "mine"),
        ("addons/amxmodx/scripting/my_plugin.sma", "mine"),
        ("addons/amxmodx/configs/my_plugin.cfg", "mine"),
        ("addons/amxmodx/data/vault/my_plugin.vault", "mine"),
        ("addons/amxmodx/data/csstats.dat", "their stats"),
        ("config.cfg", "mine"),
        ("maps/my_map.res", "my_map.wad\r\n"),
    ];
    for module in AMXX_MODULES {
        for theirs_before in [false, true] {
            let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "amxxrt-").unwrap();
            let g = root.join("cstrike");
            std::fs::create_dir_all(&g).unwrap();
            let put = |rel: &str, text: &str| {
                let p = g.join(rel);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, text).unwrap();
            };
            if theirs_before {
                put(module, "their amxx");
                put("addons/amxmodx/configs/plugins.ini", "my_plugin.amxx\r\n");
                for (f, t) in players {
                    put(f, t);
                }
            }
            // setup: AMX Mod X's module and plugins.ini (each kept first when the player had one), a plugin of ours
            let mut rec = Record::open(&g);
            rec.begin("foundation");
            let src = root.join("ours");
            std::fs::write(&src, b"ours").unwrap();
            rec.copy(&src, module).unwrap();
            rec.copy(&src, "addons/amxmodx/configs/plugins.ini").unwrap();
            rec.copy(&src, "addons/amxmodx/plugins/gm_extras.amxx").unwrap();
            rec.done("foundation", serde_json::json!(1)).unwrap();
            assert_eq!(Record::open(&g).amxx_ours(), !theirs_before, "{module}");
            // the game runs: AMX Mod X and the plugins write
            for f in runtime {
                if !(theirs_before && f.ends_with("csstats.dat")) {
                    put(f, "ran");
                }
            }
            if !theirs_before {
                // the player adds a plugin of their own to ours
                put("addons/amxmodx/plugins/my_plugin.amxx", "mine");
                put("addons/amxmodx/scripting/my_plugin.sma", "mine");
                put("config.cfg", "mine");
            }
            // the game's removal (uninstall_game): decided from the record, then the record's files
            let amxx_ours = Record::open(&g).amxx_ours();
            crate::setup::record::note_amxx_at_removal(&g, amxx_ours);
            Record::open(&g).uninstall(None).unwrap();
            super::remove_leftovers(&g);
            assert!(!g.join("addons/amxmodx/plugins/gm_extras.amxx").exists(), "a recorded file goes");
            for f in runtime.iter().filter(|f| !(theirs_before && f.ends_with("csstats.dat"))) {
                assert!(g.join(f).is_file(), "{f}: a game's Remove keeps stats and data, as its question says");
            }
            // then Remove everything's pass
            let (failed, left) = crate::app_api::clear_game_leftovers(&g);
            assert!(failed.is_empty(), "{failed:?}");
            if theirs_before {
                assert_eq!(std::fs::read_to_string(g.join(module)).unwrap(), "their amxx", "their module put back");
                assert_eq!(std::fs::read_to_string(g.join("addons/amxmodx/configs/plugins.ini")).unwrap(), "my_plugin.amxx\r\n");
                for (f, t) in players {
                    assert_eq!(std::fs::read_to_string(g.join(f)).unwrap(), t, "{f} is the player's: untouched ({module})");
                }
                // run-time files that can't be told from theirs: left, and named
                let named = left.clone();
                assert_eq!(named, maybe_yours(&g, amxx_ours));
                for f in runtime.iter().filter(|f| !f.ends_with("csstats.dat")) {
                    assert!(g.join(f).is_file(), "{f} left in place");
                }
                for f in ["addons/amxmodx/data/vault/gm_people.vault", "addons/amxmodx/data/vault/gm_trail.vault", "addons/amxmodx/modules/hamsandwich_amxx_i386.so.replaced-20261125"] {
                    assert!(named.iter().any(|n| n == f), "{f} named: {named:?}");
                }
                assert!(!named.iter().any(|n| n.contains("my_plugin")), "the player's own aren't even named: {named:?}");
                assert!(super::left_in_place_note(&named).is_some_and(|t| t.starts_with("Left in place, may be yours: ")));
            } else {
                assert!(!g.join(module).exists());
                for f in runtime {
                    assert!(!g.join(f).exists(), "{f} goes with the AMX Mod X Loner-Strike put in ({module})");
                }
                for rel in AMXX_RUNTIME {
                    assert!(!g.join(rel).exists(), "{rel}");
                }
                for f in ["addons/amxmodx/plugins/my_plugin.amxx", "addons/amxmodx/scripting/my_plugin.sma", "config.cfg"] {
                    assert_eq!(std::fs::read_to_string(g.join(f)).unwrap(), "mine", "{f} the player added stays");
                }
                assert!(left.is_empty(), "nothing left to name: {left:?}");
                assert_eq!(super::left_in_place_note(&left), None);
            }
            let _ = std::fs::remove_dir_all(&root);
        }
    }
}

/// A record from before AMXX_BEFORE: AMX Mod X counts as put in fresh only when no file the record
/// lists under addons/amxmodx had one kept from before
#[test]
fn an_older_record_tells_a_fresh_amx_mod_x_by_its_backups() {
    use crate::setup::record::{Record, AMXX_BEFORE};
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "amxxold-").unwrap();
    let g = root.join("cstrike");
    std::fs::create_dir_all(g.join("addons/amxmodx/configs")).unwrap();
    let src = root.join("ours");
    std::fs::write(&src, b"ours").unwrap();
    let mut rec = Record::open(&g);
    rec.begin("foundation");
    rec.copy(&src, "addons/amxmodx/dlls/amxmodx_mm.dll").unwrap();
    rec.done("foundation", serde_json::json!(1)).unwrap();
    let mut old = Record::open(&g);
    old.data.extra.remove(AMXX_BEFORE);
    assert!(old.amxx_ours());
    // a config of the player's that setup wrote over (kept first): their AMX Mod X folder
    std::fs::write(g.join("addons/amxmodx/configs/users.ini"), "mine").unwrap();
    old.begin("foundation");
    old.copy(&src, "addons/amxmodx/configs/users.ini").unwrap();
    old.done("foundation", serde_json::json!(1)).unwrap();
    assert!(!old.amxx_ours());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn funmaps_pick_maps_out_of_a_pack() {
    // a pack (as unpacked, nested archives and all) with two maps, of which setup takes one:
    // that map, its own files, and only the files it names come in
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "pick-").unwrap();
    let bsp = |ents: &str| {
        let mut b = Vec::new();
        b.extend_from_slice(&30i32.to_le_bytes());
        b.extend_from_slice(&12u32.to_le_bytes());
        b.extend_from_slice(&(ents.len() as u32).to_le_bytes());
        b.extend_from_slice(ents.as_bytes());
        b
    };
    let put = |rel: &str, data: &[u8]| {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    };
    let wanted = "{\n\"classname\" \"worldspawn\"\n\"skyname\" \"gg_sky\"\n\"wad\" \"\\\\half-life\\\\cstrike\\\\gg_Star.wad;\\\\half-life\\\\valve\\\\halflife.wad\"\n}\n{\n\"classname\" \"ambient_generic\"\n\"message\" \"gg_Star/heal.wav\"\n}\n{\n\"model\" \"models\\gg/tree.mdl\"\n\"classname\" \"cycler\"\n}\n";
    put("nested-a/gg_Star/cstrike/maps/gg_Star.bsp", &bsp(wanted));
    put("nested-a/gg_Star/cstrike/maps/gg_Star.res", b"// files\r\nsprites\\gg_star\\glow.spr\r\n");
    put("nested-a/gg_Star/cstrike/maps/gg_Star_Credits.txt", b"thanks");
    put("nested-a/gg_Star/cstrike/gg_Star.wad", b"WAD3");
    put("nested-a/gg_Star/cstrike/sound/gg_Star/heal.wav", b"RIFF");
    put("nested-a/gg_Star/cstrike/sprites/gg_star/glow.spr", b"IDSP");
    put("nested-a/gg_Star/cstrike/models/gg/tree.mdl", b"IDST");
    for side in ["bk", "dn", "ft", "lf", "rt", "up"] {
        put(&format!("nested-a/gg_Star/cstrike/gfx/env/gg_sky{side}.tga"), b"tga");
    }
    let other = "{\n\"classname\" \"worldspawn\"\n\"skyname\" \"junk\"\n\"wad\" \"junk.wad\"\n}\n{\n\"model\" \"models/junk.mdl\"\n}\n";
    put("nested-b/maps/gg_junk.bsp", &bsp(other));
    put("nested-b/maps/gg_junk.nav", b"nav");
    put("nested-b/junk.wad", b"WAD3");
    put("nested-b/models/junk.mdl", b"IDST");
    put("nested-b/gfx/env/junkbk.tga", b"tga");
    put("gg_loose.bsp", &bsp(other));
    let (plan, _) = crate::archive::plan(&root);
    let mut got: Vec<String> = crate::gamebanana::pick_maps(plan, &["gg_Star".to_string()]).into_iter().map(|(_, d)| d).collect();
    got.sort();
    let mut want = vec![
        "gfx/env/gg_skybk.tga", "gfx/env/gg_skydn.tga", "gfx/env/gg_skyft.tga", "gfx/env/gg_skylf.tga", "gfx/env/gg_skyrt.tga", "gfx/env/gg_skyup.tga",
        "gg_Star.wad", "maps/gg_Star.bsp", "maps/gg_Star.res", "models/gg/tree.mdl", "sound/gg_Star/heal.wav", "sprites/gg_star/glow.spr",
    ];
    want.sort();
    assert_eq!(got, want);
    // a single file by its path (a funmaps entry's "files": a map's sounds out of another of its author's downloads),
    // whatever its case, and nothing else
    let (plan, _) = crate::archive::plan(&root);
    let got: Vec<String> = crate::gamebanana::pick_maps(plan, &["sound/gg_star/HEAL.wav".to_string()]).into_iter().map(|(_, d)| d).collect();
    assert_eq!(got, vec!["sound/gg_Star/heal.wav".to_string()]);
    // without a pick, the whole pack
    let (plan, _) = crate::archive::plan(&root);
    assert!(plan.iter().any(|(_, d)| d == "maps/gg_junk.bsp") && plan.iter().any(|(_, d)| d == "maps/gg_loose.bsp"));
    let _ = std::fs::remove_dir_all(root);
}

/// Core's plugin includes are in before any mode compiles: a mode whose source #includes a core
/// .inc that's new in this version (1.2's ls_cmd.inc: Base Builder, Gun Game, Hide and Seek,
/// SuperHero) built against the last version's includes, failed, and quietly kept its old plugin.
/// With LS_TEST_AMXXPC_DIR (a game's addons/amxmodx/scripting) the real compiler runs; without it
/// a stand-in that fails exactly as amxxpc does when the include isn't there yet (not on Windows).
#[test]
fn core_includes_go_in_before_modes_compile() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "incorder-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    let g = "cstrike";
    let sc = hl.join(g).join("addons/amxmodx/scripting");
    std::fs::create_dir_all(sc.join("fakemode")).unwrap();
    std::fs::create_dir_all(sc.join("include")).unwrap();
    // (the mod's own files, as its vendor copy leaves them)
    std::fs::write(sc.join("fakemode/fake.sma"), "#include <amxmodx>\n#include <ls_cmd>\npublic plugin_init() {}\n").unwrap();
    let ours: Vec<String> = std::fs::read_dir(repo_root().join("plugins/scripting/include")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
    if let Some(real) = std::env::var_os("LS_TEST_AMXXPC_DIR").map(PathBuf::from) {
        // the compiler and AMX Mod X's own includes; ours come from setup
        for e in std::fs::read_dir(&real).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("amxxpc") {
                std::fs::copy(e.path(), sc.join(&n)).unwrap();
            }
        }
        for e in std::fs::read_dir(real.join("include")).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".inc") && !ours.contains(&n) {
                std::fs::copy(e.path(), sc.join("include").join(&n)).unwrap();
            }
        }
    } else {
        #[cfg(not(unix))]
        {
            eprintln!("core_includes_go_in_before_modes_compile: set LS_TEST_AMXXPC_DIR to run it here");
            let _ = std::fs::remove_dir_all(root);
            return;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let cc = sc.join(crate::gamebin::AMXXPC);
            std::fs::write(
                &cc,
                "#!/bin/sh\nout=\"\"\nfor a in \"$@\"; do case \"$a\" in -o*) out=\"${a#-o}\";; esac; done\nhere=$(cd \"$(dirname \"$0\")\" && pwd)\n\
                 if grep -q BROKEN \"$1\"; then echo \"$1(3) : error 017: undefined symbol\"; echo '1 Error.'; exit 1; fi\n\
                 if grep -q '<ls_cmd>' \"$1\" && [ ! -f \"$here/include/ls_cmd.inc\" ]; then echo \"$1(2) : fatal error 100: cannot read from file: \\\"ls_cmd\\\"\"; echo '1 Error.'; exit 1; fi\n\
                 mkdir -p \"$(dirname \"$out\")\"; printf amxx > \"$out\"; echo 'Done.'\n",
            )
            .unwrap();
            std::fs::set_permissions(&cc, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    // (runs the compiler directly: neither CrossOver nor Linux's 32-bit wrapper)
    let install = Install { hl: hl.clone(), kind: "test".into(), bottle: None, games: vec![g.into()], dedicated: false };
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    let comp = json!({"id": "mode-fake", "name": "Fake Mode", "compile": [{"src": "fakemode/fake.sma", "out": "fake"}]});
    let plan = InstallPlan { install: install.clone(), games: vec![g.into()], components: vec![comp], catalog: vec![], steps: vec![step(g, "mode-fake", "Fake Mode", 1.0)] };
    let mut rec = Record::open(&hl.join(g));
    let built = hl.join(g).join("addons/amxmodx/plugins/fake.amxx");
    // (the compiler really fails without core's include: the mode compiled on its own, before it)
    assert!(!components::install_component(&mut rec, &ctx, &plan.components[0]).unwrap());
    assert!(!built.exists());
    // setup's order: core's includes, then the components
    let job = job_for_test("install", plan.steps());
    install_components(&job, &plan, &ctx, g, &mut rec).unwrap();
    let v = job.view();
    assert!(v.failed_compiles.is_empty(), "{:?} {:?}", v.failed_compiles, v.notes);
    assert!(built.is_file());
    assert!(sc.join("include/ls_cmd.inc").is_file());
    assert!(rec.installed("mode-fake"));
    // and one that doesn't build is a failed compile on the job and noted unbuilt, not quietly skipped
    std::fs::write(sc.join("fakemode/fake.sma"), "#include <amxmodx>\n#include <ls_cmd>\nBROKEN\n").unwrap();
    let job2 = job_for_test("install", plan.steps());
    install_components(&job2, &plan, &ctx, g, &mut rec).unwrap();
    assert_eq!(job2.view().failed_compiles, vec!["Fake Mode".to_string()]);
    assert_eq!(rec.data.components["mode-fake"]["unbuilt"], json!(true));
    let _ = std::fs::remove_dir_all(root);
}

/// A server update whose plugins didn't all build says so (an update error), never quietly
#[test]
fn unbuilt_plugins_are_an_update_error() {
    assert_eq!(crate::setup_api::unbuilt_error(&[]), None);
    let why = crate::setup_api::unbuilt_error(&["Base Builder".into(), "gm_tactics.amxx".into()]).unwrap();
    assert!(why.contains("Base Builder, gm_tactics.amxx") && why.contains("didn't build"));
}

/// P1 (c13 Arch bench): every mode the app offers (the built-in modes.ini Play's mode list and the menu come
/// from, the mode vote's list, Play > Practice) is one setup puts in: a core mode or a component's. Practice
/// was in modes.ini but in neither, so a fresh setup never laid it.
#[test]
fn every_mode_offered_is_one_setup_puts_in() {
    let res = repo_root();
    let mut set_up: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
    for c in components::load_catalog(&res).unwrap() {
        set_up.extend(components::strs(&c["modes"]));
    }
    let ini = std::fs::read_to_string(res.join("plugins/configs/gamemodes/modes.ini")).unwrap();
    let offered: Vec<String> = ini.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';')).filter_map(|l| l.split_whitespace().next().map(String::from)).collect();
    assert!(offered.len() > 20 && offered.contains(&"practice".to_string()), "{offered:?}");
    let more = crate::modevote::DEFAULT.iter().map(|s| s.to_string()).chain(["practice".to_string()]);
    for m in offered.into_iter().chain(more) {
        assert!(set_up.contains(&m), "{m} is offered but no part of setup puts it in");
        // (and a built-in mode's own files are there to lay)
        let cfg = res.join(format!("plugins/configs/gamemodes/{m}.plugins.ini"));
        assert!(!core::CORE_MODES.contains(&m.as_str()) || cfg.is_file(), "{} missing", cfg.display());
    }
}

/// Issue #8: every model, sprite and sound a bundled mode or add-on precaches or names reaches a
/// clean game: from its catalog files, from core, or from Valve's own files. Both Zombie Plague
/// modes precached sprites/flame.spr, which the catalog never fetched, and a clean install stopped
/// with "Mod_NumForName: sprites/flame.spr not found". scripts/mode-resources-check.py does the
/// reading; this runs it in every cargo gate. It never skips: with no Python 3 found it fails
/// (set LS_PYTHON to one).
#[test]
fn every_mode_resource_reaches_a_clean_game() {
    let res = repo_root();
    let mut tries: Vec<std::path::PathBuf> = std::env::var_os("LS_PYTHON").map(Into::into).into_iter().collect();
    tries.extend(["python3", "python"].map(std::path::PathBuf::from));
    // Windows: python.org's per-user installs (not on the PATH on the gate PC), newest first
    if let Some(base) = std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("Programs").join("Python")) {
        let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(&base).into_iter().flatten().flatten().map(|e| e.path().join("python.exe")).filter(|p| p.is_file()).collect();
        found.sort();
        tries.extend(found.into_iter().rev());
    }
    let ok3 = |p: &std::path::Path| crate::sys::host_command(p).arg("-c").arg("import sys; sys.exit(0 if sys.version_info >= (3, 9) else 1)").output().is_ok_and(|o| o.status.success());
    let py = tries.into_iter().find(|p| ok3(p.as_path())).expect("no Python 3.9+ found for scripts/mode-resources-check.py: set LS_PYTHON to one");
    let out = crate::sys::host_command(&py).arg("-I").arg(res.join("scripts").join("mode-resources-check.py")).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("Mode resources OK"), "{text}");
}

/// P1: a core setup lays Practice (its settings, its plugin list, its line in modes.ini)
#[test]
fn core_setup_lays_practice() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "practice-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    let install = install_at(&hl);
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    let mut rec = Record::open(&hl.join("cstrike"));
    rec.begin("core");
    let modes: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
    core::configs(&mut rec, &ctx, &modes, &BTreeSet::new()).unwrap();
    let dir = hl.join("cstrike/addons/amxmodx/configs/gamemodes");
    assert!(dir.join("practice.cfg").is_file() && dir.join("practice.plugins.ini").is_file());
    let plugins = std::fs::read_to_string(dir.join("practice.plugins.ini")).unwrap();
    assert!(plugins.contains("gm_practice.amxx"), "{plugins}");
    let ini = std::fs::read_to_string(dir.join("modes.ini")).unwrap();
    assert!(ini.lines().any(|l| l.starts_with("practice ")), "{ini}");
    let _ = std::fs::remove_dir_all(root);
}

/// Every third-party download the modes, add-ons and Quake sounds fetch has its backup copy on
/// Loner-Strike's download server (dl.lonerstrike.com/mods/<id>/), with its SHA-256 and size:
/// the pinned file itself where the catalog pins one. And the authors stay credited.
#[test]
fn every_download_has_a_backup_copy() {
    let res = repo_root();
    let mut lists: Vec<(String, String, Value)> = components::load_catalog(&res).unwrap().into_iter().map(|c| (c["id"].as_str().unwrap().to_string(), c["credits"].as_str().unwrap_or_default().to_string(), c["fetch"].clone())).collect();
    let quake: Value = serde_json::from_str(&std::fs::read_to_string(res.join("plugins/configs/quake/sounds.json")).unwrap()).unwrap();
    lists.push(("addon-quakesounds".into(), quake["_note"].as_str().unwrap().to_string(), quake["fetch"].clone()));
    let mut n = 0;
    for (id, credits, fetch) in lists {
        for item in fetch.as_array().into_iter().flatten() {
            let url = item["archive"].as_str().or(item["url"].as_str()).unwrap_or_else(|| panic!("{id}: a download without an address"));
            let b = fetch::Backup::of(item).unwrap_or_else(|| panic!("{id}: {url} has no backup copy"));
            assert!(b.url.starts_with(&format!("{}{id}/", fetch::BACKUPS)) && b.url.len() > fetch::BACKUPS.len() + id.len() + 1, "{id}: {}", b.url);
            assert!(b.size > 0, "{id}: {url}");
            if let Some(sha) = item["sha256"].as_str() {
                assert_eq!(b.sha256, sha.to_lowercase(), "{id}: {url}: the copy is the pinned file");
            }
            assert!(!credits.trim().is_empty(), "{id}: no credits");
            n += 1;
        }
    }
    assert!(n >= 79, "{n} downloads");
}

/// The real backup copies (network): each one comes from dl.lonerstrike.com whole, with the
/// catalog's size and SHA-256. `cargo test -- --ignored live_mod_backup_copies`
#[test]
#[ignore]
fn live_mod_backup_copies() {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let res = repo_root();
    let mut items: Vec<Value> = components::load_catalog(&res).unwrap().into_iter().flat_map(|c| c["fetch"].as_array().cloned().unwrap_or_default()).collect();
    let quake: Value = serde_json::from_str(&std::fs::read_to_string(res.join("plugins/configs/quake/sounds.json")).unwrap()).unwrap();
    items.extend(quake["fetch"].as_array().cloned().unwrap());
    for item in &items {
        let b = fetch::Backup::of(item).unwrap();
        let mut body = Vec::new();
        crate::sys::http_download().get(&b.url).send().unwrap().error_for_status().unwrap().read_to_end(&mut body).unwrap();
        let sha: String = Sha256::digest(&body).iter().map(|x| format!("{x:02x}")).collect();
        assert_eq!((body.len() as u64, sha.as_str()), (b.size, b.sha256.as_str()), "{}", b.url);
    }
}

/// Mode downloads with a backup copy: the original first, the copy on Loner-Strike's download
/// server when the original can't send that file, each checked. A stand-in server plays both.
mod backup_copies {
    use super::*;
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn sha(b: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    type Hits = Arc<Mutex<HashMap<String, usize>>>;

    /// Answers each path with its (status, body); counts the requests for each
    fn serve(routes: Vec<(&str, u16, Vec<u8>)>) -> (String, Hits) {
        let routes: HashMap<String, (u16, Vec<u8>)> = routes.into_iter().map(|(p, s, b)| (p.to_string(), (s, b))).collect();
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let hits: Hits = Arc::new(Mutex::new(HashMap::new()));
        let h = hits.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut req = [0u8; 4096];
                let got = s.read(&mut req).unwrap_or(0);
                let line = String::from_utf8_lossy(&req[..got]).lines().next().unwrap_or("").to_string();
                let path = line.split(' ').nth(1).unwrap_or("").to_string();
                *h.lock().unwrap().entry(path.clone()).or_insert(0) += 1;
                let (status, body) = routes.get(&path).cloned().unwrap_or((404, b"not here".to_vec()));
                let _ = s.write_all(format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
                let _ = s.write_all(&body);
            }
        });
        (base, hits)
    }

    fn hits(h: &Hits, path: &str) -> usize {
        h.lock().unwrap().get(path).copied().unwrap_or(0)
    }

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(data).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    /// A single-file item: `to` from base+path, pinned to `good`, its copy at base+copy
    fn file_item(base: &str, path: &str, to: &str, good: &[u8], copy: Option<&str>) -> Value {
        let mut it = json!({"url": format!("{base}{path}"), "to": to, "sha256": sha(good)});
        if let Some(c) = copy {
            it["mirror"] = json!({"url": format!("{base}{c}"), "sha256": sha(good), "size": good.len()});
        }
        it
    }

    /// Runs fetch_all for a component with these items into a fresh game folder; the folder
    /// (kept until the result is dropped) and the outcome
    fn run(items: Vec<Value>) -> (TempDir, Result<(), String>) {
        let root = TempDir(crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backups-").unwrap());
        let hl = root.0.join("Half-Life");
        fake_game(&hl, "cstrike");
        let install = install_at(&hl);
        let res = repo_root();
        let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
        let mut rec = Record::open(&hl.join("cstrike"));
        rec.begin("mode-test");
        let tmp = TempDir::new().unwrap();
        let urls: Vec<String> = items.iter().filter_map(|i| i["archive"].as_str().or(i["url"].as_str()).map(String::from)).collect();
        let r = components::fetch_all(&mut rec, &ctx, &json!({"name": "Test Mode", "fetch": items}), &tmp);
        // (the downloads' cache: these addresses are this test's own)
        for u in urls {
            let _ = std::fs::remove_file(fetch::cache_dir().join(fetch::cache_name(&u)));
        }
        (root, r)
    }

    fn placed(root: &TempDir, rel: &str) -> Option<Vec<u8>> {
        std::fs::read(root.0.join("Half-Life/cstrike").join(rel)).ok()
    }

    #[test]
    fn the_original_first_and_the_copy_when_it_cant_send_it() {
        let (a, b) = (b"sound one".to_vec(), b"sound two".to_vec());
        let (base, h) = serve(vec![("/orig/a.wav", 200, a.clone()), ("/copy/a.wav", 200, a.clone()), ("/copy/b.wav", 200, b.clone())]);
        // (b.wav: the original answers 404, gone)
        let (root, r) = run(vec![file_item(&base, "/orig/a.wav", "sound/t/a.wav", &a, Some("/copy/a.wav")), file_item(&base, "/orig/b.wav", "sound/t/b.wav", &b, Some("/copy/b.wav"))]);
        r.unwrap();
        assert_eq!(placed(&root, "sound/t/a.wav"), Some(a));
        assert_eq!(placed(&root, "sound/t/b.wav"), Some(b));
        assert_eq!(hits(&h, "/copy/a.wav"), 0, "the original worked: its copy isn't touched");
        assert_eq!((hits(&h, "/orig/b.wav"), hits(&h, "/copy/b.wav")), (1, 1));
    }

    #[test]
    fn a_host_that_is_down_goes_straight_to_the_copies() {
        let (a, b) = (b"sound one".to_vec(), b"sound two".to_vec());
        let (orig, oh) = serve(vec![("/a.wav", 503, vec![]), ("/b.wav", 503, vec![])]);
        let (copy, ch) = serve(vec![("/a.wav", 200, a.clone()), ("/b.wav", 200, b.clone())]);
        let mut items = vec![file_item(&orig, "/a.wav", "sound/t/a.wav", &a, None), file_item(&orig, "/b.wav", "sound/t/b.wav", &b, None)];
        items[0]["mirror"] = json!({"url": format!("{copy}/a.wav"), "sha256": sha(&a), "size": a.len()});
        items[1]["mirror"] = json!({"url": format!("{copy}/b.wav"), "sha256": sha(&b), "size": b.len()});
        let (root, r) = run(items);
        r.unwrap();
        assert_eq!(placed(&root, "sound/t/a.wav"), Some(a));
        assert_eq!(placed(&root, "sound/t/b.wav"), Some(b));
        assert!(hits(&oh, "/a.wav") > 1, "the original asked again a few times");
        assert_eq!(hits(&oh, "/b.wav"), 0, "not waited on again");
        assert_eq!((hits(&ch, "/a.wav"), hits(&ch, "/b.wav")), (1, 1));
    }

    #[test]
    fn an_archive_that_changed_upstream_uses_the_copy() {
        // (no pinned archive sha256, like GitHub's tarballs: only the files inside tell)
        let good = zip_of(&[("pkg/sound/t/x.wav", b"the tested sound")]);
        let changed = zip_of(&[("pkg/sound/t/x.wav", b"another sound")]);
        let (base, h) = serve(vec![("/orig/pkg.zip", 200, changed), ("/copy/pkg.zip", 200, good.clone())]);
        let item = json!({"archive": format!("{base}/orig/pkg.zip"), "strip": "pkg/", "files": {"sound/t/x.wav": sha(b"the tested sound")},
            "mirror": {"url": format!("{base}/copy/pkg.zip"), "sha256": sha(&good), "size": good.len()}});
        let (root, r) = run(vec![item]);
        r.unwrap();
        assert_eq!(placed(&root, "sound/t/x.wav").as_deref(), Some(&b"the tested sound"[..]));
        assert_eq!((hits(&h, "/orig/pkg.zip"), hits(&h, "/copy/pkg.zip")), (1, 1));
    }

    #[test]
    fn a_copy_that_isnt_the_file_is_refused() {
        let a = b"sound one".to_vec();
        let (base, h) = serve(vec![("/copy/a.wav", 200, b"something else".to_vec())]);
        let (root, r) = run(vec![file_item(&base, "/orig/a.wav", "sound/t/a.wav", &a, Some("/copy/a.wav"))]);
        let e = r.unwrap_err();
        assert!(e.contains("backup copy couldn't be used either"), "{e}");
        assert_eq!(placed(&root, "sound/t/a.wav"), None, "nothing went in");
        assert!(hits(&h, "/copy/a.wav") >= 1);
    }

    #[test]
    fn without_a_copy_there_is_no_fallback() {
        let (base, h) = serve(vec![("/copy/a.wav", 200, b"sound".to_vec())]);
        let item = json!({"url": format!("{base}/orig/a.wav"), "to": "sound/t/a.wav"});
        let (root, r) = run(vec![item]);
        assert!(r.unwrap_err().contains("404"));
        assert_eq!(hits(&h, "/copy/a.wav"), 0);
        assert_eq!(placed(&root, "sound/t/a.wav"), None);
    }

    #[test]
    fn a_copy_needs_its_sha256() {
        let ok = json!({"mirror": {"url": "https://dl.lonerstrike.com/mods/mode-x/a.wav", "sha256": "A".repeat(64), "size": 1}});
        assert_eq!(fetch::Backup::of(&ok).map(|b| b.sha256), Some("a".repeat(64)));
        assert!(fetch::Backup::of(&json!({"mirror": {"url": "https://dl.lonerstrike.com/mods/mode-x/a.wav", "sha256": "abc"}})).is_none());
        assert!(fetch::Backup::of(&json!({})).is_none());
    }
}

/// A bot pack put in after Loner-Strike (its ReGameDLL over Loner-Strike's, its own bot files in
/// CS 1.6): foreign_bots says so, and the bot files' button puts Loner-Strike's back, the pack's
/// backed up and back again when Loner-Strike is removed. Nothing to say: nothing said, nothing changed.
#[test]
fn a_bot_pack_is_said_and_put_back() {
    let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "botpack-").unwrap();
    let hl = root.join("Half-Life");
    fake_game(&hl, "cstrike");
    let install = install_at(&hl);
    let res = repo_root();
    let ctx = Ctx { install: &install, res: &res, progress: &Quiet, store: None };
    let dir = hl.join("cstrike");
    // a bot pack from before Loner-Strike: setup keeps its bot files
    std::fs::write(dir.join("BotProfile.db"), "// a bot pack's\r\nDefault\r\n\tSkill = 50\r\nEnd\r\n").unwrap();
    std::fs::write(dir.join("BotChatter.db"), "// a bot pack's chatter\r\n").unwrap();
    let mut rec = Record::open(&dir);
    rec.begin("foundation");
    rec.write(crate::gamebin::MP, "MZ...ReGameDLL...bot_ls_lines").unwrap();
    rec.done("foundation", json!(1)).unwrap();
    rec.begin("core");
    core::bot_styles(&mut rec, &ctx, "cstrike").unwrap();
    rec.done("core", json!(1)).unwrap();
    assert_eq!(foundation::foreign_bots(&dir), foundation::ForeignBots { brain: false, files: vec!["BotProfile.db".into(), "BotChatter.db".into()] });

    // its ReGameDLL over Loner-Strike's (the same size, later): seen
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(dir.join(crate::gamebin::MP), "MZ...ReGameDLL...other_lines").unwrap();
    assert!(foundation::foreign_bots(&dir).brain);

    // the button: Loner-Strike's bot files, the pack's backed up
    let msg = use_our_bot_files(&install, &res, "cstrike").unwrap();
    assert!(msg.contains("Loner-Strike's bot files again"), "{msg}");
    assert!(std::fs::read_to_string(dir.join("BotProfile.db")).unwrap().starts_with("// BotProfile.db written by Loner-Strike"));
    assert!(!std::fs::read_to_string(dir.join("BotChatter.db")).unwrap().contains("a bot pack's"));
    assert!(foundation::foreign_bots(&dir).files.is_empty());
    // (again: nothing to do, nothing changes)
    let before = snapshot(&dir);
    use_our_bot_files(&install, &res, "cstrike").unwrap();
    assert_eq!(snapshot(&dir), before);

    // removing Loner-Strike: the pack's files are back
    let mut rec = Record::open(&dir);
    rec.uninstall(None).unwrap();
    assert!(std::fs::read_to_string(dir.join("BotProfile.db")).unwrap().starts_with("// a bot pack's"));
    assert!(std::fs::read_to_string(dir.join("BotChatter.db")).unwrap().starts_with("// a bot pack's chatter"));

    // Condition Zero keeps its own bot files (the game's): only the server code is looked at
    fake_game(&hl, "czero");
    let cz = hl.join("czero");
    let mut rec = Record::open(&cz);
    rec.begin("core");
    rec.write("BotProfile_Gods.db", "x").unwrap();
    rec.done("core", json!(1)).unwrap();
    assert_eq!(foundation::foreign_bots(&cz), foundation::ForeignBots::default());
    let _ = std::fs::remove_dir_all(&root);
}
