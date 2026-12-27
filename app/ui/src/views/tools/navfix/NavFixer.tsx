// Nav fixer: fix a map's bot nav by hand, the way cs_rats2's beams were fixed. Draw the
// areas the learner missed, link them (both ways, or one way for a drop), mark how bots move
// on them, name them; the problems list says what's still wrong. Save, then rebuild the bots'
// map knowledge, which is made for one nav.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { useDirty, useNav } from "../../../store";
import { deadEnd } from "../common/api";
import { useTools, useToolArg } from "../../../stores/tools";
import { Banner, BusyButton, Info, LoadError, Segmented, Skeleton, useAskText, useConfirm, useToast } from "../../../ui";
import { JobProgress } from "../../JobProgress";
import { Check, Loading } from "../common";
import { MapBrowser, NAV_MAP_FILTERS, rememberMap, type MapBadge } from "../common/MapBrowser";
import { ActionBar } from "../common/ActionBar";
import type { NavArea } from "../overlays";
import type { ToolProps } from "../registry";
import { useReportAddress } from "../common/address";
import { useMesh, useEntities } from "../toolsApi";
import { fmtVec } from "../viewer/coords";
import { canDraw3d, SceneBoundary } from "../viewer/Scene";
import { useModelMeshes } from "../viewer/World";
import { FixScene, LINK, type ColourBy, type Mode } from "./FixScene";
import { saveLayout, saveLinks, savedLayout, savedLinks, useFix, type Layout, type LinkShow, type ViewKind } from "./fixStore";
import { ATTRS, DIRS, editNav, findJumps, openFix, rebuildKnowledge, redoNav, reloadNav, saveNav, undoNav, REACH_FALLS, REACH_NEVER, REACH_OK, REACH_TRAP, type FixState, type Op, type Problem } from "./navfixApi";
import { HintsPanel } from "../common/HintsPanel";
import { isDirty, useHints } from "../common/hints";
import "./navfix.css";
import { serverList, serverText, tr, Trans, type Vars } from "../../../i18n";
import { ClipText } from "../common/ClipText";
import { JumpPanel } from "../panels/OverlayPanels";
import type { Jumps } from "../overlays";
import type { Vec3 } from "../viewer/coords";
const tx = (k: string, v?: Vars) => tr(k, v, "navfix");

export default function NavFixer({ maps }: ToolProps) {
  const arg = useToolArg();
  const [map, setMap] = useState<string | null>(arg);
  useReportAddress("navfix", map ? `navfix:${map}` : null);
  useEffect(() => {
    if (arg) setMap(arg);
  }, [arg]);
  useEffect(() => {
    if (map) rememberMap("navfix", map);
  }, [map]);
  if (!map)
    return (
      <MapBrowser
        tool="navfix"
        maps={maps}
        onPick={setMap}
        title={tx("pickMapFixNav")}
        note={<>{tx("mapsBotNav")} <Info text={tx("addWalkableSpotsBots")} /></>}
        action={tx("fixNavAction")}
        filter={(m, f) => !!(f ? f.nav : m.nav)}
        filters={NAV_MAP_FILTERS()}
        none={tx("noNavMaps")}
        badges={(_m, f) => {
          if (!f?.nav) return [];
          // (a nav for another version of the map: the browser's own problem badge says so)
          const b: MapBadge[] = [];
          if (f.lsv?.done) b.push({ text: tx("botsKnow"), tone: "ok" });
          return b;
        }}
      />
    );
  return <Fixer map={map} onBack={() => setMap(null)} />;
}

const isField = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));

const KINDS = (): [string, string][] => ([
  ["unreachable", tx("botsCantGetThere")],
  ["trap", tx("botsCantGetBackAlt")],
  ["falls", tx("falling")],
  ["ladder", tx("ladders")],
  ["cramped", tx("noRoomStand")],
  ["dangling", tx("brokenLinks")],
  ["self", tx("brokenLinks")],
  ["duplicate", tx("damagedAreas")],
  ["flat", tx("damagedAreas")],
]);
const kindLabel = (k: string) => KINDS().find((x) => x[0] === k)?.[1] ?? tx("otherProblems");

const HINTS = (): Record<Mode, string> => ({
  select: tx("clickAreaPickShift"),
  draw: tx("dragFloorDrawArea"),
  link: tx("clickAreaOneLeads"),
  hints: tx("clickMapPlaceHint"),
  jumps: tx("jumpsModeHint"),
});
const MODE_KEY: Record<Mode, string> = { select: "V", draw: "D", link: "L", hints: "H", jumps: "J" };
const MODE_NAME = (): Record<Mode, string> => ({ select: tx("select"), draw: tx("drawArea"), link: tx("link"), hints: tx("hints"), jumps: tx("jumpsMode") });

/** The middle and size of some areas (for F and Look at). */
function areasBox(st: FixState, ids: Iterable<number>): { at: [number, number, number]; size: number } | null {
  let lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const id of ids) {
    const a = st.nav.areas[st.nav.index.get(id) ?? -1];
    if (!a) continue;
    for (const p of [a.nw, a.se]) for (let k = 0; k < 3; k++) (lo[k] = Math.min(lo[k], p[k])), (hi[k] = Math.max(hi[k], p[k]));
  }
  if (!Number.isFinite(lo[0])) return null;
  return { at: [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2], size: Math.max(48, hi[0] - lo[0], hi[1] - lo[1]) };
}

