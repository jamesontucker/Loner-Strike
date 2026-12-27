//! What agents can do: MCP tools, resources and prompts over Loner-Strike's own Tools.
//!
//! Every tool calls the app's existing routes in-process (the same router the app window
//! uses, through its local guard), so the rules, checks and wording are the tools' own: no
//! logic is copied here. This file only picks routes, checks arguments, trims big answers
//! down to what an agent can read, and applies the connector's rules (changes off unless
//! allowed, the person asked before anything that can't be undone).

use super::{Ctx, Outcome};
use axum::body::Body;
use axum::http::{header, Method, Request};
use serde_json::{json, Map, Value};
use tower::ServiceExt;

/// What a tool may do: look, or change something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Read,
    /// needs "Allow changes"; undoable or adds only
    Change,
    /// needs "Allow changes" and can overwrite files or stop people playing (asks first)
    Risky,
}

pub struct Spec {
    pub name: &'static str,
    pub title: &'static str,
    pub kind: Kind,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

// ---- schemas -------------------------------------------------------------------------

pub(super) fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}
pub(super) fn none() -> Value {
    obj(json!({}), &[])
}
pub(super) fn map_prop() -> Value {
    json!({"type": "string", "description": "Map name without .bsp, e.g. de_dust2"})
}
pub(super) fn map_only() -> Value {
    obj(json!({"map": map_prop()}), &["map"])
}
pub(super) fn vec3(what: &str) -> Value {
    json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": what})
}
fn range2(what: &str) -> Value {
    json!({"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2, "description": what})
}
pub(super) fn server_prop() -> Value {
    json!({"type": "string", "description": "A server id from servers_list, or \"game\" for the game the player hosts from Play"})
}

/// How the editor says nothing is open (tools/editor.rs NO_DOC): the one doc error that's
/// safe to go ahead on.
const EDITOR_EMPTY: &str = "No map is open in the editor";

/// What new brushes get when no texture is named (the editor's starter map uses it).
const DEFAULT_TEXTURE: &str = "OUT_WALL5";

const EDITOR_OPS: &[&str] = &[
    "add_box", "add_cylinder", "add_shape", "delete", "duplicate", "transform", "move_face", "clip", "hollow", "carve", "merge", "snap",
    "set_texture", "align", "wrap_texture", "set_key", "add_entity", "tie", "to_world", "set_world", "group", "ungroup", "group_flags",
    "move_vertices", "add_vertex", "merge_vertices", "extrude_face", "array", "paste", "fix", "place_prefab", "shear",
    "collision_brushes",
];

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    let core: Vec<Spec> = vec![
        // maps
        Spec { name: "maps_list", title: "List maps", kind: Read, schema: none,
            description: "The game's maps with what the tools know about each: file size, nav (bot navigation) and its version/places, bot map knowledge (.lsv), missing WADs, recordings." },
        Spec { name: "map_info", title: "Map info", kind: Read, schema: map_only,
            description: "One map's facts: bounds, models, textures and where each comes from (or missing), entity counts by class, spawns, sky." },
        Spec { name: "map_entities", title: "Map entities", kind: Read,
            schema: || obj(json!({"map": map_prop(), "classname": {"type": "string", "description": "Only this class (prefix match, e.g. info_player or func_)"}, "limit": {"type": "integer", "minimum": 1, "maximum": 500}}), &["map"]),
            description: "A compiled map's entities: index, classname, origin, angles, model and keys." },
        Spec { name: "map_nav_summary", title: "Nav summary", kind: Read, schema: map_only,
            description: "The map's bot navigation (.nav): version, whether it fits the map, area count, places with area counts, ladders, one-way and broken links, attribute counts, and its bot hints file (maps/<map>.lsh) by kind." },
        Spec { name: "map_nav_areas", title: "Nav areas", kind: Read,
            schema: || obj(json!({"map": map_prop(), "ids": {"type": "array", "items": {"type": "integer"}}, "place": {"type": "string"}, "near": vec3("Areas whose middle is within radius of this point"), "radius": {"type": "number"}, "limit": {"type": "integer", "minimum": 1, "maximum": 300}}), &["map"]),
            description: "Nav areas by id, place name or distance from a point: corners (nw/se), heights, links per direction (N E S W), place, attributes." },
        Spec { name: "map_jump_links", title: "Jump links", kind: Read,
            schema: || obj(json!({"map": map_prop(), "risky_only": {"type": "boolean", "description": "Only links where a miss falls far enough to kill"}, "limit": {"type": "integer", "minimum": 0, "maximum": 1024}}), &["map"]),
            description: "The map's jump links (maps/<map>.jmp, the Map Viewer's Jumps layer): where the file came from (pack, found in game, own), counts by kind (1 running, 2 duck, 3 long, 4 count jump), how many a miss can kill (fall >= deadlyDrop), links that don't fit the map's nav, and the links themselves (areas, takeoff, landing, wins of 10, miss fall, the most gravity it allows: 1, or 0.75/0.5 for light zombie classes)." },
        Spec { name: "map_knowledge", title: "Bot map knowledge", kind: Read, schema: map_only,
            description: "The bot brain's learned knowledge for the map (.lsv): stage (0-4), whether it fits the current nav, counts." },
        Spec { name: "map_probe", title: "Find the floor", kind: Read,
            schema: || obj(json!({"map": map_prop(), "x": {"type": "number"}, "y": {"type": "number"}, "z": {"type": "number"}}), &["map", "x", "y", "z"]),
            description: "Traces straight down from a point in a compiled map: floor height and what's there. Handy before placing nav areas or entities." },
        Spec { name: "map_doctor", title: "Map doctor", kind: Read, schema: map_only,
            description: "Runs the map doctor and returns its report: missing textures/models/sounds/sky, the .res download list, nav and knowledge, and fixes it can make." },
        Spec { name: "map_doctor_write_res", title: "Write the .res list", kind: Risky, schema: map_only,
            description: "Writes or updates the map's .res download list (custom files only; a .bak is kept). Asks the person first if a .res is already there." },
        Spec { name: "map_doctor_copy_files", title: "Copy missing files", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "files": {"type": "array", "items": {"type": "string"}, "description": "Files the doctor found only in another game folder (as it lists them)"}}), &["map", "files"]),
            description: "Copies files the doctor found only in another game folder into the map's game folder (never replaces a file)." },
        Spec { name: "health_options", title: "Map simulator options", kind: Read, schema: map_only,
            description: "Whether the map simulator can run for a map (and why not), the modes, servers to copy and the preset mode." },
        Spec { name: "health_start", title: "Start a map simulation", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "mode": {"type": "string"}, "minutes": {"type": "integer", "minimum": 1, "maximum": 15}, "bots": {"type": "integer", "minimum": 2, "maximum": 20}, "server": {"type": "string"}}), &["map"]),
            description: "Starts a map simulation (the map simulator, once called the health check): bots play the map on a hidden server for a few minutes, then a report says where they fall, get stuck or die to the map, where fights happen and where nobody went, and who wins rounds. Asks the person first (about 6 minutes of heavy CPU). Poll health_progress." },
        Spec { name: "health_progress", title: "Map simulation progress", kind: Read, schema: none,
            description: "The running map simulation: phase, what it's doing, time left." },
        Spec { name: "health_cancel", title: "Stop the map simulation", kind: Change, schema: none, description: "Stops the running map simulation." },
        Spec { name: "health_reports", title: "Map simulation reports", kind: Read, schema: none, description: "Earlier map simulation reports (newest first)." },
        Spec { name: "health_report", title: "Map simulation report", kind: Read,
            schema: || obj(json!({"id": {"type": "string"}}), &["id"]),
            description: "One map simulation report: verdict, findings in plain words, falls, stuck spots, deaths to the map, console errors, rounds and who won them, kills by side, where fights happen, heat grids (time, deaths, kills), the nav areas and places nobody went, and perf: the bot brain's frame times (fps, p99, frames over 16 and 33 ms, spikes) and its costliest sections." },
        Spec { name: "balance_start", title: "Start a mode balance test", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "mode": {"type": "string", "description": "Game mode id (default: the map's preset mode)"}, "minutes": {"type": "integer", "minimum": 1, "maximum": 15, "description": "Minutes a run (default 5)"}, "bots": {"type": "integer", "minimum": 2, "maximum": 20}, "runs": {"type": "integer", "minimum": 1, "maximum": 10, "description": "Runs at each skill (default 3)"}, "skills": {"type": "array", "items": {"type": "integer", "minimum": 0, "maximum": 3}, "description": "Bot skills to test: 0 Easy, 1 Normal, 2 Hard, 3 Expert (default [1])"}, "server": {"type": "string"}}), &["map"]),
            description: "The mode balance tester: bots play a mode on a map on a hidden server, several runs at each skill, and the report says which side wins how often (with how sure that is), by skill and overall. Asks the person first (heavy on the CPU: runs x skills x about minutes+1). Poll health_progress (kind balance); health_cancel stops it; then balance_reports." },
        Spec { name: "balance_reports", title: "Mode balance reports", kind: Read,
            schema: || obj(json!({"id": {"type": "string", "description": "Only this report"}, "limit": {"type": "integer", "minimum": 1, "maximum": 50}}), &[]),
            description: "Mode balance test reports, newest first: map, mode, runs, and for each skill and overall the rounds each side won, the lean and its interval, and whether it ended early." },
        // the map editor
        Spec { name: "editor_state", title: "Editor: the open map", kind: Read,
            schema: || obj(json!({"limit": {"type": "integer", "minimum": 1, "maximum": 500, "description": "How many brushes/entities to list (default 100)"}}), &[]),
            description: "The map open in the map editor: name, saved/dirty, undo/redo, world keys and WADs, bounds, brushes (id, min, max) and entities (id, classname, keys), and the Hints layer: how many bot hints the map's hints file has, by kind (hints_read for them)." },
        Spec { name: "editor_list_entities", title: "Editor: entities", kind: Read,
            schema: || obj(json!({"classname": {"type": "string", "description": "Prefix match"}}), &[]),
            description: "Entities in the open editor map with their keys and brushes." },
        Spec { name: "editor_new", title: "Editor: new map", kind: Risky, schema: none,
            description: "Starts a new map in the editor: a 1024x1024 open-sky room with 2 CT and 2 T spawns and a sun. Asks the person first if the open map has unsaved changes." },
        Spec { name: "editor_open", title: "Editor: open a project", kind: Risky, schema: none,
            description: "Shows the open-file dialog on the person's screen for a .lsmap project; they pick the file. Asks first if the open map has unsaved changes." },
        Spec { name: "editor_import_map", title: "Editor: import a .map", kind: Risky, schema: none,
            description: "Shows the open-file dialog for a .map file (Valve 220 or standard); the person picks it. Asks first if the open map has unsaved changes." },
        Spec { name: "editor_add_box", title: "Editor: add a box", kind: Change,
            schema: || obj(json!({"min": vec3("Lowest corner [x, y, z]"), "max": vec3("Highest corner [x, y, z]"), "texture": {"type": "string", "description": "Texture name (default OUT_WALL5); editor_textures lists them"}}), &["min", "max"]),
            description: "Adds a box brush between two corners (GoldSrc units, Z up). Undoable." },
        Spec { name: "editor_add_cylinder", title: "Editor: add a cylinder", kind: Change,
            schema: || obj(json!({"base": vec3("Middle of the bottom [x, y, z]"), "radius": {"type": "number"}, "height": {"type": "number"}, "sides": {"type": "integer", "minimum": 3, "maximum": 64}, "texture": {"type": "string"}}), &["base", "radius", "height"]),
            description: "Adds an upright cylinder brush. Undoable." },
        Spec { name: "editor_add_entity", title: "Editor: add an entity", kind: Change,
            schema: || obj(json!({"classname": {"type": "string", "description": "e.g. info_player_start, info_player_deathmatch, light, weapon_ak47"}, "origin": vec3("Where [x, y, z]"), "keys": {"type": "object", "additionalProperties": {"type": "string"}}}), &["classname", "origin"]),
            description: "Adds a point entity (spawns, lights, weapons...). Undoable." },
        Spec { name: "editor_set_key", title: "Editor: set an entity key", kind: Change,
            schema: || obj(json!({"entity": {"type": "integer"}, "key": {"type": "string"}, "value": {"type": "string", "description": "Empty removes the key"}}), &["entity", "key", "value"]),
            description: "Sets (or with an empty value removes) a key on an entity. Undoable." },
        Spec { name: "editor_command", title: "Editor: other edits", kind: Change,
            schema: || obj(json!({"op": {"type": "string", "enum": EDITOR_OPS}, "args": {"type": "object", "description": "The op's fields, e.g. delete {brushes:[1], entities:[]}, transform {brushes, entities, translate:[x,y,z]}, hollow {brushes, thickness}, set_texture {faces:[[brush, null]], texture}, set_world {wads, keys}, collision_brushes {entities}"}}), &["op"]),
            description: "Any map editor command (the same ones the editor page sends): add_shape (wedge, spike, cone, sphere, arch, torus), delete, duplicate, transform, move_face, clip, hollow, carve, merge, snap, set_texture, align, tie, to_world, set_world, group, collision_brushes (model entities' automatic collision box, ls_collision box or box_bullets, as real brushes: a CLIP brush, or a func_wall with NULL faces; their Collision becomes custom)... All undoable." },
        Spec { name: "editor_undo", title: "Editor: undo", kind: Change, schema: none, description: "Undoes the last editor change." },
        Spec { name: "editor_redo", title: "Editor: redo", kind: Change, schema: none, description: "Redoes the last undone editor change." },
        Spec { name: "editor_checks", title: "Editor: check the map", kind: Read, schema: none,
            description: "Live checks on the open map: leaks, missing spawns, bad brushes, missing textures, limits, and what each game mode the map is made for still needs (its kit: markers, components, and for Last Stand an air spawner for fliers, code kit-no-air, which also counts the map's components file for the mode in the game; air spawners in both the map and that file: kit-air-twice)." },
        Spec { name: "editor_textures", title: "Editor: textures", kind: Read,
            schema: || obj(json!({"search": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 500}, "used": {"type": "boolean", "description": "Only textures the open map's brushes use (the browser's Used in this map)"}}), &[]),
            description: "Textures in the open map's WADs (name, size), optionally filtered; used lists every texture name the map's brushes use. With the compiler downloaded, sdhlt.wad's tool textures (HINT, SKIP, BEVEL, SOLIDHINT, CLIP, NULL...) are there too." },
        Spec { name: "editor_save", title: "Editor: save", kind: Risky,
            schema: || obj(json!({"as": {"type": "boolean", "description": "Pick a new file (the person chooses it in a dialog)"}}), &[]),
            description: "Saves the editor project. The first time (or with as) the person picks the file in a dialog; saving over the project it came from asks them first." },
        Spec { name: "editor_export_map", title: "Editor: export .map", kind: Change, schema: none,
            description: "Exports the open map as a Valve 220 .map for the compilers; the person picks where in a save dialog." },
        // compiling (SDHLT) and playtest
        Spec { name: "compile_status", title: "Compiler: status", kind: Read, schema: none,
            description: "Whether the map compiler (SDHLT) is downloaded and ready, whether it can run here (canRun; noGame is true when Counter-Strike 1.6 or Condition Zero isn't on this computer, which compiling and playtests need first), and whether a compile is running." },
        Spec { name: "compile_setup", title: "Compiler: download", kind: Risky, schema: none,
            description: "Downloads SDHLT, the free GoldSrc map compiler (about 2.9 MB, checked against a pinned SHA-256). Asks the person first." },
        Spec { name: "compile_start", title: "Compile the open map", kind: Change,
            schema: || obj(json!({"preset": {"type": "string", "enum": ["fast", "normal", "final"], "description": "fast: no VIS, quick light (to try things); normal; final: full VIS, extra light"}, "name": {"type": "string", "description": "The .bsp's name (default: the document's)"}, "install": {"type": "boolean", "description": "Put the .bsp in the game's maps folder when it's done (the old one is backed up; asks the person first)"}, "profile": {"type": "string", "description": "A compile profile by name, in place of preset: Fast, Normal, Final or one of the person's own (compile_profiles lists them with their switches)"}}), &[]),
            description: "Compiles the map open in the editor with SDHLT (CSG, BSP, VIS, RAD). Poll compile_progress: it lists problems in plain words (leaks with where they start, limits, missing textures) linked to editor brush and entity ids." },
        Spec { name: "compile_progress", title: "Compiler: progress", kind: Read,
            schema: || obj(json!({"from": {"type": "integer", "minimum": 0, "description": "Output line to start from (the last answer's next line)"}}), &[]),
            description: "The running or last compile: step, done or failed, problems, and the output from a line on." },
        Spec { name: "compile_cancel", title: "Compiler: stop", kind: Change, schema: none, description: "Stops the running compile or download." },
        Spec { name: "playtest", title: "Playtest a map", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "bots": {"type": "integer", "minimum": 0, "maximum": 31}, "mode": {"type": "string", "description": "Game mode id"}}), &["map"]),
            description: "Starts the game on the person's computer on a map (with bots, in a mode), like Play does; they join by themselves. Asks the person first, and closes a game that's already open only if they say yes." },
        // the nav fixer
        Spec { name: "nav_open", title: "Nav fixer: open", kind: Read, schema: map_only,
            description: "Opens (or returns) the nav fixer session for a map: area count, unsaved changes, undo/redo, problems with suggested fixes, knowledge status." },
        Spec { name: "nav_problems", title: "Nav fixer: problems", kind: Read, schema: map_only,
            description: "Problems in the map's nav (unreachable areas, traps, broken links, ladders with no end, cramped areas) with area ids, a spot and a one-click fix edit when there is one." },
        Spec { name: "nav_add_area", title: "Nav fixer: add an area", kind: Change,
            schema: || obj(json!({"map": map_prop(), "x": range2("[x1, x2]"), "y": range2("[y1, y2]"), "z": {"type": "number", "description": "Height (dropped to the floor unless snap is false)"}, "place": {"type": "string"}, "attr": {"type": "integer", "description": "crouch 1, jump 2, precise 4, no jump 8"}, "snap": {"type": "boolean"}}), &["map", "x", "y", "z"]),
            description: "Adds a flat nav area over the box x by y at height z. Undoable until saved." },
        Spec { name: "nav_link", title: "Nav fixer: link areas", kind: Change,
            schema: || obj(json!({"map": map_prop(), "a": {"type": "integer"}, "b": {"type": "integer"}, "oneWay": {"type": "boolean", "description": "a drop from a to b that can't be climbed back"}}), &["map", "a", "b"]),
            description: "Links area a to b (both ways unless oneWay). Undoable until saved." },
        Spec { name: "nav_unlink", title: "Nav fixer: unlink areas", kind: Change,
            schema: || obj(json!({"map": map_prop(), "a": {"type": "integer"}, "b": {"type": "integer"}, "both": {"type": "boolean"}}), &["map", "a", "b"]),
            description: "Removes the link a to b (and b to a unless both is false). Undoable until saved." },
        Spec { name: "nav_edit", title: "Nav fixer: other edits", kind: Change,
            schema: || obj(json!({"map": map_prop(), "edit": {"type": "object", "description": "{op: delete, ids} | {op: reshape, id, x, y, z?} | {op: attr, ids, set, clear} | {op: place, ids, name} | {op: jumpdelete, from, to} | {op: jumpadd, takeoff, landing} | a problem's fix edit"}}), &["map", "edit"]),
            description: "Any nav fixer edit, including a problem's suggested fix. Undoable until saved." },
        Spec { name: "nav_jump_try", title: "Nav fixer: try a jump link", kind: Read,
            schema: || obj(json!({"map": map_prop(), "takeoff": vec3("Takeoff: a point on the floor of a nav area"), "landing": vec3("Landing: a point on the floor of another nav area")}), &["map", "takeoff", "landing"]),
            description: "Test-flies a jump link from takeoff to landing over the map's hulls and the nav as it's being edited (the pack finder's kinds and 10 tries; 8 must land), without adding it: the link (kind 1 running, 2 duck, 3 long, 4 count; wins of 10; miss fall) or why not, in plain words." },
        Spec { name: "nav_jump_add", title: "Nav fixer: add a jump link", kind: Change,
            schema: || obj(json!({"map": map_prop(), "takeoff": vec3("Takeoff: a point on the floor of a nav area"), "landing": vec3("Landing: a point on the floor of another nav area")}), &["map", "takeoff", "landing"]),
            description: "Adds a jump link if it test-flies reliably (see nav_jump_try); refused with the reason otherwise. Saved to maps/<map>.jmp with the nav. Undoable until saved." },
        Spec { name: "nav_jump_delete", title: "Nav fixer: delete a jump link", kind: Change,
            schema: || obj(json!({"map": map_prop(), "from": {"type": "integer", "description": "The link's takeoff area id"}, "to": {"type": "integer", "description": "Its landing area id"}}), &["map", "from", "to"]),
            description: "Deletes the jump link between two areas. Saved to maps/<map>.jmp with the nav. Undoable until saved." },
        Spec { name: "nav_find_jumps", title: "Nav fixer: find jump links", kind: Change, schema: map_only,
            description: "Starts 'Find jumps for this map' (a job of a minute or so): every jump link the nav as edited leaves out, test-flown over the map; when done they're merged into the unsaved edits as one Undo step, leaving links added or deleted by hand as they were. nav_open's jumps.lastFind says what it did once it's done. Save writes them." },
        Spec { name: "nav_undo", title: "Nav fixer: undo", kind: Change, schema: map_only, description: "Undoes the last nav edit." },
        Spec { name: "nav_redo", title: "Nav fixer: redo", kind: Change, schema: map_only, description: "Redoes the last undone nav edit." },
        Spec { name: "nav_save", title: "Nav fixer: save", kind: Risky, schema: map_only,
            description: "Writes the edited nav over the map's .nav (a .bak of the original is kept the first time), and the jump links that still fit it to its .jmp. Asks the person first." },
        // replay
        Spec { name: "replay_list", title: "Recordings", kind: Read, schema: none,
            description: "Bot recordings (map simulations, the sim): id, map, when, length, bots, kills." },
        Spec { name: "replay_summary", title: "Recording summary", kind: Read,
            schema: || obj(json!({"id": {"type": "string"}}), &["id"]),
            description: "One recording in numbers: players, rounds, kills (with headshots, weapons, deaths to the world), falls with where they started and the drop, and stuck spots." },
        // servers
        Spec { name: "servers_list", title: "Servers", kind: Read, schema: none,
            description: "The player's own dedicated servers on this computer (id, name, state, map, port) and the game they host from Play." },
        Spec { name: "server_status", title: "Server status", kind: Read, schema: || obj(json!({"server": server_prop()}), &["server"]),
            description: "A running server's map, mode and players (people and bots)." },
        Spec { name: "server_start", title: "Start a server", kind: Change,
            schema: || obj(json!({"server": {"type": "string"}, "mode": {"type": "string", "description": "Game mode id to switch to once it's up"}}), &["server"]),
            description: "Starts one of the player's dedicated servers on this computer." },
        Spec { name: "server_stop", title: "Stop a server", kind: Risky, schema: || obj(json!({"server": {"type": "string"}}), &["server"]),
            description: "Stops one of the player's dedicated servers. Asks the person first if anyone is playing on it." },
        Spec { name: "server_change_map", title: "Change map or mode", kind: Risky,
            schema: || obj(json!({"server": server_prop(), "map": map_prop(), "mode": {"type": "string", "description": "Game mode id (leave out to keep the mode)"}}), &["server"]),
            description: "Changes a running server's (or the hosted game's) map and/or mode. Asks the person first if anyone is playing." },
        Spec { name: "server_set_bots", title: "Set the bot count", kind: Change,
            schema: || obj(json!({"server": server_prop(), "count": {"type": "integer", "minimum": 0, "maximum": 31}}), &["server", "count"]),
            description: "Sets how many bots a running server (or the hosted game) has." },
    ];
    core.into_iter()
    .chain(super::more::specs())
    .chain(super::debug::specs())
    .chain(super::editor_tools::specs())
    .chain(super::studio_tools::specs())
    .chain(super::selection_tools::specs())
    .chain(super::server_tools::specs())
    .chain(super::hints_tools::specs())
    .chain(super::tactics_tools::specs())
    .chain(super::practice_tools::specs())
    .chain(super::coach_tools::specs())
    .chain(super::settings_tools::specs())
    .chain(super::weapon_tools::specs())
    .chain(super::class_tools::specs())
    .chain(super::ramp_tools::specs())
    .chain(super::parity_tools::specs()) // 2.0 (editor parity)
    .chain(super::extras_tools::specs()) // 2.0 (editor extras)
    .collect()
}

