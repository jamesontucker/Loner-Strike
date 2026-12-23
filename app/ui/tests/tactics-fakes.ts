// Tactics' routes faked, so its specs need no game: a small made-up map, or (LS_NAV=<file.nav>) a
// real map's nav, with de_dust2's sites and spawns.
import { existsSync, readFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import templates from "../../src-tauri/src/tools/tactics/templates.json" with { type: "json" };

type Area = { id: number; attr: number; nw: number[]; se: number[]; neZ: number; swZ: number; conns: number[][]; place: number; hiding: unknown[]; approach: number; encounters: number };

/** A .nav file's areas, as /api/tools/map/<map>/nav answers. */
function readNav(file: string) {
  const b = readFileSync(file);
  let at = 0;
  const u8 = () => b.readUInt8((at += 1) - 1);
  const u16 = () => b.readUInt16LE((at += 2) - 2);
  const u32 = () => b.readUInt32LE((at += 4) - 4);
  const skip = (n: number, size: number) => void (at += n * size);
  const f32 = () => b.readFloatLE((at += 4) - 4);
  const vec = () => [f32(), f32(), f32()];
  u32();
  const version = u32();
  if (version >= 4) u32();
  const places: string[] = [];
  if (version >= 5) for (let n = u16(); n > 0; n--) {
    const len = u16();
    places.push(b.toString("latin1", at, at + len).replace(/\0/g, ""));
    at += len;
  }
  const areas: Area[] = [];
  for (let n = u32(); n > 0; n--) {
    const a: Area = { id: u32(), attr: u8(), nw: vec(), se: vec(), neZ: f32(), swZ: f32(), conns: [], place: 0, hiding: [], approach: 0, encounters: 0 };
    for (let d = 0; d < 4; d++) a.conns.push(Array.from({ length: u32() }, u32));
    skip(u8(), 17);
    skip(u8(), 14);
    for (let e = u32(); e > 0; e--) {
      skip(1, 10);
      skip(u8(), 5);
    }
    a.place = version >= 5 ? u16() : 0;
    areas.push(a);
  }
  return { places, areas };
}

/** 16 by 16 areas of 200 units, with a wall across the middle open at both ends. */
function made() {
  const N = 16;
  const wall = (x: number, y: number) => y === 8 && x > 2 && x < 13;
  const id = (x: number, y: number) => (x < 0 || y < 0 || x >= N || y >= N || wall(x, y) ? 0 : y * N + x + 1);
  const areas: Area[] = [];
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) {
      if (!id(x, y)) continue;
      const x0 = x * 200 - 1600, y0 = y * 200 - 1600;
      const place = y >= 13 ? (x < 5 ? 2 : x > 10 ? 1 : 4) : y < 3 ? 3 : y === 7 ? 5 : 0;
      areas.push({ id: id(x, y), attr: 0, nw: [x0, y0, 0], se: [x0 + 200, y0 + 200, 0], neZ: 0, swZ: 0, conns: [[id(x, y - 1)], [id(x + 1, y)], [id(x, y + 1)], [id(x - 1, y)]].map((l) => l.filter(Boolean)), place, hiding: [], approach: 0, encounters: 0 });
    }
  return { places: ["BombsiteA", "BombsiteB", "TSpawn", "CTSpawn", "Middle"], areas };
}

const REAL = process.env.LS_NAV && existsSync(process.env.LS_NAV) ? process.env.LS_NAV : null;
const zone = (kind: string, x: number, y: number, z: number, r: number, label: string | null = null) => ({ kind, lo: [x - r, y - r, z], hi: [x + r, y + r, z + r], label });
const marks = REAL
  ? [zone("bomb", 1110, 2500, 100, 150, "A"), zone("bomb", -1480, 2560, 0, 150, "B"), zone("t", -760, -640, 128, 0), zone("ct", 200, 2350, -110, 0)]
  : [zone("bomb", 1100, 1300, 0, 150, "A"), zone("bomb", -1100, 1300, 0, 150, "B"), zone("t", 0, -1400, 0, 0), zone("ct", 0, 1300, 0, 0)];

