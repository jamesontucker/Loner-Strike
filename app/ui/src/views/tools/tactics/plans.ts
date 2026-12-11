// Making plans: a blank one, a template put on the map, and what's wrong with one.

import type { Vec3 } from "../viewer/coords";
import { along, type NavGraph, type Route } from "./route";
import { clone, plainName, withOpt, type Group, type Mark, type Plan, type Side, type Stop, type Template } from "./tacticsApi";

export type Site = { id: string; at: Vec3 };
/** What the templates name on a map. */
export type Places = { t: Vec3; ct: Vec3; sites: Site[] };

const mean = (l: Vec3[]): Vec3 => l.reduce<Vec3>((s, p) => [s[0] + p[0] / l.length, s[1] + p[1] / l.length, s[2] + p[2] / l.length], [0, 0, 0]);
const middle = (m: Mark): Vec3 => [(m.lo[0] + m.hi[0]) / 2, (m.lo[1] + m.hi[1]) / 2, m.lo[2]];

/** A map's spawns and sites, from its own zones; what it doesn't have, from the names on its nav, or just apart. */
export function placesOf(nav: NavGraph, marks: Mark[], named: Map<string, Vec3>): Places {
  const on = (p: Vec3) => nav.snap(p[0], p[1], p[2]);
  const all = (kind: string) => marks.filter((m) => m.kind === kind).map(middle);
  const spot = (kind: string, name: string) => (all(kind).length ? on(mean(all(kind))) : named.get(name) ? on(named.get(name)!) : null);
  // (hostage maps: where the hostages are, then the rescue zones)
  const found = all("bomb").length ? marks.filter((m) => m.kind === "bomb") : [];
  let sites: Site[] = found.map((m, i) => ({ id: (m.label ?? "").replace(/^.*\b([A-Z])$/, "$1") || String.fromCharCode(65 + i), at: on(middle(m)) }));
  // (the names people know, when the nav has them: A is the one called A)
  const a = named.get("BombsiteA");
  const b = named.get("BombsiteB");
  if (a && b) sites = [{ id: "A", at: near(sites, a)?.at ?? on(a) }, { id: "B", at: near(sites, b)?.at ?? on(b) }];
  if (!sites.length && all("hostage").length) sites = [{ id: "", at: on(mean(all("hostage"))) }];
  const t = spot("t", "TSpawn");
  const ct = spot("ct", "CTSpawn");
  const any = t ?? ct ?? sites[0]?.at ?? [...named.values()][0] ?? nav.snap(0, 0);
  if (!sites.length) sites = [{ id: "", at: ct ?? any }];
  return { t: t ?? any, ct: ct ?? any, sites };
}
const near = (l: Site[], p: Vec3) => [...l].sort((x, y) => Math.hypot(x.at[0] - p[0], x.at[1] - p[1]) - Math.hypot(y.at[0] - p[0], y.at[1] - p[1]))[0];

export const stop = (at: Vec3, opts: Record<string, string> = {}): Stop => ({ at, opts });
export const group = (name: string, count: number, stops: Stop[]): Group => ({ name, count, opts: {}, who: "", stops, post: [], lines: [] });

export function blankPlan(nav: NavGraph, at: Places, side: Side, name: string, everyone: string): Plan {
  const site = at.sites[0].at;
  const from = side === "t" ? at.t : at.ct;
  return { name, side, opts: {}, groups: [group(everyone, 5, [stop(from), stop(nav.snap(site[0], site[1], site[2]), side === "ct" ? { do: "hold" } : {})])], finish: [], otherwise: "", lines: [] };
}