pub fn has_tool(name: &str) -> bool {
    specs().iter().any(|s| s.name == name)
}

pub fn tool_list() -> Vec<Value> {
    specs()
        .iter()
        .map(|s| {
            let note = match s.kind {
                Kind::Read => "",
                Kind::Change => " (Needs \"Allow changes\".)",
                Kind::Risky => " (Needs \"Allow changes\"; may ask the person at the computer.)",
            };
            json!({
                "name": s.name,
                "title": s.title,
                "description": format!("{}{note}", s.description),
                "inputSchema": super::selection_tools::with_selection(s.name, (s.schema)()),
                "annotations": {
                    "title": s.title,
                    "readOnlyHint": s.kind == Kind::Read,
                    "destructiveHint": s.kind == Kind::Risky,
                    "openWorldHint": false,
                },
            })
        })
        .collect()
}

// ---- calling the app ------------------------------------------------------------------

/// Why a tool didn't do it.
#[derive(Debug)]
pub enum Fail {
    /// the connector's rules or the person said no
    Refused(String),
    /// the tool itself (its own words) or bad arguments
    Error(String),
}

pub(super) type Done = Result<Value, Fail>;

pub(super) fn err(m: impl Into<String>) -> Fail {
    Fail::Error(m.into())
}

/// One request to the app's own routes, as the app window makes it.
pub async fn call(ctx: &Ctx, method: Method, path: &str, target: Option<&str>, body: Option<Value>) -> Done {
    let post = method == Method::POST;
    if post && body.as_ref().is_some_and(super::routes::has_mask) {
        return Err(err("That has a hidden password or key in it (shown as •••• or (hidden)): saving it would lose the real one. Leave that out, or ask the person to change it."));
    }
    // (every request comes the way the app window's do, x-panel included: a GET handler that wants
    // it, e.g. /api/cards or a career's export, answers an agent too; what an agent may reach at
    // all is routes::policy's, checked before this)
    let mut b = Request::builder().method(method).uri(path).header(header::HOST, &ctx.host).header("x-panel", "1");
    if post {
        b = b.header(header::CONTENT_TYPE, "application/json");
    }
    // (an agent's call, for the handlers that answer an agent with less: share/mod.rs from_agent)
    b = b.header(crate::share::AGENT_HEADER, "1");
    if let Some(t) = target {
        b = b.header("x-target", t);
    }
    // (made here, in-process: past the window's key, server.rs LOCAL_KEY; policy decided above)
    b = b.extension(crate::server::InProcess);
    let req = b
        .body(match body {
            Some(v) => Body::from(v.to_string()),
            None if post => Body::from("{}"),
            None => Body::empty(),
        })
        .map_err(|_| err("Couldn't make that request."))?;
    answer(ctx, req).await
}

