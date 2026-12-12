// Play > Practice for the fake app (fake-api.ts): drills, the de_dust2 lineup library with a
// record, sessions with mistakes and trends, a Career to count off-nights in. Shapes follow
// app/src-tauri/src/practice (mod.rs, sessions.rs, lineups.rs).

const DAY = 86400;
const NOW = 1765400000;

const card = (id: string, kind: string, map: string, name: string, description: string, spots = 0, source = "") => ({ id, name, description, kind, map, builtin: true, source, author: "", spots, spawns: 0 });
const DRILLS = [
  card("grenades", "grenades", "*", "Grenades", "Lineups, path preview, instant rethrow, flash check and a bot that shows you"),
  card("flashcheck", "grenades", "*", "Flash check", "Flash the spots CTs hold near each site; bots say how long they were blind"),
  card("flashcheck_dust2", "grenades", "de_dust2", "Flash check: Dust2", "Flash the spots era CTs held near each site", 6, "era"),
  card("aim", "aim", "*", "Aim", "Bots on spots at 1.6 ranges: still, strafing or rushing; taps, bursts and stopped shots scored"),
  card("aim_100", "aim", "*", "100 kills", "Kill 100 bots as fast as you can (kills a minute, head share, stopped shots)"),
  card("warmup", "aim", "*", "Warmup: 3 aim, 7 DM", "Three minutes on bots, then seven of deathmatch, as players warm up before a match"),
  card("targets", "targets", "*", "Targets", "Target wall drills: fast aim, grid, intensive, reflex, burst, angles, sliding, tracking"),
  card("dm", "dm", "*", "Deathmatch", "Respawns, rifles, bots that hunt"),
  card("dm_hs", "dm", "*", "Headshot deathmatch", "Only headshots count"),
  card("prefire_dust2_long", "prefire", "de_dust2", "Prefire: Long A", "Long A: bots where era CTs held (7 of 7 from 3,800 HLTV rounds)", 7, "era"),
  card("prefire_dust2_short", "prefire", "de_dust2", "Prefire: Short A", "Catwalk to A: the spots era CTs held", 5, "era"),
  card("prefire_dust2_tunnels", "prefire", "de_dust2", "Prefire: B tunnels", "Upper tunnels into B: car, back plat, window", 6, "era"),
  card("retake", "retake", "*", "Retakes", "Every round starts after the plant: Ts in post-plant spots, you and CT bots come from varied spots"),
  card("retake_dust2", "retake", "de_dust2", "Retakes: Dust2", "Retakes with era numbers: where the bomb went down and where Ts sat after", 12, "era"),
  card("execute", "execute", "*", "Executes", "Run one plan with four bots against a sparring side, again and again"),
  { ...card("my_b_hold", "prefire", "de_dust2", "B hold, my way", "The spots I lose to on pugs", 4, "mine"), builtin: false, published: false },
  { ...card("my_cbble_retakes", "retake", "de_cbble_pro", "Cbble retakes", "B site after the plant, three Ts", 6, "mine"), builtin: false, published: true },
  // installed from Community (tools/drillkind.rs): cm-<key>, marked with its author
  { ...card("cm-mod-612345", "prefire", "de_dust2", "Mid to B prefire", "Every angle from mid doors to B window", 9, "community"), builtin: false, author: "frag_queen", community: { key: "mod-612345", model: "Mod", id: 612345, url: "https://gamebanana.com/mods/612345" } },
];

const career = { host: { id: "c1", clan: "Basement Heroes", left: 1, form: [0.1, 0.05], utility: 2 }, joined: [], per_week: 2, min_active_minutes: 10 };