export const stop = (x: number, y: number, opts: Record<string, string> = {}, z = 0) => ({ at: [x, y, z], opts });
export const group = (name: string, count: number, stops: ReturnType<typeof stop>[], more: Record<string, unknown> = {}) => ({ name, count, opts: {}, who: "", stops, post: [], lines: [], ...more });
export const plan = (side: string, name: string, groups: ReturnType<typeof group>[], more: Record<string, unknown> = {}) => ({ name, side, opts: {}, groups, finish: [], otherwise: "", lines: [], ...more });
const sample = REAL
  ? [
      plan("t", "Long split", [group("Long", 3, [stop(-760, -640, {}, 128), stop(700, 500, { throw: "flash" }), stop(1430, 1500, { do: "wait" }), stop(1110, 2540, {}, 100)]), group("Catwalk", 2, [stop(-520, -560, {}, 128), stop(-300, 500), stop(332, 1500, { do: "wait", throw: "flash" }), stop(1000, 2640, {}, 100)])], { opts: { often: "often" } }),
      plan("t", "Tunnel rush", [group("Rush", 5, [stop(-800, -640, {}, 128), stop(-1590, 1000, { do: "wait", throw: "flash" }), stop(-1480, 2520)])], { opts: { when: "pistol" } }),
      plan("ct", "Standard hold", [group("A", 2, [stop(200, 2300), stop(1180, 2420, { do: "hold" }, 100)]), group("Mid", 1, [stop(100, 2260), stop(-402, 1660, { do: "hold" })]), group("B", 2, [stop(0, 2300), stop(-1440, 2560, { do: "hold" })])]),
    ]
  : [
      plan("t", "Right split", [group("Right", 3, [stop(0, -1400), stop(1300, -100, { do: "wait", throw: "flash" }), stop(1100, 1300)]), group("Left", 2, [stop(-100, -1400), stop(-1300, -100, { do: "wait", zap: "1" }), stop(900, 1300)])], { opts: { often: "often", sparkle: "yes" }, lines: ["dance 1"] }),
      plan("t", "B rush", [group("Rush", 5, [stop(0, -1400), stop(-1100, 1300)])]),
      plan("ct", "Hold", [group("A", 2, [stop(0, 1300), stop(1100, 1300, { do: "hold" })])]),
      plan("zombies", "Swarm", [group("All", 1, [stop(0, 0)])]),
    ];
const thrown = (id: string, kind: string, name: string, at: string, land: string, how = "stand") => ({ name, opts: { id, kind, at, land, view: "0,90", vel: "1,2,3", pv: "0,0,0", how } });
const throws = REAL
  ? [thrown("1", "smoke", "Mid doors", "-300,500,0", "-402,1640,-100", "jump"), thrown("2", "flash", "Long corner", "700,500,0", "1450,950,0")]
  : [thrown("1", "smoke", "Middle smoke", "0,-600,0", "-200,-100,0", "jump"), thrown("2", "flash", "A flash", "1300,300,0", "1100,1200,0")];

export type Saved = { plans: ReturnType<typeof plan>[]; books: { side: string; order: boolean; lines: { slot: string; plan: string }[] }[]; delete_throws: string[]; rename_throws: Record<string, string>; replace?: string };
export const MAP = "de_dust2";

/** A simulation's report with a T plan tested: six rounds, four won, two given up. */
function report() {
  const name = (sample[0] as { name: string }).name;
  const side = (more: object) => ({ plan: name, sync: [17.5], throws: 2, missed: 0, deaths: 1, place: "", ...more });
  const down = { sync: [], drop: "half down", drop_at: 30, drop_spot: REAL ? [1400, 900, 0] : [1300, -100, 0], place: "Middle" };
  return {
    id: "7", map: MAP, mode: "classic", modeName: "Classic", game: "cstrike", server: "", when: 1_796_000_000, minutes: 16, botsWanted: 10, seconds: 600, botsSeen: 10, botMinutes: 90, kills: 50, killsPerBotMin: 0.5, stuckPct: 0, stillPct: 0, coveragePct: 50, navAreas: 100, spawnSitters: 0, botRounds: 60,
    deaths: 50, worldDeaths: 0, falls: 0, fallSpots: [], hurtSpots: [], stuckSpots: [], knowledge: "loaded", fatal: [], pluginErrors: 0, pluginErrorList: [], endedEarly: null, compared: [], findings: [], verdict: "good", recording: null,
    plans: { t: name, ct: "none", asked: 6, rounds: ["t", "t", "ct", "t", "ct", "t"].map((winner, i) => ({ round: i + 1, map: MAP, winner, secs: 60, t: side(winner === "ct" ? { ...down, drop_spot: [down.drop_spot[0], down.drop_spot[1] + i * 60, 0] } : { drop: "planted" }), ct: null })) },
  };
}

