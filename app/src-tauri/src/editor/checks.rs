//! Live map checks: what to flag before compiling (GoldSrc limits, broken brushes, missing
//! textures, missing spawns, dangling targets). Cheap enough to run after every edit.
//! Leak detection (open hulls) needs the compiler's view of the world and comes later.
//!
//! The deeper checks (agent Checks) live in the submodules and run from `run_with`:
//! z-fighting, micro-gaps and off-grid brushes, hidden faces, texture seams and stretched
//! textures (`surfaces`); things stuck in solid, ladders, the sun and CS gameplay by map
//! prefix (`things`); faces against the void, dark rooms and heavy views (`views`); their
//! one-click fixes (`fixes`).

use super::doc::{BrushId, EntityId, MapDocument};
use super::geom::{brush_bounds, validate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub mod fixes;
pub mod logic;
pub mod ramps; // surf ramp joints
pub mod scan;
pub mod surfaces;
pub mod things;
pub mod views;

/// Limits worth warning about. Sources: the HL SDK's bspfile.h values the classic ZHLT
/// lineage still enforces, the engine's world size and default edict count, and WAD3's
/// 16-byte texture names.
pub mod limits {
    /// Game world extent: things beyond +-4096 aren't drawn or collide badly.
    pub const WORLD_EXTENT: f64 = 4096.0;
    /// Entities in the BSP (bspfile.h MAX_MAP_ENTITIES).
    pub const MAX_ENTITIES: usize = 1024;
    /// The server's default edict count (players, weapons and temporary entities share it).
    pub const DEFAULT_EDICTS: usize = 900;
    /// Brush models including the world (bspfile.h MAX_MAP_MODELS 400; newer tools allow 512).
    pub const MAX_MODELS_CLASSIC: usize = 400;
    pub const MAX_MODELS: usize = 512;
    /// Brushes in the .map (classic hlcsg 4096 (bspfile.h); current VHLT/SDHLT 32768).
    pub const MAX_BRUSHES_CLASSIC: usize = 4096;
    pub const MAX_BRUSHES: usize = 32768;
    /// Distinct textures (MAX_MAP_TEXTURES).
    pub const MAX_TEXTURES: usize = 512;
    /// Texture name length (WAD3 names are 16 bytes with the terminator).
    pub const MAX_TEXTURE_NAME: usize = 15;
    /// Entity text in the BSP (bspfile.h MAX_MAP_ENTSTRING, 128 KB).
    pub const MAX_ENTSTRING: usize = 128 * 1024;
    /// Key and value lengths the compilers and engine accept.
    pub const MAX_KEY: usize = 31;
    pub const MAX_VALUE: usize = 1023;
}

/// Textures the compilers handle themselves or ship in their own WAD (zhlt.wad / sdhlt.wad).
pub const TOOL_TEXTURES: &[&str] = &[
    "null", "skip", "hint", "solidhint", "bevel", "bevelbrush", "clipbevel", "clipbevelbrush", "boundingbox",
    "splitface", "contentempty", "contentsolid", "contentwater", "contentsky", "noclip", "noclipbevel", "nocull",
    "cliphull1", "cliphull2", "cliphull3",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
    Info,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Issue {
    pub level: Level,
    /// Stable id for the UI ("missing-texture", ...).
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brush: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<u64>,
    /// The texture it's about (missing or badly named).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// A one-click fix the editor offers (see `fix_label`), when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<&'static str>,
    /// P5: what to place to fix it, `<mode>:<marker or component>` (a mode map kit's; the page
    /// places it on a click: tools/editor/kits.rs)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Where it is (GoldSrc units), for Look and the 3D markers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 3]>,
    /// The brush face it's about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<usize>,
    /// The suggested fix in plain words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// What the fix needs beyond the brush/entity (sent back as is).
    #[serde(rename = "fixData", skip_serializing_if = "Option::is_none")]
    pub fix_data: Option<FixData>,
    /// Other one-click fixes.
    #[serde(rename = "moreFixes", skip_serializing_if = "Vec::is_empty")]
    pub more_fixes: Vec<MoreFix>,
}

/// The details a deeper check's fix needs (the page sends it back with the fix).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_brush: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_face: Option<usize>,
    /// A new position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<[f64; 3]>,
    /// How far to move a face (out is positive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dist: Option<f64>,
}

/// Another fix for the same issue, with what it's about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MoreFix {
    pub fix: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brush: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<u64>,
    #[serde(rename = "fixData", skip_serializing_if = "Option::is_none")]
    pub data: Option<FixData>,
}