/** A template's plan for a site of this map. */
export function fromTemplate(nav: NavGraph, at: Places, tpl: Template, site: Site, name: string, groupName: (g: string) => string): Plan {
  const other = at.sites.find((s) => s !== site) ?? site;
  const back = (r: Route, d: number): Vec3 => {
    const [x, y] = along(r.pts, Math.max(r.len * 0.3, r.len - d));
    return nav.snap(x, y);
  };
  const way = nav.route(at.t, site.at);
  const way2 = nav.otherWay(at.t, site.at, way);
  const near1 = back(way, 900);
  let near2 = back(way2, 900);
  if (Math.hypot(near1[0] - near2[0], near1[1] - near2[1]) < 400) near2 = back(way2, 1500);
  const across = nav.route(at.t, at.ct);
  const [mx, my] = along(across.pts, across.len * 0.5);
  const spots: Record<string, Vec3> = {
    spawn: tpl.side === "t" ? at.t : at.ct,
    site: site.at,
    othersite: other.at,
    near: near1,
    near2,
    othernear: back(nav.route(at.t, other.at), 900),
    mid: nav.snap(mx, my),
  };
  // (two groups going to one place: side by side, so both can be seen)
  const place = (to: string, gi: number): Vec3 => {
    const p = spots[to] ?? spots.spawn;
    const off = gi * 110 - (tpl.groups.length - 1) * 55;
    const s = nav.snap(p[0] + off, p[1] + (gi % 2 ? 50 : 0), p[2]);
    return Math.abs(s[2] - p[2]) < 80 ? s : p;
  };
  const made = (s: Template["groups"][number]["stops"][number], gi: number): Stop => {
    if (typeof s === "string") return stop(place(s, gi));
    const { to, ...opts } = s;
    return stop(place(to, gi), opts);
  };
  return {
    name,
    side: tpl.side,
    opts: clone(tpl.opts),
    groups: tpl.groups.map((g, gi) => ({ name: groupName(g.name), count: g.count, opts: clone(g.opts), who: "", stops: g.stops.map((s) => made(s, gi)), post: (g.post ?? []).map((s) => made(s, gi)), lines: [] })),
    finish: [],
    otherwise: "",
    lines: [],
  };
}

/** A name no other plan of that side has. */
export function freeName(plans: Plan[], side: string, want: string): string {
  const taken = (n: string) => plans.some((p) => p.side === side && plainName(p.name) === plainName(n));
  let name = want;
  for (let k = 2; taken(name); k++) name = `${want} ${k}`;
  return name;
}

/** Plans by name in the books, finishes and "else" of that side follow a new name. */
export function renamed(plans: Plan[], i: number, name: string): Plan[] {
  const was = plans[i].name;
  const swap = (n: string) => (plainName(n) === plainName(was) ? name : n);
  return plans.map((p, j) => (j === i ? { ...p, name } : p.side !== plans[i].side ? p : { ...p, finish: p.finish.map(swap), otherwise: swap(p.otherwise), lines: swapIfNames(p.lines, swap) }));
}

/** A plan's lines the page doesn't edit that name a plan ("if contact at=.. name=B rush": the rest
 *  of the round by that one), with `swap` applied to the name. */
export const swapIfNames = (lines: string[], swap: (n: string) => string) =>
  lines.map((l) => {
    const m = /^(if\b.*? name=)(.+)$/.exec(l);
    return m ? m[1] + swap(m[2].trim()) : l;
  });

/** A group's number changed: waits for a group, and who the extra bots join, are by number. */
export function withoutGroup(p: Plan, gi: number): Plan {
  const to = (v: string | undefined) => (!v || !/^[1-9]\d*$/.test(v) ? v : Number(v) === gi + 1 ? undefined : Number(v) > gi + 1 ? String(Number(v) - 1) : v);
  return {
    ...p,
    opts: withOpt(p.opts, "extras", to(p.opts.extras)),
    groups: p.groups.filter((_, j) => j !== gi).map((g) => ({ ...g, stops: g.stops.map((s) => ({ ...s, opts: withOpt(s.opts, "group", to(s.opts.group)) })) })),
  };
}

export type Problem = { plan: number; kind: "noName" | "sameName" | "noWay"; group?: number; stop?: number };
/** What must be fixed before saving (noWay: only worth knowing). */
export function problemsOf(plans: Plan[], nav: NavGraph | null): Problem[] {
  const out: Problem[] = [];
  plans.forEach((p, i) => {
    if (!plainName(p.name)) out.push({ plan: i, kind: "noName" });
    else if (plans.some((q, j) => j < i && q.side === p.side && plainName(q.name) === plainName(p.name))) out.push({ plan: i, kind: "sameName" });
    if (nav) p.groups.forEach((g, gi) => g.stops.forEach((s, k) => k > 0 && nav.route(g.stops[k - 1].at, s.at).broken && out.push({ plan: i, kind: "noWay", group: gi, stop: k })));
  });
  return out;
}
