// Tactics: plans for a map's bots (docs/notes/Tactics.md). Plans on the left, the map in the
// middle with the open plan's groups on it, the plan's settings on the right; the playbook (which
// plan when) and the map's saved throws are tabs of their own. Nothing is kept until Save.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { confirmLeave, useDirty, useNav, useSaveOnQuit } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { Banner, BusyButton, LoadError, Segmented, useAskText, useConfirm, useToast } from "../../../ui";
import { Empty, Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, useBusy } from "../common/api";
import { useReportAddress } from "../common/address";
import { discardDraft, DraftBanner, useDraft } from "../common/drafts";
import { MapBrowser, NAV_MAP_FILTERS, rememberMap } from "../common/MapBrowser";
import { NewSheet } from "../common/StudioKit";
import type { Nav } from "../overlays";
import type { ToolProps } from "../registry";
import { useNavData } from "../toolsApi";
import type { Shown } from "../callouts/TopDown";
import type { Vec3 } from "../viewer/coords";
import { planTest } from "../health/planTest";
import { useMakeClock } from "./clock";
import { PlanForm, type Arm } from "./PlanForm";
import { COLORS, Floor, PlanOverlay, PlayBar, type Pick } from "./PlanMap";
import { placeWords } from "./places";
import { Playbook } from "./Playbook";
import { blankPlan, freeName, fromTemplate, placesOf, problemsOf, stop, swapIfNames } from "./plans";
import { preview } from "./preview";
import { NavGraph } from "./route";
import { Throws } from "./Throws";
import { addShared, cleanName, clone, headCount, loadBuiltin, loadMarks, loadResults, loadShared, loadTactics, plainName, saveTactics, throwsOf, withOpt, type Book, type Builtin, type Doc, type Group, type Mark, type Plan, type Result, type SharedPlans, type Side, type TacticsFile, type Template, type Throw } from "./tacticsApi";
import { copyIn, groupsOf, playsOf } from "./builtin";
import { BuiltinHead, BuiltinList, ReplaceChoice, type Version } from "./BuiltinList";
import "../callouts/callouts.css";
import "./tactics.css";
import { hasText, serverText, tr, type Vars } from "../../../i18n";
import { shortcut } from "../../../i18n/keys";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");
/** words the locale has for an id, else the English that came with it */
const named = (key: string, english: string) => (hasText(key, "tactics") ? tx(key) : english);

export default function Tactics({ maps }: ToolProps) {
  const arg = useToolArg();
  const [map, setMap] = useState<string | null>(arg);
  useReportAddress("tactics", map ? `tactics:${map}` : null);
  useEffect(() => {
    if (arg) setMap(arg);
  }, [arg]);
  useEffect(() => {
    if (map) rememberMap("tactics", map);
  }, [map]);
  if (!map) return <MapBrowser tool="tactics" maps={maps} onPick={setMap} title={tx("pickMap")} note={tx("pickMapNote")} action={tx("makePlans")} filter={(m, f) => !!(f ? f.nav : m.nav)} filters={NAV_MAP_FILTERS()} none={tx("noNavMaps")} />;
  return <Open key={map} map={map} onMap={setMap} />;
}

function Open({ map, onMap }: { map: string; onMap: (m: string | null) => void }) {
  const file = useQuery({ queryKey: ["tools", "tactics", map], queryFn: () => loadTactics(map), retry: false, refetchOnWindowFocus: true });
  const nav = useNavData(map, true);
  const results = useQuery({ queryKey: ["tools", "tactics", map, "results"], queryFn: () => loadResults(map), retry: false, staleTime: 30_000 });
  const shared = useQuery({ queryKey: ["tools", "tactics", map, "shared"], queryFn: () => loadShared(map), retry: false, staleTime: 30_000 });
  const marks = useQuery({ queryKey: ["tools", "tactics", map, "marks"], queryFn: () => loadMarks(map), retry: false, staleTime: Infinity });
  // (the map's built-in playbook, read-only: none until it's read, and the page works without)
  const builtin = useQuery({ queryKey: ["tools", "tactics", map, "builtin"], queryFn: () => loadBuiltin(map), retry: false, staleTime: 30_000 });
  const bad = file.isError ? file : nav.isError ? nav : null;
  if (bad)
    return (
      <div className="tools-page">
        <div className="tools-bar"><span className="map-title">{map}</span><button type="button" className="btn small" onClick={() => onMap(null)}>{tx("otherMap")}</button></div>
        <LoadError title={tx("couldntOpen", { map })} text={errorText(bad.error, tx("couldntLoad"))} onRetry={() => void bad.refetch()} />
      </div>
    );
  if (!file.data || !nav.data || !marks.data) return <div className="tools-page"><div className="tools-stage co-empty"><Loading text={tx("reading", { map })} /></div></div>;
  if (!nav.data.areas.length)
    return (
      <div className="tools-page">
        <div className="tools-bar"><span className="map-title">{map}</span><button type="button" className="btn small" onClick={() => onMap(null)}>{tx("otherMap")}</button></div>
        <Empty title={tx("noNav")} text={tx("noNavOne")}>
          <button type="button" className="btn primary" onClick={() => useNav.getState().go("tools", `doctor:${map}`)}>{tx("openDoctor")}</button>
        </Empty>
      </div>
    );
  return <Editor map={map} file={file.data} nav={nav.data} marks={marks.data} results={results.data ?? []} shared={shared.data?.plans ?? []} builtin={builtin.data ?? null} onMap={onMap} />;
}