function Fixer({ map, onBack }: { map: string; onBack: () => void }) {
  const qc = useQueryClient();
  const toast = useToast();
  const confirm = useConfirm();
  const webgl = useMemo(canDraw3d, []);
  const mesh = useMesh(webgl ? map : null);
  const ents = useEntities(map, mesh.isSuccess);
  const meshes = useModelMeshes(mesh.data ?? null, ents.data ?? []);
  const key = ["tools", "navfix", map];
  const q = useQuery({ queryKey: key, queryFn: ({ signal }) => openFix(map, signal), retry: false, refetchOnWindowFocus: false, staleTime: Infinity, gcTime: 0, structuralSharing: false });
  const st = q.data;

  const fly = useFix((s) => s.fly);
  const [layout, setLayoutState] = useState<Layout>(savedLayout);
  const setLayout = (l: Layout) => (setLayoutState(l), saveLayout(l));
  const [links, setLinksState] = useState<LinkShow>(savedLinks);
  const setLinks = (l: LinkShow) => (setLinksState(l), saveLinks(l));
  const [mode, setMode] = useState<Mode>("select");
  const [colourBy, setColourBy] = useState<ColourBy>("reach");
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [linkFrom, setLinkFrom] = useState<number | null>(null);
  const [oneWay, setOneWay] = useState(false);
  const [shown, setShown] = useState<Set<number>>(new Set());
  const [busy, setBusy] = useState<string | null>(null);
  const [lost, setLost] = useState(false);
  const [n, setN] = useState(0);
  const [rebuilding, setRebuilding] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);

  const hintsDirty = useHints(isDirty);
  useDirty("navfix", !!st?.dirty || hintsDirty);
  // the map's hints (maps/<map>.lsh): the same file the Map editor's Hints layer edits
  useEffect(() => void useHints.getState().load(map, true), [map]);
  useLayoutEffect(() => useFix.setState({ mode, busy: !!busy }), [mode, busy]);
  // "look at" asked for through Tools (a link to a spot, another tool): this page's cameras
  useEffect(() => {
    const take = (r: ReturnType<typeof useTools.getState>["lookAt"]) => {
      if (!r) return;
      useTools.setState({ lookAt: null });
      useFix.getState().look(r.point, r.size);
    };
    take(useTools.getState().lookAt);
    return useTools.subscribe((s) => take(s.lookAt));
  }, []);
  // a focus waiting for a view doesn't carry over to the next visit or map
  useEffect(() => () => useFix.setState({ focus: null }), [map]);
  // what was under the mouse goes with the view it was in
  useEffect(() => useFix.setState({ hoverArea: null, hoverPoint: null, hoverView: null, mouse: null, draft: null }), [map, layout]);

  // areas that went (an undo, a delete) leave the selection
  useEffect(() => {
    if (!st) return;
    setSelected((s) => {
      const keep = new Set([...s].filter((id) => st.nav.index.has(id)));
      return keep.size === s.size ? s : keep;
    });
    if (linkFrom !== null && !st.nav.index.has(linkFrom)) setLinkFrom(null);
  }, [st, linkFrom]);

  /** Runs a request that answers with the new state; one at a time, in the order asked: one asked
   *  for while another is on its way waits for it (a Ctrl+Z pressed as an edit's answer came in
   *  was dropped: the key handler still saw the edit as busy, and nothing was undone). A request
   *  whose `fn` answers undefined had nothing to do. */
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const act = useCallback(
    (label: string, fn: () => Promise<FixState | undefined>, after?: (s: FixState) => void) => {
      const run = async () => {
        setBusy(label);
        try {
          const s = await fn();
          if (!s) return;
          qc.setQueryData(key, s);
          if (s.notes?.length) toast(serverList(s, "notes").join(" "));
          after?.(s);
        } catch (e) {
          toast(e instanceof Error ? e.message : String(e), true);
        } finally {
          setBusy(null);
        }
      };
      const done = queue.current.then(run);
      queue.current = done;
      return done;
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [map, qc, toast],
  );
  const edit = useCallback((label: string, op: Op, after?: (s: FixState) => void) => act(label, () => editNav(map, op), after), [act, map]);
  /** The state as it is now (not as this render saw it: undo and redo check what's there when they run). */
  const now = () => qc.getQueryData<FixState>(key);
  const undo = () => act(tx("busy.undoing"), async () => (now()?.undo ? undoNav(map) : undefined));
  const undoRef = useRef(undo);
  undoRef.current = undo;
  /** "Added area 812 · Undo" after a change you might not have meant */
  const said = useCallback((text: string) => toast(text, false, { label: tx("undo"), run: () => void undoRef.current() }, 6000), [toast]);
  const redo = () => act(tx("busy.redoing"), async () => (now()?.redo ? redoNav(map) : undefined));
  const save = () =>
    act(tx("busy.saving"), () => saveNav(map), (s) => {
      setSaved(serverText(s, "message") || tx("saved"));
      // the map's jump links name nav areas: the save kept only the ones that still fit (said once, and kept in view)
      const jumps = serverText(s, "jumpsMessage");
      if (jumps) {
        setSaved(`${serverText(s, "message") || tx("saved")} ${jumps}`);
        toast(jumps, true);
      }
      // the map viewer's nav layer reads the file again
      void qc.invalidateQueries({ queryKey: ["tools", "nav", map] });
      void qc.invalidateQueries({ queryKey: ["tools", "jumps", map] });
      void qc.invalidateQueries({ queryKey: ["tools", "know", map] });
    });
  const startOver = async () => {
    if (st?.dirty && !(await confirm(tx("throwAwayChangesRead"), { ok: tx("startOver"), danger: true }))) return;
    setSaved(null);
    await act(tx("readingNav"), () => reloadNav(map));
  };
  const rebuild = async () => {
    if (busy) return;
    setBusy(tx("busy.starting"));
    try {
      await rebuildKnowledge(map);
      setRebuilding(true);
    } catch (e) {
      toast(e instanceof Error ? e.message : String(e), true);
    } finally {
      setBusy(null);
    }
  };
  // one click, one Undo step (QA4-T2 L1)
  const fixAll = async (list: Problem[]) => {
    const ops = list.flatMap((p) => (p.fix ? [p.fix.op] : []));
    if (ops.length) await edit(tx("busy.fixing"), ops.length === 1 ? ops[0] : { op: "batch", ops, label: tx("fixProblems", { count: ops.length }) });
  };
  const showReach = (r: number) => {
    if (!st) return;
    const ids = st.nav.areas.filter((_, i) => st.reach[i] === r).map((a) => a.id);
    setColourBy("reach");
    setShown(new Set(ids));
    setSelected(new Set());
  };
  // the Jumps mode: a click picks the link whose takeoff is by it, or starts a new link there, then ends it
  // (the app test-flies it; one that doesn't land reliably is refused with why)
  const jumpFrom = useFix((s) => s.jumpFrom);
  const jumpSel = useFix((s) => s.jumpSel);
  useEffect(() => {
    useFix.setState({
      jumpClick: (p, r) => {
        const cur = now();
        if (!cur || busy) return;
        const { jumpFrom: from } = useFix.getState();
        if (!from) {
          const i = cur.jumps.links.findIndex((l) => Math.hypot(l.takeoff[0] - p[0], l.takeoff[1] - p[1]) <= r && Math.abs(l.takeoff[2] - 36 - p[2]) < 64);
          if (i >= 0) return void useFix.setState({ jumpSel: i });
          return void useFix.setState({ jumpFrom: p, jumpSel: null });
        }
        void edit(tx("busy.tryingJump"), { op: "jumpadd", takeoff: from, landing: p }, (s) => {
          const l = s.jumps.links[s.jumps.links.length - 1];
          useFix.setState({ jumpFrom: null, jumpSel: s.jumps.links.length - 1 });
          if (l) said(tx("addedJump", { kind: tr(`viewer:jumpKindLower${l.kind}`), wins: l.wins }));
        }).then(() => useFix.getState().jumpFrom && useFix.setState({ jumpFrom: null }));
      },
    });
    return () => useFix.setState({ jumpClick: null });
  });
  useEffect(() => {
    if (mode !== "jumps") useFix.setState({ jumpFrom: null });
  }, [mode]);
  useEffect(() => useFix.setState({ jumpFrom: null, jumpSel: null }), [map]);
  // a waypoint file's jump marks the app found landing: all in as one step (each test-flown again)
  const addJumps = (picks: [Vec3, Vec3][]) => {
    if (!picks.length) return;
    const ops: Op[] = picks.map(([takeoff, landing]) => ({ op: "jumpadd", takeoff, landing }));
    void edit(tx("busy.tryingJump"), ops.length === 1 ? ops[0] : { op: "batch", ops, label: tx("addJumpLinksLabel", { count: ops.length }) }, () => said(tx("addedJumps", { count: ops.length })));
  };
  // "Find jumps for this map": a job; its links come in as one Undo step when it's done
  const [finding, setFinding] = useState(false);
  const find = async () => {
    if (busy) return;
    setBusy(tx("busy.starting"));
    try {
      await findJumps(map);
      setFinding(true);
    } catch (e) {
      toast(e instanceof Error ? e.message : String(e), true);
    } finally {
      setBusy(null);
    }
  };
  const delJump = (i: number) => {
    const l = st?.jumps.links[i];
    if (!l) return;
    void edit(tx("busy.deletingJump"), { op: "jumpdelete", from: l.from, to: l.to }, () => (useFix.setState({ jumpSel: null }), said(tx("deletedJump", { from: l.from, to: l.to }))));
  };

  const del = (ids: number[]) =>
    ids.length && edit(ids.length === 1 ? tx("deletingArea") : tx("deletingAreas"), { op: "delete", ids }, () => (setSelected(new Set()), said(ids.length === 1 ? tx("deletedArea", { ids: ids[0] }) : tx("deletedAreas", { count: ids.length }))));

  const onPick = useCallback(
    (id: number | null, shift: boolean) => {
      if (mode === "link") {
        if (id === null) return;
        if (linkFrom === null || linkFrom === id) return setLinkFrom(id === linkFrom ? null : id);
        const one = shift || oneWay;
        const from = linkFrom;
        void edit(one ? tx("makingDrop") : tx("busy.linking"), { op: "link", a: from, b: id, oneWay: one }, () => setLinkFrom(id));
        return;
      }
      setShown(new Set());
      if (id === null) return setSelected(new Set());
      setSelected((s) => {
        if (!shift) return new Set([id]);
        const next = new Set(s);
        if (next.has(id)) next.delete(id);
        else next.add(id);
        return next;
      });
    },
    [mode, linkFrom, oneWay, edit],
  );
  const onDraw = useCallback(
    (x: [number, number], y: [number, number], z: number) =>
      edit(tx("addingArea"), { op: "add", x, y, z, snap: true }, (s) => {
        if (s.newId == null) return;
        setSelected(new Set([s.newId]));
        said(tx("addedAreaLinkNeighbors", { newId: s.newId, round: Math.round(x[1] - x[0]), round2: Math.round(y[1] - y[0]) }));
      }),
    [edit, said],
  );

  // the views get handlers that never change and call the latest ones (their props can be a
  // frame behind: a click straight after pressing L must already link)
  const handlers = useRef({ onPick, onDraw });
  handlers.current = { onPick, onDraw };
  const pickNow = useCallback((id: number | null, shift: boolean) => handlers.current.onPick(id, shift), []);
  const drawNow = useCallback((x: [number, number], y: [number, number], z: number) => handlers.current.onDraw(x, y, z), []);

  // keys: undo/redo, delete, Esc, V/D/L for the modes, O/T/S for the view, F to look at the pick
  useEffect(() => {
    const on = (e: KeyboardEvent) => {
      if (isField(e.target) || document.querySelector(".sheet-backdrop")) return;
      const mod = e.metaKey || e.ctrlKey;
      // the Jumps mode: Delete takes the picked link out; Esc drops the takeoff, then the pick
      if (mode === "jumps" && !mod && !e.altKey) {
        const j = useFix.getState();
        if ((e.key === "Delete" || e.key === "Backspace") && j.jumpSel != null) return void (e.preventDefault(), delJump(j.jumpSel));
        if (e.key === "Escape" && (j.jumpFrom || j.jumpSel != null)) return void (e.preventDefault(), useFix.setState(j.jumpFrom ? { jumpFrom: null } : { jumpSel: null }));
      }
      // the Hints layer has its own undo, delete, Enter and Esc
      if (mode === "hints") {
        const h = useHints.getState();
        if (mod && e.key.toLowerCase() === "z") {
          e.preventDefault();
          if (e.shiftKey) h.redo();
          else h.undo();
          return;
        }
        if (!mod && !e.altKey) {
          if (e.key === "Enter" && h.route.length) return void (e.preventDefault(), h.finishRoute());
          if ((e.key === "Delete" || e.key === "Backspace") && h.sel != null) return void (e.preventDefault(), h.remove(h.sel));
          if (e.key === "Escape") {
            e.preventDefault();
            if (h.armed) h.set({ armed: null });
            else if (h.route.length) h.set({ route: [] });
            else if (h.sel != null) h.set({ sel: null });
            else setMode("select");
            return;
          }
        }
      }
      if (mod && e.key.toLowerCase() === "z") {
        e.preventDefault();
        if (e.shiftKey) void redo();
        else void undo();
        return;
      }
      if (mod && e.key.toLowerCase() === "y") {
        e.preventDefault();
        void redo();
        return;
      }
      if (mod || e.altKey) return;
      if (e.key === "Escape") {
        // one step back at a time: the link's start, then the tool, then the pick
        if (linkFrom !== null) setLinkFrom(null);
        else if (mode !== "select") setMode("select");
        else {
          setSelected(new Set());
          setShown(new Set());
        }
      } else if (e.code === "KeyF" && st) {
        const box = areasBox(st, selected.size ? selected : shown.size ? shown : linkFrom !== null ? [linkFrom] : []);
        const h = useFix.getState();
        if (box) h.look(box.at, box.size);
        else if (h.hoverPoint) h.look(h.hoverPoint, 128);
        else toast(tx("pickAreaFirstF"));
      } else if ((e.key === "Delete" || e.key === "Backspace") && selected.size && mode === "select") {
        e.preventDefault();
        void del([...selected]);
      } else if (e.code === "KeyV") setMode("select");
      else if (e.code === "KeyD") setMode("draw");
      else if (e.code === "KeyL") setMode("link");
      else if (e.code === "KeyH") setMode("hints");
      else if (e.code === "KeyJ") setMode("jumps");
      else if (e.code === "KeyO") setLayout("orbit");
      else if (e.code === "KeyT") setLayout("top");
      else if (e.code === "KeyS") setLayout(layout === "split" ? "orbit" : "split");
    };
    window.addEventListener("keydown", on);
    return () => window.removeEventListener("keydown", on);
  });
  useEffect(() => {
    if (mode !== "link") setLinkFrom(null);
  }, [mode]);

  const showProblem = (p: Problem) => {
    setShown(new Set(p.areas));
    if (p.areas.length) setSelected(new Set(p.areas.length <= 20 ? p.areas : []));
    const box = p.areas.length ? areasBox(st!, p.areas) : null;
    // (1.0.1: at least 256 wide, so a one-area problem is seen from above the room, not from inside a wall)
    useFix.getState().look(p.at, Math.max(256, Math.min(box?.size ?? 256, 1200)));
  };

  const failed = mesh.error instanceof Error ? mesh.error.message : q.error instanceof Error ? q.error.message : null;
  // the app said what's wrong (a damaged map or nav): the Map doctor, not "Try again" (QA4-T2 UX-M6)
  const stuck = deadEnd(mesh.error ?? q.error);
  const ready = mesh.data && st && !ents.isLoading;

  return (
    <div className="tools-page navfix-page">
      <div className="tools-bar">
        <span className="map-title">{map}</span>
        {st?.file && <span className="muted small-note">{st.file}</span>}
        <button className="btn small" onClick={async () => (!(st?.dirty || hintsDirty) || (await confirm(tx("leaveWithoutSavingChanges"), { ok: tx("leave"), danger: true }))) && onBack()}>
          {tx("otherMap")}
        </button>
        <span className="push" />
        <div className="navfix-tools" role="group" aria-label={tx("clicks")}>
          {(["select", "draw", "link", "hints", "jumps"] as Mode[]).map((m) => (
            <button key={m} type="button" aria-pressed={mode === m} disabled={m !== "select" && !ready} title={`${HINTS()[m]} (${MODE_KEY[m]})`} onClick={() => setMode(mode === m && m !== "select" ? "select" : m)}>
              {MODE_NAME()[m]}<kbd>{MODE_KEY[m]}</kbd>
            </button>
          ))}
        </div>
        <button className="btn" disabled={!st?.undo || !!busy} title={st?.undo ? tx("undoModZ", { undo: serverText(st, "undo") }) : tx("nothingUndo")} onClick={undo}>{tx("undo")}</button>
        <button className="btn" disabled={!st?.redo || !!busy} title={st?.redo ? tx("redoShiftModZ", { redo: serverText(st, "redo") }) : tx("nothingRedo")} onClick={redo}>{tx("redo")}</button>
      </div>
      {st?.nav.warning && <Banner>{st.nav.warning}</Banner>}
      {st?.nav.matchesMap === false && <Banner>{tx("navMadeDifferentVersion")}</Banner>}
      {!webgl ? (
        <LoadError title={tx("systemCantShow3d")} text={tx("lonerStrikeCouldntStart")} />
      ) : failed ? (
        <LoadError
          title={mesh.error ? tx("couldntOpen", { map }) : tx("couldntOpenSNav", { map })}
          text={failed}
          action={stuck ? { label: tx("checkMapDoctor"), run: () => useNav.getState().go("tools", `doctor:${map}`) } : undefined}
          onRetry={stuck ? undefined : () => (mesh.error ? void mesh.refetch() : void q.refetch())}
        />
      ) : (
        <div className="tools-viewer">
          <div className="tools-stage">
            <div className={`tools-canvas navfix-canvas navfix-${mode} navfix-layout-${layout}`}>
              {!ready ? (
                <div className="tools-overlay">
                  <Loading text={mesh.data ? tx("readingNav") : tx("readingMap")} />
                </div>
              ) : lost ? (
                <div className="tools-overlay">
                  <LoadError title={tx("n3dViewStopped")} text={tx("computersGraphicsStoppedDrawing")} onRetry={() => (setLost(false), setN((v) => v + 1))} />
                </div>
              ) : (
                <SceneBoundary key={n} fallback={<div className="tools-overlay"><LoadError title={tx("n3dViewStopped")} text={tx("computersGraphicsStoppedDrawing")} onRetry={() => setN((v) => v + 1)} /></div>}>
                  <div className="navfix-views">
                    {(layout === "split" ? (["top", "orbit"] as ViewKind[]) : [layout]).map((v) => (
                      // (one view keeps its canvas when it turns between 3D and top-down)
                      <div key={layout === "split" && v === "top" ? "two" : "one"} className="navfix-view" data-view={v}>
                        <FixScene
                          bundle={mesh.data!}
                          meshes={meshes}
                          map={map}
                          view={v}
                          nav={st!.nav}
                          reach={st!.reach}
                          colourBy={colourBy}
                          links={links}
                          mode={mode}
                          oneWay={oneWay}
                          selected={selected}
                          linkFrom={linkFrom}
                          shown={shown}
                          busy={!!busy}
                          onPick={pickNow}
                          onDraw={drawNow}
                          onLost={() => setLost(true)}
                          jumps={st!.jumps.links}
                        />
                        {layout === "split" && <span className="navfix-view-label">{v === "top" ? "Top-down" : "3D"}</span>}
                      </div>
                    ))}
                  </div>
                </SceneBoundary>
              )}
              {ready && !lost && <ModeChip mode={mode} linkFrom={linkFrom} oneWay={oneWay} setOneWay={setOneWay} onDone={() => setMode("select")} fly={fly && layout !== "top"} />}
              {ready && (
                <div className="navfix-cam">
                  <Segmented
                    options={[
                      ["orbit", <span key="o" title={tx("turnRoundMapO")}>3D</span>],
                      ["top", <span key="t" title={tx("straightDownNorthT")}>{tx("viewTop")}</span>],
                      ["split", <span key="s" title={tx("topDown3dSide")}>{tx("split")}</span>],
                    ]}
                    current={layout}
                    onPick={(v) => setLayout(v as Layout)}
                    label={tx("view")}
                  />
                  {layout !== "top" && <FlySwitch />}
                </div>
              )}
              {ready && st && <CursorHint st={st} mode={mode} linkFrom={linkFrom} oneWay={oneWay} />}
              {busy && (
                <div className="navfix-busy" role="status">
                  <span className="spinner" aria-hidden="true" />
                  {busy}
                </div>
              )}
            </div>
            <Status mode={mode} linkFrom={linkFrom} oneWay={oneWay} fly={fly && layout !== "top"} />
          </div>
          <aside className="tools-side">
            {!st ? (
              <section className="tools-panel"><Skeleton rows={4} /></section>
            ) : (
              <>
                {mode === "hints" && <HintsPanel map={map} where="navfix" onJumps={addJumps} />}
                {mode === "jumps" && <JumpsEdit st={st} sel={jumpSel} from={jumpFrom} busy={!!busy} onDelete={delJump} finding={finding} onFind={find} onFound={() => (setFinding(false), void q.refetch())} />}
                <ReachPanel st={st} colourBy={colourBy} setColourBy={setColourBy} links={links} setLinks={setLinks} onShow={showReach} />
                {mode !== "select" && mode !== "hints" && (
                  <section className="tools-panel navfix-mode">
                    <h3>{mode === "link" ? tx("linkAreas") : tx("drawAreaAlt")} <Info text={mode === "link" ? tx("clickAreaLinkOne") : tx("dragBoxFloorPlayers")} /></h3>
                    {mode === "link" ? (
                      <>
                        <p className="small-note">{linkFrom === null ? tx("clickAreaLink") : tx("areaClickAreaLeads", { linkFrom })}</p>
                        <Check checked={oneWay} onChange={setOneWay} label={tx("oneWayDrop")} title={tx("dropBotsCantClimb")} />
                      </>
                    ) : (
                      <p className="small-note"><Trans t={tx} k="dragOnTheFloorCorners" vars={{ button: fly && layout !== "top" ? tx("middle") : tx("right") }} /></p>
                    )}
                  </section>
                )}
                <Selection st={st} ids={[...selected]} busy={!!busy} edit={edit} del={del} />
                <Problems st={st} busy={!!busy} onShow={showProblem} edit={edit} fixAll={fixAll} />
                <Knowledge st={st} busy={busy} rebuilding={rebuilding} onRebuild={rebuild} onDone={() => (setRebuilding(false), void q.refetch())} />
              </>
            )}
          </aside>
        </div>
      )}
      {st && (
        <ActionBar
          dirty={st.dirty}
          working={busy}
          where={saved ?? (st.dirty ? (st.did ? tx("changesLast", { count: st.steps, last: serverText(st, "did") }) : tx("changes", { count: st.steps })) : st.file)}
          info={tx("savingKeepsNavFirst")}
          save={{ label: tx("saveNav"), onClick: save }}
          undo={startOver}
        />
      )}
    </div>
  );
}