/// U-003: a file sent to a route as it is (a background picture), the way the page sends one:
/// no base64 on the way in, so the route's own size cap is the file's.
pub(super) async fn post_bytes(ctx: &Ctx, path: &str, bytes: Vec<u8>) -> Done {
    let req = Request::builder()
        .method(Method::POST)
        .uri(path)
        .header(header::HOST, &ctx.host)
        .header("x-panel", "1")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(crate::share::AGENT_HEADER, "1")
        .extension(crate::server::InProcess)
        .body(Body::from(bytes))
        .map_err(|_| err("Couldn't make that request."))?;
    answer(ctx, req).await
}

/// A route's answer, as an agent gets it (JSON, a picture, or the route's error).
async fn answer(ctx: &Ctx, req: Request<Body>) -> Done {
    let res = ctx.app.clone().oneshot(req).await.map_err(|_| err("The app didn't answer."))?;
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), 512 << 20).await.map_err(|_| err("The app's answer was too big."))?;
    // a picture (radar previews, textures, map pictures): handed on as an image
    if status.is_success() && (bytes.starts_with(b"\x89PNG") || bytes.starts_with(b"\xff\xd8")) {
        if bytes.len() > 4 << 20 {
            return Err(err("That picture is too big to pass on."));
        }
        use base64::Engine;
        let mime = if bytes.starts_with(b"\x89PNG") { "image/png" } else { "image/jpeg" };
        return Ok(json!({"__image": base64::engine::general_purpose::STANDARD.encode(&bytes), "mime": mime}));
    }
    let v = if bytes.starts_with(b"LSMB") { lsmb_header(&bytes) } else { serde_json::from_slice::<Value>(&bytes).ok() };
    match v {
        Some(v) => match v.get("error").and_then(Value::as_str) {
            Some(e) => Err(err(e)),
            None => Ok(v),
        },
        None if status.is_success() => Ok(json!({"ok": true})),
        None => Err(err(format!("The app answered {status}: {}", String::from_utf8_lossy(&bytes[..bytes.len().min(200)])))),
    }
}

pub(super) async fn get(ctx: &Ctx, path: &str) -> Done {
    call(ctx, Method::GET, path, None, None).await
}
pub(super) async fn post(ctx: &Ctx, path: &str, body: Value) -> Done {
    call(ctx, Method::POST, path, None, Some(body)).await
}

/// The JSON header of an LSMB bundle ("LSMB", u32 version, u32 JSON length, JSON...).
pub fn lsmb_header(b: &[u8]) -> Option<Value> {
    if b.len() < 12 || &b[0..4] != b"LSMB" {
        return None;
    }
    let n = u32::from_le_bytes(b[8..12].try_into().ok()?) as usize;
    let mut v: Value = serde_json::from_slice(b.get(12..12usize.checked_add(n)?)?).ok()?;
    if let Some(o) = v.as_object_mut() {
        o.remove("sections");
    }
    Some(v)
}