pub(crate) fn issue(level: Level, code: &'static str, message: String) -> Issue {
    Issue { level, code, message, brush: None, entity: None, texture: None, fix: fix_for(code), place: None, at: None, face: None, hint: None, fix_data: None, more_fixes: Vec::new() }
}

/// What the deeper checks need beyond the document.
#[derive(Clone, Debug)]
pub struct Options {
    /// The map's name (its prefix decides the gameplay checks).
    pub map: String,
    /// Texture scales outside these are "stretched".
    pub min_scale: f64,
    pub max_scale: f64,
    /// Faces each VIS leaf sees, from the last compile ([(leaf center, faces)]), and when it was.
    pub vis: Option<(Vec<(super::math::Vec3, usize)>, String)>,
}

impl Default for Options {
    fn default() -> Options {
        Options { map: String::new(), min_scale: 0.1, max_scale: 4.0, vis: None }
    }
}

/// Faces in a VIS leaf's view above which it's a heavy view (the potential view, all around).
pub const HEAVY_PVS: usize = 2500;
/// The same for the sampled estimate (line of sight all around, unsplit brush faces).
pub const HEAVY_SAMPLED: usize = 1200;

/// The fix offered for an issue code. `place:<class>` fixes are done by the page (it hands
/// the mapper the entity tool); the rest are `history::cmd_fix`.
pub fn fix_for(code: &str) -> Option<&'static str> {
    Some(match code {
        "bad-brush" | "outside-world" => "delete-brush",
        "no-classname" | "extra-worldspawn" => "to-world",
        "empty-brush-entity" | "no-origin" => "delete-entity",
        "dangling-target" => "clear-target",
        "no-wads" => "add-wads",
        "missing-texture" | "long-texture-name" => "replace-texture",
        "no-ct-spawns" | "no-spawns" => "place:info_player_start",
        "no-t-spawns" => "place:info_player_deathmatch",
        "z-fighting" => "nudge-face",
        "stuck-in-solid" | "light-in-solid" | "spawns-overlap" => "move-entity",
        "micro-gap" => "close-gap",
        "off-grid" => "snap-brush",
        "hidden-faces" => "null-hidden",
        "texture-seam" => "align-neighbor",
        "stretched-texture" => "reset-scale",
        "no-sun" => "place:light_environment",
        "dark-room" => "place:light",
        _ => return None,
    })
}

/// Plain words for a fix button.
pub fn fix_label(fix: &str) -> &'static str {
    match fix {
        "delete-brush" => "Delete the brush",
        "triangulate" => "Triangulate (split into valid brushes)",
        "to-world" => "Make its brushes world brushes",
        "delete-entity" => "Delete it",
        "clear-target" => "Clear the target",
        "add-wads" => "Add halflife.wad and cstrike.wad",
        "replace-texture" => "Replace with the current texture",
        "place:info_player_start" => "Place a CT spawn",
        "place:info_player_deathmatch" => "Place a T spawn",
        "nudge-face" => "Nudge 1 unit",
        "null-face" => "NULL the hidden face",
        "move-entity" => "Move it to free space",
        "close-gap" => "Close the gap",
        "snap-brush" => "Snap to whole units",
        "null-hidden" => "NULL them all",
        "align-neighbor" => "Align with neighbor",
        "reset-scale" => "Reset the scale to 1",
        "place:light_environment" => "Place a light_environment",
        "place:light" => "Place a light",
        "place:hostage_entity" => "Place a hostage",
        "place:info_vip_start" => "Place the VIP start",
        _ => "Fix",
    }
}

/// Counts for the status bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Stats {
    pub brushes: usize,
    pub faces: usize,
    pub entities: usize,
    pub point_entities: usize,
    pub brush_entities: usize,
    pub textures: usize,
}

pub fn stats(doc: &MapDocument) -> Stats {
    let with_brushes: HashSet<EntityId> = doc.brushes.values().filter_map(|b| b.entity).collect();
    let textures: HashSet<String> = doc.brushes.values().flat_map(|b| b.faces.iter().map(|f| f.texture.to_ascii_lowercase())).collect();
    Stats {
        brushes: doc.brushes.len(),
        faces: doc.brushes.values().map(|b| b.faces.len()).sum(),
        entities: doc.entities.len() + 1,
        brush_entities: doc.entities.keys().filter(|e| with_brushes.contains(e)).count(),
        point_entities: doc.entities.keys().filter(|e| !with_brushes.contains(e)).count(),
        textures: textures.len(),
    }
}