/** The 3D view's camera: orbit round a point, or fly (hold right mouse + WASD) like the Map Viewer. */
function FlySwitch() {
  const fly = useFix((s) => s.fly);
  const setFly = useFix((s) => s.setFly);
  return (
    <Segmented
      options={[
        ["orbit", <span key="o" title={tx("dragTurnRoundPoint")}>{tx("orbit")}</span>],
        ["fly", <span key="f" title={tx("holdRightMouseLook")}>{tx("fly")}</span>],
      ]}
      current={fly ? "fly" : "orbit"}
      onPick={(v) => setFly(v === "fly")}
      label={tx("n3dCamera")}
    />
  );
}

function Status({ mode, linkFrom, oneWay, fly }: { mode: Mode; linkFrom: number | null; oneWay: boolean; fly: boolean }) {
  const hover = useTools((s) => s.hover);
  // Fly (a 3D view on screen): the right button looks, so drawing pans with the middle button or Shift+drag
  const hint = fly
    ? tx(`flyHint.${mode}`)
    : HINTS()[mode];
  return (
    <div className="tools-status" aria-live="off">
      <ClipText className="mono">{mode === "link" && linkFrom !== null ? tx("linkingAlt", { linkFrom, oneWay: oneWay ? tx("oneWay") : "" }) : ""}</ClipText>
      <ClipText className="tools-hover mono">{hover ? <>{hover.label}{hover.point && <span className="muted"> {tx("atPoint", { point: fmtVec(hover.point) })}</span>}</> : ""}</ClipText>
      <span className="tools-hint">{hint}</span>
    </div>
  );
}