const docOf = (f: TacticsFile): Doc => ({ ...clone({ plans: f.plans, books: f.books, gone: [], names: {} }), replace: f.replace === "both" ? "both" : "sides" });
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
const isSide = (s: string): s is Side => s === "t" || s === "ct";

/** The document and its steps back. Edits with the same key, close together, are one step. */
function useDoc(start: Doc) {
  const [h, setH] = useState<{ past: Doc[]; now: Doc; next: Doc[] }>({ past: [], now: start, next: [] });
  const last = useRef<{ key: string; at: number } | null>(null);
  const edit = useCallback((f: (d: Doc) => Doc, key?: string) => {
    const at = Date.now();
    const joined = !!key && last.current?.key === key && at - last.current.at < 1500;
    last.current = key ? { key, at } : null;
    setH((x) => {
      const now = f(x.now);
      return now === x.now ? x : { past: joined && x.past.length ? x.past : [...x.past, x.now].slice(-100), now, next: [] };
    });
  }, []);
  const undo = useCallback(() => {
    last.current = null;
    setH((x) => (x.past.length ? { past: x.past.slice(0, -1), now: x.past[x.past.length - 1], next: [x.now, ...x.next] } : x));
  }, []);
  const redo = useCallback(() => {
    last.current = null;
    setH((x) => (x.next.length ? { past: [...x.past, x.now], now: x.next[0], next: x.next.slice(1) } : x));
  }, []);
  const reset = useCallback((now: Doc) => {
    last.current = null;
    setH({ past: [], now, next: [] });
  }, []);
  return { doc: h.now, canUndo: h.past.length > 0, canRedo: h.next.length > 0, edit, undo, redo, reset };
}