/// Run every check. `known_textures` is the lower-case texture names in the map's WADs; when
/// None, the document's materials are used (and texture checks are skipped if it has none).
/// (The basic checks only; `run_with` adds the deeper ones.)
pub fn run(doc: &MapDocument, known_textures: Option<&HashSet<String>>) -> Vec<Issue> {
    let mut out = basic(doc, known_textures);
    out.sort_by_key(|i| i.level);
    out
}

/// Every check, the deeper ones included (see the module notes).
pub fn run_with(doc: &MapDocument, known_textures: Option<&HashSet<String>>, opts: &Options) -> Vec<Issue> {
    let mut out = basic(doc, known_textures);
    out.extend(deeper(doc, opts));
    out.sort_by_key(|i| i.level);
    out
}

/// The deeper checks alone.
pub fn deeper(doc: &MapDocument, opts: &Options) -> Vec<Issue> {
    let mut out = Vec::new();
    let timing = std::env::var("LS_CHECKS_TIMING").is_ok();
    let t = std::time::Instant::now();
    let lap = |what: &str| {
        if timing {
            eprintln!("  {what}: {} ms", t.elapsed().as_millis());
        }
    };
    let sc = scan::Scan::new(doc);
    lap("scan");
    let field = views::Field::build(&sc);
    lap("field");
    let hidden = surfaces::hidden_faces(&sc, field.as_ref());
    lap("hidden faces");
    surfaces::pair_checks(&sc, &hidden, &mut out);
    lap("pairs");
    surfaces::off_grid(&sc, &mut out);
    out.extend(surfaces::hidden_issue(&sc, &hidden));
    surfaces::stretched(&sc, opts, &mut out);
    things::stuck(&sc, &mut out);
    things::ladders(&sc, &mut out);
    things::sky_light(&sc, &mut out);
    things::gameplay(&sc, &opts.map, &mut out);
    ramps::ramp_checks(&sc, &opts.map, &mut out);
    lap("entities");
    if let Some(f) = &field {
        views::dark_rooms(&sc, f, &mut out);
    }
    lap("rooms");
    match (&opts.vis, &field) {
        (Some((points, when)), _) => views::heavy_views(points, HEAVY_PVS, &crate::i18n::Msg::new("editor.checks.views.fromCompile", "from the compile of {{when}}").arg("when", when).en(), &mut out),
        (None, Some(f)) => views::heavy_views(&views::sampled_views(&sc, f, &hidden.set), HEAVY_SAMPLED, &crate::i18n::Msg::new("editor.checks.views.estimated", "estimated; compile for exact numbers").en(), &mut out),
        _ => {}
    }
    lap("views");
    // Terrain: faces too steep to walk, and pieces other tools broke off
    out.extend(super::terrain::checks(doc));
    lap("terrain");
    out
}

/// Faces nobody can see that aren't NULL yet: (brush, face).
pub fn hidden_face_list(doc: &MapDocument) -> Vec<(BrushId, usize)> {
    let sc = scan::Scan::new(doc);
    let field = views::Field::build(&sc);
    surfaces::hidden_faces(&sc, field.as_ref()).faces.into_iter().map(|(i, f)| (sc.brushes[i].id, f)).collect()
}

