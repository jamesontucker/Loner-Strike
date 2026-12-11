// The studio/tools walkthrough's answers (walk-studio.spec.ts): the Tools routes a first-time creator's
// pages ask for, faked in three states: "normal" (a few things made), "empty" (first run: nothing
// made yet) and "error" (the app's side answers 500). Shapes follow the Rust routes (tools/*.rs).

import type { Page } from "@playwright/test";
import { ai, bv, MODES, voice } from "./app-fakes";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

type Kind = "normal" | "empty" | "error";

const creature = (name: string, display: string, o: Record<string, unknown> = {}) => ({
  name, base: "", display, category: "infected", hp: 100, speed: 230, walk_speed: 80, aggression: 1, detect_radius: 1200, detect_fov: 160, hearing: 1, attack: "melee", damage: 20, attack_range: 64, attack_rate: 1, attack_delay: 0.4, spread: 3, flee_hp: 0,
  behaviour: "wander", radius: 400, target: "nearest", hates: "all", respawn: 0, corpse_time: 8, moves: true, friendly: false, flee_home: true, frags: 1, money: 0, model: "models/zombie.mdl models/hostage.mdl", skin: 0, body: 0, scale: 1,
  hull_min: [-16, -16, 0], hull_max: [16, 16, 72], glow: [0, 0, 0], fallback_glow: [40, 140, 20], blood: "red", anim: ["", "", "", "", "", ""], snd: ["zombie/zo_idle1.wav", "", "", "", "", "", ""], enrage_below: 0, enrage_speed: 1.35, enrage_damage: 1.3, enrage_anim: 1.25,
  tier2_skin: -1, tier2_body: -1, tier2_hp: 1, tier3_skin: -1, tier3_body: -1, tier3_hp: 1, drops: "", resist: "", ...o,
});
const BUILTIN = [
  creature("zombie", "Zombie"),
  creature("runner", "Runner", { hp: 60, speed: 300, behaviour: "chase", blood: "yellow", model: "models/houndeye.mdl" }),
  creature("brute", "Brute", { hp: 450, speed: 170, damage: 40, category: "alien", frags: 3, enrage_below: 0.4, model: "models/agrunt.mdl" }),
  creature("spitter", "Spitter", { hp: 80, category: "alien", attack: "ranged", attack_range: 900, model: "models/bullsquid.mdl" }),
  creature("hound", "Hound", { category: "wildlife", model: "models/houndeye.mdl" }),
];
const RANGES: [string, number, number][] = [["hp", 1, 100000], ["speed", 0, 2000], ["walk_speed", 0, 2000], ["aggression", 0, 1], ["detect_radius", 0, 8192], ["detect_fov", 10, 360], ["hearing", 0, 10], ["damage", 0, 10000], ["attack_range", 16, 8192], ["attack_rate", 0.1, 20], ["attack_delay", 0, 3], ["spread", 0, 45], ["flee_hp", 0, 1], ["radius", 32, 8192], ["respawn", 0, 3600], ["corpse_time", 0, 120], ["frags", -100, 100], ["money", -16000, 16000], ["skin", 0, 255], ["body", 0, 255], ["scale", 0.1, 4], ["enrage_below", 0, 0.95], ["enrage_speed", 1, 3], ["enrage_damage", 1, 5], ["enrage_anim", 1, 3], ["tier2_skin", -1, 255], ["tier3_skin", -1, 255], ["tier2_body", -1, 255], ["tier3_body", -1, 255], ["tier2_hp", 0.1, 20], ["tier3_hp", 0.1, 20]];
const creatureStatus = (mine: boolean) => ({
  game: "Counter-Strike 1.6", file: "addons/amxmodx/configs/gamemodes/creatures.ini", exists: mine,
  types: [
    ...BUILTIN.map((t) => ({ ...t, builtin: true, inFile: false, set: [], skipped: false, summary: `${t.hp} health, ${t.speed} speed, ${t.attack} ${t.damage}` })),
    ...(mine ? [{ ...creature("swamp_thing_with_a_really_long_name", "The Swamp Thing That Ate Downtown Dust", { base: "brute", hp: 900 }), builtin: false, inFile: true, set: ["base", "hp", "display"], skipped: false, summary: "900 health, like Brute" }] : []),
  ],
  templates: BUILTIN, problems: [], installed: [],
  limits: { ranges: RANGES.map(([key, min, max]) => ({ key, min, max })), categories: ["infected", "alien", "wildlife", "mechanical", "boss", "special"], behaviours: ["idle", "wander", "patrol", "guard", "chase", "flee"], attacks: ["none", "melee", "ranged"], targets: ["nearest", "weakest", "attacker", "random"], maxTypes: 64, maxDisplay: 31, maxName: 31 },
  placed: [],
});

