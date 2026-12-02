// Nav fixer (Beta): fix a map's bot nav by hand, the way cs_rats2's beams were fixed. Draw the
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
import { MapBrowser, rememberMap, type MapBadge } from "../common/MapBrowser";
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
import { ATTRS, DIRS, editNav, openFix, rebuildKnowledge, redoNav, reloadNav, saveNav, undoNav, REACH_FALLS, REACH_NEVER, REACH_OK, REACH_TRAP, type FixState, type Op, type Problem } from "./navfixApi";
import { HintsPanel } from "../common/HintsPanel";
import { isDirty, useHints } from "../common/hints";
import "./navfix.css";
import { tr, Trans, type Vars } from "../../../i18n";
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
        title={tx("pickAMapToFix")}
        note={<>{tx("onlyMapsWithABot")} <Info text={tx("addTheWalkableSpotsThe")} /></>}
        action="Fix nav"
        filter={(m, f) => !!(f ? f.nav : m.nav)}
        none="None of your maps has a bot nav yet. The map doctor can teach bots a map; then it shows up here."
        badges={(_m, f) => {
          if (!f?.nav) return [];
          const b: MapBadge[] = [];
          if (f.nav.matchesMap === false) b.push({ text: tx("navForAnotherVersion"), tone: "bad" });
          if (f.lsv?.done) b.push({ text: tx("botsKnowIt"), tone: "ok" });
          return b;
        }}
      />
    );
  return <Fixer map={map} onBack={() => setMap(null)} />;
}

const isField = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));

const KINDS = (): [string, string][] => ([
  ["unreachable", tx("botsCanTGetThere")],
  ["trap", tx("botsCanTGetBack2")],
  ["falls", tx("onlyByFallingIn")],
  ["ladder", "Ladders"],
  ["cramped", tx("noRoomToStand")],
  ["dangling", tx("brokenLinks")],
  ["self", tx("brokenLinks")],
  ["duplicate", tx("damagedAreas")],
  ["flat", tx("damagedAreas")],
]);
const kindLabel = (k: string) => KINDS().find((x) => x[0] === k)?.[1] ?? "Other";