/// The person at the computer says yes, or the tool stops.
pub(super) async fn ask(ctx: &Ctx, text: String) -> Result<(), Fail> {
    let text = super::prompt::question(&text).map_err(Fail::Refused)?;
    let confirm = ctx.confirm.clone();
    let yes = tokio::task::spawn_blocking(move || confirm(text)).await.unwrap_or(false);
    if yes {
        Ok(())
    } else {
        Err(Fail::Refused("The person at the computer didn't allow it.".into()))
    }
}

// ---- arguments ------------------------------------------------------------------------

pub(super) fn s<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str)
}

pub(super) fn map_arg(a: &Value) -> Result<String, Fail> {
    let m = s(a, "map").ok_or_else(|| err("Say which map (map: \"de_dust2\")."))?;
    let m = m.strip_suffix(".bsp").unwrap_or(m);
    if !crate::maps::safe_arg(m) {
        return Err(err("That isn't a map name."));
    }
    Ok(m.to_string())
}

/// An id going into a route's path: letters, digits, - and _ only.
pub(super) fn id_arg(a: &Value, k: &str) -> Result<String, Fail> {
    let v = s(a, k).ok_or_else(|| err(format!("Missing {k}.")))?;
    if v.is_empty() || v.len() > 64 || !v.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return Err(err(format!("That isn't a {k}.")));
    }
    Ok(v.to_string())
}

pub(super) fn limit(a: &Value, default: usize, max: usize) -> usize {
    a.get("limit").and_then(Value::as_u64).map(|n| (n as usize).clamp(1, max)).unwrap_or(default)
}

pub(super) fn vec3_arg(a: &Value, k: &str) -> Result<Value, Fail> {
    match a.get(k).and_then(Value::as_array) {
        Some(v) if v.len() == 3 && v.iter().all(|x| x.as_f64().is_some_and(f64::is_finite)) => Ok(Value::Array(v.clone())),
        _ => Err(err(format!("{k} must be [x, y, z]."))),
    }
}

/// Copies the listed fields that are there.
pub(super) fn pick(a: &Value, keys: &[&str]) -> Map<String, Value> {
    keys.iter().filter_map(|k| a.get(*k).map(|v| (k.to_string(), v.clone()))).collect()
}

// ---- trimming -------------------------------------------------------------------------