const summary = (id: string, drill: string, kind: string, ago: number, active: number, o: Record<string, unknown> = {}) => ({
  id, drill, name: null, kind, map: "de_dust2", player: "Jinx", started: NOW - ago, ended: NOW - ago + active * 60 + 300, final: true,
  minutes: active + 5, active_minutes: active, offnight_ok: active >= 10, throws: 0, landed: 0, kills: 0, hs_pct: 0, hit_pct: 0, stopped_pct: 0,
  taps: 0, bursts: 0, score: 0, wallbangs: 0, rounds: 0, won: 0, lost: 0, steps: 0, react_ms: null, ttd_ms: null, best_run_ms: null, counted: null, ...o,
});
const SESSIONS = [
  summary("1765390000-jinx", "grenades", "grenades", DAY, 24, { throws: 31, landed: 22 }),
  summary("1765300000-jinx", "warmup", "aim", 2 * DAY, 12, { kills: 212, hs_pct: 41, hit_pct: 34, stopped_pct: 71, react_ms: 380, kpm: 17, counted: { career: "c1", kind: "aim", at: NOW - 2 * DAY } }),
  summary("1765200000-jinx", "prefire_dust2_long", "prefire", 3 * DAY, 9, { kills: 27, hs_pct: 78, react_ms: 310, best_run_ms: 7400, steps: 9 }),
  summary("1765100000-jinx", "retake_dust2", "retake", 6 * DAY, 18, { rounds: 6, won: 4, lost: 2, kills: 11 }),
];
const MISTAKES = [
  { type: "lineup", map: "de_dust2", id: 5003, tries: 6, landed: 2 },
  { type: "spot", map: "de_dust2", drill: "prefire_dust2_long", name: "pit", deaths: 3, best_ms: 640 },
  { type: "retake_time", lost: 2, median_secs_left: 14 },
  { type: "moving_shots", pct: 29, shots: 610 },
];
const week = Math.floor((NOW / DAY + 3) / 7);
const TRENDS = [
  { week, active_minutes: 45, kills: 239, hs_pct: 45, throws: 31, landed_pct: 71, sessions: 3 },
  { week: week - 1, active_minutes: 28, kills: 120, hs_pct: 38, throws: 12, landed_pct: 58, sessions: 2 },
  { week: week - 2, active_minutes: 12, kills: 60, hs_pct: 33, throws: 0, landed_pct: 0, sessions: 1 },
];

const lu = (id: number, kind: string, how: string, name: string, from: string, to: string, side: string, source: string, at: number[], land: number[], n = 0, rec = { tries: 0, landed: 0, best: -1 }, used_by: string[] = [], tag = "", breaks: string[] = [], doors: { what: string; state: string; side: string }[] = []) => ({
  id, map: "de_dust2", kind, how, name, tip: "", at: [...at, 0], view: [-20, 90], land: [...land, 0], r: 48, n, from, to, side, source, exact: true, used_by, record: rec, tag, breaks, doors,
});
const LINEUPS = [
  lu(5001, "smoke", "jump", "Mid doors smoke", "T spawn", "mid doors", "t", "era", [-250, -650], [-380, 1700], 560, { tries: 5, landed: 3, best: 18 }),
  lu(5002, "flash", "stand", "Top mid flash over CT mid", "Top mid", "CT mid", "t", "era", [-300, 800], [200, 2000], 772),
  lu(5003, "flash", "stand", "Long doors pop flash", "T long", "long doors", "t", "era", [600, 300], [1000, 900], 520, { tries: 6, landed: 2, best: 41 }),
  lu(5004, "he", "run", "Pit car HE to outside long", "A car", "outside long", "ct", "era", [1300, 2350], [800, 800], 1059),
  lu(5005, "smoke", "stand", "Cross smoke for the A push", "Long doors", "CT cross", "t", "book", [1050, 1000], [350, 2150], 0, undefined, ["compLexity long take"]),
  lu(5006, "flash", "stand", "B tunnels pop flash", "Upper tunnel", "B site", "t", "book", [-1700, 1150], [-1750, 2000]),
  lu(5007, "smoke", "run", "Lower tunnel smoke through the vent", "Lower tunnels", "mid doors", "t", "era", [-900, 1100], [-420, 1650], 214, undefined, [], "needs the vent grate broken", ["*12"]),
  lu(5008, "flash", "run", "Window pop flash", "Mid", "B window", "t", "era", [-600, 1300], [-1300, 2100], 133, undefined, [], "needs the window broken", ["b_window"]),
  lu(5009, "he", "run", "Long corner HE", "Long doors", "A long corner", "t", "era", [700, 500], [1250, 1400], 402),
  lu(5010, "smoke", "run", "CT smoke from short", "Catwalk", "CT spawn", "t", "era", [200, 1300], [500, 2300], 288),
  lu(5011, "flash", "run", "Lobby pop flash", "Lobby", "squeaky", "t", "era", [-300, -300], [-100, 300], 91, undefined, [], "needs the lobby door open", [], [{ what: "*60", state: "open", side: "t" }]),
  lu(5012, "smoke", "stand", "Lobby smoke over the door", "Lobby", "ramp", "t", "era", [-200, -400], [300, 200], 47, undefined, [], "needs the lobby door shut", [], [{ what: "*60", state: "shut", side: "" }]),
  lu(7, "smoke", "jump", "My xbox smoke", "T ramp", "xbox", "t", "mine", [100, 450], [-180, 950], 0, { tries: 6, landed: 4, best: 9 }),
];

