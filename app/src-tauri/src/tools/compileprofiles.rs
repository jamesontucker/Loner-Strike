//! 2.0 (editor parity): compile profiles, like Hammer's and J.A.C.K.'s expert compile settings.
//! Beside Fast, Normal and Final, a mapper saves named profiles: which stages run (VIS and RAD
//! can be left out) and each stage's own switches for the bundled SDHLT 1.3.1 (RAD -bounce,
//! -smooth, -texchop, -extra; VIS -full; CSG -cliptype; ...). Playtest compiles with the chosen
//! profile too.
//!
//! Switches are never passed through a shell: they're checked one by one against the switches
//! this compiler version has (its own usage text, `testdata/sdhlt-1.3.1-usage-*.txt`, checked
//! by `switches_are_the_compilers_own`), with each value's kind and range, and handed to the
//! program as a list of arguments. A typo is refused with the closest real switch instead of
//! being passed on (or silently ignored by the compiler). Switches the app sets itself (threads,
//! priority, WADs) or that would break the app's steps (entities-only, leak-only, a file the
//! compiler would read from anywhere) aren't allowed, and say why.
//!
//!   GET  /api/tools/compile/profiles          the profiles (built-in and saved) and every switch
//!   GET  /api/tools/compile/profiles/check    ?stage=rad&text=-bounce 4 -smooth 50: checked
//!   POST /api/tools/compile/profiles/save     {name, stages{vis, rad}, switches{csg,bsp,vis,rad}, note?, replace?}
//!   POST /api/tools/compile/profiles/delete   {name}
//! Profiles are the person's, kept in `<app data>/tools/compile/profiles.json`.

use super::compile::{Preset, Stage};
use crate::server::Shared;
use axum::extract::Query;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

// ---- the compiler's switches ---------------------------------------------------------------

/// What a switch takes after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arg {
    /// nothing
    Flag,
    /// a whole number in a range
    Int(i64, i64),
    /// a number in a range
    Num(f64, f64),
    /// one word of a list
    Choice(&'static [&'static str]),
    /// three numbers in a range (red green blue)
    Rgb(f64, f64),
}

#[derive(Clone, Debug)]
pub struct Switch {
    pub name: &'static str,
    pub arg: Arg,
    /// what it does, in plain words (the panel shows it translated: list_in)
    pub help: crate::i18n::Msg,
}

const fn sw(name: &'static str, arg: Arg, help: crate::i18n::Msg) -> Switch {
    Switch { name, arg, help }
}

use Arg::*;