/// Long lists cut to `n` items, with `<key>Omitted` saying how many went.
fn cut(v: &mut Value, n: usize) {
    match v {
        Value::Object(o) => {
            let mut omitted = vec![];
            for (k, x) in o.iter_mut() {
                if let Value::Array(a) = x {
                    if a.len() > n {
                        omitted.push((format!("{k}Omitted"), a.len() - n));
                        a.truncate(n);
                    }
                }
                cut(x, n);
            }
            for (k, c) in omitted {
                o.insert(k, json!(c));
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| cut(x, n)),
        _ => {}
    }
}

/// Small enough for an agent to read (about 48 KB of JSON at most).
pub fn trimmed(mut v: Value) -> Value {
    const MAX: usize = 48 * 1024;
    if let Value::Array(a) = &v {
        if v.to_string().len() > MAX {
            v = json!({"items": a.clone()});
        }
    }
    for n in [200, 60, 20, 5, 1] {
        if v.to_string().len() <= MAX {
            break;
        }
        cut(&mut v, n);
    }
    v
}

// ---- the tools ------------------------------------------------------------------------

/// Runs a tool under the connector's rules and logs what happened.
pub async fn call_tool(ctx: &Ctx, name: &str, args: Value) -> Value {
    let kind = specs().iter().find(|s| s.name == name).map(|s| s.kind).unwrap_or(Kind::Read);
    let detail = super::short(&args);
    let r = if kind != Kind::Read && !ctx.changes {
        Err(Fail::Refused("Changes are off. The person can turn on \"Allow changes\" under AI agents in Loner-Strike's Settings; until then only reading works.".into()))
    } else {
        // ("selection: true": what the person has selected in the editor)
        match super::selection_tools::expand(ctx, name, &args).await {
            Ok(a) => run(ctx, name, &a).await,
            Err(e) => Err(e),
        }
    };
    let mut image = None;
    let (outcome, text, is_error) = match r {
        Ok(mut v) => {
            if let Some(data) = v.get("__image").and_then(Value::as_str) {
                image = Some(json!({"type": "image", "data": data, "mimeType": v["mime"]}));
                v = json!({"image": v["mime"]});
            }
            // (never a password, token or key, whichever tool it came from)
            if super::routes::is_source(name, &args) {
                super::routes::redact_source(&mut v);
            } else {
                super::routes::redact(&mut v);
            }
            (Outcome::Done, trimmed(v).to_string(), false)
        }
        Err(Fail::Refused(m)) => (Outcome::Refused, m, true),
        Err(Fail::Error(m)) => (Outcome::Failed, m, true),
    };
    let note = if is_error { text.chars().take(160).collect() } else { String::new() };
    ctx.log.add(name, &detail, outcome, &note);
    let mut content = vec![json!({"type": "text", "text": text})];
    content.extend(image);
    json!({"content": content, "isError": is_error})
}

async fn run(ctx: &Ctx, name: &str, a: &Value) -> Done {
    match name {
        "maps_list" => get(ctx, "/api/tools/maps").await,
        "map_info" => get(ctx, &format!("/api/tools/map/{}/info", map_arg(a)?)).await,
        "map_entities" => {
            let v = get(ctx, &format!("/api/tools/map/{}/entities", map_arg(a)?)).await?;
            let class = s(a, "classname").unwrap_or("");
            let all = v.as_array().cloned().unwrap_or_default();
            let total = all.len();
            let picked: Vec<Value> = all.into_iter().filter(|e| e["classname"].as_str().unwrap_or("").starts_with(class)).collect();
            let matched = picked.len();
            Ok(json!({"total": total, "matched": matched, "entities": picked.into_iter().take(limit(a, 200, 500)).collect::<Vec<_>>()}))
        }
        "map_nav_summary" => {
            let m = map_arg(a)?;
            let v = get(ctx, &format!("/api/tools/map/{m}/nav")).await?;
            let mut out = nav_summary(&v);
            // (hints sit on top of the nav: the brain reads both)
            out["hints"] = super::hints_tools::summary(ctx, &m).await;
            Ok(out)
        }
        "map_nav_areas" => {
            let v = get(ctx, &format!("/api/tools/map/{}/nav", map_arg(a)?)).await?;
            nav_areas(&v, a)
        }
        "map_jump_links" => {
            let v = get(ctx, &format!("/api/tools/map/{}/jumps", map_arg(a)?)).await?;
            Ok(jump_summary(&v, a))
        }
        "map_knowledge" => get(ctx, &format!("/api/tools/map/{}/know", map_arg(a)?)).await,
        "map_probe" => {
            let m = map_arg(a)?;
            let n = |k: &str| a.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).ok_or_else(|| err(format!("{k} must be a number.")));
            get(ctx, &format!("/api/tools/map/{m}/probe?x={}&y={}&z={}&dir=down", n("x")?, n("y")?, n("z")?)).await
        }
        "map_doctor" => get(ctx, &format!("/api/tools/doctor/{}", map_arg(a)?)).await,
        "map_doctor_write_res" => {
            let m = map_arg(a)?;
            let report = get(ctx, &format!("/api/tools/doctor/{m}")).await?;
            if report["res"]["exists"] == true {
                ask(ctx, format!("An AI agent wants to update {m}.res, the list of files players download with the map. A .bak copy is kept. Allow it?")).await?;
            } else {
                ask(ctx, format!("An AI agent wants to write {m}.res, the list of files players download with the map, into your game. Allow it?")).await?;
            }
            post(ctx, &format!("/api/tools/doctor/{m}/res"), json!({})).await
        }
        "map_doctor_copy_files" => {
            let m = map_arg(a)?;
            let files = a.get("files").filter(|f| f.as_array().is_some_and(|l| l.iter().all(Value::is_string))).ok_or_else(|| err("files must be a list of file names."))?;
            ask(ctx, format!("An AI agent wants to copy {} missing file(s) for {m} into your game. Allow it?", files.as_array().map(Vec::len).unwrap_or(0))).await?;
            post(ctx, &format!("/api/tools/doctor/{m}/copy"), json!({"files": files})).await
        }
        "health_options" => get(ctx, &format!("/api/tools/health/options?map={}", map_arg(a)?)).await,
        "health_start" => {
            let m = map_arg(a)?;
            let mut b = pick(a, &["mode", "minutes", "bots", "server"]);
            b.insert("map".into(), json!(m));
            // (5 minutes of play by default, plus about a minute to start and stop the server)
            let mins = a.get("minutes").and_then(Value::as_u64).unwrap_or(5).clamp(1, 15) + 1;
            ask(ctx, format!("An AI agent wants to run a map simulation on {m}: bots play it on a hidden server for about {mins} minutes, which uses a lot of CPU. Allow it?")).await?;
            post(ctx, "/api/tools/health/start", Value::Object(b)).await
        }
        "health_progress" => get(ctx, "/api/tools/health/progress").await,
        "health_cancel" => post(ctx, "/api/tools/health/cancel", json!({})).await,
        "health_reports" => get(ctx, "/api/tools/health/reports").await,
        "health_report" => get(ctx, &format!("/api/tools/health/report/{}", id_arg(a, "id")?)).await,
        "balance_start" => {
            let m = map_arg(a)?;
            let mut b = pick(a, &["mode", "minutes", "bots", "server", "runs", "skills"]);
            b.insert("map".into(), json!(m));
            let runs = a.get("runs").and_then(Value::as_u64).unwrap_or(3).clamp(1, 10);
            let skills = a.get("skills").and_then(Value::as_array).map(|s| s.iter().filter(|k| k.as_u64().is_some_and(|k| k <= 3)).count()).filter(|n| *n > 0).unwrap_or(1) as u64;
            let mins = (a.get("minutes").and_then(Value::as_u64).unwrap_or(5).clamp(1, 15) + 1) * runs * skills;
            ask(ctx, format!("An AI agent wants to run a mode balance test on {m}: bots play it on a hidden server {} time(s), for about {mins} minutes in all, which uses a lot of CPU. Allow it?", runs * skills)).await?;
            post(ctx, "/api/tools/balance/start", Value::Object(b)).await
        }
        "balance_reports" => {
            let mut v = get(ctx, "/api/tools/balance/reports").await?;
            if let Some(list) = v.get_mut("reports").and_then(Value::as_array_mut) {
                if let Some(id) = s(a, "id") {
                    list.retain(|r| r["id"].as_str() == Some(id));
                }
                list.truncate(limit(a, 10, 50));
            }
            Ok(v)
        }

        "editor_state" => {
            let mut v = get(ctx, "/api/tools/editor/doc").await?;
            let n = limit(a, 100, 500);
            for k in ["brushes", "entities"] {
                if let Some(list) = v.get_mut(k).and_then(Value::as_array_mut) {
                    let total = list.len();
                    list.truncate(n);
                    v[format!("{k}Total")] = json!(total);
                }
            }
            // the Hints layer: the saved hints file of the map (the page keeps unsaved hint edits itself)
            if let Some(name) = v["name"].as_str().filter(|m| crate::maps::safe_arg(m)).map(String::from) {
                v["hints"] = super::hints_tools::summary(ctx, &name).await;
            }
            Ok(v)
        }
        "editor_list_entities" => {
            let v = get(ctx, "/api/tools/editor/doc").await?;
            let class = s(a, "classname").unwrap_or("");
            let list: Vec<Value> = v["entities"].as_array().into_iter().flatten().filter(|e| e["classname"].as_str().unwrap_or("").starts_with(class)).cloned().collect();
            Ok(json!({"entities": list}))
        }
        "editor_new" | "editor_open" | "editor_import_map" => {
            // (unsaved changes, or no way to tell: ask; only nothing open at all goes ahead)
            match get(ctx, "/api/tools/editor/doc").await {
                Ok(doc) if doc["state"]["dirty"] == false => {}
                Ok(doc) => {
                    let what = doc["state"]["name"].as_str().unwrap_or("the open map").to_string();
                    ask(ctx, format!("An AI agent wants to close \"{what}\" in the map editor. It has changes that aren't saved, and they'd be lost. Allow it?")).await?;
                }
                Err(Fail::Error(e)) if e.starts_with(EDITOR_EMPTY) => {}
                Err(_) => ask(ctx, "An AI agent wants to close the map open in the map editor. Loner-Strike couldn't tell whether it has unsaved changes, which would be lost. Allow it?".into()).await?,
            }
            let path = match name {
                "editor_new" => "/api/tools/editor/new",
                "editor_open" => "/api/tools/editor/open",
                _ => "/api/tools/editor/import-map",
            };
            post(ctx, path, json!({})).await
        }
        "editor_add_box" => {
            let b = json!({"op": "add_box", "min": vec3_arg(a, "min")?, "max": vec3_arg(a, "max")?, "texture": s(a, "texture").unwrap_or(DEFAULT_TEXTURE)});
            editor_cmd(ctx, b).await
        }
        "editor_add_cylinder" => {
            let mut b = json!({"op": "add_cylinder", "base": vec3_arg(a, "base")?});
            b.as_object_mut().unwrap().extend(pick(a, &["radius", "height", "sides", "texture"]));
            if b.get("sides").is_none() {
                b["sides"] = json!(16);
            }
            if b.get("texture").is_none() {
                b["texture"] = json!(DEFAULT_TEXTURE);
            }
            editor_cmd(ctx, b).await
        }
        "editor_add_entity" => {
            let class = s(a, "classname").filter(|c| !c.is_empty()).ok_or_else(|| err("Say which classname."))?;
            let mut b = json!({"op": "add_entity", "classname": class, "origin": vec3_arg(a, "origin")?});
            if let Some(k) = a.get("keys").filter(|k| k.is_object()) {
                // (the editor takes keys as [[key, value]] pairs)
                let pairs: Vec<Value> = k.as_object().unwrap().iter().map(|(k, v)| json!([k, v.as_str().map(String::from).unwrap_or_else(|| v.to_string())])).collect();
                b["keys"] = json!(pairs);
            }
            editor_cmd(ctx, b).await
        }
        "editor_set_key" => {
            let mut b = json!({"op": "set_key"});
            b.as_object_mut().unwrap().extend(pick(a, &["entity", "key", "value"]));
            editor_cmd(ctx, b).await
        }
        "editor_command" => {
            let op = s(a, "op").filter(|o| EDITOR_OPS.contains(o)).ok_or_else(|| err(format!("op must be one of: {}.", EDITOR_OPS.join(", "))))?;
            let mut b = a.get("args").and_then(Value::as_object).cloned().unwrap_or_default();
            b.insert("op".into(), json!(op));
            editor_cmd(ctx, Value::Object(b)).await
        }
        "editor_undo" => post(ctx, "/api/tools/editor/undo", json!({})).await,
        "editor_redo" => post(ctx, "/api/tools/editor/redo", json!({})).await,
        "editor_checks" => get(ctx, "/api/tools/editor/checks").await,
        "editor_textures" => {
            let v = get(ctx, "/api/tools/editor/textures").await?;
            let q = s(a, "search").unwrap_or("").to_ascii_lowercase();
            let n = limit(a, 200, 500);
            let only_used = a.get("used").and_then(Value::as_bool) == Some(true);
            let used: Vec<String> = v["used"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect();
            let wads: Vec<Value> = v["wads"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|w| {
                    let tex: Vec<Value> = w["textures"].as_array().into_iter().flatten().filter(|t| { let name = t["name"].as_str().unwrap_or("").to_ascii_lowercase(); name.contains(&q) && (!only_used || used.contains(&name)) }).take(n).cloned().collect();
                    json!({"name": w["name"], "found": w["found"], "error": w["error"], "textures": tex})
                })
                .collect();
            Ok(json!({"wads": wads, "noGame": v["noGame"], "used": used}))
        }
        "editor_save" => {
            let save_as = a.get("as").and_then(Value::as_bool).unwrap_or(false);
            let doc = get(ctx, "/api/tools/editor/doc").await?;
            if doc["state"]["saved"] == true && !save_as {
                let what = doc["state"]["name"].as_str().unwrap_or("the project").to_string();
                ask(ctx, format!("An AI agent wants to save the map editor's changes over \"{what}\". Allow it?")).await?;
            }
            post(ctx, "/api/tools/editor/save", json!({"as": save_as})).await
        }
        "editor_export_map" => post(ctx, "/api/tools/editor/export-map", json!({})).await,

        "compile_status" => get(ctx, "/api/tools/compile/status").await,
        "compile_setup" => {
            ask(ctx, "An AI agent wants to download SDHLT, the free map compiler (about 2.9 MB, from its official release). Allow it?".into()).await?;
            post(ctx, "/api/tools/compile/setup", json!({})).await
        }
        "compile_start" => {
            let mut b = pick(a, &["preset", "name", "profile"]);
            if let Some(n) = s(a, "name") {
                if !crate::maps::safe_arg(n) {
                    return Err(err("That isn't a map name."));
                }
            }
            if a.get("install").and_then(Value::as_bool) == Some(true) {
                let doc = get(ctx, "/api/tools/editor/doc").await?;
                let name = s(a, "name").or(doc["state"]["name"].as_str()).unwrap_or("the map").to_string();
                ask(ctx, format!("An AI agent wants to compile the editor's map and put it in your game's maps folder as {name}.bsp. A map already there with that name is backed up first. Allow it?")).await?;
                b.insert("install".into(), json!(true));
            }
            post(ctx, "/api/tools/compile/start", Value::Object(b)).await
        }
        "compile_progress" => {
            let from = a.get("from").and_then(Value::as_u64).unwrap_or(0);
            get(ctx, &format!("/api/tools/compile/progress?from={from}")).await
        }
        "compile_cancel" => post(ctx, "/api/tools/compile/cancel", json!({})).await,
        "playtest" => {
            let m = map_arg(a)?;
            let mode = s(a, "mode").map(String::from);
            if mode.as_deref().is_some_and(|x| !crate::maps::safe_arg(x)) {
                return Err(err("That isn't a mode id."));
            }
            let bots = a.get("bots").and_then(Value::as_u64).map(|n| n.min(31));
            ask(ctx, format!("An AI agent wants to start Counter-Strike on {m}{}{}. If the game is open it's closed first. Allow it?",
                mode.as_deref().map(|x| format!(" in {x}")).unwrap_or_default(), bots.map(|n| format!(" with {n} bots")).unwrap_or_default())).await?;
            let mut b = json!({"map": m, "restart": true});
            if let Some(n) = bots {
                b["bots"] = json!(n);
            }
            if let Some(x) = mode {
                b["mode"] = json!(x);
            }
            post(ctx, "/api/app/launch", b).await
        }
        "nav_open" | "nav_problems" => {
            let v = get(ctx, &format!("/api/tools/navfix/{}", map_arg(a)?)).await?;
            Ok(if name == "nav_open" { nav_session(&v) } else { json!({"problems": v["problems"]}) })
        }
        "nav_add_area" => {
            let mut e = pick(a, &["x", "y", "z", "place", "attr", "snap"]);
            e.insert("op".into(), json!("add"));
            nav_edit(ctx, a, Value::Object(e)).await
        }
        "nav_link" => {
            let mut e = pick(a, &["a", "b", "oneWay"]);
            e.insert("op".into(), json!("link"));
            nav_edit(ctx, a, Value::Object(e)).await
        }
        "nav_unlink" => {
            let mut e = pick(a, &["a", "b", "both"]);
            e.insert("op".into(), json!("unlink"));
            nav_edit(ctx, a, Value::Object(e)).await
        }
        "nav_edit" => {
            let e = a.get("edit").filter(|e| e["op"].is_string()).cloned().ok_or_else(|| err("edit must be an object with an op."))?;
            nav_edit(ctx, a, e).await
        }
        "nav_jump_try" => {
            let m = map_arg(a)?;
            let p = |k: &str| -> Result<[f64; 3], Fail> {
                let v = a.get(k).and_then(Value::as_array).filter(|v| v.len() == 3).ok_or_else(|| err(format!("{k} must be [x, y, z].")))?;
                let n = |i: usize| v[i].as_f64().filter(|x| x.is_finite()).ok_or_else(|| err(format!("{k} must be [x, y, z].")));
                Ok([n(0)?, n(1)?, n(2)?])
            };
            let (t, l) = (p("takeoff")?, p("landing")?);
            get(ctx, &format!("/api/tools/navfix/{m}/jumpfly?tx={}&ty={}&tz={}&lx={}&ly={}&lz={}", t[0], t[1], t[2], l[0], l[1], l[2])).await
        }
        "nav_jump_add" => {
            let mut e = pick(a, &["takeoff", "landing"]);
            e.insert("op".into(), json!("jumpadd"));
            nav_edit(ctx, a, Value::Object(e)).await
        }
        "nav_jump_delete" => {
            let mut e = pick(a, &["from", "to"]);
            e.insert("op".into(), json!("jumpdelete"));
            nav_edit(ctx, a, Value::Object(e)).await
        }
        "nav_find_jumps" => post(ctx, &format!("/api/tools/navfix/{}/findjumps", map_arg(a)?), json!({})).await,
        "nav_undo" | "nav_redo" => {
            let m = map_arg(a)?;
            let v = post(ctx, &format!("/api/tools/navfix/{m}/{}", if name == "nav_undo" { "undo" } else { "redo" }), json!({})).await?;
            Ok(nav_session(&v))
        }
        "nav_save" => {
            let m = map_arg(a)?;
            ask(ctx, format!("An AI agent wants to save its changes to {m}.nav, the bots' map of {m}. The original is kept as {m}.nav.bak the first time. Allow it?")).await?;
            let v = post(ctx, &format!("/api/tools/navfix/{m}/save"), json!({})).await?;
            Ok(nav_session(&v))
        }

        "replay_list" => get(ctx, "/api/tools/recordings").await,
        "replay_summary" => {
            let v = get(ctx, &format!("/api/tools/recording/{}", id_arg(a, "id")?)).await?;
            Ok(replay_summary(&v))
        }

        "servers_list" => {
            let v = get(ctx, "/api/servers").await?;
            let servers: Vec<Value> = v["servers"].as_array().into_iter().flatten().filter(|e| e["host"].is_null() && e["shared"] != true && e["id"].is_string()).map(server_view).collect();
            let game = call(ctx, Method::GET, "/api/state", None, None).await.ok().map(|s| state_view(&s));
            Ok(json!({"servers": servers, "game": game}))
        }
        "server_status" => {
            let t = target_arg(ctx, a).await?;
            let v = call(ctx, Method::GET, "/api/state", t.as_deref(), None).await?;
            Ok(state_view(&v))
        }
        "server_start" => {
            let id = own_server(ctx, a).await?;
            let mut b = json!({});
            if let Some(m) = s(a, "mode") {
                b["mode"] = json!(m);
            }
            post(ctx, &format!("/api/servers/{id}/start"), b).await
        }
        "server_stop" => {
            let id = own_server(ctx, a).await?;
            let name = server_name(ctx, Some(&id)).await;
            match people_on(ctx, Some(&id)).await {
                Some(0) => {}
                Some(n) => ask(ctx, format!("An AI agent wants to stop {name}. {} on it right now. Allow it?", plural(n))).await?,
                None => ask(ctx, format!("An AI agent wants to stop {name}. Loner-Strike couldn't tell who's on it. Allow it?")).await?,
            }
            post(ctx, &format!("/api/servers/{id}/stop"), json!({})).await
        }
        "server_change_map" => {
            let t = target_arg(ctx, a).await?;
            let map = match s(a, "map") {
                Some(_) => Some(map_arg(a)?),
                None => None,
            };
            let mode = s(a, "mode").map(String::from);
            if let Some(m) = &mode {
                if !crate::maps::safe_arg(m) {
                    return Err(err("That isn't a mode id."));
                }
            }
            let (cmd, args) = match (&mode, &map) {
                (Some(mode), Some(map)) => ("gm_mode", vec![mode.clone(), map.clone()]),
                (Some(mode), None) => ("gm_mode", vec![mode.clone()]),
                (None, Some(map)) => ("gm_map", vec![map.clone()]),
                (None, None) => return Err(err("Say a map, a mode or both.")),
            };
            let people = people_on(ctx, t.as_deref()).await;
            if people != Some(0) {
                let where_ = server_name(ctx, t.as_deref()).await;
                let to = [mode.as_deref().map(|m| format!("mode {m}")), map.as_deref().map(|m| format!("map {m}"))].into_iter().flatten().collect::<Vec<_>>().join(", ");
                let who = people.map(|n| format!("{} playing.", plural(n))).unwrap_or_else(|| "Loner-Strike couldn't tell who's playing.".into());
                ask(ctx, format!("An AI agent wants to change {where_} to {to}. {who} Allow it?")).await?;
            }
            call(ctx, Method::POST, "/api/cmd", t.as_deref(), Some(json!({"cmd": cmd, "args": args}))).await
        }
        "server_set_bots" => {
            let t = target_arg(ctx, a).await?;
            let n = a.get("count").and_then(Value::as_u64).filter(|n| *n <= 31).ok_or_else(|| err("count must be 0 to 31."))?;
            call(ctx, Method::POST, "/api/cmd", t.as_deref(), Some(json!({"cmd": "gm_bots", "args": ["count", n.to_string()]}))).await
        }
        _ => match super::more::run(ctx, name, a).await {
            Some(r) => r,
            None => match super::debug::run(ctx, name, a).await {
                Some(r) => r,
                None => match super::editor_tools::run(ctx, name, a).await {
                    Some(r) => r,
                    None => match super::studio_tools::run(ctx, name, a).await {
                        Some(r) => r,
                        None => match super::selection_tools::run(ctx, name, a).await {
                            Some(r) => r,
                            None => match super::server_tools::run(ctx, name, a).await {
                                Some(r) => r,
                                None => match super::hints_tools::run(ctx, name, a).await {
                                    Some(r) => r,
                                    None => match super::settings_tools::run(ctx, name, a).await {
                                        Some(r) => r,
                                        None => match super::weapon_tools::run(ctx, name, a).await {
                                            Some(r) => r,
                                            None => match super::class_tools::run(ctx, name, a).await {
                                                Some(r) => r,
                                                None => match super::tactics_tools::run(ctx, name, a).await {
                                                    Some(r) => r,
                                                    None => match super::practice_tools::run(ctx, name, a).await {
                                                        Some(r) => r,
                                                        None => match super::coach_tools::run(ctx, name, a).await {
                                                            Some(r) => r,
                                                            None => match super::ramp_tools::run(ctx, name, a).await {
                                                                Some(r) => r,
                                                                // 2.0 (editor parity): decals, sky, texture lights, paths, compile profiles
                                                                None => match super::parity_tools::run(ctx, name, a).await {
                                                                    Some(r) => r,
                                                                    // 2.0 (editor extras): triangulate, backgrounds, portals, export
                                                                    None => match super::extras_tools::run(ctx, name, a).await {
                                                                        Some(r) => r,
                                                                        None => Err(err(format!("Unknown tool: {name}"))),
                                                                    },
                                                                },
                                                            },
                                                        },
                                                    },
                                                },
                                            },
                                        },
                                    },
                                },
                            },
                        },
                    },
                },
            },
        },
    }
}

pub(super) fn plural(n: usize) -> String {
    if n == 1 {
        "1 person is".into()
    } else {
        format!("{n} people are")
    }
}

pub(super) async fn editor_cmd(ctx: &Ctx, body: Value) -> Done {
    post(ctx, "/api/tools/editor/cmd", body).await
}

async fn nav_edit(ctx: &Ctx, a: &Value, edit: Value) -> Done {
    let m = map_arg(a)?;
    let v = post(ctx, &format!("/api/tools/navfix/{m}/edit"), edit).await?;
    Ok(nav_session(&v))
}

/// The Jumps layer's answer in a few numbers, with the links (risky only if asked, up to limit).
fn jump_summary(v: &Value, a: &Value) -> Value {
    if v["found"] != json!(true) {
        return json!({"found": false, "hasNav": v["hasNav"]});
    }
    let all = v["links"].as_array().cloned().unwrap_or_default();
    let mut kinds = Map::new();
    for l in &all {
        let k = l["kind"].as_u64().unwrap_or(0).to_string();
        let n = kinds.get(&k).and_then(Value::as_u64).unwrap_or(0) + 1;
        kinds.insert(k, json!(n));
    }
    let risky = all.iter().filter(|l| l["risky"] == json!(true)).count();
    let only_risky = a.get("risky_only").and_then(Value::as_bool).unwrap_or(false);
    let picked: Vec<Value> = all.iter().filter(|l| !only_risky || l["risky"] == json!(true)).take(limit(a, 50, 1024)).cloned().collect();
    let mut out = Map::new();
    for k in ["file", "folder", "source", "badLines", "extra", "noArea", "offArea", "walkable", "hasNav", "navMatches", "checked", "deadlyDrop"] {
        out.insert(k.into(), v[k].clone());
    }
    out.insert("found".into(), json!(true));
    out.insert("count".into(), json!(all.len()));
    out.insert("byKind".into(), Value::Object(kinds));
    out.insert("risky".into(), json!(risky));
    out.insert("shown".into(), json!(picked.len()));
    out.insert("links".into(), json!(picked));
    Value::Object(out)
}

/// The nav fixer's whole-state answer, without the whole nav.
fn nav_session(v: &Value) -> Value {
    let mut out = Map::new();
    for (k, x) in v.as_object().into_iter().flatten() {
        if k != "nav" && k != "reach" {
            out.insert(k.clone(), x.clone());
        }
    }
    let areas = v["nav"]["areas"].as_array().map(Vec::len).unwrap_or(0);
    out.insert("areas".into(), json!(areas));
    // (the jump links in a few numbers: map_jump_links lists them)
    if let Some(j) = v.get("jumps").filter(|j| j.is_object()) {
        let links = j["links"].as_array().map(Vec::len).unwrap_or(0);
        out.insert("jumps".into(), json!({"links": links, "file": j["file"], "edited": j["edited"], "byHand": j["byHand"], "lastFind": j["lastFind"], "noArea": j["noArea"], "offArea": j["offArea"], "walkable": j["walkable"]}));
    }
    if let Some(r) = v["reach"].as_array() {
        let count = |n: i64| r.iter().filter(|x| x.as_i64() == Some(n)).count();
        out.insert("unreachable".into(), json!(count(1)));
        out.insert("traps".into(), json!(count(2)));
    }
    Value::Object(out)
}

fn place_name(nav: &Value, p: &Value) -> Value {
    match p.as_u64() {
        Some(0) | None => Value::Null,
        Some(i) => nav["places"].get(i as usize - 1).cloned().unwrap_or(Value::Null),
    }
}

fn nav_summary(v: &Value) -> Value {
    let areas = v["areas"].as_array().cloned().unwrap_or_default();
    let mut places: std::collections::BTreeMap<String, usize> = Default::default();
    let mut unnamed = 0;
    let (mut crouch, mut jump, mut hiding) = (0, 0, 0);
    for a in &areas {
        match place_name(v, &a["place"]).as_str() {
            Some(p) => *places.entry(p.to_string()).or_default() += 1,
            None => unnamed += 1,
        }
        let attr = a["attr"].as_u64().unwrap_or(0);
        crouch += (attr & 1 != 0) as usize;
        jump += (attr & 2 != 0) as usize;
        hiding += a["hiding"].as_array().map(Vec::len).unwrap_or(0);
    }
    let ladders = v["ladders"].as_array().cloned().unwrap_or_default();
    json!({
        "version": v["version"], "matchesMap": v["matchesMap"], "areas": areas.len(),
        "places": places, "unnamedAreas": unnamed, "crouchAreas": crouch, "jumpAreas": jump, "hidingSpots": hiding,
        "ladders": ladders.len(), "danglingLadders": ladders.iter().filter(|l| l["dangling"] == true).count(),
        "oneWayLinks": v["oneWay"], "danglingLinks": v["danglingLinks"],
    })
}

fn nav_areas(v: &Value, a: &Value) -> Done {
    let ids: Option<Vec<u64>> = a.get("ids").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_u64).collect());
    let place = s(a, "place");
    let near = match a.get("near") {
        Some(_) => Some(vec3_arg(a, "near")?),
        None => None,
    };
    let radius = a.get("radius").and_then(Value::as_f64).unwrap_or(512.0);
    let n = limit(a, 100, 300);
    let mut out = vec![];
    for x in v["areas"].as_array().into_iter().flatten() {
        if ids.as_ref().is_some_and(|ids| !x["id"].as_u64().is_some_and(|i| ids.contains(&i))) {
            continue;
        }
        let pname = place_name(v, &x["place"]);
        if place.is_some_and(|p| pname.as_str() != Some(p)) {
            continue;
        }
        if let Some(p) = &near {
            let f = |v: &Value, i: usize| v.get(i).and_then(Value::as_f64).unwrap_or(0.0);
            let (cx, cy) = ((f(&x["nw"], 0) + f(&x["se"], 0)) / 2.0, (f(&x["nw"], 1) + f(&x["se"], 1)) / 2.0);
            let cz = (f(&x["nw"], 2) + f(&x["se"], 2)) / 2.0;
            let d = ((cx - f(p, 0)).powi(2) + (cy - f(p, 1)).powi(2) + (cz - f(p, 2)).powi(2)).sqrt();
            if d > radius {
                continue;
            }
        }
        out.push(json!({"id": x["id"], "nw": x["nw"], "se": x["se"], "neZ": x["neZ"], "swZ": x["swZ"], "attr": x["attr"],
            "place": pname, "links": {"n": x["conns"][0], "e": x["conns"][1], "s": x["conns"][2], "w": x["conns"][3]},
            "hidingSpots": x["hiding"].as_array().map(Vec::len)}));
    }
    let matched = out.len();
    out.truncate(n);
    Ok(json!({"matched": matched, "areas": out}))
}