export function practice(path: string, post: boolean, o: { idle?: boolean }): unknown {
  if (post) {
    if (path === "/api/practice/start") return { ok: true, live: !o.idle, map: "de_dust2" };
    if (path === "/api/practice/do") return { ok: true, reply: ["prac_do ok"] };
    return { ok: true };
  }
  if (path === "/api/practice") return { kinds: ["grenades", "aim", "targets", "dm", "prefire", "retake", "execute", "custom"], drills: DRILLS, maps: [{ map: "de_dust2", library: 6, drills: 6, routes: 4 }, { map: "de_inferno", library: 5, drills: 5 }], last: SESSIONS[0], running: !o.idle, career };
  if (path.startsWith("/api/practice/lineups/")) return { map: "de_dust2", lineups: path.endsWith("de_dust2") ? LINEUPS : [], mistakes: MISTAKES.filter((m) => m.type === "lineup") };
  if (path === "/api/practice/sessions") return { sessions: SESSIONS, mistakes: MISTAKES, trends: TRENDS, career };
  if (path.startsWith("/api/practice/plans/")) return { t: ["compLexity default split", "Fast B"], ct: ["2-1-2 standard"], styles: ["rush", "awp", "slow", "fakes", "plain"] };
  if (path.startsWith("/api/practice/placed")) return { bots: [{ map: "de_dust2", x: 1, y: 2, z: 3, yaw: 90, pitch: 0, stance: "duck", team: "ct" }], spawns: [], plants: [{ map: "de_dust2", x: 4, y: 5, z: 6, site: "b" }] };
  return null;
}

// ---- Practice drills on Community (tools/drillkind.rs, community.rs) ------------------------------

const drillEntry = (id: number, name: string, author: string, kind: string, map: string, spots: number) => ({
  model: "Mod", id, key: `mod:${id}`, kind: "drill", name, author, summary: "", category: "Other/Misc", image: null, likes: 12, added: NOW - 3 * DAY, updated: NOW - DAY,
  listed: true, map: null, modes: [], have: false, badges: [], bots: "", games: [], creatures: 0, drill: { kind, map, spots },
  trust: { level: "data", id: "drill", label: "Settings only", allowed: true, confirm: null, note: "A practice drill" }, canTry: true, url: `https://gamebanana.com/mods/${id}`,
});
const DRILL_ENTRIES = [drillEntry(612345, "Mid to B prefire", "frag_queen", "prefire", "de_dust2", 9), drillEntry(612400, "Cbble B retakes", "Moose", "retake", "de_cbble_pro", 12), drillEntry(612401, "Flash check: any map", "Lefty", "grenades", "*", 0)];

const ready = (id: string) => {
  const update = id === "my_cbble_retakes";
  return {
    id, name: update ? "Cbble retakes" : "B hold, my way", description: update ? "B site after the plant, three Ts" : "The spots I lose to on pugs", kind: update ? "retake" : "prefire",
    map: update ? "de_cbble_pro" : "de_dust2", author: "", bots: update ? 3 : 4, spawns: update ? 3 : 0, plants: 0, spots: update ? 6 : 4,
    needsMap: update ? "de_cbble_pro" : null, mapOnCommunity: update, blockers: [], warnings: [], member: 0,
    update: update ? { url: "https://gamebanana.com/mods/611111", gb: 611111, model: "Mod", name: "Cbble retakes" } : null,
  };
};