/** What clicks do now, on the view itself: easy to miss in the bar when you're looking at the map. */
function ModeChip({ mode, linkFrom, oneWay, setOneWay, onDone, fly }: { mode: Mode; linkFrom: number | null; oneWay: boolean; setOneWay: (v: boolean) => void; onDone: () => void; fly: boolean }) {
  if (mode === "select") return null;
  return (
    <div className={`navfix-chip navfix-chip-${mode}`} role="status" data-mode={mode}>
      <strong>{mode === "draw" ? tx("drawingAreas") : mode === "hints" ? tx("mapHints") : mode === "jumps" ? tx("jumpsMode") : tx("linking")}</strong>
      <span className="navfix-chip-text">
        {mode === "draw"
          ? tx("dragFloorDragPans", { button: fly ? tx("middle") : tx("right") })
          : mode === "hints"
            ? tx("likeWaypointsTopNav")
          : mode === "jumps"
            ? tx("jumpsChip")
            : linkFrom === null
            ? tx("clickAreaLinkAlt")
            : tx("clickAreaLeadsAlt", { linkFrom })}
      </span>
      {mode === "link" && (
        <span className="seg navfix-chip-seg" role="group" aria-label={tx("linkDirection")}>
          <button type="button" aria-pressed={!oneWay} onClick={() => setOneWay(false)} title={tx("botsWalkBothWays")}>{tx("bothWays")}</button>
          <button type="button" aria-pressed={oneWay} onClick={() => setOneWay(true)} title={tx("dropBotsCantClimbAlt")}>{tx("oneWayAlt")}</button>
        </span>
      )}
      <button type="button" className="btn small" onClick={onDone} title={tx("backSelectEsc")}><Trans t={tx} k="doneEsc" components={{ kbd: <kbd /> }} /></button>
    </div>
  );
}