fn replay_summary(v: &Value) -> Value {
    let players = v["players"].as_array().cloned().unwrap_or_default();
    let name = |id: &Value| players.iter().find(|p| p["id"] == *id).and_then(|p| p["name"].as_str()).unwrap_or("?").to_string();
    let kills = v["kills"].as_array().cloned().unwrap_or_default();
    let world = kills.iter().filter(|k| k["killer"] == k["victim"] || k["cause"] != "weapon").count();
    let headshots = kills.iter().filter(|k| k["headshot"] == true).count();
    let mut weapons: std::collections::BTreeMap<String, usize> = Default::default();
    for k in &kills {
        if let Some(w) = k["weapon"].as_str().filter(|w| !w.is_empty()) {
            *weapons.entry(w.to_string()).or_default() += 1;
        }
    }
    let falls: Vec<Value> = kills
        .iter()
        .filter(|k| !k["fall"].is_null())
        .map(|k| json!({"t": k["t"], "who": name(&k["victim"]), "from": k["fall"]["from"], "drop": k["fall"]["drop"], "speed": k["fall"]["speed"], "at": k["at"]}))
        .collect();
    let stuck: Vec<Value> = v["stuck"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|st| json!({"who": name(&st["id"]), "from": st["from"], "seconds": st["to"].as_f64().zip(st["from"].as_f64()).map(|(b, a)| ((b - a) * 10.0).round() / 10.0), "at": st["at"]}))
        .collect();
    json!({
        "id": v["id"], "map": v["map"], "file": v["file"], "hasTrace": v["hasTrace"],
        "start": v["start"], "end": v["end"], "seconds": v["seconds"],
        "players": players.iter().map(|p| json!({"id": p["id"], "name": p["name"], "bot": p["bot"], "team": p["team"]})).collect::<Vec<_>>(),
        "rounds": v["rounds"].as_array().map(Vec::len),
        "kills": {"total": kills.len(), "headshots": headshots, "toTheWorld": world, "byWeapon": weapons},
        "falls": falls, "stuck": stuck,
    })
}