const HINTS = (): Record<Mode, string> => ({
  select: tx("clickAnAreaToPick"),
  draw: tx("dragOnTheFloorTo"),
  link: tx("clickAnAreaThenThe"),
  hints: tx("clickTheMapToPlace"),
});
const MODE_KEY: Record<Mode, string> = { select: "V", draw: "D", link: "L", hints: "H" };
const MODE_NAME = (): Record<Mode, string> => ({ select: "Select", draw: tx("drawArea"), link: "Link", hints: "Hints" });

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

  /** Runs a request that answers with the new state; one at a time. */
  const act = useCallback(
    async (label: string, fn: () => Promise<FixState>, after?: (s: FixState) => void) => {
      if (busy) return;
      setBusy(label);
      try {
        const s = await fn();
        qc.setQueryData(key, s);
        if (s.notes?.length) toast(s.notes.join(" "));
        after?.(s);
      } catch (e) {
        toast(e instanceof Error ? e.message : String(e), true);
      } finally {
        setBusy(null);
      }
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [busy, map, qc, toast],
  );
  const edit = useCallback((label: string, op: Op, after?: (s: FixState) => void) => act(label, () => editNav(map, op), after), [act, map]);
  const undo = () => st?.undo && act("Undoing…", () => undoNav(map));
  const undoRef = useRef(undo);
  undoRef.current = undo;
  /** "Added area 812 · Undo" after a change you might not have meant */
  const said = useCallback((text: string) => toast(text, false, { label: tx("undo"), run: () => void undoRef.current() }, 6000), [toast]);
  const redo = () => st?.redo && act("Redoing…", () => redoNav(map));
  const save = () =>
    act("Saving…", () => saveNav(map), (s) => {
      setSaved(s.message ?? "Saved.");
      // the map viewer's nav layer reads the file again
      void qc.invalidateQueries({ queryKey: ["tools", "nav", map] });
      void qc.invalidateQueries({ queryKey: ["tools", "know", map] });
    });
  const startOver = async () => {
    if (st?.dirty && !(await confirm(tx("throwAwayYourChangesAnd"), { ok: tx("startOver"), danger: true }))) return;
    setSaved(null);
    await act(tx("readingTheNav"), () => reloadNav(map));
  };
  const rebuild = async () => {
    if (busy) return;
    setBusy("Starting…");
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
    if (ops.length) await edit("Fixing…", ops.length === 1 ? ops[0] : { op: "batch", ops, label: tx("fixProblems", { count: ops.length }) });
  };
  const showReach = (r: number) => {
    if (!st) return;
    const ids = st.nav.areas.filter((_, i) => st.reach[i] === r).map((a) => a.id);
    setColourBy("reach");
    setShown(new Set(ids));
    setSelected(new Set());
  };
  const del = (ids: number[]) =>
    ids.length && edit(ids.length === 1 ? tx("deletingTheArea") : tx("deletingTheAreas"), { op: "delete", ids }, () => (setSelected(new Set()), said(ids.length === 1 ? tx("deletedArea", { v1: ids[0] }) : tx("deletedAreas", { count: ids.length }))));

  const onPick = useCallback(
    (id: number | null, shift: boolean) => {
      if (mode === "link") {
        if (id === null) return;
        if (linkFrom === null || linkFrom === id) return setLinkFrom(id === linkFrom ? null : id);
        const one = shift || oneWay;
        const from = linkFrom;
        void edit(one ? tx("makingTheDrop") : "Linking…", { op: "link", a: from, b: id, oneWay: one }, () => setLinkFrom(id));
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
      edit(tx("addingTheArea"), { op: "add", x, y, z, snap: true }, (s) => {
        if (s.newId == null) return;
        setSelected(new Set([s.newId]));
        said(tx("addedAreaLinkItTo", { newId: s.newId, round: Math.round(x[1] - x[0]), round2: Math.round(y[1] - y[0]) }));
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
        else toast(tx("pickAnAreaFirstThen"));
      } else if ((e.key === "Delete" || e.key === "Backspace") && selected.size && mode === "select") {
        e.preventDefault();
        void del([...selected]);
      } else if (e.code === "KeyV") setMode("select");
      else if (e.code === "KeyD") setMode("draw");
      else if (e.code === "KeyL") setMode("link");
      else if (e.code === "KeyH") setMode("hints");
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
        <button className="btn small" onClick={async () => (!(st?.dirty || hintsDirty) || (await confirm(tx("leaveWithoutSavingYourChanges"), { ok: "Leave", danger: true }))) && onBack()}>
          {tx("otherMap")}
        </button>
        <span className="push" />
        <div className="navfix-tools" role="group" aria-label={tx("whatClicksDo")}>
          {(["select", "draw", "link", "hints"] as Mode[]).map((m) => (
            <button key={m} type="button" aria-pressed={mode === m} disabled={m !== "select" && !ready} title={`${HINTS()[m]} (${MODE_KEY[m]})`} onClick={() => setMode(mode === m && m !== "select" ? "select" : m)}>
              {MODE_NAME()[m]}<kbd>{MODE_KEY[m]}</kbd>
            </button>
          ))}
        </div>
        <button className="btn" disabled={!st?.undo || !!busy} title={st?.undo ? tx("undoModZ", { undo: st.undo }) : tx("nothingToUndo")} onClick={undo}>{tx("undo")}</button>
        <button className="btn" disabled={!st?.redo || !!busy} title={st?.redo ? tx("redoShiftModZ", { redo: st.redo }) : tx("nothingToRedo")} onClick={redo}>{tx("redo")}</button>
      </div>
      {st?.nav.warning && <Banner>{st.nav.warning}</Banner>}
      {st?.nav.matchesMap === false && <Banner>{tx("thisNavWasMadeFor")}</Banner>}
      {!webgl ? (
        <LoadError title={tx("yourSystemCanTShow")} text={tx("lonerStrikeCouldnTStart")} />
      ) : failed ? (
        <LoadError
          title={mesh.error ? tx("couldnTOpen", { map }) : tx("couldnTOpenSNav", { map })}
          text={failed}
          action={stuck ? { label: tx("checkItInTheMap"), run: () => useNav.getState().go("tools", `doctor:${map}`) } : undefined}
          onRetry={stuck ? undefined : () => (mesh.error ? void mesh.refetch() : void q.refetch())}
        />
      ) : (
        <div className="tools-viewer">
          <div className="tools-stage">
            <div className={`tools-canvas navfix-canvas navfix-${mode} navfix-layout-${layout}`}>
              {!ready ? (
                <div className="tools-overlay">
                  <Loading text={mesh.data ? tx("readingTheNav") : tx("readingTheMap")} />
                </div>
              ) : lost ? (
                <div className="tools-overlay">
                  <LoadError title={tx("the3dViewStopped")} text={tx("yourComputerSGraphicsStopped")} onRetry={() => (setLost(false), setN((v) => v + 1))} />
                </div>
              ) : (
                <SceneBoundary key={n} fallback={<div className="tools-overlay"><LoadError title={tx("the3dViewStopped")} text={tx("yourComputerSGraphicsStopped")} onRetry={() => setN((v) => v + 1)} /></div>}>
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
                      ["orbit", <span key="o" title={tx("turnRoundTheMapO")}>3D</span>],
                      ["top", <span key="t" title={tx("straightDownNorthUpT")}>Top-down</span>],
                      ["split", <span key="s" title={tx("topDownAnd3dSide")}>{tx("split")}</span>],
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
                {mode === "hints" && <HintsPanel map={map} where="navfix" />}
                <ReachPanel st={st} colourBy={colourBy} setColourBy={setColourBy} links={links} setLinks={setLinks} onShow={showReach} />
                {mode !== "select" && mode !== "hints" && (
                  <section className="tools-panel navfix-mode">
                    <h3>{mode === "link" ? tx("linkAreas") : tx("drawAnArea")} <Info text={mode === "link" ? tx("clickTheAreaToLink") : "Drag a box on the floor where players can walk. It's laid at the height you start on and each corner is dropped to the floor. Corners snap to an 8-unit grid and to the edges of areas next to it (the edge turns blue); hold Alt for no snapping. Top-down (T) or Split (S) makes narrow spots easiest. Then link it to its neighbors."} /></h3>
                    {mode === "link" ? (
                      <>
                        <p className="small-note">{linkFrom === null ? tx("clickTheAreaToLink2") : tx("fromAreaClickTheArea", { linkFrom })}</p>
                        <Check checked={oneWay} onChange={setOneWay} label={tx("oneWayADrop")} title={tx("aDropBotsCanT")} />
                      </>
                    ) : (
                      <p className="small-note"><Trans t={tx} k="dragOnTheFloorCorners" vars={{ v1: fly && layout !== "top" ? tx("middle") : tx("right") }} /></p>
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
          where={saved ?? (st.dirty ? `${st.steps} change${st.steps === 1 ? "" : "s"}${st.did ? ` · last: ${st.did}` : ""}` : st.file)}
          info={tx("savingKeepsTheNavAs")}
          save={{ label: tx("saveTheNav"), onClick: save }}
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
        ["orbit", <span key="o" title={tx("dragToTurnRoundA")}>{tx("orbit")}</span>],
        ["fly", <span key="f" title={tx("holdRightMouseToLook")}>{tx("fly")}</span>],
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
    ? tx("holdRightMouseWasdTo", { replace: HINTS()[mode].replace("right-drag pans", "middle-drag pans") })
    : HINTS()[mode];
  return (
    <div className="tools-status" aria-live="off">
      <span className="mono">{mode === "link" && linkFrom !== null ? tx("linkingFrom", { linkFrom, v2: oneWay ? tx("oneWay") : "" }) : ""}</span>
      <span className="tools-hover mono">{hover ? <>{hover.label}{hover.point && <span className="muted"> at {fmtVec(hover.point)}</span>}</> : ""}</span>
      <span className="tools-hint">{hint}</span>
    </div>
  );
}

/** What clicks do now, on the view itself: easy to miss in the bar when you're looking at the map. */
function ModeChip({ mode, linkFrom, oneWay, setOneWay, onDone, fly }: { mode: Mode; linkFrom: number | null; oneWay: boolean; setOneWay: (v: boolean) => void; onDone: () => void; fly: boolean }) {
  if (mode === "select") return null;
  return (
    <div className={`navfix-chip navfix-chip-${mode}`} role="status" data-mode={mode}>
      <strong>{mode === "draw" ? tx("drawingAreas") : mode === "hints" ? tx("mapHints") : tx("linking")}</strong>
      <span className="navfix-chip-text">
        {mode === "draw"
          ? tx("dragOnTheFloorDrag", { v1: fly ? "middle" : "right" })
          : mode === "hints"
            ? tx("likeWaypointsOnTopOf")
            : linkFrom === null
            ? tx("clickTheAreaToLink3")
            : tx("fromClickTheAreaIt", { linkFrom })}
      </span>
      {mode === "link" && (
        <span className="seg navfix-chip-seg" role="group" aria-label={tx("linkDirection")}>
          <button type="button" aria-pressed={!oneWay} onClick={() => setOneWay(false)} title={tx("botsWalkBothWays")}>{tx("bothWays")}</button>
          <button type="button" aria-pressed={oneWay} onClick={() => setOneWay(true)} title={tx("aDropBotsCanT2")}>{tx("oneWay2")}</button>
        </span>
      )}
      <button type="button" className="btn small" onClick={onDone} title={tx("backToSelectEsc")}><Trans t={tx} k="doneEsc" components={{ kbd: <kbd /> }} /></button>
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
  if (mode === "select" || mode === "hints" || !mouse || !view) return null;
  let text: string;
  let tone = "";
  if (mode === "draw") {
    if (draft && (draft.w || draft.h)) {
      text = tx("text", { round: Math.round(draft.w), round2: Math.round(draft.h), v3: draft.snapped ? tx("linedUpWithTheArea") : "" });
      tone = draft.snapped ? "snap" : "";
    } else text = tx("dragToDrawAnArea");
  } else if (linkFrom === null) text = area !== null ? tx("linkFromArea", { area }) : tx("clickAnAreaToStart");
  else if (area === null || area === linkFrom) text = area === linkFrom ? tx("nowClickTheAreaIt") : tx("clickTheAreaItLeads");
  else {
    const a = st.nav.areas[st.nav.index.get(linkFrom) ?? -1];
    const there = !!a?.conns.flat().includes(area);
    const back = !!st.nav.areas[st.nav.index.get(area) ?? -1]?.conns.flat().includes(linkFrom);
    const one = oneWay || shift;
    text = there && (one ? !back : back) ? tx("alreadyLinked", { linkFrom, area }) : tx("text2", { linkFrom, v2: one ? "→" : "↔", area, v4: one ? tx("oneWayADrop2") : tx("bothWays2") });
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
      const typed = await askText(tx("nameForTheseAreasAs"), { label: tx("placeName"), max: 63, placeholder: tx("catwalk") }, { ok: tx("nameThem") });
      if (typed === null || !typed.trim()) return;
      name = typed.trim();
    }
    await edit("Naming…", { op: "place", ids, name });
  };
  return (
    <section className="tools-panel">
      <h3>{one ? tx("area", { id: one.id }) : tx("areas2", { count: areas.length })}</h3>
      {one && <AreaFacts st={st} a={one} busy={busy} edit={edit} />}
      <h4>{tx("howBotsMoveHere")}</h4>
      <div className="navfix-attrs">
        {ATTRS.map((t) => {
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
                onChange={() => void edit(all ? "Unmarking…" : "Marking…", all ? { op: "attr", ids, clear: bit } : { op: "attr", ids, set: bit })}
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
        }}>{tx("lookAt")}</button>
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
    void edit(tx("movingTheArea"), { op: "reshape", id: a.id, x: [v.x0, v.x1], y: [v.y0, v.y1], z: v.z, snap: true });
  };
  const changed = JSON.stringify(box) !== JSON.stringify(boxOf(a));
  return (
    <>
      <p className="small-note muted">
        <Trans t={tx} k="unitsFloorAt" vars={{ round: Math.round(a.se[0] - a.nw[0]), round2: Math.round(a.se[1] - a.nw[1]), round3: Math.round(Math.min(a.nw[2], a.se[2], a.neZ, a.swZ)), v4: a.place ? ` · ${st.nav.places[a.place - 1]}` : "", v5: reach === REACH_NEVER ? tx("botsCanTGetHere") : reach === REACH_TRAP ? tx("botsCanTGetBack") : reach === REACH_FALLS ? tx("botsOnlyGetHereBy") : "", v6: a.hiding.length ? tx("hidingSpot", { count: a.hiding.length, v2: a.hiding.length === 1 ? "" : "s" }) : "" }} />
      </p>
      <h4>
        {tx("links")} <Info text="Bots walk from an area to the ones it links to. Both ways is normal; one way is a drop they can't climb back up." />
      </h4>
      {out.length || into.length ? (
        <ul className="tools-links navfix-links">
          {out.map((l) => (
            <li key={`${l.id}-${l.d}`}>
              <span>{l.back ? "↔" : "↓"} {l.id} <span className="muted">({DIRS[l.d]}{l.back ? "" : ", one way"})</span></span>
              <button className="btn small" disabled={busy} title={tx("removeThisLinkBothWays")} onClick={() => void edit("Unlinking…", { op: "unlink", a: a.id, b: l.id, both: true })}>{tx("unlink")}</button>
            </li>
          ))}
          {into.map((id) => (
            <li key={`in-${id}`}>
              <span><Trans t={tx} k="fromADropIntoThis" vars={{ id }} components={{ span: <span className="muted" /> }} /></span>
              <button className="btn small" disabled={busy} onClick={() => void edit("Unlinking…", { op: "unlink", a: id, b: a.id, both: false })}>{tx("unlink")}</button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="small-note">{tx("noLinksBotsCanT")}</p>
      )}
      <details className="navfix-box">
        <summary>{tx("positionAndSize")}</summary>
        <div className="navfix-grid">
          <span>x</span>{num("x0")}{num("x1")}
          <span>y</span>{num("y0")}{num("y1")}
          <span>floor</span>{num("z")}<span />
        </div>
        <div className="row">
          <button className="btn small" disabled={busy || !changed} onClick={apply}>{tx("moveIt")}</button>
          <button className="btn small" disabled={busy} title={tx("dropEachCornerToThe")} onClick={() => void edit("Snapping…", { op: "reshape", id: a.id, x: [a.nw[0], a.se[0]], y: [a.nw[1], a.se[1]], snap: true })}>{tx("snapToFloor")}</button>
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
        <Info text={tx("checkedAfterEveryChangeAreas")} />
      </h3>
      {st.checkNote && <p className="small-note muted">{st.checkNote}</p>}
      {!st.problems.length ? (
        <p className="small-note navfix-clear">{tx("nothingFoundBotsCanReach")}</p>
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
                {fixable.length > 1 && <button className="btn small" disabled={busy} title={tx("oneUndoTakesThemAll")} onClick={() => void fixAll(fixable)}><Trans t={tx} k="fix" vars={{ count: fixable.length }} /></button>}
              </div>
              {isOpen && (
                <ul className="navfix-problems">
                  {list.map((p, i) => (
                    <li key={`${p.kind}-${p.areas[0] ?? i}-${i}`} className={`navfix-problem navfix-${p.kind}`} title={p.hint}>
                      <span>{p.text}</span>
                      <div className="row">
                        <button className="btn small" onClick={() => onShow(p)}>{tx("showMe")}</button>
                        {p.fix && <button className="btn small primary" disabled={busy} onClick={() => void edit("Fixing…", p.fix!.op)}>{p.fix.label}</button>}
                        <Info text={p.hint} />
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
    [REACH_OK, "k-ok", tx("botsGetThereAndBack")],
    [REACH_NEVER, "k-never", tx("canTGetThere")],
    [REACH_TRAP, "k-trap", tx("canTGetBack")],
    [REACH_FALLS, "k-falls", tx("onlyByFallingIn")],
  ];
  return (
    <section className="tools-panel">
      <h3>
        {tx("reachCheck")} <Info text={tx("fromTheSpawnsAlongLinks")} />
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
        <Segmented label={tx("colors")} values="reach place moves" labels="Reach|Places|Moves" current={colourBy} onPick={(v) => setColourBy(v as ColourBy)} />
      </div>
      <div className="tools-field">
        <span>{tx("links")} <Info text={tx("pickedTheLinksOfThe")} /></span>
        <Segmented label={tx("links")} values="picked all" labels="Picked|All" current={links} onPick={(v) => setLinks(v as LinkShow)} />
      </div>
      <p className="navfix-legend small-note" aria-label={tx("linkColors")}>
        <span><i style={{ background: LINK.both }} />{tx("bothWays3")}</span>
        <span><i style={{ background: LINK.out }} />{tx("oneWayOut")}</span>
        <span><i style={{ background: LINK.into }} />{tx("dropIntoIt")}</span>
      </p>
    </section>
  );
}

// ---- the bots' map knowledge -----------------------------------------------------------------

function Knowledge({ st, busy, rebuilding, onRebuild, onDone }: { st: FixState; busy: string | null; rebuilding: boolean; onRebuild: () => void; onDone: () => void }) {
  const k = st.knowledge;
  const status = !k
    ? tx("theBotsHavenTStudied")
    : k.fits && k.done
      ? tx("upToDateMadeFor")
      : k.fits
        ? tx("halfDoneForThisNav")
        : st.dirty
          ? tx("madeForTheNavBefore")
          : tx("madeForTheOldNav");
  const needed = !k || !k.fits || !k.done;
  return (
    <section className="tools-panel">
      <h3>
        {tx("botKnowledge")} <Info text={tx("whatTheBotsWorkOut")} />
      </h3>
      <p className="small-note">{status}</p>
      {rebuilding ? (
        <JobProgress title={tx("botsAreStudyingTheNew")} onEnd={onDone} onClose={onDone} />
      ) : (
        <>
          <BusyButton
            className="btn"
            busy={busy === "Starting…"}
            busyLabel={tx("starting")}
            label={tx("rebuildBotKnowledge")}
            disabled={!!busy || st.dirty || !st.rebuild.can || !needed}
            onClick={onRebuild}
          />
          <p className="small-note muted navfix-row">
            {!st.rebuild.can && st.rebuild.why ? st.rebuild.why : tx("takes", { about: st.rebuild.about })}
            <Info text={`A hidden server on this computer loads the map with one bot; it takes ${st.rebuild.about} for this map's ${st.nav.areas.length} areas (longer the first time: it downloads Valve's server, about 1 GB).`} />
          </p>
        </>
      )}
    </section>
  );
}