/** `nav`: "none" a map the bots don't know (no areas), "unnamed" one whose nav has no place names. */
/** `builtin`: the map's built-in playbook (/api/tools/tactics/<map>/builtin); none: an answer without one. */
export async function fakeTactics(page: Page, more: { plans?: unknown[]; books?: unknown[]; throws?: unknown[]; shared?: unknown[]; skipped?: string[]; newer?: boolean; limits?: Record<string, number>; nav?: "none" | "unnamed"; builtin?: unknown; replace?: string } = {}) {
  const navKind = more.nav;
  delete more.nav;
  const builtin = more.builtin ?? {};
  delete more.builtin;
  const limits = { plans: 64, groups: 4, stops: 12, finish: 6, book: 32, name: 40, ...more.limits };
  delete more.limits;
  const navOf = () => {
    const n = REAL ? readNav(REAL) : made();
    if (navKind === "none") return { places: [], areas: [] };
    if (navKind === "unnamed") return { places: [], areas: n.areas.map((a) => ({ ...a, place: 0 })) };
    return n;
  };
  const file = { file: `/game/cstrike/maps/${MAP}.lsp`, exists: true, version: 1, plans: sample as unknown[], books: [] as unknown[], throws: throws as unknown[], skipped: [], limits, templates, ...more };
  const sent: Saved[] = [];
  const drafts: Record<string, unknown> = {};
  const other: string[] = [];
  const started: unknown[] = [];
  const published: unknown[] = [];
  let shared = (more.shared ?? []) as unknown[];
  delete more.shared;
  let run: unknown = { run: null, active: false };
  await page.route(/\/api\//, (r) => {
    const { pathname } = new URL(r.request().url());
    const post = r.request().method() === "POST";
    if (pathname === `/api/tools/tactics/${MAP}`) return r.fulfill({ json: file });
    if (pathname === `/api/tools/tactics/${MAP}/marks`) return r.fulfill({ json: { marks } });
    if (pathname === `/api/tools/tactics/${MAP}/builtin`) return r.fulfill({ json: builtin });
    if (pathname === `/api/tools/tactics/${MAP}/save`) {
      const body = r.request().postDataJSON() as Saved;
      sent.push(body);
      Object.assign(file, { plans: body.plans, books: body.books, replace: body.replace ?? (file as { replace?: string }).replace, throws: (file.throws as { name: string; opts: { id: string } }[]).filter((t) => !body.delete_throws.includes(t.opts.id)).map((t) => ({ ...t, name: body.rename_throws[t.opts.id] ?? t.name })) });
      return r.fulfill({ json: { ...file, saved: true } });
    }
    if (pathname === `/api/tools/map/${MAP}/nav`) return r.fulfill({ json: { version: 5, matchesMap: true, ladders: [], oneWay: [], danglingLinks: [], attrBits: { crouch: 1, jump: 2, precise: 4, noJump: 8 }, spotFlags: {}, ...navOf() } });
    if (pathname === "/api/tools/maps") return r.fulfill({ json: { maps: [{ name: MAP, nav: { version: 5, places: 12 }, source: "stock", cat: "defuse" }] } });
    if (pathname === "/api/tools/health/options") return r.fulfill({ json: { map: MAP, mode: "classic", modes: [{ id: "classic", name: "Classic" }, { id: "comp", name: "Competitive" }], servers: [{ id: "game", name: "your game" }], server: "game" } });
    if (pathname === `/api/tools/tactics/${MAP}/results`) return r.fulfill({ json: { results: [{ side: "t", plan: (sample[0] as { name: string }).name, runs: 9, won: 6 }] } });
    if (pathname === `/api/tools/tactics/${MAP}/shared`) return r.fulfill({ json: { plans: shared, throws: 0 } });
    if (pathname === `/api/tools/tactics/${MAP}/shared/add`) {
      const room = file.limits.plans - file.plans.length;
      const add = shared.slice(0, Math.max(0, room)).map((x) => plan((x as { side: string }).side, (x as { name: string }).name, [group("All", 5, [stop(0, -1400), stop(-1100, 1300)])]));
      file.plans = [...file.plans, ...add];
      const full = shared.length - add.length;
      shared = [];
      return r.fulfill({ json: { ok: true, added: add.length, full } });
    }
    if (pathname === `/api/tools/community/publish/${MAP}`) {
      if (post) published.push(r.request().postDataJSON());
      return r.fulfill({ json: post ? { error: "stop here" } : { ready: { blockers: [], warnings: [], tips: [], map: { name: MAP, nav: true, modes: [] }, health: null, files: [], title: MAP, game: "cstrike", assets: [], credits: [], tactics: 3 }, suggestedModes: [], tag: "", projects: [] } });
    }
    if (pathname === "/api/tools/health/progress") return r.fulfill({ json: run });
    if (pathname === "/api/tools/health/reports") return r.fulfill({ json: { reports: [] } });
    if (pathname === "/api/tools/health/report/7") return r.fulfill({ json: { report: report() } });
    if (pathname === "/api/tools/health/start") {
      started.push(r.request().postDataJSON());
      run = { run: { id: "7", kind: "sim", map: MAP, mode: "classic", modeName: "Classic", minutes: 16, bots: 10, server: "your game", phase: "done", detail: "", report: "7" }, active: false };
      return r.fulfill({ json: { ok: true, id: "7" } });
    }
    const d = /\/api\/tools\/drafts\/([a-z-]+)(\/discard)?$/.exec(pathname);
    if (d) {
      if (d[2]) delete drafts[d[1]];
      else if (post) drafts[d[1]] = r.request().postDataJSON();
      else return r.fulfill({ json: drafts[d[1]] ? { found: true, id: "a", time: 1_796_000_000, ...(drafts[d[1]] as object) } : { found: false } });
      return r.fulfill({ json: { ok: true } });
    }
    other.push(pathname);
    return r.fulfill({ json: {} });
  });
  return { file, sent, drafts, started, published, other };
}