/// A server as the list shows it, without its password or folder.
fn server_view(e: &Value) -> Value {
    json!({"id": e["id"], "name": e["name"], "game": e["game"], "state": e["state"], "map": e["map"], "port": e["port"],
           "maxplayers": e["maxplayers"], "ready": e["ready"], "uptime": e["uptime"], "error": e["error"]})
}

/// A game's state in brief: map, mode and who's on.
fn state_view(v: &Value) -> Value {
    if v["online"] != true {
        return json!({"online": false, "reason": v["reason"]});
    }
    let players = v["players"].as_array().cloned().unwrap_or_default();
    let bots = players.iter().filter(|p| p["bot"].as_i64() == Some(1)).count();
    let mode = v["modes"].as_array().into_iter().flatten().find(|m| m["active"] == true || m["current"] == true).cloned();
    json!({"online": true, "map": v["map"], "mode": mode.as_ref().map(|m| m["id"].clone()).or_else(|| v.get("mode").cloned()),
           "people": players.len() - bots, "bots": bots,
           "players": players.iter().map(|p| json!({"name": p["name"], "bot": p["bot"].as_i64() == Some(1), "team": p["team"], "frags": p["frags"]})).collect::<Vec<_>>()})
}

/// People (not bots) on a game right now; None when that can't be told (the game didn't
/// answer, or answered without a player list), which callers treat as "maybe someone".
pub(super) async fn people_on(ctx: &Ctx, target: Option<&str>) -> Option<usize> {
    match call(ctx, Method::GET, "/api/state", target, None).await {
        Ok(v) if v["online"] == true => v["players"].as_array().map(|l| l.iter().filter(|p| p["bot"].as_i64() != Some(1)).count()),
        _ => None,
    }
}

/// What a question calls a server ("the server "Friday night""), or the game they host from Play.
pub(super) async fn server_name(ctx: &Ctx, id: Option<&str>) -> String {
    let Some(id) = id.filter(|id| *id != "local" && !id.starts_with("local:")) else { return "your game".into() };
    let name = get(ctx, "/api/servers").await.ok().and_then(|v| v["servers"].as_array()?.iter().find(|e| e["id"] == id)?["name"].as_str().map(String::from));
    format!("the server {}", super::prompt::quoted(name.as_deref().unwrap_or(id)))
}

/// Servers as a question names them: each once, "and N more" past the first 20.
pub(super) async fn server_names(ctx: &Ctx, ids: &[&str]) -> String {
    let (ids, more) = super::prompt::once(ids.iter().copied());
    let mut out = vec![];
    for id in &ids {
        out.push(server_name(ctx, Some(id.as_str())).await);
    }
    super::prompt::with_more(out, more)
}

/// What a send of `kind` ("weapons", "classes") does to the servers' mode lists: the question's words,
/// and the plans the send must still find so.
pub(super) async fn send_plan(ctx: &Ctx, kind: &str, servers: &[&str], add: &[&str], remove: &[&str], modes: bool) -> (Vec<String>, Value) {
    let q = json!({"servers": servers, "add": add, "remove": remove, "modes": modes}).to_string();
    let seen = get(ctx, &format!("/api/tools/{kind}/send-preview?q={}", super::debug::enc(&q))).await.unwrap_or_default();
    (super::prompt::mode_changes(&seen, servers, add, modes), super::prompt::mode_plans(&seen, servers))
}

/// A server id that is one of the player's own on this computer.
pub(super) async fn own_server(ctx: &Ctx, a: &Value) -> Result<String, Fail> {
    let id = id_arg(a, "server")?;
    let v = get(ctx, "/api/servers").await?;
    let ok = v["servers"].as_array().into_iter().flatten().any(|e| e["id"] == id.as_str() && e["host"].is_null() && e["shared"] != true);
    if ok {
        Ok(id)
    } else {
        Err(err("That isn't one of your servers on this computer (servers_list has them)."))
    }
}

/// "game" (the hosted game: no target) or one of the player's own servers.
pub(super) async fn target_arg(ctx: &Ctx, a: &Value) -> Result<Option<String>, Fail> {
    match s(a, "server") {
        Some("game") | Some("local") => Ok(None),
        _ => own_server(ctx, a).await.map(Some),
    }
}

// ---- resources ------------------------------------------------------------------------

pub enum ResourceError {
    Unknown,
    Failed(String),
}