/** A short line next to the mouse while drawing or linking: the box's size and whether it
 *  snapped, or what the next click links. */
function CursorHint({ st, mode, linkFrom, oneWay }: { st: FixState; mode: Mode; linkFrom: number | null; oneWay: boolean }) {
  const mouse = useFix((s) => s.mouse);
  const view = useFix((s) => s.hoverView);
  const area = useFix((s) => s.hoverArea);
  const draft = useFix((s) => s.draft);
  const shift = useShift();
  if (mode === "select" || mode === "hints" || mode === "jumps" || !mouse || !view) return null;
  let text: string;
  let tone = "";
  if (mode === "draw") {
    if (draft && (draft.w || draft.h)) {
      text = tx("text", { round: Math.round(draft.w), round2: Math.round(draft.h), snapped: draft.snapped ? tx("linedAreaNext") : "" });
      tone = draft.snapped ? "snap" : "";
    } else text = tx("dragDrawArea");
  } else if (linkFrom === null) text = area !== null ? tx("linkArea", { area }) : tx("clickAreaStart");
  else if (area === null || area === linkFrom) text = area === linkFrom ? tx("nowClickAreaLeads") : tx("clickAreaLeads");
  else {
    const a = st.nav.areas[st.nav.index.get(linkFrom) ?? -1];
    const there = !!a?.conns.flat().includes(area);
    const back = !!st.nav.areas[st.nav.index.get(area) ?? -1]?.conns.flat().includes(linkFrom);
    const one = oneWay || shift;
    text = there && (one ? !back : back) ? tx("alreadyLinked", { linkFrom, area }) : tx("text2", { linkFrom, arrow: one ? "→" : "↔", area, direction: one ? tx("oneWayDropAlt") : tx("bothWaysAlt") });
    tone = one ? "out" : "link";
  }
  const host = document.querySelector(".navfix-canvas")?.getBoundingClientRect();
  const left = mouse.x - (host?.left ?? 0) + 16;
  const top = mouse.y - (host?.top ?? 0) + 18;
  return (
    <div className={`navfix-hint ${tone ? `navfix-hint-${tone}` : ""}`} style={{ left, top }} aria-hidden="true">
      {text}
    </div>
  );
}