/// Every stage has these.
const SHARED: &[Switch] = &[
    sw("-chart", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.shared.chart", "Print the map's limits (planes, clipnodes, ...) in the log.")),
    sw("-estimate", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.shared.estimate", "Show the time left while it works.")),
    sw("-verbose", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.shared.verbose", "A longer log, with more detail.")),
    sw("-noinfo", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.shared.noinfo", "Leave the settings list out of the log.")),
    sw("-dev", Int(0, 4), crate::i18n::Msg::new("tools.compileProfiles.help.shared.dev", "Developer messages in the log (0 to 4).")),
    sw("-texdata", Int(1024, 1_048_576), crate::i18n::Msg::new("tools.compileProfiles.help.shared.texdata", "Memory for textures, in KB.")),
    sw("-lightdata", Int(1024, 1_048_576), crate::i18n::Msg::new("tools.compileProfiles.help.shared.lightdata", "Memory for lighting, in KB.")),
];

const CSG: &[Switch] = &[
    sw("-nowadtextures", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.nowadtextures", "Put every texture the map uses inside the .bsp (players then need no WADs).")),
    sw("-noclip", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.noclip", "Build no collision: players fall through everything. For quick looks only.")),
    sw("-clipeconomy", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.clipeconomy", "Leave out collision nobody can reach (fewer clipnodes).")),
    sw("-cliptype", Choice(&["smallest", "normalized", "simple", "precise", "legacy"]), crate::i18n::Msg::new("tools.compileProfiles.help.csg.cliptype", "How collision is built round brushes: simple is the default (the compiler's own help says legacy, but simple is what it uses); precise stops floaty ramps.")),
    sw("-noskyclip", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.noskyclip", "Don't add collision to sky brushes automatically.")),
    sw("-tiny", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.csg.tiny", "Faces smaller than this area are thrown away.")),
    sw("-brushunion", Num(0.0, 100.0), crate::i18n::Msg::new("tools.compileProfiles.help.csg.brushunion", "Warn when brushes overlap by more than this percent.")),
    sw("-nonulltex", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.nonulltex", "Keep NULL faces (they're normally removed).")),
    sw("-nonullifytrigger", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.nonullifytrigger", "Keep AAATRIGGER faces (they're normally removed).")),
    sw("-nolightopt", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.nolightopt", "Don't merge lights that need no entity in the game.")),
    sw("-notextconvert", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.notextconvert", "Don't convert game_text messages to UTF-8.")),
    sw("-nowadautodetect", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.csg.nowadautodetect", "Use every WAD the map lists, used or not.")),
];

const BSP: &[Switch] = &[
    sw("-subdivide", Int(64, 512), crate::i18n::Msg::new("tools.compileProfiles.help.bsp.subdivide", "Split faces bigger than this (240 is the game's usual; up to 512 for the 25th anniversary game).")),
    sw("-maxnodesize", Int(64, 65536), crate::i18n::Msg::new("tools.compileProfiles.help.bsp.maxnodesize", "The biggest piece the map is cut into for visibility (default 1024).")),
    sw("-notjunc", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.notjunc", "Don't fix T-junctions (cracks may show). Not for final maps.")),
    sw("-nobrink", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.nobrink", "Don't smooth brinks (players may catch on edges). Not for final maps.")),
    sw("-noclip", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.noclip", "Build no collision. For quick looks only.")),
    sw("-nofill", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.nofill", "Don't fill the outside: hides leaks instead of finding them. Not for final maps.")),
    sw("-noinsidefill", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.noinsidefill", "Don't fill empty spaces inside solid areas.")),
    sw("-noopt", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.noopt", "Don't optimize planes when writing the map. Not for final maps.")),
    sw("-noclipnodemerge", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.noclipnodemerge", "Don't merge clipnodes.")),
    sw("-nonulltex", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.nonulltex", "Keep NULL faces.")),
    sw("-nohull2", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.nohull2", "Leave out the big hull (big monsters and pushables): saves clipnodes; Counter-Strike doesn't use it.")),
    sw("-nohull3", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.nohull3", "Leave out the crouching hull. Counter-Strike players crouch: keep it.")),
    sw("-viewportal", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.bsp.viewportal", "Write the portals to a .pts file to look at.")),
];

const VIS: &[Switch] = &[
    sw("-fast", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.vis.fast", "Quick visibility: draws more than it needs. For testing.")),
    sw("-full", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.vis.full", "Thorough visibility: slower, draws less. For release.")),
    sw("-nofixprt", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.vis.nofixprt", "Keep the portal file as it is (for J.A.C.K.'s portal view).")),
    sw("-maxdistance", Int(0, 65536), crate::i18n::Msg::new("tools.compileProfiles.help.vis.maxdistance", "Nothing further than this many units is drawn (0: no limit).")),
];

const RAD: &[Switch] = &[
    sw("-fast", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.fast", "Quick lighting. For testing.")),
    sw("-extra", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.extra", "Smoother lighting (9 samples per point), and at least 12 bounces unless -bounce says otherwise. For release.")),
    sw("-vismatrix", Choice(&["normal", "sparse", "off"]), crate::i18n::Msg::new("tools.compileProfiles.help.rad.vismatrix", "How RAD keeps what sees what: sparse or off use less memory on big maps.")),
    sw("-pre25", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.pre25", "Light for the game from before its 25th anniversary update.")),
    sw("-bounce", Int(0, 100), crate::i18n::Msg::new("tools.compileProfiles.help.rad.bounce", "Light bounces off walls this many times (default 8).")),
    sw("-ambient", Rgb(0.0, 1.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.ambient", "Light everywhere, red green blue from 0 to 1.")),
    sw("-ao", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.ao", "Ambient occlusion: darker corners and creases.")),
    sw("-aoscale", Num(0.0, 1024.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aoscale", "Ambient occlusion: how far it reaches.")),
    sw("-aogain", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aogain", "Ambient occlusion: how sharp corners get.")),
    sw("-aolevel", Int(1, 8), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aolevel", "Ambient occlusion: sampling level, 1 to 8.")),
    sw("-aominweight", Num(0.0, 0.1), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aominweight", "Ambient occlusion: skip rays below this weight (0 to 0.1).")),
    sw("-aostudio", Int(0, 3), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aostudio", "Ambient occlusion from models: 0 as they say, 1 fast, 2 normal, 3 slow.")),
    sw("-aoopacity", Num(0.0, 8.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aoopacity", "Ambient occlusion: strength, 0 to 8.")),
    sw("-aocolor", Rgb(0.0, 255.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aocolor", "Ambient occlusion: tint, red green blue from 0 to 255.")),
    sw("-aomode", Int(0, 1), crate::i18n::Msg::new("tools.compileProfiles.help.rad.aomode", "Ambient occlusion tint: 0 normal, 1 additive.")),
    sw("-aostats", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.aostats", "Ambient occlusion statistics in the log.")),
    sw("-limiter", Int(-1, 255), crate::i18n::Msg::new("tools.compileProfiles.help.rad.limiter", "Clip light brighter than this (-1: no limit).")),
    sw("-circus", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.circus", "Light unlit spots brightly so you can find them.")),
    sw("-nospread", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.nospread", "No spread on the sun's light.")),
    sw("-nopaque", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.nopaque", "Brush entities set to cast shadows don't, this time.")),
    sw("-nostudioshadow", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.nostudioshadow", "Models don't cast shadows, this time.")),
    sw("-smooth", Num(0.0, 180.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.smooth", "Corners sharper than this many degrees aren't lit smoothly.")),
    sw("-smooth2", Num(0.0, 180.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.smooth2", "The same between faces with different textures.")),
    sw("-chop", Num(1.0, 1024.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.chop", "Light sample size on walls in units (default 64; smaller is finer and slower).")),
    sw("-texchop", Num(1.0, 1024.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.texchop", "Light sample size on texture lights (default 32).")),
    sw("-notexscale", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.notexscale", "Light samples don't follow the texture's scale.")),
    sw("-coring", Num(0.0, 255.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.coring", "Light under this is black.")),
    sw("-dlight", Num(0.0, 255.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.dlight", "Direct light under this is left out.")),
    sw("-nolerp", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.nolerp", "Nearest bounce light instead of blending.")),
    sw("-fade", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.fade", "Lights fade faster (bigger) or slower.")),
    sw("-texlightgap", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.texlightgap", "Dark gap in front of texture lights, in texture pixels.")),
    sw("-scale", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.scale", "All light times this.")),
    sw("-gamma", Num(0.1, 4.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.gamma", "Lighting gamma (default 0.55).")),
    sw("-sky", Num(0.0, 1.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.sky", "How much sunlight reaches the shade outside.")),
    sw("-noskyfix", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.noskyfix", "light_environment doesn't light the whole map from the sky (the old way).")),
    sw("-incremental", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.incremental", "Keep the light transfers in a file to reuse next time.")),
    sw("-colourgamma", Rgb(0.1, 4.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.colourgamma", "Gamma for red, green and blue.")),
    sw("-colourscale", Rgb(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.colourscale", "Light scale for red, green and blue.")),
    sw("-colourjitter", Rgb(0.0, 255.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.colourjitter", "Noise per color, against banding.")),
    sw("-jitter", Rgb(0.0, 255.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.jitter", "Gray noise, against banding.")),
    sw("-customshadowwithbounce", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.customshadowwithbounce", "Custom shadows also on bounced light.")),
    sw("-rgbtransfers", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.rgbtransfers", "Colored light transfers (for custom shadows).")),
    sw("-minlight", Int(0, 255), crate::i18n::Msg::new("tools.compileProfiles.help.rad.minlight", "The darkest any surface gets, 0 to 255.")),
    sw("-compress", Int(0, 2), crate::i18n::Msg::new("tools.compileProfiles.help.rad.compress", "Light transfer precision: 0 32-bit, 1 16-bit, 2 8-bit.")),
    sw("-rgbcompress", Int(0, 3), crate::i18n::Msg::new("tools.compileProfiles.help.rad.rgbcompress", "Colored transfer precision: 0 96-bit to 3 24-bit.")),
    sw("-softsky", Int(0, 1), crate::i18n::Msg::new("tools.compileProfiles.help.rad.softsky", "Smooth sky light: 0 off, 1 on.")),
    sw("-depth", Num(0.0, 64.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.depth", "Thickness of see-through surfaces.")),
    sw("-blockopaque", Int(0, 1), crate::i18n::Msg::new("tools.compileProfiles.help.rad.blockopaque", "Remove dark edges round shadow-casting entities: 0 off, 1 on.")),
    sw("-notextures", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.notextures", "Don't read textures: no colored bounce light.")),
    sw("-texreflectgamma", Num(0.1, 4.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.texreflectgamma", "How texture color turns into reflected light.")),
    sw("-texreflectscale", Num(0.0, 1.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.texreflectscale", "How much a white texture reflects.")),
    sw("-blur", Num(1.0, 16.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.blur", "Blur the lightmap (bigger samples).")),
    sw("-blurclamp", Num(0.0, 1.0), crate::i18n::Msg::new("tools.compileProfiles.help.rad.blurclamp", "Keep blur out of shadow edges, 0 to 1.")),
    sw("-nobleedfix", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.nobleedfix", "Don't fix light bleeding through walls with big blur.")),
    sw("-noemitterrange", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.noemitterrange", "Don't fix the sharp bright spots small texture lights make.")),
    sw("-pcf", Int(1, 8), crate::i18n::Msg::new("tools.compileProfiles.help.rad.pcf", "Softer shadow edges: samples per axis, 1 (off) to 8.")),
    sw("-drawoverload", Flag, crate::i18n::Msg::new("tools.compileProfiles.help.rad.drawoverload", "Show the spots that are too bright.")),
];

/// Switches the app sets itself or that would break its steps, with why.
const NOT_ALLOWED: &[(&str, crate::i18n::Msg)] = &[
    ("-low", crate::i18n::Msg::new("tools.compileProfiles.why.low", "Loner-Strike already runs the compiler at low priority.")),
    ("-high", crate::i18n::Msg::new("tools.compileProfiles.why.high", "Loner-Strike runs the compiler at low priority so the computer stays usable.")),
    ("-threads", crate::i18n::Msg::new("tools.compileProfiles.why.threads", "Set how many cores it uses with Use all cores in the Compile panel.")),
    ("-console", crate::i18n::Msg::new("tools.compileProfiles.why.console", "The compiler's output already shows in the Compile panel.")),
    ("-lang", crate::i18n::Msg::new("tools.compileProfiles.why.lang", "The compiler's messages stay in English, so Loner-Strike can read them.")),
    ("-nolog", crate::i18n::Msg::new("tools.compileProfiles.why.nolog", "Loner-Strike reads the compile log to show problems.")),
    ("-noresetlog", crate::i18n::Msg::new("tools.compileProfiles.why.noresetlog", "Loner-Strike keeps each compile's log for you.")),
    ("-wadinclude", crate::i18n::Msg::new("tools.compileProfiles.why.wadinclude", "Loner-Strike puts your own WADs inside the map for you.")),
    ("-wadcfgfile", crate::i18n::Msg::new("tools.compileProfiles.why.wadcfgfile", "WADs come from the map's WAD list (Map properties).")),
    ("-wadconfig", crate::i18n::Msg::new("tools.compileProfiles.why.wadcfgfile", "WADs come from the map's WAD list (Map properties).")),
    ("-waddir", crate::i18n::Msg::new("tools.compileProfiles.why.wadcfgfile", "WADs come from the map's WAD list (Map properties).")),
    ("-nullfile", crate::i18n::Msg::new("tools.compileProfiles.why.nullfile", "It reads a file from anywhere on the computer.")),
    ("-hullfile", crate::i18n::Msg::new("tools.compileProfiles.why.nullfile", "It reads a file from anywhere on the computer.")),
    ("-lights", crate::i18n::Msg::new("tools.compileProfiles.why.lights", "Use Map > Texture lights… for this map's texture lights.")),
    ("-onlyents", crate::i18n::Msg::new("tools.compileProfiles.why.onlyents", "An entities-only update needs a map compiled before; compile the whole map.")),
    ("-leakonly", crate::i18n::Msg::new("tools.compileProfiles.why.leakonly", "A leak-only run makes no map, and the next stages need one.")),
    ("-scale", crate::i18n::Msg::new("tools.compileProfiles.why.scale", "On CSG it scales the whole map away from what the editor shows.")),
    ("-worldextent", crate::i18n::Msg::new("tools.compileProfiles.why.worldextent", "The game can't load maps beyond its usual size limits.")),
    ("-dump", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-drawpatch", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-drawsample", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-drawedge", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-drawlerp", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-drawnudge", crate::i18n::Msg::new("tools.compileProfiles.why.dump", "It writes debug files you can't look at here.")),
    ("-sparse", crate::i18n::Msg::new("tools.compileProfiles.why.sparse", "Use -vismatrix sparse.")),
    ("-nomatrix", crate::i18n::Msg::new("tools.compileProfiles.why.nomatrix", "Use -vismatrix off.")),
];

/// The switches a stage takes here (the stage's own, then the shared ones).
pub fn switches(stage: Stage) -> Vec<Switch> {
    let own: &[Switch] = match stage {
        Stage::Csg => CSG,
        Stage::Bsp => BSP,
        Stage::Vis => VIS,
        Stage::Rad => RAD,
    };
    own.iter().chain(SHARED.iter()).cloned().collect()
}

fn arg_json(a: Arg) -> Value {
    match a {
        Flag => json!({"kind": "flag"}),
        Int(lo, hi) => json!({"kind": "int", "min": lo, "max": hi}),
        Num(lo, hi) => json!({"kind": "number", "min": lo, "max": hi}),
        Choice(c) => json!({"kind": "choice", "choices": c}),
        Rgb(lo, hi) => json!({"kind": "rgb", "min": lo, "max": hi}),
    }
}

fn stage_of(id: &str) -> Option<Stage> {
    Stage::ALL.into_iter().find(|s| s.id() == id)
}

/// Edit distance, for "did you mean".
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (row[j] + 1).min(row[j - 1] + 1).min(prev + usize::from(a[i - 1] != b[j - 1]));
            prev = cur;
        }
    }
    row[b.len()]
}

fn number(v: &str) -> Option<f64> {
    // plain decimal numbers only (no hex, inf, nan or exponents)
    let ok = !v.is_empty() && v.len() <= 16 && v.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') && v.chars().filter(|c| *c == '.').count() <= 1 && v.rfind('-').map_or(true, |i| i == 0);
    ok.then(|| v.parse::<f64>().ok()).flatten().filter(|n| n.is_finite())
}

/// Checks a stage's switches as typed: Ok(the arguments to pass, one per item) or Err(every
/// problem, in plain words).
pub fn check(stage: Stage, text: &str) -> Result<Vec<String>, Vec<String>> {
    if text.len() > 2000 {
        return Err(vec![crate::i18n::Msg::new("tools.compileProfiles.tooLong", "That's too many switches for one stage.").en()]);
    }
    let known = switches(stage);
    let program = stage.program();
    let words: Vec<&str> = text.split_whitespace().collect();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let mut seen: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        i += 1;
        if !w.starts_with('-') || w.len() < 2 {
            errors.push(crate::i18n::Msg::new("tools.compileProfiles.notASwitch", "\"{{word}}\" isn't a switch: switches start with - (like -bounce 4).").arg("word", &w).en());
            continue;
        }
        let low = w.to_ascii_lowercase();
        let Some(s) = known.iter().find(|s| s.name == low) else {
            if let Some((_, why)) = NOT_ALLOWED.iter().find(|(n, _)| *n == low) {
                // (why is a message of its own: the panel translates it inside this one)
                errors.push(crate::i18n::Msg::new("tools.compileProfiles.notAllowedHere", "{{switch}} can't be used here: {{text}}").arg("switch", &low).arg("text", why).en());
            } else {
                let near = known.iter().map(|s| (distance(&low, s.name), s.name)).min().filter(|(d, _)| *d <= 3).map(|(_, n)| n);
                errors.push(match near {
                    Some(n) => crate::i18n::Msg::new("tools.compileProfiles.unknownDidYouMean", "{{program}} has no {{switch}} switch. Did you mean {{near}}?").arg("program", &program).arg("switch", &low).arg("near", &n).en(),
                    None => crate::i18n::Msg::new("tools.compileProfiles.unknown", "{{program}} has no {{switch}} switch.").arg("program", &program).arg("switch", &low).en(),
                });
            }
            // skip what looks like its value
            while i < words.len() && !words[i].starts_with('-') {
                i += 1;
            }
            continue;
        };
        if seen.contains(&s.name) {
            errors.push(crate::i18n::Msg::new("tools.compileProfiles.twice", "{{switch}} is there twice.").arg("switch", &s.name).en());
        }
        seen.push(s.name);
        let need = match s.arg {
            Flag => 0,
            Rgb(..) => 3,
            _ => 1,
        };
        let vals: Vec<&str> = words[i..].iter().take(need).copied().collect();
        // (a value can be negative, so "-1" after -limiter is its value)
        if vals.len() < need || vals.iter().any(|v| v.starts_with('-') && number(v).is_none()) {
            errors.push(needs_value(s.name, s.arg));
            continue;
        }
        i += need;
        let mut bad = false;
        let mut vals_out = Vec::new();
        for v in &vals {
            let ok = match s.arg {
                Flag => true,
                Int(lo, hi) => v.parse::<i64>().ok().filter(|n| (lo..=hi).contains(n)).is_some(),
                Num(lo, hi) | Rgb(lo, hi) => number(v).filter(|n| *n >= lo && *n <= hi).is_some(),
                Choice(c) => c.contains(&v.to_ascii_lowercase().as_str()),
            };
            if !ok {
                bad = true;
            }
            vals_out.push(if matches!(s.arg, Choice(_)) { v.to_ascii_lowercase() } else { v.to_string() });
        }
        if bad {
            errors.push(bad_value(s.name, s.arg, &vals.join(" ")));
            continue;
        }
        out.push(s.name.to_string());
        out.extend(vals_out);
    }
    if stage == Stage::Vis && seen.contains(&"-fast") && seen.contains(&"-full") {
        errors.push(crate::i18n::Msg::new("tools.compileProfiles.fastAndFull", "VIS can't be both -fast and -full: pick one.").en());
    }
    if stage == Stage::Rad && seen.contains(&"-fast") && seen.contains(&"-extra") {
        errors.push(crate::i18n::Msg::new("tools.compileProfiles.fastAndExtra", "RAD can't be both -fast and -extra: pick one.").en());
    }
    // RAD's -extra raises the bounces to 12 when it's read, so after an explicit -bounce it would
    // undo it: it goes first, and the -bounce the person typed wins
    if stage == Stage::Rad && seen.contains(&"-extra") && seen.contains(&"-bounce") {
        out.retain(|w| w != "-extra");
        out.insert(0, "-extra".into());
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// "-bounce needs a whole number from 0 to 1000 after it." (a message for each kind of value,
/// so a language says what it takes in its own words)
fn needs_value(name: &str, a: Arg) -> String {
    use crate::i18n::Msg;
    let n = crate::editor::mapfile::fmt_num;
    let m = match a {
        Flag => Msg::new("tools.compileProfiles.needsNothing", "{{switch}} needs nothing after it.").arg("switch", name),
        Int(lo, hi) => Msg::new("tools.compileProfiles.needsInt", "{{switch}} needs a whole number from {{min}} to {{max}} after it.").arg("switch", name).arg("min", lo).arg("max", hi),
        Num(lo, hi) => Msg::new("tools.compileProfiles.needsNumber", "{{switch}} needs a number from {{min}} to {{max}} after it.").arg("switch", name).arg("min", n(lo)).arg("max", n(hi)),
        Rgb(lo, hi) => Msg::new("tools.compileProfiles.needsRgb", "{{switch}} needs three numbers (red green blue) from {{min}} to {{max}} after it.").arg("switch", name).arg("min", n(lo)).arg("max", n(hi)),
        Choice(c) => Msg::new("tools.compileProfiles.needsChoice", "{{switch}} needs one of {{choices}} after it.").arg("switch", name).arg("choices", c.join(", ")),
    };
    m.en()
}

/// "-bounce takes a whole number from 0 to 1000, not "x"."
fn bad_value(name: &str, a: Arg, value: &str) -> String {
    use crate::i18n::Msg;
    let n = crate::editor::mapfile::fmt_num;
    let m = match a {
        Flag => Msg::new("tools.compileProfiles.badNothing", "{{switch}} takes no value (not \"{{value}}\").").arg("switch", name),
        Int(lo, hi) => Msg::new("tools.compileProfiles.badInt", "{{switch}} takes a whole number from {{min}} to {{max}}, not \"{{value}}\".").arg("switch", name).arg("min", lo).arg("max", hi),
        Num(lo, hi) => Msg::new("tools.compileProfiles.badNumber", "{{switch}} takes a number from {{min}} to {{max}}, not \"{{value}}\".").arg("switch", name).arg("min", n(lo)).arg("max", n(hi)),
        Rgb(lo, hi) => Msg::new("tools.compileProfiles.badRgb", "{{switch}} takes three numbers (red green blue) from {{min}} to {{max}}, not \"{{value}}\".").arg("switch", name).arg("min", n(lo)).arg("max", n(hi)),
        Choice(c) => Msg::new("tools.compileProfiles.badChoice", "{{switch}} takes one of {{choices}}, not \"{{value}}\".").arg("switch", name).arg("choices", c.join(", ")),
    };
    m.arg("value", value).en()
}

// ---- profiles --------------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stages {
    #[serde(default = "yes")]
    pub vis: bool,
    #[serde(default = "yes")]
    pub rad: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Switches {
    #[serde(default)]
    pub csg: String,
    #[serde(default)]
    pub bsp: String,
    #[serde(default)]
    pub vis: String,
    #[serde(default)]
    pub rad: String,
}

impl Switches {
    pub fn of(&self, s: Stage) -> &str {
        match s {
            Stage::Csg => &self.csg,
            Stage::Bsp => &self.bsp,
            Stage::Vis => &self.vis,
            Stage::Rad => &self.rad,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub stages: Stages,
    #[serde(default)]
    pub switches: Switches,
}

/// What a compile runs: the stages and each one's checked switches.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// the profile's name as the panel shows it ("Normal", "Lit test")
    pub label: String,
    pub stages: Vec<Stage>,
    /// per stage, in Stage::ALL order
    pub flags: [Vec<String>; 4],
    /// the built-in preset it's closest to (the panel's "Final compile" steps, the logs)
    pub base: Preset,
}

impl Recipe {
    pub fn flags(&self, s: Stage) -> &[String] {
        &self.flags[Stage::ALL.iter().position(|x| *x == s).unwrap_or(0)]
    }
}

fn builtin(p: Preset) -> Profile {
    let (name, vis, sw) = match p {
        Preset::Fast => ("Fast", false, Switches { rad: "-fast".into(), ..Default::default() }),
        Preset::Normal => ("Normal", true, Switches::default()),
        Preset::Final => ("Final", true, Switches { vis: "-full".into(), rad: "-extra".into(), ..Default::default() }),
    };
    Profile { name: name.into(), note: String::new(), stages: Stages { vis, rad: true }, switches: sw }
}

const BUILTINS: [Preset; 3] = [Preset::Fast, Preset::Normal, Preset::Final];

fn builtin_named(name: &str) -> Option<Preset> {
    BUILTINS.into_iter().find(|p| builtin(*p).name.eq_ignore_ascii_case(name.trim()))
}

/// A profile as a recipe, every switch checked again (a profile file edited by hand can't slip
/// anything past the check).
pub fn recipe(p: &Profile, base: Option<Preset>) -> Result<Recipe, String> {
    let mut flags: [Vec<String>; 4] = Default::default();
    let mut problems = Vec::new();
    for (i, s) in Stage::ALL.into_iter().enumerate() {
        match check(s, p.switches.of(s)) {
            Ok(v) => flags[i] = v,
            Err(e) => problems.extend(e.into_iter().map(|m| format!("{}: {m}", s.short()))),
        }
    }
    if !problems.is_empty() {
        return Err(crate::i18n::Msg::new("tools.compileProfiles.profileHasProblems", "The compile profile \"{{name}}\" has problems: {{problems}}").arg("name", &p.name).arg("problems", &problems.join(" ")).en());
    }
    let stages: Vec<Stage> = Stage::ALL.into_iter().filter(|s| match s {
        Stage::Vis => p.stages.vis,
        Stage::Rad => p.stages.rad,
        _ => true,
    }).collect();
    let base = base.unwrap_or(if !p.stages.vis {
        Preset::Fast
    } else if p.switches.vis.contains("-full") && p.switches.rad.contains("-extra") {
        Preset::Final
    } else {
        Preset::Normal
    });
    Ok(Recipe { label: p.name.clone(), stages, flags, base })
}

/// The recipe for a compile: the named profile (built-in or saved), else the preset.
pub fn recipe_for(profile: Option<&str>, preset: Preset) -> Result<Recipe, String> {
    recipe_in(&profiles_file(), profile, preset)
}

fn recipe_in(file: &Path, profile: Option<&str>, preset: Preset) -> Result<Recipe, String> {
    let Some(name) = profile.map(str::trim).filter(|n| !n.is_empty()) else { return recipe(&builtin(preset), Some(preset)) };
    if let Some(p) = builtin_named(name) {
        return recipe(&builtin(p), Some(p));
    }
    let saved = load(file);
    let p = saved.iter().find(|p| p.name.eq_ignore_ascii_case(name)).ok_or_else(|| crate::i18n::Msg::new("tools.compileProfiles.noSuchProfile", "There's no compile profile called \"{{name}}\" any more. Pick another in the Compile panel.").arg("name", &name).en())?;
    recipe(p, None)
}

pub fn profiles_file() -> PathBuf {
    crate::localdata::dir("tools/compile").join("profiles.json")
}

const MAX_PROFILES: usize = 50;

fn load(file: &Path) -> Vec<Profile> {
    std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| serde_json::from_value::<Vec<Profile>>(v["profiles"].clone()).ok()).unwrap_or_default()
}

fn store(file: &Path, list: &[Profile]) -> Result<(), String> {
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    crate::sys::write_atomic(file, serde_json::to_string_pretty(&json!({"profiles": list})).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.compileProfiles.couldntSave", "Couldn't save the compile profiles ({{reason}}).").arg("reason", &e).en())
}

fn valid_name(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.chars().count() <= 40 && n.chars().all(|c| c.is_alphanumeric() || " -_().,+'".contains(c))
}

/// The saved name of the person's own profile that saving `name` would replace (trimmed, any
/// case, as save_in matches it): what agents are asked about before they save over one.
pub fn yours_named(name: &str) -> Option<String> {
    yours_named_in(&profiles_file(), name)
}

fn yours_named_in(file: &Path, name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    load(file).into_iter().find(|p| p.name.eq_ignore_ascii_case(name)).map(|p| p.name)
}

/// Saves (or with `replace`, overwrites) a profile after checking it.
pub fn save_in(file: &Path, mut p: Profile, replace: bool) -> Result<Value, String> {
    p.name = p.name.trim().to_string();
    p.note = p.note.trim().chars().take(300).collect();
    if !valid_name(&p.name) {
        return Err(crate::i18n::Msg::new("tools.compileProfiles.badName", "A profile name is 1 to 40 letters, digits, spaces and - _ ( ) . , + '.").en());
    }
    if let Some(b) = builtin_named(&p.name) {
        return Err(crate::i18n::Msg::new("tools.compileProfiles.builtinName", "{{name}} is a built-in profile. Give yours another name.").arg("name", builtin(b).name).en());
    }
    for s in Stage::ALL {
        let v = match s {
            Stage::Csg => &mut p.switches.csg,
            Stage::Bsp => &mut p.switches.bsp,
            Stage::Vis => &mut p.switches.vis,
            Stage::Rad => &mut p.switches.rad,
        };
        *v = v.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    recipe(&p, None)?;
    let mut list = load(file);
    match list.iter().position(|x| x.name.eq_ignore_ascii_case(&p.name)) {
        Some(_) if !replace => return Err(crate::i18n::Msg::new("tools.compileProfiles.exists", "There's already a profile called \"{{name}}\".").arg("name", &p.name).en()),
        Some(i) => list[i] = p.clone(),
        None => {
            if list.len() >= MAX_PROFILES {
                return Err(crate::i18n::Msg::new("tools.compileProfiles.tooMany", "That's as many compile profiles as you can keep. Delete one first.").en());
            }
            list.push(p.clone());
        }
    }
    store(file, &list)?;
    Ok(json!({"ok": true, "profile": profile_json(&p, false)}))
}

pub fn delete_in(file: &Path, name: &str) -> Result<Value, String> {
    let mut list = load(file);
    let before = list.len();
    list.retain(|p| !p.name.eq_ignore_ascii_case(name.trim()));
    if list.len() == before {
        return Err(crate::i18n::Msg::new("tools.compileProfiles.noSuchProfileToDelete", "There's no saved profile called \"{{name}}\".").arg("name", &name).en());
    }
    store(file, &list)?;
    Ok(json!({"ok": true}))
}

/// A profile for the page: with the command lines each stage runs (the map and the app's own
/// switches shown as <map> and -low -threads N).
fn profile_json(p: &Profile, builtin: bool) -> Value {
    let r = recipe(p, None);
    let lines: Value = match &r {
        Ok(r) => Stage::ALL.iter().filter(|s| r.stages.contains(s)).map(|s| json!({"stage": s.id(), "line": format!("{} -low -threads N {}<map>", s.program(), r.flags(*s).iter().map(|f| format!("{f} ")).collect::<String>())})).collect(),
        Err(_) => json!([]),
    };
    json!({"name": p.name, "builtin": builtin, "note": p.note, "stages": p.stages, "switches": p.switches, "lines": lines, "error": r.err()})
}

pub fn list_in(file: &Path) -> Value {
    let mut profiles: Vec<Value> = BUILTINS.iter().map(|b| profile_json(&builtin(*b), true)).collect();
    profiles.extend(load(file).iter().map(|p| profile_json(p, false)));
    let sw: serde_json::Map<String, Value> = Stage::ALL
        .iter()
        .map(|s| {
            let list = switches(*s)
                .iter()
                .map(|x| {
                    let mut v = json!({"name": x.name, "arg": arg_json(x.arg)});
                    x.help.put(&mut v, "help");
                    v
                })
                .collect();
            (s.id().to_string(), Value::Array(list))
        })
        .collect();
    let not: Vec<Value> = NOT_ALLOWED
        .iter()
        .map(|(n, why)| {
            let mut v = json!({"name": n});
            why.put(&mut v, "why");
            v
        })
        .collect();
    json!({"compiler": format!("SDHLT {}", super::compile::SDHLT_VERSION), "profiles": profiles, "switches": sw, "notAllowed": not})
}

// ---- func_detail without a detail level -----------------------------------------------------

/// The compiler treats a func_detail's brushes as detail only with a detail level of 1 or more;
/// without the key they're plain world brushes (SDHLT reads a missing level as 0). A func_detail
/// made by retyping an entity, or imported from a .map that left the key out, gets level 1 in
/// the compiler's copy, as Hammer and J.A.C.K. write it. Returns the map to write (None: as it
/// is) and how many were filled in.
pub fn detail_defaults(doc: &crate::editor::doc::MapDocument) -> (Option<crate::editor::doc::MapDocument>, usize) {
    let ids: Vec<_> = doc.entities.iter().filter(|(_, e)| e.classname().eq_ignore_ascii_case("func_detail") && e.get("zhlt_detaillevel").map_or(true, |v| v.trim().is_empty())).map(|(id, _)| *id).collect();
    if ids.is_empty() {
        return (None, 0);
    }
    let mut d = doc.clone();
    for id in &ids {
        if let Some(e) = d.entities.get_mut(id) {
            e.set("zhlt_detaillevel", "1");
        }
    }
    (Some(d), ids.len())
}

// ---- texture lights: info_texlights to <map>.rad ----------------------------------------------

/// The map's texture lights (info_texlights, what Map > Texture lights… edits) for the lighting
/// stage as `<map>.rad`, the file RAD reads beside the map; the entity is left out of the
/// compiler's copy, so the finished map has nothing the game doesn't know ("Can't init
/// info_texlights" in its console). Returns the map to write (None: as it is), the .rad text
/// (None: no texture lights) and lights that were skipped (not 1, 3 or 4 numbers).
pub fn texlights_to_rad(doc: &crate::editor::doc::MapDocument) -> (Option<crate::editor::doc::MapDocument>, Option<String>, Vec<String>) {
    let ids: Vec<_> = doc.entities.iter().filter(|(_, e)| e.classname().eq_ignore_ascii_case("info_texlights")).map(|(id, _)| *id).collect();
    if ids.is_empty() {
        return (None, None, Vec::new());
    }
    let mut d = doc.clone();
    let (mut lines, mut skipped) = (Vec::new(), Vec::new());
    for id in ids {
        let Some(e) = d.entities.remove(&id) else { continue };
        for (k, v) in &e.keys {
            if matches!(k.as_str(), "classname" | "origin" | "targetname" | "spawnflags") {
                continue;
            }
            let n: Option<Vec<f64>> = v.split_whitespace().map(|x| x.parse::<f64>().ok().filter(|f| f.is_finite() && *f >= 0.0)).collect();
            let ok = !k.is_empty() && k.len() <= 15 && k.bytes().all(|c| c.is_ascii_graphic()) && n.as_ref().is_some_and(|n| matches!(n.len(), 1 | 3 | 4));
            if ok {
                lines.push(format!("{k} {}", n.unwrap().iter().map(|x| crate::editor::mapfile::fmt_num(*x)).collect::<Vec<_>>().join(" ")));
            } else {
                skipped.push(k.clone());
            }
        }
    }
    let rad = (!lines.is_empty()).then(|| format!("// texture lights from the map (Map > Texture lights...), written by Loner-Strike\n{}\n", lines.join("\n")));
    (Some(d), rad, skipped)
}

// ---- compiler-only entities out of the finished map ----------------------------------------

/// Point entities only the compiler reads that it leaves in the map (the game DLL prints "Can't
/// init <class>" for each): VIS's info_overview_point and info_portal, RAD's per-texture ones,
/// and info_compile_parameters, which every stage reads. Checked with a real compile
/// (real_compile_editor_parity). The others SDHLT deals with itself: CSG deletes info_hullshape
/// and turns light_surface, light_shadow, light_bounce and info_sunlight into game entities;
/// info_texlights goes to <map>.rad before the compile (`texlights_to_rad`). Removed after the
/// last stage (`strip_compiler_entities`), so VIS and RAD still see them.
pub const COMPILER_ONLY: &[&str] = &[
    "info_compile_parameters",
    "info_overview_point",
    "info_portal",
    "info_minlights",
    "info_smoothvalue",
    "info_translucent",
    "info_angularfade",
    // (RAD reads it like the other per-texture ones)
    "info_chopscale",
];

/// The entity blocks of an entity lump as byte ranges, with each one's classname. Quote-aware
/// (a value such as a decal name "{scorch1" holds a brace) and byte-exact (the lump is in the
/// game's code page, not UTF-8).
fn entity_blocks(text: &[u8]) -> Vec<(usize, usize, Vec<u8>)> {
    let (mut out, mut quote, mut start, mut strings) = (Vec::new(), false, None, Vec::<Vec<u8>>::new());
    let mut cur: Option<usize> = None;
    for (i, &c) in text.iter().enumerate() {
        match c {
            b'"' => {
                if quote {
                    strings.push(text[cur.take().unwrap_or(i)..i].to_vec());
                } else {
                    cur = Some(i + 1);
                }
                quote = !quote;
            }
            b'{' if !quote => {
                start = Some(i);
                strings.clear();
            }
            b'}' if !quote => {
                if let Some(s) = start.take() {
                    let class = strings.chunks(2).find(|kv| kv.len() == 2 && kv[0] == b"classname").map(|kv| kv[1].clone()).unwrap_or_default();
                    out.push((s, i + 1, class));
                }
            }
            _ => {}
        }
    }
    out
}

/// Removes the compiler-only entities (COMPILER_ONLY) from a built map's entity lump, in place
/// (the lump only gets shorter: the rest of the file doesn't move). Returns the classnames
/// removed, one per entity.
pub fn strip_compiler_entities(bsp: &Path) -> Result<Vec<String>, String> {
    use crate::goldsrc::bsp;
    let mut b = std::fs::read(bsp).map_err(|e| e.to_string())?;
    if b.len() as u64 > crate::goldsrc::MAX_BSP {
        return Err("map too big".into());
    }
    let lumps = bsp::header(&b).map_err(|e| e.to_string())?;
    let l = lumps[0];
    let (o, n) = (l.offset as usize, l.length as usize);
    let text = b[o..o + n].to_vec();
    let mut kept = Vec::with_capacity(n);
    let mut removed = Vec::new();
    let mut last = 0;
    for (s, e, class) in entity_blocks(&text) {
        let c = String::from_utf8_lossy(&class).to_ascii_lowercase();
        if COMPILER_ONLY.contains(&c.as_str()) {
            kept.extend_from_slice(&text[last..s]);
            // (and the line end after the block)
            last = if text.get(e) == Some(&b'\n') { e + 1 } else { e };
            removed.push(c);
        }
    }
    if removed.is_empty() {
        return Ok(removed);
    }
    kept.extend_from_slice(&text[last..]);
    // the lump ends in a NUL; what's left of the old space is zeroed
    while kept.last() == Some(&0) {
        kept.pop();
    }
    kept.push(0);
    b[o..o + n].fill(0);
    b[o..o + kept.len()].copy_from_slice(&kept);
    b[8..12].copy_from_slice(&(kept.len() as u32).to_le_bytes());
    let tmp = bsp.with_extension("bsp.tmp");
    std::fs::write(&tmp, &b).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, bsp).map_err(|e| e.to_string())?;
    Ok(removed)
}

// ---- info_compile_parameters in the map ------------------------------------------------------

/// The compiler reads an info_compile_parameters entity in the map, and its settings win over
/// the command line. A stage key it doesn't have counts as 0 there, which cancels that stage
/// (so an entity placed without them would stop the compile half way). For the compiler's copy
/// of the map: missing stage keys are filled in to match the profile, a stage set to Off is
/// left out here too (instead of failing), and settings that would break the app's steps
/// (entities only, leak only) are refused in plain words. Every other key a stage reads whether
/// it's set or not gets what that stage would use without the entity (param_fill), so placing
/// the entity, say to turn VIS off, changes nothing else: not the collision, not the lighting.
/// The entity's smooth, which SDHLT 1.3.1's RAD reads but never uses, becomes RAD's -smooth.
/// Returns the map to write (None: as it is), the recipe to run and notes for the log.
pub fn apply_map_params(doc: &crate::editor::doc::MapDocument, r: &Recipe) -> Result<(Option<crate::editor::doc::MapDocument>, Recipe, Vec<String>), String> {
    let ids: Vec<_> = doc.entities.iter().filter(|(_, e)| e.classname().eq_ignore_ascii_case("info_compile_parameters")).map(|(id, _)| *id).collect();
    if ids.is_empty() {
        return Ok((None, r.clone(), Vec::new()));
    }
    let mut d = doc.clone();
    let mut r = r.clone();
    let mut notes = vec![crate::i18n::Msg::new("tools.compileProfiles.mapHasParams", "The map has an info_compile_parameters entity: the compiler uses its settings over the profile's where both set something.").en()];
    let fill = param_fill(&r);
    for id in ids {
        let e = d.entities.get_mut(&id).expect("listed");
        let val = |e: &crate::editor::doc::Entity, k: &str| e.get(k).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
        match val(e, "hlcsg").as_deref() {
            None | Some("1") => e.set("hlcsg", "1"),
            Some("2") => return Err(crate::i18n::Msg::new("tools.compileProfiles.paramsOnlyEnts", "The map's info_compile_parameters asks CSG for an entities-only update, which needs a map compiled before. Set Brushes (CSG) to Normal on it.").en()),
            Some(_) => return Err(crate::i18n::Msg::new("tools.compileProfiles.paramsCsgOff", "The map's info_compile_parameters turns CSG off, so nothing would be compiled. Set Brushes (CSG) to Normal on it.").en()),
        }
        match val(e, "hlbsp").as_deref() {
            None | Some("1") => e.set("hlbsp", "1"),
            Some("2") => return Err(crate::i18n::Msg::new("tools.compileProfiles.paramsLeakOnly", "The map's info_compile_parameters asks BSP for a leak-only run, which makes no map. Set Map (BSP) to Normal on it.").en()),
            Some(_) => return Err(crate::i18n::Msg::new("tools.compileProfiles.paramsBspOff", "The map's info_compile_parameters turns BSP off, so no map would be made. Set Map (BSP) to Normal on it.").en()),
        }
        for (key, want) in &fill {
            if val(e, key).is_none() {
                e.set(key, want);
            }
        }
        for (key, stage) in [("hlvis", Stage::Vis), ("hlrad", Stage::Rad)] {
            if val(e, key).as_deref() == Some("0") {
                if r.stages.contains(&stage) {
                    notes.push(crate::i18n::Msg::new("tools.compileProfiles.paramsStageOff", "info_compile_parameters turns {{stage}} off, so it's left out.").arg("stage", &stage.short()).en());
                }
                r.stages.retain(|s| *s != stage);
            }
        }
        // The app's own priority wins: every stage runs with -low (Layout::command_line_with), the
        // lowest SDHLT has, and the stages read priority after it ("1" high, "-1" low, anything
        // else nothing). So the entity can ask for low, never for more: only "-1" is kept.
        if let Some(v) = e.remove("priority") {
            let v = v.trim();
            if v == "-1" {
                e.set("priority", "-1");
            } else if v.parse::<f64>().is_ok_and(|n| n > 0.0) {
                notes.push(crate::i18n::Msg::new("tools.compileProfiles.paramsPriority", "info_compile_parameters asks for high priority; Loner-Strike always compiles at low priority, so the rest of the computer stays quick.").en());
            }
        }
        // (RAD 1.3.1 reads smooth and then keeps its command line's -smooth: the entity's goes there)
        if let Some(v) = val(e, "smooth") {
            match v.parse::<f64>().ok().filter(|n| n.is_finite() && (0.0..=180.0).contains(n)) {
                // (0 is "not set" to RAD, as for its other numbers)
                Some(n) if n > 0.0 => {
                    let rad = &mut r.flags[Stage::ALL.iter().position(|x| *x == Stage::Rad).expect("a stage")];
                    if let Some(i) = rad.iter().position(|f| f == "-smooth") {
                        rad.drain(i..(i + 2).min(rad.len()));
                    }
                    rad.extend(["-smooth".to_string(), crate::editor::mapfile::fmt_num(n)]);
                }
                Some(_) => {}
                None => notes.push(crate::i18n::Msg::new("tools.compileProfiles.paramsBadSmooth", "info_compile_parameters' smooth isn't a number of degrees from 0 to 180, so the profile's is used.").en()),
            }
        }
    }
    Ok((Some(d), r, notes))
}

/// Whether SDHLT shows time estimates without -estimate (its Linux build does, the Windows one
/// doesn't: DEFAULT_ESTIMATE in csg.h and bsp5.h).
const ESTIMATE_BY_DEFAULT: bool = cfg!(target_os = "linux");

/// What each info_compile_parameters key a stage reads whether it's set or not gets when the
/// entity leaves it out: the value that stage would use without the entity, from the profile's
/// switches and SDHLT 1.3.1's own defaults (csg.h, bsp5.h, qrad.h, and each stage's
/// GetParamsFromEnt; checked against the stages' own settings lists by
/// real_compile_map_params_keep_the_compile). A missing key is 0 to the compiler, and 0 isn't
/// always the default: cliptype 0 is "smallest" (the default is simple), sparse 0 turns RAD's
/// vismatrix off (the default is sparse), verbose 0 cancels -verbose. The editor's compiler.fgd
/// shows the same values as each key's Default (test compiler_fgd_defaults_are_what_the_compile_uses).
pub fn param_fill(r: &Recipe) -> Vec<(&'static str, String)> {
    let has = |s: Stage, f: &str| r.flags(s).iter().any(|x| x == f);
    let arg = |s: Stage, f: &str| r.flags(s).iter().position(|x| x == f).and_then(|i| r.flags(s).get(i + 1)).map(String::as_str);
    let yes = |b: bool| if b { "1" } else { "0" }.to_string();
    // (every stage reads verbose as 1 on, 0 off, anything else left as its command line says)
    let verbose: Vec<bool> = Stage::ALL.into_iter().filter(|s| r.stages.contains(s)).map(|s| has(s, "-verbose")).collect();
    let verbose = if verbose.iter().all(|v| *v) { "1" } else if verbose.iter().all(|v| !*v) { "0" } else { "2" };
    // (estimate is on for anything but 0: one value for every stage, and it only changes the log)
    let estimate = ESTIMATE_BY_DEFAULT || Stage::ALL.into_iter().filter(|s| r.stages.contains(s)).any(|s| has(s, "-estimate"));
    vec![
        // CSG (DEFAULT_CLIPTYPE clip_simple; the usage text's "legacy (default)" is out of date)
        ("cliptype", match arg(Stage::Csg, "-cliptype") {
            Some("smallest") => "0",
            Some("normalized") => "1",
            Some("precise") => "3",
            Some("legacy") => "4",
            _ => "2",
        }
        .to_string()),
        // (noclipeconomy 1 turns clipnode economy on: SDHLT's name for the key is backwards)
        ("noclipeconomy", yes(has(Stage::Csg, "-clipeconomy"))),
        ("noskyclip", yes(has(Stage::Csg, "-noskyclip"))),
        // (anything but 0 is on)
        ("wadautodetect", yes(!has(Stage::Csg, "-nowadautodetect"))),
        // CSG: 1 is no collision, anything else collision; BSP: 0 and 1 set it, anything else
        // leaves BSP's own -noclip
        ("nocliphull", if has(Stage::Csg, "-noclip") { "1" } else if has(Stage::Bsp, "-noclip") { "2" } else { "0" }.to_string()),
        // BSP
        ("noopt", yes(has(Stage::Bsp, "-noopt"))),
        // VIS
        ("hlvis", if has(Stage::Vis, "-full") { "3" } else if has(Stage::Vis, "-fast") { "1" } else { "2" }.to_string()),
        // RAD (DEFAULT_METHOD sparse)
        ("hlrad", if has(Stage::Rad, "-extra") { "2" } else { "1" }.to_string()),
        ("sparse", match arg(Stage::Rad, "-vismatrix") {
            Some("normal") => "2",
            Some("off") => "0",
            _ => "1",
        }
        .to_string()),
        ("circus", yes(has(Stage::Rad, "-circus"))),
        // every stage
        ("verbose", verbose.to_string()),
        ("estimate", yes(estimate)),
    ]
}

// ---- routes ------------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

async fn api_profiles_list() -> Response {
    answer(tokio::task::spawn_blocking(|| Ok(list_in(&profiles_file()))).await.unwrap_or_else(|_| Err("internal".into())))
}

#[derive(Deserialize)]
struct CheckQ {
    stage: String,
    #[serde(default)]
    text: String,
}

async fn api_profiles_check(Query(q): Query<CheckQ>) -> Response {
    let Some(stage) = stage_of(&q.stage) else { return answer(Err(crate::i18n::Msg::new("tools.compileProfiles.badStage", "The stage is csg, bsp, vis or rad.").en())) };
    answer(Ok(match check(stage, &q.text) {
        Ok(args) => json!({"ok": true, "args": args}),
        Err(errors) => json!({"ok": false, "errors": errors}),
    }))
}

#[derive(Deserialize)]
struct SaveReq {
    name: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    stages: Stages,
    #[serde(default)]
    switches: Switches,
    /// overwrite a saved profile of that name
    #[serde(default)]
    replace: bool,
}

async fn api_profiles_save(h: HeaderMap, Json(b): Json<SaveReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return (axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response();
    }
    let p = Profile { name: b.name, note: b.note, stages: b.stages, switches: b.switches };
    answer(tokio::task::spawn_blocking(move || save_in(&profiles_file(), p, b.replace)).await.unwrap_or_else(|_| Err("internal".into())))
}

#[derive(Deserialize)]
struct DeleteReq {
    name: String,
}

async fn api_profiles_delete(h: HeaderMap, Json(b): Json<DeleteReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return (axum::http::StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response();
    }
    answer(tokio::task::spawn_blocking(move || delete_in(&profiles_file(), &b.name)).await.unwrap_or_else(|_| Err("internal".into())))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/compile/profiles", get(api_profiles_list))
        .route("/api/tools/compile/profiles/check", get(api_profiles_check))
        .route("/api/tools/compile/profiles/save", post(api_profiles_save))
        .route("/api/tools/compile/profiles/delete", post(api_profiles_delete))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_are_checked_one_by_one() {
        // (-extra goes first: read after -bounce, RAD would raise the bounces to 12 again)
        assert_eq!(check(Stage::Rad, "-bounce 4 -smooth 50 -texchop 16 -extra").unwrap(), ["-extra", "-bounce", "4", "-smooth", "50", "-texchop", "16"]);
        assert_eq!(check(Stage::Rad, "-smooth 50 -extra").unwrap(), ["-smooth", "50", "-extra"]);
        assert_eq!(check(Stage::Vis, "  -FULL ").unwrap(), ["-full"]);
        assert_eq!(check(Stage::Csg, "-cliptype Precise").unwrap(), ["-cliptype", "precise"]);
        assert_eq!(check(Stage::Rad, "-ambient 0.1 0.1 0.2 -limiter -1").unwrap(), ["-ambient", "0.1", "0.1", "0.2", "-limiter", "-1"]);
        assert!(check(Stage::Rad, "").unwrap().is_empty());
        // a typo: refused, with the closest real switch
        let e = check(Stage::Rad, "-bounc 4").unwrap_err();
        assert!(e[0].contains("-bounce"), "{e:?}");
        // a value out of range, missing, or not a number
        assert!(check(Stage::Rad, "-bounce 1000").is_err());
        assert!(check(Stage::Rad, "-bounce").is_err());
        assert!(check(Stage::Rad, "-bounce lots").is_err());
        assert!(check(Stage::Rad, "-gamma 1e9").is_err());
        assert!(check(Stage::Rad, "-gamma nan").is_err());
        assert!(check(Stage::Rad, "-ambient 0.1 0.1").is_err());
        // shell tricks are just bad words
        for t in ["-bounce 4; del x", "-bounce 4 && calc", "-bounce $(x)", "-smooth `x`", "| calc", "-chop \"64\"", "-bounce 4 > out"] {
            assert!(check(Stage::Rad, t).is_err(), "{t}");
        }
        // what the app sets itself, or that breaks its steps
        for (s, t) in [(Stage::Rad, "-threads 64"), (Stage::Csg, "-wadinclude x.wad"), (Stage::Csg, "-onlyents"), (Stage::Bsp, "-leakonly"), (Stage::Rad, "-lights C:\\x.rad"), (Stage::Rad, "-high"), (Stage::Csg, "-scale 2")] {
            let e = check(s, t).unwrap_err();
            assert!(e[0].contains("can't be used here"), "{t}: {e:?}");
        }
        // a switch from another stage
        assert!(check(Stage::Csg, "-bounce 4").is_err());
        assert!(check(Stage::Vis, "-fast -full").is_err());
        assert!(check(Stage::Rad, "-extra -extra").is_err());
    }

    /// Every switch offered is one this compiler version lists in its own usage text (the
    /// programs run with no map: testdata/sdhlt-1.3.1-usage-*.txt), with the stage it's on.
    #[test]
    fn switches_are_the_compilers_own() {
        for s in Stage::ALL {
            let usage = match s {
                Stage::Csg => include_str!("testdata/sdhlt-1.3.1-usage-csg.txt"),
                Stage::Bsp => include_str!("testdata/sdhlt-1.3.1-usage-bsp.txt"),
                Stage::Vis => include_str!("testdata/sdhlt-1.3.1-usage-vis.txt"),
                Stage::Rad => include_str!("testdata/sdhlt-1.3.1-usage-rad.txt"),
            };
            let listed: Vec<String> = usage.lines().filter_map(|l| l.trim_start().split([' ', '\t', ':']).next()).filter(|w| w.starts_with('-')).flat_map(|w| w.split('|').map(str::to_string).collect::<Vec<_>>()).collect();
            for sw in switches(s) {
                assert!(listed.iter().any(|l| l == sw.name), "{} isn't in {}'s usage", sw.name, s.program());
            }
            // (-scale is RAD's light scale, refused only on CSG)
            for (n, _) in NOT_ALLOWED.iter().filter(|(n, _)| !(s == Stage::Rad && *n == "-scale")) {
                assert!(!switches(s).iter().any(|x| x.name == *n), "{n} is both offered and refused on {}", s.program());
            }
        }
    }

    /// The same check against the real programs: `LS_SDHLT_TOOLS=<...>/sdhlt/v1.3.1/tools cargo
    /// test switches_match_the_installed_compiler -- --ignored` (Windows or Linux).
    #[test]
    #[ignore]
    fn switches_match_the_installed_compiler() {
        let dir = PathBuf::from(std::env::var("LS_SDHLT_TOOLS").expect("LS_SDHLT_TOOLS"));
        for s in Stage::ALL {
            let exe = if cfg!(windows) { dir.join("Win64").join(format!("{}_x64.exe", s.program())) } else { dir.join("Linux").join(s.program()) };
            let out = crate::sys::host_command(&exe).output().expect("runs");
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(text.contains(super::super::compile::SDHLT_VERSION), "{text}");
            for sw in switches(s) {
                assert!(text.contains(&format!("{} ", sw.name)) || text.contains(&format!("{}:", sw.name)) || text.contains(&format!("{}|", sw.name)), "{} isn't in {}'s usage", sw.name, s.program());
            }
        }
    }

    #[test]
    fn profiles_save_list_run_and_delete() {
        let dir = std::env::temp_dir().join(format!("ls-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = dir.join("profiles.json");
        // built-ins
        let n = recipe_in(&f, None, Preset::Final).unwrap();
        assert_eq!(n.stages.len(), 4);
        assert_eq!(n.flags(Stage::Vis), ["-full"]);
        assert_eq!(n.flags(Stage::Rad), ["-extra"]);
        assert_eq!(recipe_in(&f, Some("fast"), Preset::Normal).unwrap().stages, vec![Stage::Csg, Stage::Bsp, Stage::Rad]);
        // a saved one
        let p = Profile { name: "Lit test".into(), note: "quick light check".into(), stages: Stages { vis: false, rad: true }, switches: Switches { rad: "-bounce  2   -texchop 16".into(), csg: "-cliptype precise".into(), ..Default::default() } };
        save_in(&f, p.clone(), false).unwrap();
        assert!(save_in(&f, p.clone(), false).is_err(), "no silent overwrite");
        save_in(&f, p.clone(), true).unwrap();
        let r = recipe_in(&f, Some("lit TEST"), Preset::Normal).unwrap();
        assert_eq!(r.stages, vec![Stage::Csg, Stage::Bsp, Stage::Rad]);
        assert_eq!(r.flags(Stage::Rad), ["-bounce", "2", "-texchop", "16"]);
        assert_eq!(r.flags(Stage::Csg), ["-cliptype", "precise"]);
        assert_eq!(r.label, "Lit test");
        let l = list_in(&f);
        assert_eq!(l["profiles"].as_array().unwrap().len(), 4);
        assert_eq!(l["profiles"][3]["switches"]["rad"], "-bounce 2 -texchop 16", "kept tidy");
        assert!(l["profiles"][3]["lines"][2]["line"].as_str().unwrap().starts_with("sdHLRAD -low -threads N -bounce 2"));
        assert!(l["switches"]["rad"].as_array().unwrap().iter().any(|s| s["name"] == "-bounce"));
        // bad ones aren't saved
        let mut bad = p.clone();
        bad.name = "Typo".into();
        bad.switches.rad = "-bounc 4".into();
        assert!(save_in(&f, bad, false).is_err());
        let mut builtin_name = p.clone();
        builtin_name.name = "final".into();
        assert!(save_in(&f, builtin_name, false).is_err());
        // a file changed by hand is checked again when it's used
        let mut list = load(&f);
        list[0].switches.rad = "-threads 999".into();
        store(&f, &list).unwrap();
        assert!(recipe_in(&f, Some("Lit test"), Preset::Normal).is_err());
        delete_in(&f, "lit test").unwrap();
        assert!(recipe_in(&f, Some("Lit test"), Preset::Normal).is_err());
        assert!(delete_in(&f, "Lit test").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn map_params_never_cancel_a_stage_by_accident() {
        use crate::editor::doc::{Entity, MapDocument};
        let r = recipe(&builtin(Preset::Final), Some(Preset::Final)).unwrap();
        let mut d = MapDocument::new();
        assert!(apply_map_params(&d, &r).unwrap().0.is_none(), "no entity: the map as it is");
        let id = d.new_entity_id();
        d.entities.insert(id, Entity::new("info_compile_parameters"));
        let (m, r2, notes) = apply_map_params(&d, &r).unwrap();
        let e = &m.unwrap().entities[&id];
        assert_eq!((e.get("hlcsg"), e.get("hlbsp"), e.get("hlvis"), e.get("hlrad")), (Some("1"), Some("1"), Some("3"), Some("2")), "filled in to match Final");
        assert_eq!((e.get("cliptype"), e.get("noclipeconomy"), e.get("noskyclip"), e.get("nocliphull")), (Some("2"), Some("0"), Some("0"), Some("0")), "the compiler's defaults, not 0 = smallest");
        let mut p = builtin(Preset::Normal);
        p.switches.csg = "-cliptype precise -clipeconomy".into();
        let (m, _, _) = apply_map_params(&d, &recipe(&p, None).unwrap()).unwrap();
        let m = m.unwrap();
        assert_eq!((m.entities[&id].get("cliptype"), m.entities[&id].get("noclipeconomy")), (Some("3"), Some("1")));
        assert_eq!(r2.stages.len(), 4);
        assert_eq!(notes.len(), 1);
        assert_eq!(d.entities[&id].get("hlvis"), None, "the document itself isn't changed");
        d.entities.get_mut(&id).unwrap().set("hlrad", "0");
        let (_, r3, notes) = apply_map_params(&d, &r).unwrap();
        assert_eq!(r3.stages, vec![Stage::Csg, Stage::Bsp, Stage::Vis]);
        assert_eq!(notes.len(), 2);
        d.entities.get_mut(&id).unwrap().set("hlcsg", "2");
        assert!(apply_map_params(&d, &r).is_err());
        d.entities.get_mut(&id).unwrap().set("hlcsg", "1");
        d.entities.get_mut(&id).unwrap().set("hlbsp", "2");
        assert!(apply_map_params(&d, &r).is_err());
    }

    /// S-017: placing the entity, say only to turn VIS off, changes nothing else about the
    /// compile: every key a stage reads whether it's set or not is filled with what that stage
    /// would use without the entity (SDHLT's own defaults, or the profile's switch), so no
    /// collision type, clipnode economy, RAD vismatrix or log switch changes behind the mapper's
    /// back. What the mapper sets stays theirs.
    #[test]
    fn map_params_left_out_keep_the_compile_as_it_would_be() {
        use crate::editor::doc::{Entity, MapDocument};
        let mut d = MapDocument::new();
        let id = d.new_entity_id();
        let mut e = Entity::new("info_compile_parameters");
        e.set("hlvis", "0");
        d.entities.insert(id, e);
        let filled = |d: &MapDocument, p: &Profile| {
            let (m, r, _) = apply_map_params(d, &recipe(p, None).unwrap()).unwrap();
            let e = m.unwrap().entities[&id].clone();
            (e, r)
        };
        let key = |e: &Entity, k: &str| e.get(k).unwrap_or_else(|| panic!("{k} filled")).to_string();
        // the built-in profiles: SDHLT 1.3.1's defaults
        let (e, r) = filled(&d, &builtin(Preset::Normal));
        assert!(!r.stages.contains(&Stage::Vis), "the entity's VIS off stands");
        for (k, v) in [("cliptype", "2"), ("noclipeconomy", "0"), ("noskyclip", "0"), ("wadautodetect", "1"), ("nocliphull", "0"), ("noopt", "0"), ("sparse", "1"), ("circus", "0"), ("verbose", "0"), ("hlrad", "1"), ("hlvis", "0")] {
            assert_eq!(key(&e, k), v, "{k}");
        }
        assert_eq!(key(&e, "estimate"), if cfg!(target_os = "linux") { "1" } else { "0" });
        assert_eq!(key(&filled(&d, &builtin(Preset::Final)).0, "hlrad"), "2");
        // a profile's switches, each where the stage reads it
        let mut p = builtin(Preset::Normal);
        p.switches = Switches { csg: "-cliptype legacy -clipeconomy -noskyclip -nowadautodetect -verbose".into(), bsp: "-noopt -noclip".into(), vis: String::new(), rad: "-vismatrix normal -circus".into() };
        let (e, _) = filled(&d, &p);
        for (k, v) in [("cliptype", "4"), ("noclipeconomy", "1"), ("noskyclip", "1"), ("wadautodetect", "0"), ("noopt", "1"), ("sparse", "2"), ("circus", "1")] {
            assert_eq!(key(&e, k), v, "{k}");
        }
        // only BSP has -noclip: CSG keeps its collision, BSP its own switch (2: neither 0 nor 1)
        assert_eq!(key(&e, "nocliphull"), "2");
        // -verbose in CSG only: each stage keeps its own (2 leaves the command line's)
        assert_eq!(key(&e, "verbose"), "2");
        p.switches.csg = "-noclip -cliptype precise".into();
        p.switches.rad = "-vismatrix off -verbose".into();
        p.switches.bsp = "-verbose".into();
        let (e, _) = filled(&d, &p);
        assert_eq!((key(&e, "nocliphull"), key(&e, "cliptype"), key(&e, "sparse"), key(&e, "verbose")), ("1".to_string(), "3".to_string(), "0".to_string(), "2".to_string()));
        // set by the mapper: theirs, whatever the profile says
        d.entities.get_mut(&id).unwrap().set("cliptype", "4");
        d.entities.get_mut(&id).unwrap().set("sparse", "2");
        let (e, _) = filled(&d, &builtin(Preset::Normal));
        assert_eq!((key(&e, "cliptype"), key(&e, "sparse")), ("4".to_string(), "2".to_string()));
        // every key a stage reads even when it's missing is in param_fill (GetParamsFromEnt
        // in each SDHLT 1.3.1 stage); the others only count when set (texdata, lightdata, bounce,
        // chop, texchop, dscale, ambient, priority, wadconfig, wadcfgfile, hullfile: an empty one
        // is ignored, or only printed)
        let names: Vec<&str> = param_fill(&recipe(&builtin(Preset::Normal), None).unwrap()).iter().map(|(k, _)| *k).collect();
        for k in ["cliptype", "noclipeconomy", "noskyclip", "wadautodetect", "nocliphull", "noopt", "hlvis", "hlrad", "sparse", "circus", "verbose", "estimate"] {
            assert!(names.contains(&k), "{k}");
        }
    }

    /// The entity's smooth: RAD 1.3.1 reads it but keeps its command line's -smooth, so the
    /// compile hands it to RAD as -smooth (in place of the profile's); a bad one is left out
    /// with a note.
    #[test]
    fn map_params_smooth_reaches_rad() {
        use crate::editor::doc::{Entity, MapDocument};
        let mut d = MapDocument::new();
        let id = d.new_entity_id();
        let mut e = Entity::new("info_compile_parameters");
        e.set("smooth", "30");
        d.entities.insert(id, e);
        let mut p = builtin(Preset::Final);
        p.switches.rad = "-extra -smooth 50 -bounce 2".into();
        let (_, r, _) = apply_map_params(&d, &recipe(&p, None).unwrap()).unwrap();
        assert_eq!(r.flags(Stage::Rad), ["-extra", "-bounce", "2", "-smooth", "30"]);
        assert!(check(Stage::Rad, &r.flags(Stage::Rad).join(" ")).is_ok());
        d.entities.get_mut(&id).unwrap().set("smooth", "lots");
        let (_, r, notes) = apply_map_params(&d, &recipe(&p, None).unwrap()).unwrap();
        assert_eq!(r.flags(Stage::Rad), ["-extra", "-smooth", "50", "-bounce", "2"]);
        assert!(notes.iter().any(|n| n.contains("smooth")), "{notes:?}");
        d.entities.get_mut(&id).unwrap().set("smooth", "0");
        let (_, r, _) = apply_map_params(&d, &recipe(&p, None).unwrap()).unwrap();
        assert_eq!(r.flags(Stage::Rad), ["-extra", "-smooth", "50", "-bounce", "2"], "0 is not set, to RAD as here");
    }

    /// The app's own priority wins (coordinator, after S-017): the entity's priority can ask for
    /// low (what the app uses anyway), never raise it; high is left out of the compiler's copy
    /// with a note, and anything SDHLT wouldn't act on goes too.
    #[test]
    fn map_params_priority_never_raises_the_compile() {
        use crate::editor::doc::{Entity, MapDocument};
        let r = recipe(&builtin(Preset::Normal), None).unwrap();
        let mut d = MapDocument::new();
        let id = d.new_entity_id();
        d.entities.insert(id, Entity::new("info_compile_parameters"));
        let run = |d: &MapDocument, v: &str| {
            let mut d = d.clone();
            d.entities.get_mut(&id).unwrap().set("priority", v);
            let (m, _, notes) = apply_map_params(&d, &r).unwrap();
            (m.unwrap().entities[&id].get("priority").map(str::to_string), notes.iter().any(|n| n.contains("high priority")))
        };
        assert_eq!(run(&d, "1"), (None, true), "high: left out, with a note");
        assert_eq!(run(&d, " 1 "), (None, true));
        assert_eq!(run(&d, "-1"), (Some("-1".into()), false), "low: kept");
        assert_eq!(run(&d, " -1"), (Some("-1".into()), false), "low, as the compiler reads it");
        assert_eq!(run(&d, "0"), (None, false), "normal: nothing to the compiler, so nothing kept");
        assert_eq!(run(&d, "fast"), (None, false));
        let (m, _, notes) = apply_map_params(&d, &r).unwrap();
        assert_eq!(m.unwrap().entities[&id].get("priority"), None, "not set: nothing added");
        assert_eq!(notes.len(), 1);
        // the app's side: every stage starts with -low
        use crate::tools::compile::{Layout, Runner};
        let l = Layout { runner: Runner::Native, tools: PathBuf::from("t"), work: PathBuf::from("w"), x64: true, threads: Some(4) };
        for s in Stage::ALL {
            let (_, args) = l.command_line_with(s, &[], std::path::Path::new("m"), &[]).unwrap();
            assert_eq!(args.first().map(String::as_str), Some("-low"), "{s:?}");
        }
    }

    /// S-017: the editor's panel shows each info_compile_parameters key's Default from
    /// compiler.fgd; that is what the compile uses for a key left out. Keys the compile fills
    /// in (param_fill) show what it fills for the built-in Normal profile; the rest show SDHLT
    /// 1.3.1's own default (qrad.h: DEFAULT_BOUNCE 8, DEFAULT_SMOOTHING_VALUE 50,
    /// DEFAULT_DLIGHT_SCALE 1, DEFAULT_CHOP 64, DEFAULT_TEXCHOP 32, ambient 0 0 0). The stage
    /// keys show Normal. A new key in the fgd needs a line here.
    #[test]
    fn compiler_fgd_defaults_are_what_the_compile_uses() {
        let fgd = crate::editor::fgd::parse(crate::editor::fgd::COMPILER_FGD).unwrap();
        let cp = fgd.iter().find(|c| c.name == "info_compile_parameters").unwrap();
        let fill = param_fill(&recipe(&builtin(Preset::Normal), None).unwrap());
        // (priority: the app's own, low, which the entity can't raise)
        let sdhlt = [("hlcsg", "1"), ("hlbsp", "1"), ("bounce", "8"), ("smooth", "50"), ("dscale", "1"), ("chop", "64"), ("texchop", "32"), ("ambient", "0 0 0"), ("priority", "-1")];
        for k in &cp.keys {
            let want = match fill.iter().find(|(n, _)| *n == k.name) {
                // (the Linux compiler shows time left by default: the fgd says No, as on Windows and macOS, and its help says so)
                Some((n, _)) if *n == "estimate" => "0".to_string(),
                Some((_, v)) => v.clone(),
                None => sdhlt.iter().find(|(n, _)| *n == k.name).map(|(_, v)| v.to_string()).unwrap_or_else(|| panic!("{}: a key the test doesn't know", k.name)),
            };
            assert_eq!(k.default, want, "{}: the panel's Default", k.name);
            if !k.choices.is_empty() {
                assert!(k.choices.iter().any(|c| c.value == k.default), "{}: the default is one of its choices", k.name);
            }
        }
        // (the collision shape the panel offers first and shows as Default is the compiler's own)
        let clip = cp.keys.iter().find(|k| k.name == "cliptype").unwrap();
        assert_eq!(clip.choices.iter().find(|c| c.value == "2").unwrap().label, "Simple");
        assert!(!clip.choices.iter().any(|c| c.label.contains("default")), "no choice is called the default: Default is");
        let help = CSG.iter().find(|s| s.name == "-cliptype").unwrap().help.en();
        assert!(help.contains("simple is the default"), "{help}");
    }

    #[test]
    fn saving_over_a_profile_is_found_by_its_saved_name() {
        let dir = std::env::temp_dir().join(format!("ls-profiles-yours-{}", std::process::id()));
        let file = dir.join("profiles.json");
        assert_eq!(yours_named_in(&file, "Lit test"), None);
        save_in(&file, Profile { name: "Lit test".into(), note: String::new(), stages: Stages { vis: true, rad: true }, switches: Switches::default() }, false).unwrap();
        assert_eq!(yours_named_in(&file, "  LIT TEST "), Some("Lit test".into()));
        assert_eq!(yours_named_in(&file, "Lit"), None);
        assert_eq!(yours_named_in(&file, "  "), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn func_detail_gets_a_detail_level() {
        use crate::editor::doc::{Entity, MapDocument};
        let mut d = MapDocument::new();
        assert_eq!(detail_defaults(&d).1, 0);
        let a = d.new_entity_id();
        d.entities.insert(a, Entity::new("func_detail"));
        let b = d.new_entity_id();
        let mut e = Entity::new("func_detail");
        e.set("zhlt_detaillevel", "2");
        d.entities.insert(b, e);
        let (m, n) = detail_defaults(&d);
        let m = m.unwrap();
        assert_eq!(n, 1);
        assert_eq!(m.entities[&a].get("zhlt_detaillevel"), Some("1"));
        assert_eq!(m.entities[&b].get("zhlt_detaillevel"), Some("2"), "a level that's there is kept");
        assert_eq!(d.entities[&a].get("zhlt_detaillevel"), None, "the document itself isn't changed");
    }

    #[test]
    fn texture_lights_go_to_the_maps_rad_file() {
        use crate::editor::doc::{Entity, MapDocument};
        let mut d = MapDocument::new();
        assert_eq!(texlights_to_rad(&d).1, None);
        let id = d.new_entity_id();
        let mut e = Entity::new("info_texlights");
        e.set("+0~LIGHT3A", "10000");
        e.set("~SPOTRED", "255 0 0 4000");
        e.set("BAD", "lots");
        d.entities.insert(id, e);
        let (m, rad, skipped) = texlights_to_rad(&d);
        assert!(m.unwrap().entities.is_empty(), "left out of the compiler's map");
        let rad = rad.unwrap();
        assert!(rad.contains("\n+0~LIGHT3A 10000\n") && rad.contains("\n~SPOTRED 255 0 0 4000\n"), "{rad}");
        assert_eq!(skipped, vec!["BAD".to_string()]);
        assert!(d.entities.contains_key(&id), "the document keeps it");
    }

    #[test]
    fn compiler_only_entities_leave_the_finished_map() {
        use crate::goldsrc::bsp;
        // a minimal map file: the header and an entity lump
        let ents = b"{\n\"classname\" \"worldspawn\"\n\"wad\" \"x.wad\"\n}\n{\n\"classname\" \"info_overview_point\"\n\"origin\" \"0 0 0\"\n}\n{\n\"classname\" \"infodecal\"\n\"texture\" \"{scorch1\"\n}\n{\n\"classname\" \"INFO_MINLIGHTS\"\n\"~LIGHT\" \"0.5\"\n}\n{\n\"classname\" \"light\"\n\"message\" \"caf\xe9\"\n}\n\0";
        let mut b = vec![0u8; bsp::HEADER_SIZE];
        b[0..4].copy_from_slice(&bsp::VERSION.to_le_bytes());
        b[4..8].copy_from_slice(&(bsp::HEADER_SIZE as u32).to_le_bytes());
        b[8..12].copy_from_slice(&(ents.len() as u32).to_le_bytes());
        for i in 1..bsp::LUMPS {
            b[4 + i * 8..8 + i * 8].copy_from_slice(&((bsp::HEADER_SIZE + ents.len()) as u32).to_le_bytes());
        }
        b.extend_from_slice(ents);
        let dir = std::env::temp_dir().join(format!("ls-strip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("m.bsp");
        std::fs::write(&p, &b).unwrap();
        let removed = strip_compiler_entities(&p).unwrap();
        assert_eq!(removed, vec!["info_overview_point".to_string(), "info_minlights".to_string()]);
        let out = std::fs::read(&p).unwrap();
        assert_eq!(out.len(), b.len(), "nothing else moves");
        let lump = &bsp::read_lumps(&p, &[0]).unwrap()[0];
        assert_eq!(lump, b"{\n\"classname\" \"worldspawn\"\n\"wad\" \"x.wad\"\n}\n{\n\"classname\" \"infodecal\"\n\"texture\" \"{scorch1\"\n}\n{\n\"classname\" \"light\"\n\"message\" \"caf\xe9\"\n}\n\0");
        assert!(strip_compiler_entities(&p).unwrap().is_empty(), "nothing left to strip");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