pub fn resource_list() -> Vec<Value> {
    let docs = super::debug::DOCS.iter().map(|(n, what, _)| json!({"uri": format!("loner://docs/{n}"), "name": format!("doc-{n}"), "title": what, "mimeType": if *n == "studio-nodes" { "application/json" } else { "text/markdown" }}));
    vec![
        json!({"uri": "loner://maps", "name": "maps", "title": "Maps", "description": "The game's maps with nav, knowledge and missing files.", "mimeType": "application/json"}),
        json!({"uri": "loner://editor/doc", "name": "editor-doc", "title": "Map editor: open map", "description": "The map open in the map editor.", "mimeType": "application/json"}),
        json!({"uri": "loner://health/reports", "name": "health-reports", "title": "Map simulation reports", "description": "Earlier map simulations.", "mimeType": "application/json"}),
    ]
    .into_iter()
    .chain(docs)
    .collect()
}

pub fn resource_templates() -> Vec<Value> {
    vec![
        json!({"uriTemplate": "loner://map/{map}/info", "name": "map-info", "title": "Map info", "description": "One map's facts.", "mimeType": "application/json"}),
        json!({"uriTemplate": "loner://map/{map}/doctor", "name": "map-doctor", "title": "Map doctor report", "description": "The map doctor's report for a map.", "mimeType": "application/json"}),
        json!({"uriTemplate": "loner://map/{map}/nav", "name": "map-nav", "title": "Nav summary", "description": "The map's bot navigation in brief.", "mimeType": "application/json"}),
        json!({"uriTemplate": "loner://map/{map}/jumps", "name": "map-jumps", "title": "Jump links", "description": "The map's jump links (.jmp) in brief, with the first links.", "mimeType": "application/json"}),
        json!({"uriTemplate": "loner://health/{id}", "name": "health-report", "title": "Map simulation report", "description": "One map simulation report.", "mimeType": "application/json"}),
    ]
}

/// Reads a resource as text (read-only, logged like a tool).
pub async fn read_resource(ctx: &Ctx, uri: &str) -> Result<String, ResourceError> {
    let parts: Vec<&str> = uri.strip_prefix("loner://").ok_or(ResourceError::Unknown)?.split('/').collect();
    if let ["docs", name] = parts.as_slice() {
        let v = super::debug::doc_page(name, 0).ok_or(ResourceError::Unknown)?;
        ctx.log.add("read", uri, Outcome::Done, "");
        let mut text = v["text"].as_str().unwrap_or("").to_string();
        if let Some(next) = v["next"].as_u64() {
            text.push_str(&format!("\n\n[... continues: docs_read with doc \"{name}\" and offset {next}]"));
        }
        return Ok(text);
    }
    let (tool, args) = match parts.as_slice() {
        ["maps"] => ("maps_list", json!({})),
        ["editor", "doc"] => ("editor_state", json!({})),
        ["health", "reports"] => ("health_reports", json!({})),
        ["health", id] => ("health_report", json!({"id": id})),
        ["map", m, "info"] => ("map_info", json!({"map": m})),
        ["map", m, "doctor"] => ("map_doctor", json!({"map": m})),
        ["map", m, "nav"] => ("map_nav_summary", json!({"map": m})),
        ["map", m, "jumps"] => ("map_jump_links", json!({"map": m})),
        _ => return Err(ResourceError::Unknown),
    };
    let r = run(ctx, tool, &args).await;
    let (outcome, note) = match &r {
        Ok(_) => (Outcome::Done, String::new()),
        Err(Fail::Refused(m)) | Err(Fail::Error(m)) => (Outcome::Failed, m.chars().take(160).collect()),
    };
    ctx.log.add("read", uri, outcome, &note);
    match r {
        Ok(v) => Ok(trimmed(v).to_string()),
        Err(Fail::Refused(m)) | Err(Fail::Error(m)) => Err(ResourceError::Failed(m)),
    }
}

// ---- prompts --------------------------------------------------------------------------

pub fn prompt_list() -> Vec<Value> {
    vec![
        json!({"name": "make_small_arena", "title": "Make a small arena",
               "description": "Builds a small enclosed arena in the map editor with spawns for both teams, checks it and exports a .map.",
               "arguments": [{"name": "size", "description": "Floor size in units (default 1024)", "required": false},
                             {"name": "theme", "description": "A look to aim for, e.g. desert, office", "required": false}]}),
        json!({"name": "debug_bots_on_map", "title": "Debug my bots on this map",
               "description": "Finds out why bots misbehave on a map: map simulation, recordings, the brain's trace and the console, then explains and suggests fixes.",
               "arguments": [{"name": "map", "description": "Map name", "required": true}, {"name": "problem", "description": "What you see, e.g. they fall off the beams", "required": false}]}),
        json!({"name": "make_game_mode", "title": "Make a game mode",
               "description": "Builds a game mode in the Game Mode Studio from a description, checks it, compiles it and offers a playtest with the debugger.",
               "arguments": [{"name": "idea", "description": "What the mode is", "required": true}]}),
        json!({"name": "fix_map_nav", "title": "Fix this map's nav",
               "description": "Uses the nav fixer to find and fix where bots can't get, then saves (asking you) and rebuilds bot knowledge.",
               "arguments": [{"name": "map", "description": "Map name", "required": true}]}),
        json!({"name": "check_map_for_bots", "title": "Check this map for bots",
               "description": "Looks at a map's nav, knowledge and files, lists what stops bots playing it well, and suggests fixes.",
               "arguments": [{"name": "map", "description": "Map name, e.g. de_dust2", "required": true}]}),
    ]
}

pub fn get_prompt(name: &str, args: &Map<String, Value>) -> Option<Value> {
    let arg = |k: &str| args.get(k).and_then(Value::as_str).filter(|v| !v.trim().is_empty()).map(|v| v.trim().to_string());
    let (description, text) = match name {
        "make_small_arena" => {
            let size = arg("size").and_then(|s| s.parse::<u32>().ok()).filter(|s| (256..=4096).contains(s)).unwrap_or(1024);
            let theme = arg("theme").map(|t| format!(" Aim for a {t} look when you pick textures (editor_textures lists them).")).unwrap_or_default();
            ("Make a small arena", format!(
                "Using Loner-Strike's map editor tools, make a small arena about {size} by {size} units.{theme}\n\
                 1. editor_new for a fresh map (it already has a sky room, 2 CT and 2 T spawns and a sun), or editor_state to see what's open.\n\
                 2. Add a floor, four walls about 256 units high and a few boxes for cover with editor_add_box (GoldSrc units, Z up; keep brushes on a 16-unit grid).\n\
                 3. Put the spawns at opposite ends with editor_command transform or editor_add_entity (info_player_start for CT, info_player_deathmatch for T), at least 64 units apart and 1 unit above the floor.\n\
                 4. Run editor_checks and fix every problem it lists.\n\
                 5. Tell me what you made, then editor_export_map so I can pick where to save the .map."
            ))
        }
        "debug_bots_on_map" => {
            let map = arg("map").filter(|m| crate::maps::safe_arg(m))?;
            let problem = arg("problem").map(|p| format!(" What I see: {p}.")).unwrap_or_default();
            ("Debug bots on a map", format!(
                "Find out why bots play {map} badly and what to do about it.{problem}\n\
                 1. Read docs_read mcp (the debugging walkthrough) if you haven't.\n\
                 2. Look at what's known: map_doctor, map_nav_summary, nav_reach, map_knowledge for {map}; health_reports for an earlier check.\n\
                 3. If there's no recent report, health_start {map} (a few minutes, a hidden server; poll health_progress), then health_report.\n\
                 4. For a spot in the report, replay_list then replay_summary and replay_trace (bot, from/to around the time) to see what the brain was doing (task, why, goal).\n\
                 5. If the game or a server is running {map}: console_log with errors, brain_settings, and (with my OK) brain_trace on, ls_mark notes, brain_trace_read; bot_ls_surf 2 + console_log prefixes LSSURF for surf maps.\n\
                 6. Tell me, worst first, what goes wrong and why, and the fix for each (nav edits, components, settings). Ask before changing anything."
            ))
        }
        "make_game_mode" => {
            let idea = arg("idea")?;
            let idea: String = idea.chars().take(500).collect();
            ("Make a game mode", format!(
                "Make a Counter-Strike game mode with the Game Mode Studio: {idea}\n\
                 1. Read docs_read studio-nodes (what graphs are built from) and look at studio_graphs for examples (studio_graph_read).\n\
                 2. Build the graph JSON, then studio_validate and fix every problem.\n\
                 3. Save it with studio_graph_save, check studio_code to see the plugin it makes.\n\
                 4. studio_compile, then offer a studio_playtest (it starts the game, so I'll be asked) and use studio_debug_events / studio_debug to check it works.\n\
                 Components (docs_read components) can add capture points, doors and the like to maps."
            ))
        }
        "fix_map_nav" => {
            let map = arg("map").filter(|m| crate::maps::safe_arg(m))?;
            ("Fix a map's nav", format!(
                "Fix the bots' nav for {map} with the nav fixer.\n\
                 1. nav_open and nav_problems {map}; nav_reach for unreachable areas, traps and fall-in areas.\n\
                 2. For each problem: use its one-click fix with nav_edit if it has one, else nav_add_area / nav_link (oneWay for drops) with map_probe for floor heights.\n\
                 3. Check nav_problems again until only real ones are left; explain any you leave.\n\
                 4. nav_save (I'll be asked), then app_call POST /api/tools/navfix/{map}/rebuild to rebuild the bots' knowledge."
            ))
        }
        "check_map_for_bots" => {
            let map = arg("map")?;
            if !crate::maps::safe_arg(&map) {
                return None;
            }
            ("Check a map for bots", format!(
                "Check the map {map} for bots with Loner-Strike's tools.\n\
                 1. map_doctor {map}: missing files, the .res list, whether it has a nav and if the nav fits the map.\n\
                 2. map_nav_summary and nav_problems {map}: unreachable areas, traps, broken links, ladders with no end, unnamed places.\n\
                 3. map_knowledge {map}: has the bot brain learned the map, and does its knowledge fit the nav.\n\
                 4. health_reports: if there's a map simulation report for {map}, read it with health_report (falls, stuck spots, deaths to the map, fights, places nobody went).\n\
                 Then give me a short list, worst first, of what stops bots playing {map} well and what to do about each. \
                 Don't change anything yet; ask me before using any tool that changes files."
            ))
        }
        _ => return None,
    };
    Some(json!({"description": description, "messages": [{"role": "user", "content": {"type": "text", "text": text}}]}))
}