const now = 1765400000;
const folder = (id: string, label: string, path: string, files: [string, boolean][]) => ({ id, label, path, files: files.map(([name, readOnly], i) => ({ name, size: 1200 + i * 300, modified: now - i * 3600, readOnly })) });
const pluginOverview = (mine: boolean) => ({
  game: "cstrike", compiler: true, compilerProblem: null, running: false, trying: [],
  folders: [
    folder("mine", "My plugins", "/fake/cstrike/addons/amxmodx/scripting/mine", mine ? [["welcome_message.sma", false], ["round_timer_with_a_rather_long_file_name.sma", false]] : []),
    folder("game", "Game's plugins", "/fake/cstrike/addons/amxmodx/scripting", [["admin.sma", true], ["adminchat.sma", true], ["mapchooser.sma", true]]),
    folder("include", "Includes", "/fake/cstrike/addons/amxmodx/scripting/include", [["amxmodx.inc", true], ["cstrike.inc", true]]),
  ],
});
const WORDS = { includes: ["amxmodx", "amxmisc", "cstrike", "fakemeta"], files: 4, symbols: [{ name: "client_print", kind: "native", detail: "client_print(index, type, const message[], any:...)", params: [], doc: "Prints a message to a player's screen or console.", file: "amxmodx.inc", line: 300 }] };
const demos = (some: boolean) => ({
  places: [{ at: "game:cstrike", label: "Counter-Strike", folder: "/fake/cstrike" }],
  gameOpen: false,
  demos: some
    ? [
        { at: "game:cstrike", where: "Counter-Strike", game: "cstrike", hltv: false, name: "ace_on_dust2.dem", size: 4.2e6, modified: now - 7200, playable: true, map: "de_dust2", seconds: 312, protocol: 48 },
        { at: "game:cstrike", where: "Counter-Strike", game: "cstrike", hltv: false, name: "my clutch (final) round 30 vs the regulars.dem", size: 9.1e6, modified: now - 86400, playable: false, safeName: "my_clutch_final_round_30.dem", map: "de_inferno", seconds: 1840, protocol: 48 },
        { at: "game:cstrike", where: "Counter-Strike", game: "cstrike", hltv: false, name: "broken.dem", size: 1.1e5, modified: now - 3 * 86400, playable: true, problem: "Cut short: it stops 40 seconds in." },
      ]
    : [],
});
const recordings = (some: boolean) => ({
  folders: ["/fake/recordings"],
  recordings: some
    ? [
        { id: "a", file: "health-1_de_dust2_1.csv", map: "de_dust2", when: now - 4000, size: 100, hasTrace: true, seconds: 300, bots: 10, players: 10, kills: 31, rounds: 3, source: "Map simulator, Classic, 10 bots, 5 min" },
        { id: "b", file: "demo-TopFrag_de_inferno_1.csv", map: "de_inferno", when: now - 90000, size: 100, hasTrace: false, seconds: 1595, bots: 0, players: 1, kills: 0, rounds: 0, source: "Demo TopFrag" },
      ]
    : [],
});
const graphs = (some: boolean) => ({
  graphs: some
    ? [
        { id: "my_first_mode", name: "My first mode", description: "Knife only, low gravity.", nodes: 12, modified: now - 3600, installed: true },
        { id: "zombie_night_v2", name: "Zombie night v2 with an extra long name that keeps going", description: "Survive five waves; the last one has a boss that keeps on coming back.", nodes: 64, modified: now - 86400, installed: false },
      ]
    : [],
});
// ---- the map editor: "my_first_map", a room of five boxes and four spawns, its shapes as an LSMB bundle
type V3 = [number, number, number];
const BOXES: [V3, V3, string][] = [[[-512, -512, -16], [512, 512, 0], "DUST_FLOOR1"], [[-528, -512, 0], [-512, 512, 256], "DUSTWALL01"], [[512, -512, 0], [528, 512, 256], "DUSTWALL01"], [[-512, -528, 0], [512, -512, 256], "DUSTWALL01"], [[-512, 512, 0], [512, 528, 256], "DUSTWALL01"], [[-64, -64, 0], [64, 64, 128], "CRATE01"]];
const ENTS: [string, V3][] = [["info_player_start", [-300, -300, 36]], ["info_player_start", [-300, -200, 36]], ["info_player_deathmatch", [300, 300, 36]], ["info_player_deathmatch", [300, 200, 36]], ["light", [0, 0, 220]]];
const stats0 = { brushes: 0, faces: 0, entities: 0, point_entities: 0, brush_entities: 0, textures: 0 };
const stats1 = { brushes: BOXES.length, faces: BOXES.length * 6, entities: ENTS.length, point_entities: ENTS.length, brush_entities: 0, textures: 3 };
const doc = {
  docId: 1, revision: 3, name: "my_first_map", saved: true, dirty: false, undo: "Add box", redo: null, world: { wads: ["cs_dust.wad"], keys: [["classname", "worldspawn"], ["wad", "cs_dust.wad"]] },
  editor: { fgd: null, visSets: [], cordon: { boxes: [], on: false, seal: "sky", keepLights: false } },
  brushes: BOXES.map(([min, max], i) => ({ id: i + 1, entity: null, group: null, min, max })),
  entities: ENTS.map(([classname, at], i) => ({ id: 100 + i, classname, keys: [["classname", classname], ["origin", at.join(" ")], ["angles", "0 0 0"]], group: null, brushes: [] })),
  groups: [], bounds: [[-528, -528, -16], [528, 528, 256]], stats: stats1,
};
/** The shapes of the boxes, as /api/tools/editor/meshes sends them (viewer/bundle.ts' LSMB). */
export function editorMeshes(): Buffer {
  const pos: number[] = [], uv: number[] = [];
  const brushes = BOXES.map(([[x0, y0, z0], [x1, y1, z1]], b) => {
    const sides: [V3, V3[]][] = [
      [[0, 0, 1], [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]], [[0, 0, -1], [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]]],
      [[0, -1, 0], [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]]], [[0, 1, 0], [[x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1]]],
      [[-1, 0, 0], [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]]], [[1, 0, 0], [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]],
    ];
    const faces = sides.map(([normal, c], f) => {
      const start = pos.length / 3;
      for (const v of c) pos.push(...v), uv.push((v[0] + v[1]) / 64, v[2] / 64);
      return { face: f, texture: BOXES[b][2], normal, start, count: 4 };
    });
    return { id: b + 1, entity: null, group: null, faces };
  });
  const json = Buffer.from(JSON.stringify({ docId: 1, revision: 3, full: true, removed: [], brushes, sections: [] }));
  // (offsets settle in two passes, as encodeBundle does)
  const align = (n: number) => (n + 3) & ~3;
  const P = Buffer.from(new Float32Array(pos).buffer), U = Buffer.from(new Float32Array(uv).buffer);
  let head = json;
  for (let pass = 0; pass < 4; pass++) {
    const at = align(12 + head.length);
    head = Buffer.from(JSON.stringify({ docId: 1, revision: 3, full: true, removed: [], brushes, sections: [{ name: "pos", offset: at, length: P.length, type: "f32", stride: 3 }, { name: "uv", offset: align(at + P.length), length: U.length, type: "f32", stride: 2 }] }));
  }
  const at = align(12 + head.length);
  const out = Buffer.alloc(align(align(at + P.length) + U.length));
  out.write("LSMB", 0, "latin1");
  out.writeUInt32LE(1, 4);
  out.writeUInt32LE(head.length, 8);
  head.copy(out, 12);
  P.copy(out, at);
  U.copy(out, align(at + P.length));
  return out;
}
const mapFacts = { maps: ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec", "surf_ski_2"].map((name, i) => ({ name, bspSize: 1e6, nav: i === 5 ? null : { version: 9, places: i < 3 ? 20 : 0, matchesMap: true }, missingWads: i === 4 ? ["ancient.wad"] : [] })) };
const healthOptions = { map: "de_dust2", game: "cstrike", hasNav: true, hasKnowledge: true, servers: [], server: null, modes: [{ id: "classic", name: "Classic" }, { id: "csdm", name: "Deathmatch" }], mode: "classic", bots: 10, minutes: 5, limits: { minutes: [2, 20], bots: [2, 32] }, why: null, busy: null, running: false };

/** The answer for a Tools route in a state, or undefined (not one of these). */
export function toolAnswer(kind: Kind, path: string, post: boolean): unknown {
  if (kind === "error" && path.startsWith("/api/tools/") && !/community|drafts/.test(path)) return { __status: 500, error: "The app couldn't read that (test: a broken answer)." };
  const some = kind === "normal";
  const table: Record<string, unknown> = {
    "/api/tools/maps": mapFacts,
    "/api/tools/creatures": creatureStatus(some),
    "/api/tools/creatures/live": { running: false },
    "/api/tools/creatures/used-by": { usedBy: { runner: [{ kind: "mode", name: "Last Stand", id: "laststand" }] } },
    "/api/tools/creatures/waves": { file: "waves.ini", exists: false, sets: [], defaults: {}, types: BUILTIN.map((t) => t.name), modes: [{ id: "laststand", name: "Last Stand", reads: true, note: "" }] },
    "/api/tools/creatures/servers": { servers: [] },
    "/api/tools/plugins": pluginOverview(some),
    "/api/tools/plugins/words": WORDS,
    "/api/tools/demos": demos(some),
    "/api/tools/demos/clip": { clip: null, active: false, ffmpeg: null, maxSeconds: 60, seconds: 15, limit: 60 },
    "/api/tools/recordings": recordings(some),
    "/api/tools/health/reports": { reports: [] },
    "/api/tools/health/progress": { run: null, active: false },
    "/api/tools/health/options": healthOptions,
    "/api/tools/balance/reports": { reports: [] },
    "/api/tools/studio/graphs": graphs(some),
    "/api/tools/studio/snippets": { snippets: [] },
    "/api/tools/studio/status": { game: true, compiler: true, graphsDir: "/fake/graphs" },
    "/api/tools/editor/doc": some ? doc : { error: "No map is open in the editor. Start a new map or open one." },
    "/api/tools/editor/checks": { docId: 1, revision: 3, issues: some ? [{ level: "warning", code: "no_ct_spawn", message: "No CT spawns: the map needs at least one info_player_start.", entity: 100 }] : [], stats: some ? stats1 : stats0, texturesChecked: true },
    "/api/tools/editor/selection": { ok: true },
    "/api/tools/editor/recent": { files: some ? [{ index: 0, name: "my_first_map.lsproj", folder: "/fake/maps-src", project: false, found: true }] : [] },
    "/api/tools/editor/recovery": { found: false },
  };
  if (path in table) return table[path];
  if (path.startsWith("/api/tools/drafts/")) return post ? { ok: true } : { drafts: [] };
  return undefined;
}

const MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec", "surf_ski_2"].map((name, i) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "stock", fav: i < 2, hidden: false, recent: i }));

export type Walk = { kind?: "normal" | "empty" | "error"; slow?: number; own?: Record<string, unknown> };
export async function fakeAll(page: Page, w: Walk = {}) {
  const { kind = "normal", slow = 0, own = {} } = w;
  const asked = new Set<string>();
  const unanswered = new Set<string>();
  (asked as Set<string> & { unanswered?: Set<string> }).unanswered = unanswered;
  await fakeStudios(page);
  await fakeModels(page);
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  // (Weapon and Class Studio's own answers: studio-fakes.ts, registered first, reached by fallback)
  const studios = /^\/api\/tools\/(weapons|classes|assets\/|creatures\/(models|sounds|model\b))/;
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    asked.add(`${r.request().method()} ${path}`);
    if (slow && path.startsWith("/api/tools/")) await new Promise((done) => setTimeout(done, slow));
    if (kind === "error" && studios.test(path) && /weapons|classes/.test(path)) return r.fulfill({ status: 500, json: { error: "The app couldn't read that (test: a broken answer)." } }).catch(() => undefined);
    if (studios.test(path) || path.includes("sprite/info")) return r.fallback();
    // (the editor's long poll: held, as the app holds it)
    if (path === "/api/tools/editor/state") { await new Promise((done) => setTimeout(done, 25_000)); return r.fulfill({ json: { docId: 1, revision: 3, name: "my_first_map", saved: true, dirty: false, undo: null, redo: null } }).catch(() => undefined); }
    if (path === "/api/tools/editor/meshes") return kind === "normal" ? r.fulfill({ status: 200, contentType: "application/octet-stream", body: editorMeshes() }).catch(() => undefined) : r.fulfill({ status: 404, json: { error: "No map is open in the editor. Start a new map or open one." } }).catch(() => undefined);
    const t = toolAnswer(kind, path, post);
    if (t && typeof t === "object" && "__status" in t) return r.fulfill({ status: 500, json: { error: (t as unknown as { error: string }).error } }).catch(() => undefined);
    if (t !== undefined) return r.fulfill({ json: t }).catch(() => undefined);
    const answer: Record<string, unknown> = {
      "/api/app": { version: "2.0.0", update: null, game: { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed: ["core", "foundation"] }, bots: 9, lastmap: "de_dust2" },
      "/api/state": { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: false },
      "/api/setup/scan": { installs: [{ hl: "/fake", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core"], foreign: false }] }], catalog: [], native_mac: false },
      "/api/app/start-options": { mode: "classic", modes: MODES.map((m) => ({ ...m, settings: {} })) },
      "/api/maps": MAPS,
      "/api/app/launch": { ok: true },
      "/api/app/saved-settings": post ? { ok: true } : { mode: "classic", map: "de_dust2", bots: 9, modes: MODES, settings: [], addons: [], addonsets: [], foundation: true },
      "/api/smartchat": ai(false),
      "/api/botvoice": bv(),
      "/api/playvoice": voice(false),
      "/api/playvoice/mics": { mics: [] },
      "/api/tools/community/library": { maps: {}, modes: {}, prefabs: {}, creatures: {} },
      "/api/tools/community/origins": { maps: {}, modes: {}, prefabs: {}, creatures: {} },
      "/api/servers": { servers: [] },
      ...own,
    };
    const v = typeof answer[path] === "function" ? (answer[path] as (b: unknown) => unknown)(post ? r.request().postDataJSON() : null) : answer[path];
    if (v !== undefined) return r.fulfill({ json: v }).catch(() => undefined);
    unanswered.add(path);
    return r.fulfill({ json: post ? { ok: true } : {} }).catch(() => undefined);
  });
  return asked;
}

export async function openTool(page: Page, tool: string, first = true) {
  await page.addInitScript(([t, f]) => {
    localStorage.setItem("ls.section", "tools");
    localStorage.setItem("ls.tools.tool", t);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    // a returning creator: tours offered and the Focus hint seen already
    if (!f) {
      localStorage.setItem("ls.studio.tour", '{"offered":true}');
      localStorage.setItem("ls.editor.tour", '{"offered":true}');
      localStorage.setItem("ls.tools.focusHintSeen", '["editor","studio","plugins","creatures"]');
      localStorage.setItem("ls.editor.navHint", "1");
    }
  }, [tool, first] as const);
  await page.goto("/");
}