function useShift() {
  const [on, setOn] = useState(false);
  useEffect(() => {
    const f = (e: KeyboardEvent) => setOn(e.shiftKey);
    window.addEventListener("keydown", f);
    window.addEventListener("keyup", f);
    return () => {
      window.removeEventListener("keydown", f);
      window.removeEventListener("keyup", f);
    };
  }, []);
  return on;
}

// ---- the picked areas ------------------------------------------------------------------------

type Edit = (label: string, op: Op, after?: (s: FixState) => void) => Promise<void> | void;

function Selection({ st, ids, busy, edit, del }: { st: FixState; ids: number[]; busy: boolean; edit: Edit; del: (ids: number[]) => void }) {
  const askText = useAskText();
  const areas = ids.map((id) => st.nav.areas[st.nav.index.get(id) ?? -1]).filter(Boolean) as NavArea[];
  if (!areas.length)
    return (
      <section className="tools-panel">
        <h3>{tx("areas")}</h3>
        <p className="small-note muted"><Trans t={tx} k="areasClickOneToChange" vars={{ count: st.nav.areas.length }} /></p>
      </section>
    );
  const bits = st.nav.attrBits;
  const one = areas.length === 1 ? areas[0] : null;
  const placeOf = (a: NavArea) => (a.place ? st.nav.places[a.place - 1] ?? "" : "");
  const places = new Set(areas.map(placeOf));
  const place = places.size === 1 ? [...places][0] : null;
  const setPlace = async (v: string) => {
    let name = v;
    if (v === "\u0000new") {
      const typed = await askText(tx("nameAreasBotsSay"), { label: tx("placeName"), max: 63, placeholder: tx("catwalk") }, { ok: tx("name") });
      if (typed === null || !typed.trim()) return;
      name = typed.trim();
    }
    await edit(tx("busy.naming"), { op: "place", ids, name });
  };
  return (
    <section className="tools-panel">
      <h3>{one ? tx("area", { id: one.id }) : tx("areasAlt", { count: areas.length })}</h3>
      {one && <AreaFacts st={st} a={one} busy={busy} edit={edit} />}
      <h4>{tx("botsMove")}</h4>
      <div className="navfix-attrs">
        {ATTRS().map((t) => {
          const bit = bits[t.bit];
          const all = areas.every((a) => a.attr & bit);
          const some = areas.some((a) => a.attr & bit);
          return (
            <label key={t.bit} className="navfix-attr" title={t.help}>
              <input
                type="checkbox"
                checked={all}
                ref={(el) => el && (el.indeterminate = some && !all)}
                disabled={busy}
                onChange={() => void edit(all ? tx("busy.unmarking") : tx("busy.marking"), all ? { op: "attr", ids, clear: bit } : { op: "attr", ids, set: bit })}
              />
              {t.label}
            </label>
          );
        })}
      </div>
      <label className="tools-field">
        {tx("place")}
        <select value={place ?? "\u0000mixed"} disabled={busy} onChange={(e) => void setPlace(e.target.value)}>
          {place === null && <option value={"\u0000mixed"}>{tx("different")}</option>}
          <option value="">{tx("none")}</option>
          {st.nav.places.map((p) => <option key={p} value={p}>{p}</option>)}
          <option value={"\u0000new"}>{tx("newName")}</option>
        </select>
      </label>
      <div className="row">
        <button className="btn small danger" disabled={busy} onClick={() => del(ids)}>{one ? tx("deleteArea") : tx("deleteAreas", { count: areas.length })}</button>
        <button className="btn small" title="F" onClick={() => {
          const box = areasBox(st, ids);
          if (box) useFix.getState().look(box.at, box.size);
        }}>{tx("look")}</button>
      </div>
    </section>
  );
}