/** Community's drill routes for the fake app (undefined: not one of them). */
export function drillCommunity(path: string, post: boolean, body: Record<string, unknown> | null): unknown {
  const pub = /^\/api\/tools\/community\/publish-drill\/(.+)$/.exec(path);
  if (pub && !post) return ready(decodeURIComponent(pub[1]));
  if (pub && post) {
    const r = ready(decodeURIComponent(pub[1]));
    const title = String(body?.title ?? r.name);
    const file = `${title.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-drill-loner-strike.zip`;
    const lines = Array.isArray(body?.changelog) ? (body!.changelog as { text: string; type: string }[]).filter((l) => l.text.trim()).map((l) => `${l.text.replace(/,/g, ";")}, ${l.type}`) : [];
    return {
      package: { file, size: 2810, md5: "0".repeat(32), sha256: "0".repeat(64), contents: ["README.txt", "loner-strike.json", "drills/drill.lsdrill"], screenshots: [], warnings: [], item: { kind: "drill", name: title } },
      form: {
        submitUrl: "https://gamebanana.com/mods/add", game: "Counter-Strike 1.6", category: "Resources > Other/Misc", title, file, md5: "0".repeat(32),
        text: `${r.description}\n\nA practice drill for Loner-Strike's Practice page (lonerstrike.com): ...`, tag: { title: "Software Used", value: "LonerStrike" }, authors: [`${String(body?.author ?? "Me")} — Practice drill`],
        ...(r.update ? { update: r.update, changelog: lines.join("\n") } : {}),
      },
    };
  }
  if (path === "/api/tools/community/try" && post && Number(body?.id) >= 612345)
    return { ok: true, kind: "drill", drill: `cm-mod-${Number(body?.id)}`, map: "de_cbble_pro", missingMap: "de_cbble_pro", message: "Added the drill to Practice (Build a drill). It plays on de_cbble_pro, which this game doesn't have yet: get the map too (its Community page, or wherever its maker shares it)." };
  if (path === "/api/tools/community/browse") return { items: DRILL_ENTRIES, index: "live", gamebanana: "live", indexUpdated: NOW, tag: "LonerStrike" };
  const item = /^\/api\/tools\/community\/item\/mod\/(\d+)$/i.exec(path);
  if (item) {
    const e = DRILL_ENTRIES.find((x) => x.id === Number(item[1])) ?? DRILL_ENTRIES[1];
    const custom = e.drill.map === "de_cbble_pro";
    return {
      model: "Mod", id: e.id, kind: "drill", name: e.name, author: e.author, category: "Other/Misc", text: "Retakes on cbble B: three Ts in post-plant spots.", images: [], files: [{ id: 1, file: "cbble-b-retakes-drill-loner-strike.zip", size: 2900, added: NOW - DAY, md5: "0".repeat(32), clean: true, supported: true }],
      url: e.url, tagged: true, likes: 12, downloads: 40, trust: e.trust, canTry: true, why: null, have: false, installed: e.id === 612345 ? { key: "mod-612345", file: 1, installed: NOW - DAY, maps: [], mode: "", prefabs: [], update: null } : null,
      item: { kind: "drill", model: "Mod", gb: e.id, file: 1, md5: "0".repeat(32), name: e.name, author: e.author, summary: "B site after the plant, three Ts in post-plant spots.", games: [], map: null, mode: null, health: null, screenshots: [], tags: [], featured: false, added: e.added, updated: e.updated, status: "listed", drill: e.drill },
      needs: custom ? { defaultMap: null, maps: [{ name: "de_cbble_pro", have: false, base: false, item: { model: "Mod", id: 600001, name: "Cobble Pro" } }], content: [], brain: { componentsPlugin: false, components: [], creatures: [], modeVer: 0, creatureVer: 0, features: [] } } : null,
    };
  }
  return undefined;
}