fn basic(doc: &MapDocument, known_textures: Option<&HashSet<String>>) -> Vec<Issue> {
    let mut out = Vec::new();
    let st = stats(doc);

    // Brushes.
    let mut out_of_world = 0usize;
    for (id, b) in &doc.brushes {
        if let Some(p) = validate(b).first() {
            // 2.0: an invalid solid from vertex editing (or broken planes round a closed shape):
            // Triangulate splits it into valid brushes; deleting it is the other way out
            // (what's wrong goes in as the message's {{text}}: the panel translates both)
            let what = if b.shape.is_some() {
                crate::i18n::Msg::new("editor.checks.invalidSolid", "Invalid solid: {{text}}")
            } else {
                crate::i18n::Msg::new("editor.checks.brokenBrush", "Broken brush: {{text}}")
            };
            let mut i = Issue { brush: Some(id.0), ..issue(Level::Error, "bad-brush", what.arg("text", p.message()).en()) };
            if b.shape.is_some() {
                i.hint = Some(crate::i18n::Msg::new("editor.checks.invalidSolidHint", "The compiler would build something else from it, or nothing. Triangulate splits it into valid brushes that fill the same shape.").en());
            }
            if super::triangulate::can_fix(b) {
                i.fix = Some("triangulate");
                i.more_fixes.push(MoreFix { fix: "delete-brush", brush: Some(id.0), entity: None, data: None });
            }
            out.push(i);
            continue;
        }
        let bb = brush_bounds(b);
        if bb.min.x < -limits::WORLD_EXTENT
            || bb.min.y < -limits::WORLD_EXTENT
            || bb.min.z < -limits::WORLD_EXTENT
            || bb.max.x > limits::WORLD_EXTENT
            || bb.max.y > limits::WORLD_EXTENT
            || bb.max.z > limits::WORLD_EXTENT
        {
            out_of_world += 1;
            if out_of_world <= 20 {
                out.push(Issue {
                    brush: Some(id.0),
                    ..issue(Level::Warning, "outside-world", crate::i18n::Msg::new("editor.checks.outsideWorld", "This brush goes past the edge of the world (4096 units from the center).").en())
                });
            }
        }
    }
    if out_of_world > 20 {
        out.push(Issue { fix: None, ..issue(Level::Warning, "outside-world", crate::i18n::Msg::plural("editor.checks.moreOutsideWorld", "{{count}} more brush goes past the edge of the world.", "{{count}} more brushes go past the edge of the world.").count(out_of_world - 20).en()) });
    }
    if st.brushes > limits::MAX_BRUSHES {
        out.push(issue(Level::Error, "too-many-brushes", crate::i18n::Msg::new("editor.checks.tooManyBrushes", "{{count}} brushes; the compilers stop at {{max}}.").arg("count", st.brushes).arg("max", limits::MAX_BRUSHES).en()));
    } else if st.brushes > limits::MAX_BRUSHES_CLASSIC {
        out.push(issue(
            Level::Info,
            "many-brushes",
            crate::i18n::Msg::new("editor.checks.manyBrushes", "{{count}} brushes: fine for current compilers, too many for old ZHLT ({{max}}).").arg("count", st.brushes).arg("max", limits::MAX_BRUSHES_CLASSIC).en(),
        ));
    }

    // Entities.
    // P5: func_detail is merged into the world by the compiler (SDHLT): not an entity or a
    // brush model in the compiled map, so it doesn't count toward those limits
    let detail: HashSet<EntityId> = doc.entities.iter().filter(|(_, e)| e.classname().eq_ignore_ascii_case("func_detail")).map(|(id, _)| *id).collect();
    let detail_models = doc.brushes.values().filter_map(|b| b.entity).filter(|e| detail.contains(e)).collect::<HashSet<_>>().len();
    let st = Stats { entities: st.entities - detail.len(), brush_entities: st.brush_entities - detail_models, ..st };
    if st.entities > limits::MAX_ENTITIES {
        out.push(issue(Level::Error, "too-many-entities", crate::i18n::Msg::new("editor.checks.tooManyEntities", "{{count}} entities; a map can hold {{max}}.").arg("count", st.entities).arg("max", limits::MAX_ENTITIES).en()));
    } else if st.entities > limits::DEFAULT_EDICTS - 100 {
        out.push(issue(
            Level::Warning,
            "many-entities",
            crate::i18n::Msg::new("editor.checks.manyEntities", "{{count}} entities: close to the server's default of {{max}} (players and dropped guns count too).").arg("count", st.entities).arg("max", limits::DEFAULT_EDICTS).en(),
        ));
    }
    let models = st.brush_entities + 1;
    if models > limits::MAX_MODELS - 1 {
        out.push(issue(Level::Error, "too-many-models", crate::i18n::Msg::new("editor.checks.tooManyModels", "{{count}} brush entities; the limit is {{max}}.").arg("count", st.brush_entities).arg("max", limits::MAX_MODELS - 1).en()));
    } else if models > limits::MAX_MODELS_CLASSIC {
        out.push(issue(Level::Warning, "many-models", crate::i18n::Msg::new("editor.checks.manyModels", "{{count}} brush entities: over the classic limit of {{max}}.").arg("count", st.brush_entities).arg("max", limits::MAX_MODELS_CLASSIC - 1).en()));
    }
    let mut entstring = 40 + doc.world.keys.iter().map(|(k, v)| k.len() + v.len() + 6).sum::<usize>() + doc.world.wad_key().len();
    let with_brushes: HashSet<EntityId> = doc.brushes.values().filter_map(|b| b.entity).collect();
    for (id, e) in &doc.entities {
        let eid = Some(id.0);
        entstring += 4 + e.keys.iter().map(|(k, v)| k.len() + v.len() + 6).sum::<usize>();
        let cls = e.classname();
        if cls.is_empty() {
            out.push(Issue { entity: eid, ..issue(Level::Error, "no-classname", crate::i18n::Msg::new("editor.checks.noClassname", "An entity has no classname.").en()) });
            continue;
        }
        if cls == "worldspawn" {
            out.push(Issue { entity: eid, ..issue(Level::Error, "extra-worldspawn", crate::i18n::Msg::new("editor.checks.extraWorldspawn", "There's a second worldspawn.").en()) });
        }
        // trigger_relay, trigger_auto, trigger_camera and trigger_changetarget are point entities
        let point_trigger = matches!(
            cls,
            "trigger_relay" | "trigger_auto" | "trigger_camera" | "trigger_changetarget" | "trigger_random" | "trigger_random_time" | "trigger_random_unique" | "trigger_setorigin"
        );
        let needs_brushes = ((cls.starts_with("func_") || cls.starts_with("trigger_")) && !point_trigger) || matches!(cls, "momentary_rot_button" | "momentary_door" | "button_target" | "game_zone_player");
        let has_brushes = with_brushes.contains(id);
        if needs_brushes && !has_brushes {
            out.push(Issue { entity: eid, ..issue(Level::Error, "empty-brush-entity", crate::i18n::Msg::new("editor.checks.noBrushes", "{{classname}} has no brushes.").arg("classname", cls).en()) });
        }
        if !has_brushes && !needs_brushes && e.origin().is_none() && !matches!(cls, "info_map_parameters" | "env_fog" | "game_player_equip") {
            out.push(Issue { entity: eid, ..issue(Level::Warning, "no-origin", crate::i18n::Msg::new("editor.checks.noOrigin", "{{classname}} has no position (origin).").arg("classname", cls).en()) });
        }
        for (k, v) in &e.keys {
            if k.len() > limits::MAX_KEY || v.len() > limits::MAX_VALUE {
                out.push(Issue { entity: eid, ..issue(Level::Warning, "long-key", crate::i18n::Msg::new("editor.checks.longKey", "{{classname}}: the key \"{{key}}\" or its value is too long.").arg("classname", cls).arg("key", k).en()) });
            }
        }
    }
    // P5: every link that names nothing (target, killtarget, master, pathtarget, a
    // multi_manager's names…), from the one I/O graph the I/O panel and MCP editor_io use
    for l in super::io::graph(doc).broken() {
        // (a beam's or laser's ends get their own warning in effects())
        if BEAM_END_KEYS.contains(&l.key.as_str()) {
            continue;
        }
        let cls = doc.entities.get(&l.from).map(|e| e.classname()).unwrap_or("");
        let how = match l.kind {
            super::io::Kind::Master => crate::i18n::Msg::new("editor.checks.masterNamesNothing", "{{classname}}'s master is \"{{name}}\", which nothing is named: it may never work.").arg("classname", cls).arg("name", &l.name).en(),
            _ if l.key == l.name || l.key.starts_with(&format!("{}#", l.name)) => crate::i18n::Msg::new("editor.checks.firesNothingNamed", "{{classname}} fires \"{{name}}\", which nothing is named.").arg("classname", cls).arg("name", &l.name).en(),
            _ => crate::i18n::Msg::new("editor.checks.pointsAtNothingNamed", "{{classname}} points at \"{{name}}\" ({{key}}), which nothing is named.").arg("classname", cls).arg("name", &l.name).arg("key", &l.key).en(),
        };
        out.push(Issue { entity: Some(l.from.0), ..issue(Level::Info, "dangling-target", how) });
    }
    effects(doc, &mut out);
    if entstring > limits::MAX_ENTSTRING {
        out.push(issue(Level::Warning, "entstring", crate::i18n::Msg::new("editor.checks.entstring", "About {{kb}} KB of entity text; older tools stop at 128 KB.").arg("kb", entstring / 1024).en()));
    }

    // the stock entities' own needs (random triggers, game_ rules, trains, turrets)
    logic::stock(doc, &mut out);

    // Spawns (Counter-Strike: CTs use info_player_start, Ts info_player_deathmatch).
    let count = |c: &str| doc.entities.values().filter(|e| e.classname() == c).count();
    let (ct, t) = (count("info_player_start"), count("info_player_deathmatch"));
    if ct == 0 && t == 0 {
        out.push(issue(Level::Warning, "no-spawns", crate::i18n::Msg::new("editor.checks.noSpawns", "No spawn points: add info_player_start (CT) and info_player_deathmatch (T).").en()));
    } else {
        if ct == 0 {
            out.push(issue(Level::Warning, "no-ct-spawns", crate::i18n::Msg::new("editor.checks.noCtSpawns", "No CT spawns (info_player_start).").en()));
        }
        if t == 0 {
            out.push(issue(Level::Warning, "no-t-spawns", crate::i18n::Msg::new("editor.checks.noTSpawns", "No T spawns (info_player_deathmatch).").en()));
        }
    }

    // Textures.
    let mut used: BTreeMap<String, Vec<BrushId>> = BTreeMap::new();
    for (id, b) in &doc.brushes {
        for f in &b.faces {
            let e = used.entry(f.texture.to_ascii_lowercase()).or_default();
            if e.last() != Some(id) {
                e.push(*id);
            }
        }
    }
    if used.len() > limits::MAX_TEXTURES {
        out.push(issue(Level::Error, "too-many-textures", crate::i18n::Msg::new("editor.checks.tooManyTextures", "{{count}} different textures; a map can use {{max}}.").arg("count", used.len()).arg("max", limits::MAX_TEXTURES).en()));
    }
    for (name, ids) in &used {
        if name.len() > limits::MAX_TEXTURE_NAME {
            out.push(Issue { brush: Some(ids[0].0), texture: Some(name.clone()), ..issue(Level::Error, "long-texture-name", crate::i18n::Msg::new("editor.checks.longTextureName", "Texture name \"{{name}}\" is longer than 15 letters.").arg("name", name).en()) });
        }
    }
    let from_doc: HashSet<String>;
    let known = match known_textures {
        Some(k) => Some(k),
        None if !doc.materials.is_empty() => {
            from_doc = doc.materials.keys().cloned().collect();
            Some(&from_doc)
        }
        None => None,
    };
    if let Some(known) = known {
        for (name, ids) in &used {
            if known.contains(name) {
                continue;
            }
            let (level, msg) = if TOOL_TEXTURES.contains(&name.as_str()) {
                (Level::Info, crate::i18n::Msg::new("editor.checks.toolTexture", "\"{{name}}\" is a compiler tool texture; it comes from the compiler's own WAD.").arg("name", name).en())
            } else {
                (Level::Error, crate::i18n::Msg::plural("editor.checks.textureIsntMapsWads", "Texture \"{{name}}\" isn't in any of the map's WADs ({{count}} brush).", "Texture \"{{name}}\" isn't in any of the map's WADs ({{count}} brushes).").count(ids.len()).arg("name", &name).en())
            };
            let fix = if level == Level::Error { fix_for("missing-texture") } else { None };
            out.push(Issue { brush: Some(ids[0].0), texture: Some(name.clone()), fix, ..issue(level, "missing-texture", msg) });
        }
    }
    if doc.world.wads.is_empty() && !used.is_empty() {
        out.push(issue(Level::Warning, "no-wads", crate::i18n::Msg::new("editor.checks.noWads", "The map lists no WAD files, so the compiler won't find any textures.").en()));
    }
    out
}