function AreaFacts({ st, a, busy, edit }: { st: FixState; a: NavArea; busy: boolean; edit: Edit }) {
  const i = st.nav.index.get(a.id)!;
  const [box, setBox] = useState(() => boxOf(a));
  useEffect(() => setBox(boxOf(a)), [a]);
  const reach = st.reach[i];
  const oneWay = new Set(st.nav.oneWay.map(([x, y]) => `${x}>${y}`));
  const out = a.conns.flatMap((ids, d) => ids.map((id) => ({ id, d, back: !oneWay.has(`${a.id}>${id}`) })));
  // links into this area that don't go back: drops into it
  const into = st.nav.areas.filter((o) => oneWay.has(`${o.id}>${a.id}`)).map((o) => o.id);
  const num = (k: keyof typeof box) => (
    <input type="number" step={1} value={box[k]} aria-label={k} onChange={(e) => setBox({ ...box, [k]: e.target.value })} />
  );
  const apply = () => {
    const v = Object.fromEntries(Object.entries(box).map(([k, s]) => [k, Number(s)])) as Record<keyof typeof box, number>;
    if (Object.values(v).some((x) => !Number.isFinite(x))) return;
    void edit(tx("movingArea"), { op: "reshape", id: a.id, x: [v.x0, v.x1], y: [v.y0, v.y1], z: v.z, snap: true });
  };
  const changed = JSON.stringify(box) !== JSON.stringify(boxOf(a));
  return (
    <>
      <p className="small-note muted">
        <Trans t={tx} k="unitsFloorAt" vars={{ round: Math.round(a.se[0] - a.nw[0]), round2: Math.round(a.se[1] - a.nw[1]), round3: Math.round(Math.min(a.nw[2], a.se[2], a.neZ, a.swZ)), place: a.place ? ` · ${st.nav.places[a.place - 1]}` : "", reach: reach === REACH_NEVER ? tx("botsCantGet") : reach === REACH_TRAP ? tx("botsCantGetBack") : reach === REACH_FALLS ? tx("botsGetFallingNo") : "", hiding: a.hiding.length ? tx("hidingSpot", { count: a.hiding.length }) : "" }} />
      </p>
      <h4>
        {tx("links")} <Info text={tx("botsWalkAreaOnes")} />
      </h4>
      {out.length || into.length ? (
        <ul className="tools-links navfix-links">
          {out.map((l) => (
            <li key={`${l.id}-${l.d}`}>
              <span>{l.back ? "↔" : "↓"} {l.id} <span className="muted">({DIRS[l.d]}{l.back ? "" : tx("oneWayNote")})</span></span>
              <button className="btn small" disabled={busy} title={tx("removeLinkBothWays")} onClick={() => void edit(tx("busy.unlinking"), { op: "unlink", a: a.id, b: l.id, both: true })}>{tx("unlink")}</button>
            </li>
          ))}
          {into.map((id) => (
            <li key={`in-${id}`}>
              <span><Trans t={tx} k="fromADropIntoThis" vars={{ id }} components={{ span: <span className="muted" /> }} /></span>
              <button className="btn small" disabled={busy} onClick={() => void edit(tx("busy.unlinking"), { op: "unlink", a: id, b: a.id, both: false })}>{tx("unlink")}</button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="small-note">{tx("noLinksBotsCant")}</p>
      )}
      <details className="navfix-box">
        <summary>{tx("positionSize")}</summary>
        <div className="navfix-grid">
          <span>x</span>{num("x0")}{num("x1")}
          <span>y</span>{num("y0")}{num("y1")}
          <span>{tx("floorLabel")}</span>{num("z")}<span />
        </div>
        <div className="row">
          <button className="btn small" disabled={busy || !changed} onClick={apply}>{tx("move")}</button>
          <button className="btn small" disabled={busy} title={tx("dropCornerFloorBelow")} onClick={() => void edit(tx("busy.snapping"), { op: "reshape", id: a.id, x: [a.nw[0], a.se[0]], y: [a.nw[1], a.se[1]], snap: true })}>{tx("snapFloor")}</button>
        </div>
      </details>
    </>
  );
}

function boxOf(a: NavArea) {
  const r = (v: number) => String(Math.round(v * 100) / 100);
  return { x0: r(Math.min(a.nw[0], a.se[0])), x1: r(Math.max(a.nw[0], a.se[0])), y0: r(Math.min(a.nw[1], a.se[1])), y1: r(Math.max(a.nw[1], a.se[1])), z: r(Math.min(a.nw[2], a.se[2], a.neZ, a.swZ)) };
}

// ---- problems --------------------------------------------------------------------------------

function Problems({ st, busy, onShow, edit, fixAll }: { st: FixState; busy: boolean; onShow: (p: Problem) => void; edit: Edit; fixAll: (list: Problem[]) => Promise<void> }) {
  const [open, setOpen] = useState<Record<string, boolean>>({});
  const groups = new Map<string, Problem[]>();
  for (const p of st.problems) groups.set(kindLabel(p.kind), [...(groups.get(kindLabel(p.kind)) ?? []), p]);
  return (
    <section className="tools-panel">
      <h3>
        {tx("problems")} <span className="muted small-note">{st.problems.length + st.moreProblems || ""}</span>
        <Info text={tx("checkedAfterChangeAreas")} />
      </h3>
      {st.checkNote && <p className="small-note muted">{serverText(st, "checkNote")}</p>}
      {!st.problems.length ? (
        <p className="small-note navfix-clear">{tx("nothingFoundBotsReach")}</p>
      ) : (
        [...groups.entries()].map(([label, list]) => {
          const isOpen = open[label] ?? groups.size <= 2;
          const fixable = list.filter((p) => p.fix);
          return (
            <div key={label} className={`navfix-group navfix-${list[0].kind}`}>
              <div className="navfix-group-head">
                <button className="navfix-group-btn" aria-expanded={isOpen} onClick={() => setOpen({ ...open, [label]: !isOpen })}>
                  <span className="navfix-caret" aria-hidden="true">{isOpen ? "▾" : "▸"}</span>
                  {label} <span className="muted">{list.length}</span>
                </button>
                {fixable.length > 1 && <button className="btn small" disabled={busy} title={tx("oneUndoTakesAll")} onClick={() => void fixAll(fixable)}><Trans t={tx} k="fix" vars={{ count: fixable.length }} /></button>}
              </div>
              {isOpen && (
                <ul className="navfix-problems">
                  {list.map((p, i) => (
                    <li key={`${p.kind}-${p.areas[0] ?? i}-${i}`} className={`navfix-problem navfix-${p.kind}`} title={serverText(p, "hint")}>
                      <span>{serverText(p, "text")}</span>
                      <div className="row">
                        <button className="btn small" onClick={() => onShow(p)}>{tx("showMe")}</button>
                        {p.fix && <button className="btn small primary" disabled={busy} onClick={() => void edit(tx("busy.fixing"), p.fix!.op)}>{serverText(p.fix, "label")}</button>}
                        <Info text={serverText(p, "hint")} />
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          );
        })
      )}
      {st.moreProblems > 0 && <p className="small-note muted"><Trans t={tx} k="andMoreNotListed" vars={{ moreProblems: st.moreProblems }} /></p>}
    </section>
  );
}

// ---- the reach check -------------------------------------------------------------------------

function ReachPanel({ st, colourBy, setColourBy, links, setLinks, onShow }: { st: FixState; colourBy: ColourBy; setColourBy: (c: ColourBy) => void; links: LinkShow; setLinks: (l: LinkShow) => void; onShow: (r: number) => void }) {
  const n = [0, 0, 0, 0];
  for (const r of st.reach) if (r >= 0 && r <= 3) n[r]++;
  const total = st.reach.length || 1;
  const rows: [number, string, string][] = [
    [REACH_OK, "k-ok", tx("botsGetBack")],
    [REACH_NEVER, "k-never", tx("cantGet")],
    [REACH_TRAP, "k-trap", tx("cantGetBack")],
    [REACH_FALLS, "k-falls", tx("falling")],
  ];
  return (
    <section className="tools-panel">
      <h3>
        {tx("reachCheck")} <Info text={tx("spawnsAlongLinksLadders")} />
      </h3>
      <div className="navfix-bar" aria-hidden="true">
        {rows.map(([r, cls]) => n[r] > 0 && <i key={r} className={cls} style={{ flexGrow: n[r] / total }} />)}
      </div>
      <ul className="navfix-reach">
        {rows.map(([r, cls, label]) => (
          <li key={r}>
            <button className="navfix-reach-row" disabled={!n[r]} onClick={() => onShow(r)}>
              <i className={cls} /> {label} <span className="push">{n[r]}</span>
            </button>
          </li>
        ))}
      </ul>
      <div className="tools-field">
        <span>{tx("colors")}</span>
        <Segmented label={tx("colors")} values="reach place moves" labels={[tx("colorReach"), tx("colorPlaces"), tx("colorMoves")].join("|")} current={colourBy} onPick={(v) => setColourBy(v as ColourBy)} />
      </div>
      <div className="tools-field">
        <span>{tx("links")} <Info text={tx("pickedLinksAreaUnder")} /></span>
        <Segmented label={tx("links")} values="picked all" labels={[tx("linksPicked"), tx("linksAll")].join("|")} current={links} onPick={(v) => setLinks(v as LinkShow)} />
      </div>
      <p className="navfix-legend small-note" aria-label={tx("linkColors")}>
        <span><i style={{ background: LINK.both }} />{tx("bothWaysNote")}</span>
        <span><i style={{ background: LINK.out }} />{tx("oneWayOut")}</span>
        <span><i style={{ background: LINK.into }} />{tx("drop")}</span>
      </p>
    </section>
  );
}

// ---- the bots' map knowledge -----------------------------------------------------------------

function Knowledge({ st, busy, rebuilding, onRebuild, onDone }: { st: FixState; busy: string | null; rebuilding: boolean; onRebuild: () => void; onDone: () => void }) {
  const k = st.knowledge;
  const status = !k
    ? tx("botsHaventStudiedMap")
    : k.fits && k.done
      ? tx("dateMadeNav")
      : k.fits
        ? tx("halfDoneNavBots")
        : st.dirty
          ? tx("madeNavBeforeChanges")
          : tx("madeOldNavRebuild");
  const needed = !k || !k.fits || !k.done;
  return (
    <section className="tools-panel">
      <h3>
        {tx("botKnowledge")} <Info text={tx("botsWorkNavSightlines")} />
      </h3>
      <p className="small-note">{status}</p>
      {rebuilding ? (
        <JobProgress title={tx("botsStudyingNewNav")} onEnd={onDone} onClose={onDone} />
      ) : (
        <>
          <BusyButton
            className="btn"
            busy={busy === tx("busy.starting")}
            busyLabel={tx("starting")}
            label={tx("rebuildBotKnowledge")}
            disabled={!!busy || st.dirty || !st.rebuild.can || !needed}
            onClick={onRebuild}
          />
          <p className="small-note muted navfix-row">
            {!st.rebuild.can && st.rebuild.why ? serverText(st.rebuild, "why") : tx("takes", { about: serverText(st.rebuild, "about") })}
            <Info text={tx("hiddenServerComputerLoads", { about: serverText(st.rebuild, "about"), count: st.nav.areas.length })} />
          </p>
        </>
      )}
    </section>
  );
}

/** The Jumps mode's panel: how many links, the picked one (with Delete), and how to add one. */
function JumpsEdit({ st, sel, from, busy, onDelete, finding, onFind, onFound }: { st: FixState; sel: number | null; from: Vec3 | null; busy: boolean; onDelete: (i: number) => void; finding: boolean; onFind: () => void; onFound: () => void }) {
  const j = st.jumps;
  const off = j.noArea + j.offArea;
  const l = sel != null ? j.links[sel] : undefined;
  const jumps: Jumps = { found: true, file: "", folder: "", source: "own", links: j.links, badLines: 0, extra: 0, noArea: j.noArea, offArea: j.offArea, walkable: j.walkable, hasNav: true, navMatches: null, checked: null, deadlyDrop: 400 };
  return (
    <section className="tools-panel navfix-jumps" aria-label={tx("jumpsMode")} data-testid="navfix-jumps">
      <h3>{tx("jumpLinksTitle")} <Info text={tx("jumpLinksHelp")} /></h3>
      <p className="small-note muted">
        {j.links.length ? tx("jumpLinksCount", { count: j.links.length }) : j.file ? tx("jumpLinksNoneLeft") : tx("jumpLinksNone")}
        {j.edited ? ` ${tx("jumpLinksEdited")}` : ""}
      </p>
      {off > 0 && <p className="small-note tools-warn">{tx("jumpLinksOff", { count: off })}</p>}
      {finding ? (
        <JobProgress title={tx("findingJumps")} onEnd={onFound} onClose={onFound} />
      ) : (
        <div className="navfix-row">
          <button type="button" className="btn small" disabled={busy} onClick={onFind}>{tx("findJumps")}</button>
          <Info text={tx("findJumpsHelp")} />
        </div>
      )}
      {!finding && j.lastFind?.said && <p className="small-note muted" data-testid="last-find">{j.lastFind.said}</p>}
      {(j.byHand?.added || j.byHand?.removed) ? <p className="small-note muted">{tx("jumpsByHand", { added: j.byHand?.added ?? 0, removed: j.byHand?.removed ?? 0 })}</p> : null}
      <p className="small-note">{from ? tx("jumpPickLanding", { xyz: fmtVec(from) }) : tx("jumpPickTakeoff")}</p>
      {l && sel != null && (
        <>
          <JumpPanel jumps={jumps} nav={st.nav} index={sel} look={(p, size) => useFix.getState().look(p, size)} />
          <button type="button" className="btn small danger" disabled={busy} onClick={() => onDelete(sel)}>{tx("deleteJump")}</button>
        </>
      )}
    </section>
  );
}