function Editor({ map, file, nav, marks, results, shared, builtin, onMap }: { map: string; file: TacticsFile; nav: Nav; marks: Mark[]; results: Result[]; shared: SharedPlans["plans"]; builtin: Builtin | null; onMap: (m: string | null) => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const clock = useMakeClock();
  const [saved, setSaved] = useState<Doc>(() => docOf(file));
  const { doc, canUndo, canRedo, edit, undo, redo, reset } = useDoc(saved);
  const [tab, setTab] = useState<"plans" | "book" | "throws">("plans");
  const [side, setSide] = useState<Side>(() => (doc.plans.some((p) => p.side === "t") || !doc.plans.some((p) => p.side === "ct") ? "t" : "ct"));
  const [sel, setSel] = useState<Record<Side, number>>(() => ({ t: doc.plans.findIndex((p) => p.side === "t"), ct: doc.plans.findIndex((p) => p.side === "ct") }));
  const [picked, setPicked] = useState<Pick | null>(null);
  const [arm, setArm] = useState<Arm | null>(null);
  const [making, setMaking] = useState(false);
  /** a built-in plan open instead of one's own (by side and name), and which version of the book is shown */
  const [view, setView] = useState<{ side: Side; name: string } | null>(null);
  const [wantVer, setVer] = useState<Version | null>(null);
  /** the open plan's name before it was typed over: what names it follows once it's typed */
  const was = useRef<{ i: number; name: string } | null>(null);

  // ---- the map
  const graph = useMemo(() => new NavGraph(nav), [nav]);
  const places = useMemo(() => {
    const at = new Map<string, { p: Vec3; n: number }>();
    nav.areas.forEach((a, i) => {
      const name = a.place ? nav.places[a.place - 1] : "";
      if (!name) return;
      const c = nav.centres[i];
      const x = at.get(name) ?? { p: [0, 0, 0] as Vec3, n: 0 };
      at.set(name, { p: [x.p[0] + c[0], x.p[1] + c[1], x.p[2] + c[2]], n: x.n + 1 });
    });
    return placesOf(graph, marks, new Map([...at].map(([k, v]) => [k, [v.p[0] / v.n, v.p[1] / v.n, v.p[2] / v.n] as Vec3])));
  }, [graph, nav, marks]);
  // the map's own bomb sites and spawns, by its zones (not the nav's names)
  const landmarks = useMemo(() => {
    const mid = (m: Mark): Vec3 => [(m.lo[0] + m.hi[0]) / 2, (m.lo[1] + m.hi[1]) / 2, m.lo[2]];
    const sites = marks.filter((m) => m.kind === "bomb");
    return [
      ...sites.map((m, i) => ({ at: mid(m), name: tx("near.site", { site: (m.label ?? "").replace(/^.*\b([A-Z])$/, "$1") || String.fromCharCode(65 + i) }) })),
      ...marks.filter((m) => m.kind === "t" || m.kind === "ct").map((m) => ({ at: mid(m), name: tx(`near.${m.kind}`) })),
    ];
  }, [marks]);
  /** the nav has no place names at all: stops are named by what's near */
  const unnamed = !nav.areas.some((a) => a.place && nav.places[a.place - 1]);
  const placeOf = useCallback(
    (p: Vec3) => {
      const i = graph.areaAt(p[0], p[1], p[2]);
      let name = i >= 0 && nav.areas[i].place ? nav.places[nav.areas[i].place - 1] : "";
      if (!name) {
        // (an area without a name: the nearest that has one)
        let best = 500;
        nav.areas.forEach((a, j) => {
          const d = Math.hypot(nav.centres[j][0] - p[0], nav.centres[j][1] - p[1], (nav.centres[j][2] - p[2]) * 2);
          if (a.place && d < best) [best, name] = [d, nav.places[a.place - 1]];
        });
      }
      if (name) return placeWords(name);
      // (no name near: a bomb site or spawn that is, else none)
      const near = landmarks.map((l) => ({ ...l, d: Math.hypot(l.at[0] - p[0], l.at[1] - p[1]) })).filter((l) => l.d < 900).sort((a, b) => a.d - b.d)[0];
      return near ? near.name : tx("somewhere");
    },
    [graph, nav, landmarks],
  );

  // ---- what's open
  const sides = doc.plans.map((p, i) => ({ p, i })).filter(({ p }) => p.side === side);
  const index = sides.some(({ i }) => i === sel[side]) ? sel[side] : (sides[0]?.i ?? -1);
  const plan: Plan | null = doc.plans[index] ?? null;
  // the built-in playbook (read-only): the version bots play now, unless another is picked
  const ver: Version = wantVer ?? (builtin?.playing === "main" && builtin.versions?.main ? "main" : "pro");
  const bset = builtin?.kind === "era" ? builtin.versions?.[ver] ?? builtin.versions?.pro ?? builtin.versions?.main ?? null : null;
  const bShips = !!bset && !!builtin?.sides?.[side];
  const bPlans = bShips ? bset!.plans.filter((p) => p.side === side) : [];
  const bBook = bShips ? bset!.books.find((b) => b.side === side) : undefined;
  // (a side with none of one's own: its first built-in plan is shown, so the map isn't empty)
  const bFirst = groupsOf(bPlans, bBook)[0]?.plans[0] ?? null;
  const viewing: Plan | null = (view?.side === side ? bPlans.find((p) => p.name === view.name) : undefined) ?? (!sides.length ? bFirst : null);
  /** what each side plays with the plans as they are here, once saved (one's own a side at a time, or on both sides) */
  const plays = builtin ? playsOf(doc, builtin) : { t: "none" as const, ct: "none" as const };
  /** what the map and the form show: a built-in plan being looked at, else the open one of one's own */
  const shown: Plan | null = viewing ?? plan;
  const look = (name: string) => {
    setView({ side, name });
    setPicked(null);
    setArm(null);
    clock.seek(0);
  };
  const open = (i: number, s: Side = side) => {
    setView(null);
    setSide(s);
    setSel((x) => ({ ...x, [s]: i }));
    setPicked(null);
    setArm(null);
    clock.seek(0);
  };
  // (a site whose name is on the map already needs no letter there)
  const marked = useMemo(() => places.sites.filter((s) => !nav.places.includes(`Bombsite${s.id}`)), [places, nav]);
  const ok = (p: Pick | null, at: Plan | null) => (p && at?.groups[p.group]?.[p.kind][p.i] ? p : null);
  const pick = ok(picked, shown);
  const armed = arm && !viewing && plan?.groups[arm.group] ? arm : null;
  const throws = useMemo(() => file.throws.filter((t) => !doc.gone.includes(t.opts.id)).map((t) => ({ ...t, name: doc.names[t.opts.id] ?? t.name })), [file.throws, doc.gone, doc.names]);
  const pv = useMemo(() => (shown && shown.groups.length && shown.groups.every((g) => g.stops.length) ? preview(shown, graph, throws) : null), [shown, graph, throws]);
  const problems = useMemo(() => problemsOf(doc.plans, graph), [doc.plans, graph]);
  const errors = problems.filter((p) => p.kind !== "noWay");

  const dirty = !same(doc, saved);
  useDirty("tactics", dirty);
  // (what the game wrote meanwhile, with nothing unsaved here: shown)
  useEffect(() => {
    const now = docOf(file);
    if (!dirty && !same(now, saved)) {
      setSaved(now);
      reset(now);
    }
  }, [file]); // eslint-disable-line react-hooks/exhaustive-deps

  // ---- editing
  const editPlan = (next: Plan, key?: string) => edit((d) => ({ ...d, plans: d.plans.map((p, j) => (j === index ? next : p)) }), key && `${index}.${key}`);
  const rename = (name: string) => {
    if (!plan) return;
    if (was.current?.i !== index) was.current = { i: index, name: plan.name };
    editPlan({ ...plan, name }, "name");
  };
  /** The names that say the plan just renamed (books, finishes, "else") follow it. */
  const settled = (d: Doc, w = was.current): Doc => {
    const p = w && d.plans[w.i];
    const trimmed = d.plans.some((x) => x.name !== x.name.trim()) ? { ...d, plans: d.plans.map((x) => (x.name !== x.name.trim() ? { ...x, name: x.name.trim() } : x)) } : d;
    if (!w || !p || !plainName(p.name) || plainName(p.name) === plainName(w.name)) return trimmed;
    const swap = (n: string) => (plainName(n) === plainName(w.name) ? p.name.trim() : n);
    return {
      ...trimmed,
      plans: trimmed.plans.map((x) => (x.side === p.side ? { ...x, finish: x.finish.map(swap), otherwise: swap(x.otherwise), lines: swapIfNames(x.lines, swap) } : x)),
      books: trimmed.books.map((b) => (b.side === p.side ? { ...b, lines: b.lines.map((l) => ({ ...l, plan: swap(l.plan) })) } : b)),
    };
  };
  const nameDone = () => {
    // (kept now: the edit may run after it's cleared)
    const w = was.current;
    was.current = null;
    edit((d) => settled(d, w), `${index}.name`);
  };
  const editList = (p: Pick, f: (l: Group["stops"]) => Group["stops"], key?: string) => plan && editPlan({ ...plan, groups: plan.groups.map((g, j) => (j === p.group ? { ...g, [p.kind]: f(g[p.kind]) } : g)) }, key);
  const move = (p: Pick, to: Vec3) => editList(p, (l) => l.map((s, j) => (j === p.i ? { ...s, at: to } : s)), `move.${p.group}.${p.kind}.${p.i}`);
  const removeStop = (p: Pick) => {
    // (where a group sets off from stays)
    if (p.kind === "stops" && p.i === 0) return;
    setPicked(null);
    editList(p, (l) => l.filter((_, j) => j !== p.i));
  };
  const place = (x: number, y: number) => {
    if (!plan || viewing) return;
    if (!armed) return setPicked(null);
    const g = plan.groups[armed.group];
    const list = g[armed.kind];
    if (list.length >= file.limits.stops) return setArm(null);
    const near = list[list.length - 1] ?? g.stops[g.stops.length - 1];
    const at = graph.snap(x, y, graph.areasAt(x, y).length > 1 ? near?.at[2] : undefined);
    editList({ ...armed, i: 0 }, (l) => [...l, stop(at)]);
    setPicked({ ...armed, i: list.length });
    setArm(null);
  };

  const add = (made: Plan[], s: Side) => {
    edit((d) => ({ ...d, plans: [...d.plans, ...made] }));
    open(doc.plans.length, s);
    setTab("plans");
  };
  const full = doc.plans.length >= file.limits.plans;
  /** plans for another mode's sides (seekers, guards...): kept as they are, not edited here */
  const modePlans = doc.plans.filter((p) => !isSide(p.side)).length;
  const templates = file.templates.filter((t) => t.side === side);
  const create = (id: string) => {
    setMaking(false);
    const [tid, siteId] = id.split("@");
    const t = templates.find((x) => x.id === tid);
    if (!t) return add([blankPlan(graph, places, side, freeName(doc.plans, side, tx("newPlan")), tx("everyone"))], side);
    const site = places.sites.find((s) => s.id === (siteId ?? "")) ?? places.sites[0];
    const call = (x: Template) => [named(`templates.${x.id}.name`, x.name), x.side === "t" && places.sites.length > 1 ? site.id : ""].filter(Boolean).join(" ");
    const make = (x: Template, name: string) => fromTemplate(graph, places, x, site, name, (g) => named(`groups.${g}`, g));
    const first = make(t, freeName(doc.plans, side, call(t)));
    const made = [first];
    // (the plans it can finish with come too, when they aren't there yet)
    for (const f of t.finish ?? []) {
      const x = file.templates.find((y) => y.id === f && y.side === side);
      if (!x) continue;
      const name = call(x);
      first.finish.push(name);
      if (!doc.plans.some((p) => p.side === side && plainName(p.name) === plainName(name)) && doc.plans.length + made.length < file.limits.plans) made.push(make(x, name));
    }
    add(made, side);
    if (made.length > 1) toast(tx("madeToo", { plans: made.slice(1).map((p) => p.name).join(", ") }));
  };
  const duplicate = () => plan && add([{ ...clone(plan), name: freeName(doc.plans, plan.side, plan.name) }], side);
  // ---- the built-in playbook: copied into one's own, then theirs to change (nothing is kept until Save)
  const copyBuiltin = (names: string[] | null) => {
    if (!bset || !builtin) return;
    const r = copyIn(doc, bset, side, names, { plans: file.limits.plans, book: file.limits.book ?? 32, name: file.limits.name });
    const changed = r.added > 0 || r.doc.books !== doc.books;
    if (changed) edit(() => r.doc);
    const at = r.first ? r.doc.plans.findIndex((p) => p.side === side && p.name === r.first) : -1;
    if (at >= 0) open(at, side);
    setTab("plans");
    if (!changed) return toast(r.full ? tx("builtin.full", { plans: file.limits.plans, book: file.limits.book ?? 32 }) : tx("builtin.already"), r.full);
    const words = [tx("builtin.copied")];
    // (with "Your plans replace: Both sides", saving plans of one's own turns the book off for both sides: say so when
    // the other side's would stop now; with just their sides, the other side keeps its built-in plans)
    const other: Side = side === "t" ? "ct" : "t";
    if (doc.replace === "both" && !builtin.own && builtin.sides?.[other] && !doc.plans.some((p) => p.side === other)) words.push(tx("builtin.otherSideOff", { side: other.toUpperCase() }));
    if (r.full) words.push(tx("builtin.full", { plans: file.limits.plans, book: file.limits.book ?? 32 }));
    toast(words.join(" "), r.full);
  };
  const remove = async () => {
    if (!plan || !(await ask(tx("removeAsk", { plan: plan.name || tx("unnamed") }), { ok: tx("removePlan"), danger: true }))) return;
    const i = index;
    edit((d) => ({ ...d, plans: d.plans.filter((_, j) => j !== i) }));
    setSel((x) => {
      const shift = (n: number) => (n > i ? n - 1 : n);
      const next = { t: shift(x.t), ct: shift(x.ct) };
      const left = sides.filter((y) => y.i !== i).map((y) => shift(y.i));
      return { ...next, [side]: left.find((n) => n >= i) ?? left[left.length - 1] ?? -1 };
    });
    setPicked(null);
    setArm(null);
    clock.seek(0);
  };
  const removeThrow = async (t: Throw, used: number) => {
    if (used && !(await ask(tx("throws.removeAsk", { name: t.name, count: used }), { ok: tx("remove"), danger: true }))) return;
    const drop = (token: string) => token !== `#${t.opts.id}`;
    const without = (l: Group["stops"]) => l.map((s) => (s.opts.throw ? { ...s, opts: withOpt(s.opts, "throw", throwsOf(s).filter(drop).join(",")) } : s));
    edit((d) => ({ ...d, gone: [...d.gone, t.opts.id], plans: used ? d.plans.map((p) => ({ ...p, groups: p.groups.map((g) => ({ ...g, stops: without(g.stops), post: without(g.post) })) })) : d.plans }));
  };
  const renameThrow = async (t: Throw) => {
    const typed = await askText(tx("throws.renameOne", { name: t.name }), { label: tx("throws.newName"), placeholder: t.name, max: file.limits.name }, { ok: tx("throws.rename") });
    const name = cleanName(typed ?? "", file.limits.name).trim();
    if (typed === null || name === t.name) return;
    if (!plainName(name)) return toast(tx("throws.badName"), true);
    if (throws.some((x) => x.opts.id !== t.opts.id && plainName(x.name) === plainName(name))) return toast(tx("throws.sameName"), true);
    edit((d) => ({ ...d, names: { ...d.names, [t.opts.id]: name } }));
  };
  const editBook = (b: Book, key?: string) => edit((d) => ({ ...d, books: [...d.books.filter((x) => x.side !== b.side), ...(b.lines.length ? [b] : [])] }), key);

  // ---- saving
  const put = async (): Promise<boolean> => {
    const d = settled(doc);
    const bad = problemsOf(d.plans, null)[0];
    if (bad) {
      showProblem(bad.plan);
      toast(tx(`problem.${bad.kind}`), true);
      return false;
    }
    const r = await saveTactics(map, d);
    if (r.error || !r.plans) {
      toast(serverText(r) || tx("couldntSave"), true);
      return false;
    }
    was.current = null;
    const now = docOf(r);
    setSaved(now);
    reset(now);
    qc.setQueryData(["tools", "tactics", map], r);
    // (whether plans of one's own now turn the built-in book off)
    void qc.invalidateQueries({ queryKey: ["tools", "tactics", map, "builtin"] });
    return true;
  };
  const save = () => run(tx("saving"), async () => (await put()) && toast(tx("saved")));
  // the plans that came with the map: the person's to add (what's unsaved here is saved first)
  const addThem = () =>
    run(tx("shared.adding"), async () => {
      if (dirty && !(await put())) return;
      const r = await addShared(map);
      if (r.error) return toast(serverText(r), true);
      const added = r.added ?? shared.length;
      const now = await loadTactics(map).catch(() => null);
      if (now) {
        setSaved(docOf(now));
        reset(docOf(now));
        qc.setQueryData(["tools", "tactics", map], now);
      }
      await qc.invalidateQueries({ queryKey: ["tools", "tactics", map, "shared"] });
      if (r.full) toast(tx("shared.full", { count: r.full, max: file.limits.plans }), true);
      else toast(tx("shared.added", { count: added }));
    });
  const showProblem = (i: number) => {
    const s = doc.plans[i]?.side;
    if (s && isSide(s)) open(i, s);
    setTab("plans");
  };
  useSaveOnQuit("tactics", put, () => void discardDraft("tactics"));
  useDraft("tactics", dirty, () => ({ name: map, data: { map, doc } }));
  // (Save and leave, Leave, or Stay; leaving forgets the recovery copy)
  const leave = async (to: string | null) => (await confirmLeave(ask)) && onMap(to);

  useEffect(() => {
    const key = (e: globalThis.KeyboardEvent) => {
      const t = e.target as HTMLElement;
      if (document.querySelector(".sheet-backdrop")) return;
      const mod = e.metaKey || e.ctrlKey;
      const k = e.key.toLowerCase();
      if (mod && k === "s") {
        e.preventDefault();
        if (dirty && !working) void save();
        return;
      }
      const typing = t.tagName === "TEXTAREA" || (t instanceof HTMLInputElement && !["range", "checkbox"].includes(t.type));
      if (typing) return;
      if (mod && (k === "z" || k === "y")) {
        e.preventDefault();
        if (k === "y" || e.shiftKey) redo();
        else undo();
      } else if (e.key === "Escape") {
        setArm(null);
        setPicked(null);
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  const go = async (section: "bots" | "maps" | "tools", to?: string) => (await confirmLeave(ask)) && useNav.getState().go(section, to);
  const overlay = (v: Shown) =>
    shown && pv ? <PlanOverlay v={v} plan={shown} nav={graph} pv={pv} clock={clock} sites={marked} saved={throws} picked={pick} onPick={setPicked} onMove={viewing ? () => {} : move} onRemove={viewing ? () => {} : removeStop} readOnly={!!viewing} /> : null;
  const summary = (p: Plan) => p.groups.map((g, i) => `${g.count} ${g.name || tx("groupN", { n: i + 1 })}`).join(", ");
  // (a template for each site: the one thing to choose is which)
  const twoSites = places.sites.length > 1 && places.sites.every((s) => s.id);
  const cards = (siteId: string) => templates.map((t) => ({ id: siteId ? `${t.id}@${siteId}` : t.id, title: named(`templates.${t.id}.name`, t.name), text: named(`templates.${t.id}.text`, "") }));
  const [wantSite, setWantSite] = useState("");
  const siteFor = places.sites.some((s) => s.id === wantSite) ? wantSite : twoSites ? places.sites[0].id : "";

  return (
    <div className="tools-page tc-page">
      <DraftBanner<{ map?: string; doc?: Doc }>
        tool="tactics"
        hidden={dirty}
        onRecover={(d) => {
          if (!d.doc || !Array.isArray(d.doc.plans)) return false;
          if (d.map && d.map !== map) {
            // (another map's: there, where it's asked again)
            onMap(d.map);
            return false;
          }
          const back = d.doc;
          edit((now) => ({ plans: back.plans, books: back.books ?? [], gone: back.gone ?? [], names: back.names ?? {}, replace: back.replace === "both" || back.replace === "sides" ? back.replace : now.replace }));
        }}
      />
      <div className="tools-bar">
        <span className="map-title">{map}</span>
        <button type="button" className="btn small" onClick={() => void leave(null)}>{tx("otherMap")}</button>
        <Segmented label={tx("parts")} values="plans book throws" labels={[tx("tabs.plans"), tx("tabs.book"), tx("tabs.throws")].join("|")} current={tab} onPick={(v) => (setTab(v as typeof tab), setArm(null), clock.pause())} />
        {tab !== "throws" && <Segmented label={tx("team")} values="t ct" labels="T|CT" current={side} onPick={(v) => open(sel[v as Side], v as Side)} />}
        <span className="push" />
        <button type="button" className="btn" onClick={undo} disabled={!canUndo} title={shortcut("Mod+Z")}>{tx("undo")}</button>
        <button type="button" className="btn" onClick={redo} disabled={!canRedo} title={shortcut("Mod+Shift+Z")}>{tx("redo")}</button>
      </div>
      {shared.length > 0 && !doc.plans.some((p) => isSide(p.side)) && (
        <Banner action={<BusyButton className="btn small primary" busy={working === tx("shared.adding")} disabled={!!working} label={tx("shared.add")} busyLabel={tx("shared.adding")} onClick={addThem} />}>
          {tx("shared.found", { count: shared.length, names: shared.map((p) => p.name).join(", ") })}
        </Banner>
      )}
      {builtin?.kind === "mode" && !!builtin.mode?.plans.length && <Banner>{tx(doc.replace === "both" ? "builtin.modeBook" : "builtin.modeBookSides", { names: builtin.mode.plans.map((p) => p.name).join(", ") })}</Banner>}
      {file.skipped.length > 0 && <Banner>{tx("skipped", { count: file.skipped.length })}</Banner>}
      {file.newer && <Banner>{tx("newer")}</Banner>}

      {tab === "throws" ? (
        <Throws map={map} nav={nav} throws={throws} plans={doc.plans} placeOf={placeOf} onRemove={(t, used) => void removeThrow(t, used)} onRename={(t) => void renameThrow(t)} />
      ) : tab === "book" ? (
        <Playbook side={side} plans={sides.map((x) => x.p)} book={doc.books.find((b) => b.side === side)} max={file.limits.book ?? 32} onChange={editBook} />
      ) : (
        <div className="tc-grid">
          <nav className="tc-plans" aria-label={tx("tabs.plans")}>
            <button type="button" className={`btn${sides.length ? "" : " primary"}`} disabled={full} title={full ? tx("plansFull", { count: file.limits.plans }) : undefined} onClick={() => setMaking(true)}>{tx("newPlanButton")}</button>
            {sides.map(({ p, i }) => (
              <button key={i} type="button" className={`tc-plan${errors.some((e) => e.plan === i) ? " bad" : ""}`} aria-pressed={i === index && !viewing} onClick={() => open(i)}>
                <strong>{p.name.trim() || tx("unnamed")}</strong>
                <span>{[tx("bots", { count: headCount(p) }), tx(`whenShort.${["pistol", "broke"].includes(p.opts.when) ? p.opts.when : "any"}`)].join(" · ")}</span>
                <span className="tc-plan-groups" title={summary(p)}>{p.groups.map((g, gi) => <i key={gi} style={{ background: COLORS[gi % COLORS.length], flexGrow: g.count }} />)}</span>
              </button>
            ))}
            {full && <p className="tc-plans-note small-note muted">{tx("plansFull", { count: file.limits.plans })}</p>}
            {modePlans > 0 && <p className="tc-plans-note small-note muted" title={tx("modePlansInfo")}>{tx("modePlans", { count: modePlans })}</p>}
            {builtin && <ReplaceChoice b={builtin} value={doc.replace} plays={plays} onPick={(v) => edit((d) => (d.replace === v ? d : { ...d, replace: v }))} busy={!!working} />}
            {builtin && <BuiltinList side={side} b={builtin} plays={plays} ver={ver} onVer={(v) => (setVer(v), setPicked(null), clock.seek(0))} plans={bPlans} book={bBook} viewing={viewing?.name ?? null} onLook={look} onCopyAll={() => copyBuiltin(null)} busy={!!working} />}
          </nav>
          <div className="tools-stage">
            <Floor map={map} nav={nav} overlay={overlay} onMap={place} placing={!!armed} />
            {!shown && (
              <div className="tc-start">
                <Empty title={tx(`start.${side}`)} text={tx("start.text")}><button type="button" className="btn primary" onClick={() => setMaking(true)}>{tx("newPlanButton")}</button></Empty>
              </div>
            )}
            {armed && <div className="co-brush" role="status">{tx("placing", { group: plan?.groups[armed.group].name || tx("groupN", { n: armed.group + 1 }) })}</div>}
            {shown && pv && <PlayBar key={viewing ? `b:${viewing.name}` : index} plan={shown} pv={pv} clock={clock} />}
          </div>
          {viewing && builtin ? (
            <PlanForm
              key={`b${side}${ver}${viewing.name}`} map={map} plan={viewing} others={bPlans.filter((p) => p !== viewing)} limits={file.limits} saved={throws} nav={graph} placeOf={placeOf}
              problems={[]} picked={pick} arm={null} result={results.find((r) => r.side === viewing.side && plainName(r.plan) === plainName(viewing.name))}
              onEdit={() => {}} onName={() => {}} onNameDone={() => {}} onPick={setPicked} onArm={() => {}} onRemove={() => {}}
              locked={<BuiltinHead b={builtin} plan={viewing} book={bBook} ver={ver} replace={doc.replace} sides={plays} onCopy={() => copyBuiltin([viewing.name])} busy={!!working} />}
            />
          ) : plan && (
            <PlanForm
              key={`${side}${index}`} map={map} plan={plan} others={sides.filter((x) => x.i !== index).map((x) => x.p)} limits={file.limits} saved={throws} nav={graph} placeOf={placeOf}
              problems={problems.filter((x) => x.plan === index)} picked={pick} arm={armed} result={results.find((r) => r.side === plan.side && plainName(r.plan) === plainName(plan.name))}
              onEdit={(n, key) => (clock.pause(), editPlan(n, key))} onName={rename} onNameDone={nameDone} onPick={setPicked} onArm={setArm}
              onDuplicate={full ? undefined : duplicate} onRemove={() => void remove()}
              onNames={unnamed ? () => void go("tools", `callouts:${map}`) : undefined}
            />
          )}
        </div>
      )}

      {making && (
        <NewSheet
          title={tx(`newTitle.${side}`)}
          groups={[{ cards: [{ id: "blank", title: tx("templates.blank.name"), text: tx("templates.blank.text"), wide: true }, ...cards(siteFor)] }]}
          extra={twoSites && <p className="tc-site-pick"><span>{tx("whichSite")}</span><Segmented label={tx("whichSite")} options={places.sites.map((s) => [s.id, s.id] as const)} current={siteFor} onPick={setWantSite} /></p>}
          onPick={create}
          onClose={() => setMaking(false)}
        />
      )}

      <ActionBar
        dirty={dirty}
        errors={errors.length}
        working={working}
        where={errors.length ? <button type="button" className="link inline" onClick={() => showProblem(errors[0].plan)}>{tx(`problem.${errors[0].kind}`)}</button> : tx("savedWhere")}
        info={tx("saveInfo")}
        save={{ onClick: save, busyLabel: tx("saving"), title: shortcut("Mod+S") }}
        undo={() => reset(saved)}
        actions={[{ label: tx("test"), title: tx(dirty ? "testSaves" : "testNote"), disabled: !doc.plans.some((p) => isSide(p.side)), onClick: () => run(tx("saving"), async () => (!dirty || (await put())) && (planTest.ask = { map, t: plan?.side === "t" ? plan.name : "none", ct: plan?.side === "ct" ? plan.name : "none" }, setTimeout(() => useNav.getState().go("tools", `health:${map}`)))) }]}
        more={[
          { label: tx("shared.addMenu", { count: shared.length }), note: shared.map((p) => p.name).join(", "), hidden: !shared.length, onClick: addThem },
          { label: tx("setting"), note: tx("settingNote"), onClick: () => go("bots") },
          { label: tx("toServers"), note: tx("toServersNote"), onClick: () => go("maps") },
        ]}
      />
    </div>
  );
}