// ---- beams, gibs and the other engine effects ----------------------------------------------

/** The keys that name a beam's or laser's ends. */
const BEAM_END_KEYS: [&str; 3] = ["LightningStart", "LightningEnd", "LaserTarget"];

/// What stops an effect entity working in the game: a beam or laser with no sprite removes
/// itself, an end that names nothing, a shooter with nothing to throw, effects that only work
/// when set off but have no name (missing sprite and model files are the assets check's).
fn effects(doc: &MapDocument, out: &mut Vec<Issue>) {
    let named: HashSet<&str> = doc.entities.values().filter_map(|e| e.get("targetname")).map(str::trim).filter(|n| !n.is_empty()).collect();
    let val = |e: &crate::editor::doc::Entity, k: &str| e.get(k).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string);
    for (id, e) in &doc.entities {
        let eid = Some(id.0);
        let cls = e.classname();
        let mut warn = |level: Level, code: &'static str, msg: String| out.push(Issue { entity: eid, ..issue(level, code, msg) });
        match cls {
            "env_beam" | "env_laser" => {
                if val(e, "texture").is_none() {
                    warn(Level::Error, "beam-no-sprite", crate::i18n::Msg::new("editor.checks.beamNoSprite", "{{classname}} has no beam sprite: in the game it removes itself. Pick one (sprites/laserbeam.spr is the usual).").arg("classname", cls).en());
                }
                if cls == "env_laser" && val(e, "LaserTarget").is_none() {
                    warn(Level::Warning, "beam-no-end", crate::i18n::Msg::new("editor.checks.laserNoEnd", "env_laser points at nothing: name an entity in Points at (an info_target is usual).").en());
                }
                for k in BEAM_END_KEYS {
                    if let Some(n) = val(e, k) {
                        if !named.contains(n.as_str()) {
                            warn(Level::Warning, "beam-end-missing", if k == "LightningStart" {
                                crate::i18n::Msg::new("editor.checks.beamStartMissing", "{{classname}}'s start \"{{name}}\" names nothing, so the beam has no start there.").arg("classname", cls).arg("name", &n).en()
                            } else {
                                crate::i18n::Msg::new("editor.checks.beamEndMissing", "{{classname}}'s end \"{{name}}\" names nothing, so the beam has no end there.").arg("classname", cls).arg("name", &n).en()
                            });
                        }
                    }
                }
            }
            "env_shooter" if val(e, "shootmodel").or_else(|| val(e, "model")).is_none() => {
                warn(Level::Error, "shooter-no-model", crate::i18n::Msg::new("editor.checks.shooterNoModel", "env_shooter has nothing to throw: pick a model or sprite.").en());
            }
            // (a sprite with no draw mode is drawn Normal: a glow's black background shows as a box)
            "env_sprite" | "env_glow" if val(e, "rendermode").is_none_or(|m| m == "0") && val(e, "model").is_none_or(|m| m.to_ascii_lowercase().ends_with(".spr")) => {
                warn(Level::Warning, "sprite-normal", if cls == "env_glow" {
                    crate::i18n::Msg::new("editor.checks.spriteNormalGlow", "{{classname}}'s Draw mode is Normal: a glow or light sprite shows its black background as a box. Set Draw mode to Glow (Normal is only for an opaque picture).").arg("classname", cls).en()
                } else {
                    crate::i18n::Msg::new("editor.checks.spriteNormalAdditive", "{{classname}}'s Draw mode is Normal: a glow or light sprite shows its black background as a box. Set Draw mode to Additive (Normal is only for an opaque picture).").arg("classname", cls).en()
                });
            }
            "env_message" if val(e, "message").is_none() => {
                warn(Level::Warning, "message-empty", crate::i18n::Msg::new("editor.checks.messageEmpty", "env_message has no message name (from titles.txt), so it shows nothing.").en());
            }
            _ => {}
        }
        if matches!(cls, "gibshooter" | "env_shooter" | "env_blood" | "env_funnel" | "env_beverage" | "env_message") && val(e, "targetname").is_none() {
            out.push(Issue { entity: eid, ..issue(Level::Info, "effect-unnamed", crate::i18n::Msg::new("editor.checks.effectUnnamed", "{{classname}} only works when set off, and it has no name for anything to set it off.").arg("classname", cls).en()) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::doc::{Entity, Material};
    use crate::editor::math::v3;
    use crate::editor::ops::make_box;

    fn codes(v: &[Issue]) -> Vec<&'static str> {
        v.iter().map(|i| i.code).collect()
    }

    #[test]
    fn effect_entities_say_what_stops_them() {
        let mut d = MapDocument::new();
        let ent = |kv: &[(&str, &str)]| Entity { keys: kv.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), group: None };
        let beam = d.insert_entity(ent(&[("classname", "env_beam"), ("origin", "0 0 0"), ("LightningStart", "a"), ("LightningEnd", "nowhere")]));
        let laser = d.insert_entity(ent(&[("classname", "env_laser"), ("origin", "0 0 0"), ("texture", "sprites/laserbeam.spr")]));
        let shooter = d.insert_entity(ent(&[("classname", "env_shooter"), ("origin", "0 0 0")]));
        d.insert_entity(ent(&[("classname", "info_target"), ("origin", "0 0 64"), ("targetname", "a")]));
        let ok = d.insert_entity(ent(&[("classname", "env_beam"), ("origin", "0 0 0"), ("texture", "sprites/laserbeam.spr"), ("LightningStart", "a"), ("targetname", "b1")]));
        let v = run(&d, None);
        let of = |id: EntityId| v.iter().filter(|i| i.entity == Some(id.0)).map(|i| i.code).collect::<Vec<_>>();
        assert!(of(beam).contains(&"beam-no-sprite") && of(beam).contains(&"beam-end-missing"));
        // a sprite with no draw mode (or Normal) shows a box; Additive / Glow doesn't
        let bare = d.insert_entity(ent(&[("classname", "env_sprite"), ("origin", "0 0 0"), ("model", "sprites/glow01.spr")]));
        let add = d.insert_entity(ent(&[("classname", "env_sprite"), ("origin", "0 0 0"), ("model", "sprites/glow01.spr"), ("rendermode", "5")]));
        let glow = d.insert_entity(ent(&[("classname", "env_glow"), ("origin", "0 0 0"), ("model", "sprites/glow01.spr"), ("rendermode", "0")]));
        let mut out2 = Vec::new();
        effects(&d, &mut out2);
        let of2 = |id: EntityId| out2.iter().filter(|i| i.entity == Some(id.0)).map(|i| i.code).collect::<Vec<_>>();
        assert!(of2(bare).contains(&"sprite-normal") && of2(glow).contains(&"sprite-normal") && !of2(add).contains(&"sprite-normal"));
        assert!(!v.iter().any(|i| i.code == "dangling-target" && i.entity == Some(beam.0)), "said once, as the beam's warning");
        assert_eq!(of(laser), vec!["beam-no-end"]);
        assert!(of(shooter).contains(&"shooter-no-model") && of(shooter).contains(&"effect-unnamed"));
        assert!(of(ok).is_empty(), "{:?}", of(ok));
    }

    #[test]
    fn clean_room_has_no_errors() {
        let mut d = MapDocument::new();
        d.world.set_wad_key("halflife.wad");
        d.insert_brush(make_box(v3(-128.0, -128.0, -16.0), v3(128.0, 128.0, 0.0), "CRATE"));
        for (c, o) in [("info_player_start", "0 0 36"), ("info_player_deathmatch", "64 0 36")] {
            let mut e = Entity::new(c);
            e.set("origin", o);
            d.insert_entity(e);
        }
        d.add_material(Material { name: "CRATE".into(), width: 64, height: 64, wad: None });
        assert!(run(&d, None).is_empty(), "{:?}", run(&d, None));
        let s = stats(&d);
        assert_eq!((s.brushes, s.faces, s.entities, s.point_entities, s.textures), (1, 6, 3, 2, 1));
    }

    #[test]
    fn flags_problems() {
        let mut d = MapDocument::new();
        let mut broken = make_box(v3(0.0, 0.0, 0.0), v3(8.0, 8.0, 8.0), "CRATE");
        broken.faces.pop();
        d.insert_brush(broken);
        d.insert_brush(make_box(v3(4000.0, 0.0, 0.0), v3(4200.0, 8.0, 8.0), "A_VERY_LONG_TEXTURE_NAME"));
        d.insert_brush(make_box(v3(0.0, 0.0, 0.0), v3(8.0, 8.0, 8.0), "NULL"));
        let door = d.insert_entity(Entity::new("func_door"));
        let mut btn = Entity::new("info_target");
        btn.set("origin", "0 0 0");
        btn.set("target", "nowhere");
        d.insert_entity(btn);
        d.insert_entity(Entity::new("info_player_start"));
        let known: HashSet<String> = ["crate".to_string()].into_iter().collect();
        let issues = run(&d, Some(&known));
        let c = codes(&issues);
        for want in ["bad-brush", "outside-world", "long-texture-name", "missing-texture", "empty-brush-entity", "dangling-target", "no-t-spawns", "no-origin", "no-wads"] {
            assert!(c.contains(&want), "missing {want}: {c:?}");
        }
        assert!(issues.iter().any(|i| i.code == "empty-brush-entity" && i.entity == Some(door.0)));
        assert!(issues.iter().any(|i| i.code == "missing-texture" && i.level == Level::Info && i.message.contains("null")));
        // Errors come first.
        assert!(issues.windows(2).all(|w| w[0].level <= w[1].level));
        // Without any texture list, missing-texture checks are skipped.
        assert!(!codes(&run(&d, None)).contains(&"missing-texture"));
    }

    #[test]
    fn limit_counts() {
        let mut d = MapDocument::new();
        for i in 0..1030 {
            let mut e = Entity::new("info_target");
            e.set("origin", &format!("{i} 0 0"));
            d.insert_entity(e);
        }
        assert!(codes(&run(&d, None)).contains(&"too-many-entities"));
    }
}

#[cfg(test)]
mod deep_tests;
