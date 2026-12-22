// Game Mode Studio: a mode's rules as nodes and wires, compiled into an AMX Mod X plugin
// and installed as a mode of the Game Mode Menu; Playtest starts the game in it with bots and
// shows the nodes running. The graph is our own JSON (schema.ts); the app does the checks,
// the Pawn and the compiling (app/src-tauri/src/tools/studio/).

import { useRegisterStudioPlay } from "../../../stores/studioPlay";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { ReactFlowProvider, useReactFlow } from "@xyflow/react";
import type { ToolProps } from "../registry";
import { afterSheetBack, Sheet, useAskText, useConfirm, useToast } from "../../../ui";
import { Empty, Loading } from "../common";
import { busy, errorText } from "../common/api";
import { useToolCrumbs } from "../common/shell";
import { ActionBar } from "../common/ActionBar";
import { useReportAddress } from "../common/address";
import { useToolArg } from "../../../stores/tools";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { DraftBanner, discardDraft, useDraft } from "../common/drafts"; // 1.2
import { useStudio, activeBreakpoints, checkKey } from "./store";
import { Canvas, type CanvasApi } from "./Canvas";
import { builtInSnippets, mySnippets } from "./snippets";
import type { Snippet } from "./graphOps";
import { Inspector } from "./Inspector";
import { MyBlueprint } from "./MyBlueprint";
import { TabBar } from "./TabBar";
import { TimelineEditor } from "./TimelineEditor";
import { tabView } from "./graphOps";
import { Results, fullText, testText, withStop } from "./Results";
import { DebugPanel } from "./DebugPanel";
import { NodeHelp } from "./NodeHelp";
import { HelpMenu } from "./HelpMenu";
import { ViewMenu } from "./BookmarksMenu";
import { VersionHistory } from "./VersionHistory";
import { usePanels } from "./panels";
import { DeleteDialogHost } from "./DeleteDialog";
import { TableEditorHost } from "./TableEditor";
import { StudioTour, TourOffer, startStudioTour, useStudioTour } from "./Tour";
import { YourGraphs } from "./YourModes";
import { applyLayout, autoLayout } from "./layout";
import { nativeMenuOk } from "./ContextMenu";
import { emptyGraph, newUid, parseGraph, type Graph } from "./schema";
import rifleRaw from "./templates/team-dm.graph.json?raw";
import lastStandRaw from "./templates/last-stand.graph.json?raw";
import royaleRaw from "./templates/battle-royale.graph.json?raw";
import { EXAMPLES } from "./examples";
import * as api from "./studioApi";
import { nodeDef } from "./registry";
import "./studio.css";
import { serverText, tr } from "../../../i18n";
import { modPrefix } from "../../../i18n/keys";
import { problemText } from "./problemText"; // 1.2
import { NumInput } from "../../../numInput";

const PREFS = "ls.studio.playtest";

/** Ready-made modes to start from (shipped laid out). */
const TEMPLATES = [
  { id: "rifle", get label() { return tr("studio:studioPage.rifleReward"); }, get blurb() { return tr("studio:studioPage.everyKillEarnsTheKiller"); }, raw: rifleRaw },
  { id: "laststand", get label() { return tr("studio:studioPage.lastStand"); }, get blurb() { return tr("studio:studioPage.everyoneDefendsAgainstCreatureWaves"); }, raw: lastStandRaw },
  { id: "royale", get label() { return tr("studio:studioPage.battleRoyale"); }, get blurb() { return tr("studio:studioPage.everyoneForThemselvesAShrinking"); }, raw: royaleRaw },
];

type Prefs = { map: string; bots: number; compileOnSave: boolean };
function loadPrefs(): Prefs {
  try {
    const v = JSON.parse(localStorage.getItem(PREFS) ?? "{}");
    return { map: typeof v.map === "string" ? v.map : "de_dust2", bots: Number.isInteger(v.bots) ? v.bots : 9, compileOnSave: v.compileOnSave !== false };
  } catch {
    return { map: "de_dust2", bots: 9, compileOnSave: true };
  }
}

function savePrefs(p: Prefs) {
  try {
    localStorage.setItem(PREFS, JSON.stringify(p));
  } catch {
    /* private window */
  }
}

/** A mode id from a name: "Rifle Reward" -> "rifle_reward", unique among `taken`. */
function idFrom(name: string, taken: Set<string>): string {
  let base = name.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "").slice(0, 20);
  if (!/^[a-z]/.test(base)) base = `mode_${base}`.slice(0, 20);
  if (base.length < 2) base = "my_mode";
  let id = base;
  for (let i = 2; taken.has(id); i++) id = `${base}_${i}`;
  return id;
}

/** "Find in this mode": the list opens as you type, ↑ ↓ and Enter pick, Escape or a click elsewhere closes it. */
function FindBox({ graph, onPick }: { graph: Graph; onPick: (id: string) => void }) {
  const [find, setFind] = useState("");
  const [open, setOpen] = useState(false);
  const [cur, setCur] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const found = find.trim() ? findNodes(graph, find) : [];
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("pointerdown", away, true);
    return () => window.removeEventListener("pointerdown", away, true);
  }, [open]);
  const pick = (id: string) => {
    onPick(id);
    setFind("");
    setOpen(false);
  };
  return (
    <div className="st-find" ref={box}>
      <input
        className="st-field"
        type="search"
        placeholder={tr("studio:studioPage.find")}
        title={tr("studio:studioPage.findInThisMode")}
        value={find}
        role="combobox"
        aria-expanded={open && !!find.trim()}
        aria-controls="st-find-list"
        onFocus={() => setOpen(true)}
        onChange={(e) => {
          setFind(e.target.value);
          setOpen(true);
          setCur(0);
        }}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            if (open && find) setOpen(false);
            else setFind("");
          } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
            e.preventDefault();
            setOpen(true);
            if (found.length) setCur((c) => (c + (e.key === "ArrowDown" ? 1 : found.length - 1)) % found.length);
          } else if (e.key === "Enter" && found[cur]) {
            e.preventDefault();
            pick(found[cur].id);
          }
        }}
        aria-label={tr("studio:studioPage.findInThisMode")}
      />
      {open && find.trim() && (
        <div className="st-find-list" role="listbox" id="st-find-list">
          {found.map((n, k) => (
            <button key={n.id} type="button" role="option" aria-selected={k === cur} className={`st-palette-item${k === cur ? " cur" : ""}`} onMouseEnter={() => setCur(k)} onClick={() => pick(n.id)}>
              <span className="st-palette-title">{nodeDef(n.type)?.title ?? n.type}</span>
              <span className="st-palette-help">{Object.values(n.params).filter((x) => typeof x === "string" && x).join(" · ") || n.id}</span>
            </button>
          ))}
          {found.length === 0 && <div className="st-palette-none">{tr("studio:studioPage.nothingMatches")}</div>}
        </div>
      )}
    </div>
  );
}

/** Nodes whose title, kind, id or settings have the words. */
function findNodes(g: Graph, q: string) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  return g.nodes
    .filter((n) => {
      const hay = `${nodeDef(n.type)?.title ?? ""} ${n.type} ${n.id} ${Object.values(n.params).join(" ")}`.toLowerCase();
      return words.every((w) => hay.includes(w));
    })
    .slice(0, 30);
}

/** the shortcut key, as the shortcut list writes it (one notation: UX review M12) */
// (Ctrl+ or ⌘ in the app's language: i18n/keys.ts)
const MODK = () => modPrefix();

function Studio({ maps }: ToolProps) {
  const graph = useStudio((s) => s.graph);
  // a weapon's logic graph (Weapon Studio): no playtest or test run, it isn't a mode
  const weaponLogic = !!graph?.mode.weapon;
  const saved = useStudio((s) => s.saved);
  const playing = useStudio((s) => s.playing);
  const problems = useStudio((s) => s.problems);
  const history = useStudio((s) => s.history);
  // (a Timeline's tab shows the Timeline until Mode settings is pressed)
  const onMode = useStudio((s) => !s.selected.length && !s.part && !s.selectedVar && (s.modeShown || !(s.graph?.timelines ?? []).some((t) => t.id === s.tab)));
  const st = useStudio.getState();
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const rf = useReactFlow();
  const go = useNav((s) => s.go);
  const [list, setList] = useState<api.GraphInfo[] | null>(null);
  const [listError, setListError] = useState<string | null>(null);
  const [working, setWorking] = useState<string | null>(null);
  const [code, setCode] = useState<string | null>(null);
  const [prefs, setPrefs] = useState(loadPrefs);
  const prefsRef = useRef(prefs);
  prefsRef.current = prefs;
  const full = useStudio((s) => s.full);
  const fullStale = useMemo(() => !!graph && full.state !== "running" && full.state !== "none" && full.key !== checkKey(graph), [graph, full]);
  const focusRef = useRef<(id: string) => void>(() => {});
  const [canvas, setCanvas] = useState<CanvasApi | null>(null);
  /** node help: null closed, "" the list, else a node's type */
  const [helpFor, setHelpFor] = useState<string | null>(null);
  const [versions, setVersions] = useState(false);
  const narrow = useNarrow();
  const panels = usePanels();
  /** an example open to look at (its label), until Make it mine */
  const [exampleOpen, setExampleOpen] = useState<string | null>(null);
  const onApi = useCallback((a: CanvasApi) => {
    focusRef.current = a.focus;
    setCanvas(a);
  }, []);
  const [mine, setMine] = useState<Snippet[]>([]);
  const reloadSnippets = useCallback(() => {
    mySnippets().then(setMine, () => setMine([]));
  }, []);
  useEffect(() => reloadSnippets(), [reloadSnippets]);
  const snippets = [...builtInSnippets, ...mine];
  const dirty = !!graph && graph !== saved;
  const funcFocus = useStudio((s) => s.funcFocus);
  const tab = useStudio((s) => s.tab);
  // (the open tab joins the crumbs: a Function's or Macro's graph, or an old Function node looked at)
  const tabName = tab ? graph?.functions?.find((f) => f.id === tab)?.name ?? graph?.macros?.find((m) => m.id === tab)?.name ?? "" : "";
  const tabKind = tab && graph?.macros?.some((m) => m.id === tab) ? tr("studio:tabBar.macro") : tr("studio:tabBar.function");
  const funcName = tabName || (funcFocus ? String(graph?.nodes.find((n) => n.id === funcFocus)?.params.name ?? "") : "");
  useToolCrumbs("studio", graph ? [{ label: graph.mode.name || graph.mode.id, address: funcName ? `studio:${graph.mode.id}` : undefined }, ...(funcName ? [{ label: tr("studio:studioPage.crumb", { kind: tabName ? tabKind : tr("studio:tabBar.function"), name: funcName }) }] : [])] : null);

  // the canvas's look: "a" (the restrained Loner-Strike touch); development can show the plain one
  const [skin, setSkin] = useState<"a" | "none">("a");
  useEffect(() => {
    if (!import.meta.env.DEV) return;
    (window as unknown as { __studioSkin?: (s: "a" | "none") => void }).__studioSkin = setSkin;
    // (development: what the open graph holds now, for a test's failure report)
    (window as unknown as { __studioPeek?: () => unknown }).__studioPeek = () => {
      const s = useStudio.getState();
      return { mode: s.graph?.mode.id ?? null, variables: s.graph?.variables.map((v) => `${v.id} ${v.name}`) ?? null, nodes: s.graph?.nodes.length ?? null, tab: s.tab, selected: s.selected, selectedVar: s.selectedVar, undo: s.history.past.length, redo: s.history.future.length, unsaved: s.graph !== s.saved };
    };
  }, []);
  useDirty("studio", dirty);
  // 1.2: Save on the way out (QuitGuard), and a recovery copy while it's unsaved
  useSaveOnQuit("studio", () => save(false), () => void discardDraft("studio"));
  useDraft("studio", dirty, () => {
    const g = useStudio.getState().graph;
    return g ? { name: g.mode.name || g.mode.id, data: { graph: g } } : null;
  });
  // the open graph is the address ("studio:<id>"), so Back and the crumbs step in and out of it
  // (an open Function's or Macro's tab too: "studio:<id>/<tab>", so Back steps out of it and
  // the mode's crumb goes back to the Event Graph)
  useReportAddress("studio", graph ? `studio:${graph.mode.id}${tab ? `/${tab}` : ""}` : null);
  const arg = useToolArg();

  const refreshList = useCallback(async () => {
    try {
      setList((await api.listGraphs()).graphs);
      setListError(null);
    } catch (e) {
      setListError(errorText(e));
    }
  }, []);
  useEffect(() => {
    void refreshList();
  }, [refreshList]);

  // the app's checks, shortly after each change. Only the newest check's answer is shown: on a big
  // graph (2000 nodes) a check can take longer than the pause between edits, and an older one that
  // comes back last mustn't put back the problems of a graph that's already changed.
  const checkSeq = useRef(0);
  useEffect(() => {
    if (!graph) return;
    const t = setTimeout(async () => {
      const seq = ++checkSeq.current;
      const r = await api.validate(graph);
      if (seq === checkSeq.current && !r.error && r.problems) useStudio.getState().setProblems(r.problems);
    }, 300);
    return () => clearTimeout(t);
  }, [graph]);

  // leaving with unsaved changes
  useEffect(() => {
    if (!dirty) return;
    const warn = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [dirty]);

  // the Playtest's events, read every 150 ms while debugging
  useEffect(() => {
    if (!playing) return;
    let from = 0;
    let stop = false;
    let timer: ReturnType<typeof setTimeout>;
    const tick = async () => {
      const r = await api.debugEvents(playing, from).catch(() => ({ error: "x" }) as { error: string; events?: undefined; next?: undefined; reset?: undefined });
      if (stop) return;
      if (!r.error && r.events) {
        if (r.events.length) useStudio.getState().events(r.events);
        from = r.next ?? from;
      }
      timer = setTimeout(tick, r.events?.length ? 60 : 150);
    };
    void tick();
    return () => {
      stop = true;
      clearTimeout(timer);
    };
  }, [playing]);

  // breakpoints changed while playing: tell the game
  const bpKey = graph ? activeBreakpoints(graph, useStudio.getState().bpsOff).join(" ") : "";
  const bpsOff = useStudio((s) => s.bpsOff);
  const firstBp = useRef(true);
  useEffect(() => {
    if (!playing) {
      firstBp.current = true;
      return;
    }
    if (firstBp.current) {
      firstBp.current = false;
      return;
    }
    void api.debugCommand({ mode: playing, breakpoints: bpKey ? bpKey.split(" ") : [] });
  }, [bpKey, bpsOff, playing]);

  const openId = async (id: string, fromAddress = false, tabId = "") => {
    if (!fromAddress && dirty && !(await ask(tr("studio:studioPage.thisGraphHasChanges"), { get ok() { return tr("studio:studioPage.openWithoutSaving"); }, danger: true }))) return;
    try {
      const r = await api.openGraph(id);
      const p = parseGraph(r.graph);
      if ("error" in p) toast(serverText(p), true);
      else {
        st.open(p.graph, true);
        // an address with a tab ("studio:<id>/<tab>") opens that Function's or Macro's graph too
        if (tabId && [...(p.graph.functions ?? []), ...(p.graph.macros ?? []), ...(p.graph.eventGraphs ?? []), ...(p.graph.timelines ?? [])].some((x) => x.id === tabId)) useStudio.getState().openTab(tabId);
      }
    } catch (e) {
      toast(errorText(e), true);
    }
  };

  /** A new mode, from a template or example if given (`named`: no question, e.g. the tour's). */
  const newGraph = async (template?: { label: string; raw: string }, named?: string) => {
    if (dirty && !(await ask(tr("studio:studioPage.graphHasChanges"), { get ok() { return tr("studio:studioPage.startANewOne"); }, danger: true }))) return;
    const name = named ?? (await askText(tr("studio:studioPage.whatsTheModeCalled"), { get label() { return tr("studio:studioPage.name"); }, placeholder: template?.label ?? tr("studio:studioPage.myMode"), max: 40 }, { ok: tr("studio:studioPage.create") }));
    if (name == null) return;
    // (the name dialog's Back lands first: late, on WebKit, it would take the address back to
    // the page before, after the new mode had opened)
    if (named == null) await afterSheetBack();
    const clean = [...name.trim()].filter((c) => /[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$]/u.test(c)).join("").slice(0, 40) || template?.label || tr("studio:studioPage.myMode");
    const id = idFrom(clean, new Set((list ?? []).map((g) => g.id)));
    let g: Graph;
    if (template) {
      const p = parseGraph(JSON.parse(template.raw));
      if ("error" in p) return toast(serverText(p), true);
      g = { ...p.graph, mode: { ...p.graph.mode, id, uid: newUid(), name: clean } };
    } else g = emptyGraph(id, clean);
    // saved straight away: a new mode isn't "unsaved changes"
    const r = await busy("studio-save", tr("studio:studioPage.savingTheGraph"), () => api.saveGraph(g));
    if (r.error) return toast(serverText(r), true);
    st.open(g, true);
    void refreshList();
  };

  /** The tour, on the Infection example: opened as a new mode that isn't saved until you save it. */
  /** An example opened to look at: not saved (nothing is made in Your modes) until Make it mine
   *  (UX review M10). The tour opens Infection this way. */
  const openExample = async (ex: (typeof EXAMPLES)[number], label = "example") => {
    if (dirty) {
      if (!(await ask(tr("studio:studioPage.thisGraphHasChangesThatArent"), { ok: tr("studio:studioPage.open"), danger: true }))) return false;
      await afterSheetBack();
    }
    const p = parseGraph(JSON.parse(ex.raw));
    if ("error" in p) return toast(serverText(p), true), false;
    const id = idFrom(`${ex.label} ${label}`, new Set((list ?? []).map((g) => g.id)));
    st.open({ ...p.graph, mode: { ...p.graph.mode, id, uid: newUid(), name: tr(label === "tour" ? "studio:examples.tourName" : "studio:examples.exampleName", { name: ex.name }) } }, true);
    setExampleOpen(ex.name);
    return true;
  };
  /** Make it mine: name it and save it as a mode of your own. */
  const makeMine = async () => {
    const g = useStudio.getState().graph;
    if (!g) return;
    const name = await askText(tr("studio:studioPage.whatsYourCopyCalled"), { get label() { return tr("studio:studioPage.name"); }, placeholder: exampleOpen ?? tr("studio:studioPage.myMode"), max: 40 }, { get ok() { return tr("studio:studioPage.makeItMine"); } });
    if (name == null) return;
    // 1.2: the name dialog's Back lands first. Late (WebKit, seen on Linux), it took the address
    // back to the example's after the copy was renamed, and the example's id was opened: "That
    // graph isn't there any more."
    await afterSheetBack();
    const clean = [...name.trim()].filter((c) => /[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$]/u.test(c)).join("").slice(0, 40) || exampleOpen || tr("studio:studioPage.myMode");
    const id = idFrom(clean, new Set((list ?? []).map((x) => x.id)));
    const mine = { ...g, mode: { ...g.mode, id, name: clean } };
    const r = await busy("studio-save", tr("studio:studioPage.savingYourCopy"), () => api.saveGraph(mine));
    if (r.error) return toast(serverText(r), true);
    st.edit(() => mine);
    useStudio.getState().markSaved();
    setExampleOpen(null);
    void refreshList();
    toast(tr("studio:studioPage.isYoursNow", { name: clean }));
  };
  const tour = async () => {
    // the tour points at both side panels
    usePanels.getState().set({ left: true, right: true });
    if (await openExample(EXAMPLES[0], "tour")) setTimeout(startStudioTour, 400);
  };

  // the address says which graph is open: open it (Back, a crumb, a link), or the list
  useEffect(() => {
    const cur = useStudio.getState().graph;
    if (!arg) {
      if (cur) useStudio.getState().close();
      return;
    }
    const [gid, tabId = ""] = arg.split("/");
    if (cur?.mode.id === gid) {
      const st = useStudio.getState();
      if (st.tab !== tabId && (!tabId || [...(cur.functions ?? []), ...(cur.macros ?? []), ...(cur.eventGraphs ?? []), ...(cur.timelines ?? [])].some((x) => x.id === tabId))) st.openTab(tabId);
      if (!tabId) st.setFuncFocus(null);
      return;
    }
    if (/^[a-z][a-z0-9_]{1,23}$/.test(gid)) void openId(gid, true, tabId);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [arg]);

  /** Saves; then Compile on save starts its background check, unless the caller compiles
   *  right after anyway (Install, Playtest: two compiles of the same mode at once would race). */
  const save = async (checkAfter = true): Promise<boolean> => {
    const g = useStudio.getState().graph;
    if (!g) return false;
    const r = await busy("studio-save", tr("studio:studioPage.savingTheGraph"), () => api.saveGraph(g));
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    useStudio.getState().markSaved();
    void refreshList();
    // Compile on save: in the background (never blocks typing), only when the quick check is clean
    if (checkAfter && prefsRef.current.compileOnSave && !useStudio.getState().problems.some((p) => p.level === "error")) void compileNow(true);
    return true;
  };

  // Test run (the real-world check): a hidden server plays the mode; progress read every second
  const testRun = useStudio((s) => s.testRun);
  const testKey = useStudio((s) => s.testKey);
  const [testNow, setTestNow] = useState(Date.now());
  const pollTest = useCallback(async () => {
    const v = await api.testRunProgress();
    const s0 = useStudio.getState();
    const run = v?.run;
    if (!run || run.mode !== s0.graph?.mode.id) return;
    const was = s0.testRun?.phase;
    s0.setTestRun(run);
    if (run.phase !== "running" && was === "running") {
      s0.showResults("testrun");
      const verdict = run.result?.verdict;
      if (run.phase === "done") toast(verdict === "pass" ? tr("studio:studioPage.testRunPassed") : verdict === "warn" ? tr("studio:studioPage.testRunPassedWithWarnings") : tr("studio:studioPage.testRunFailedResultsBelow"), verdict === "fail");
    }
  }, [toast]);
  useEffect(() => {
    if (!graph) return;
    // (a run going on for this mode from before: picked up)
    void pollTest();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [graph?.mode.id]);
  useEffect(() => {
    if (testRun?.phase !== "running") return;
    const t = setInterval(() => void pollTest(), 1000);
    return () => clearInterval(t);
  }, [testRun?.phase, pollTest]);
  useEffect(() => {
    const t = setInterval(() => setTestNow(Date.now()), 30_000);
    return () => clearInterval(t);
  }, []);
  const testStale = !!graph && !!testKey && testRun?.phase === "done" && testKey !== checkKey(graph);
  const startTest = async () => {
    const g = useStudio.getState().graph;
    if (!g) return;
    if (useStudio.getState().problems.some((p) => p.level === "error")) {
      toast(tr("studio:studioPage.fixTheQuickChecksErrors"), true);
      useStudio.getState().showResults("problems");
      return;
    }
    const key = checkKey(g);
    const r = await busy("studio-test", tr("studio:studioPage.startingTheTestRun"), () => api.startTestRun(g));
    if (r.error) return toast(serverText(r), true);
    useStudio.getState().setTestRun({ mode: g.mode.id, phase: "running", steps: [{ get label() { return tr("studio:studioPage.gettingReady"); }, at: Date.now() }], started: Date.now() }, key);
    useStudio.getState().showResults("testrun");
  };

  // Compile (the full check): the real compiler, nothing installed or started. `quiet`: from a
  // save (no toasts unless it finds errors).
  const compileNow = async (quiet = false) => {
    const s0 = useStudio.getState();
    const g = s0.graph;
    if (!g || s0.full.state === "running") return;
    const key = checkKey(g);
    if (s0.problems.some((p) => p.level === "error")) {
      s0.setFull({ state: "none", key: "", problems: [] });
      if (!quiet) (toast(tr("studio:studioPage.fixTheQuickChecksErrors"), true), s0.showResults("problems"));
      return;
    }
    s0.setFull({ ...s0.full, state: "running" });
    const r = await api.checkCompile(g);
    const s1 = useStudio.getState();
    if (s1.graph?.mode.id !== g.mode.id) return;
    if (r.error) {
      s1.setFull({ state: "failed", key, problems: [], message: serverText(r) });
      if (!quiet) toast(tr("studio:studioPage.theCompilerCouldntRun", { error: serverText(r) }), true);
      return;
    }
    if (r.problems) s1.setProblems(r.problems);
    if (r.output) s1.setOutput(r.output);
    const found = r.compiler ?? [];
    const state = r.stopped ? "none" : found.some((p) => p.level === "error") ? "error" : found.length ? "warn" : "ok";
    s1.setFull({ state, key: r.stopped ? "" : key, problems: found });
    if (state === "error") {
      toast(tr("studio:studioPage.theCompilerFoundErrorsProblems"), true);
      s1.showResults("problems");
      const first = found.find((p) => p.level === "error" && p.node);
      if (first?.node && !quiet) focusRef.current(first.node);
    } else if (!quiet) toast(state === "ok" ? (r.secs ? tr("studio:studioPage.compiledOkSecs", { seconds: r.secs }) : tr("studio:studioPage.compiledOk")) : tr("studio:studioPage.compiledWithWarningsProblemsBelow"));
  };

  const run = async <T,>(label: string, f: () => Promise<T>) => {
    if (working) return undefined;
    setWorking(label);
    try {
      return await busy("studio-work", label, f);
    } finally {
      setWorking(null);
    }
  };

  const showCompile = (r: api.CompileResult): boolean => {
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    if (r.problems) st.setProblems(r.problems);
    if (!r.ok) {
      const first = r.problems?.find((p) => p.level === "error");
      toast(first ? tr("studio:studioPage.notCompiled", { message: problemText(first) }) : tr("studio:studioPage.notCompiledTheCompilerSaid"), true);
      if (first?.node) focusRef.current(first.node);
      return false;
    }
    return true;
  };

  const install = () =>
    run(tr("studio:studioPage.compilingAndInstalling"), async () => {
      const g = useStudio.getState().graph;
      if (!g || !(await save(false))) return;
      const r = await api.compile(g, false);
      if (r.output) st.setOutput(r.output);
      if (showCompile(r)) toast(tr("studio:studioPage.installedPick", { name: g.mode.name }));
      void refreshList();
    });

  // Playtest, step by step: each step says what it's doing and for how long (the first compile
  // and starting the game under CrossOver can take a while); Cancel stops before the next step
  const cancelled = useRef(false);
  const playtest = () =>
    run(tr("studio:studioPage.startingThePlaytest"), async () => {
      cancelled.current = false;
      const g = useStudio.getState().graph;
      if (!g) return;
      setStep(tr("studio:studioPage.saving"));
      if (!(await save(false)) || cancelled.current) return;
      setStep(tr("studio:studioPage.compilingTheFirstTimeTakes"));
      const r = await api.playtest(g, activeBreakpoints(g, useStudio.getState().bpsOff));
      if (r.output) st.setOutput(r.output);
      if (!showCompile(r) || cancelled.current) return;
      // (installed under another short id when another mode in the game has this one)
      const mode = r.installedAs ?? g.mode.id;
      setStep(tr("studio:studioPage.checkingTheGame"));
      const state = await api.gameState();
      if (cancelled.current) return;
      if (state.game_open) {
        // the open game switches to the mode with a map change: much quicker than a restart
        if (await ask(tr("studio:studioPage.gameIsOpenSwitch", { name: g.mode.name, map: prefs.map }), { get ok() { return tr("studio:studioPage.switchTheOpenGame"); } })) {
          setStep(tr("studio:studioPage.switchingTheOpenGame"));
          const sw = await api.switchOpenGame(mode, prefs.map);
          if (!sw.error) {
            st.startPlaying(mode);
            toast(tr("studio:studioPage.switchingToNodesLightUp", { map: prefs.map }));
            return;
          }
          if (!(await ask(tr("studio:studioPage.closeTheGameAndStart", { error: sw.error }), { get ok() { return tr("studio:studioPage.restartAndPlaytest"); } }))) return;
        } else return;
        setStep(tr("studio:studioPage.restartingTheGame"));
        const l = await api.launchGame({ map: prefs.map, bots: prefs.bots, mode, restart: true });
        if (l.error) return void toast(serverText(l), true);
      } else {
        setStep(tr("studio:studioPage.startingTheGame"));
        const l = await api.launchGame({ map: prefs.map, bots: prefs.bots, mode });
        if (l.error) return void toast(serverText(l), true);
      }
      st.startPlaying(mode);
      toast(tr("studio:studioPage.startingTheGameOnNodes", { map: prefs.map }));
    }).finally(() => setStep(null));

  const [step, setStepState] = useState<{ label: string; at: number } | null>(null);
  const setStep = (label: string | null) => setStepState(label ? { label, at: Date.now() } : null);
  const [, tick] = useState(0);
  useEffect(() => {
    if (!step) return;
    const t = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(t);
  }, [step]);

  const showCode = () =>
    run(tr("studio:studioPage.makingTheCode"), async () => {
      const g = useStudio.getState().graph;
      if (!g) return;
      const r = await api.generate(g, false);
      if (r.error) toast(serverText(r), true);
      else if (!r.source) toast(tr("studio:studioPage.fixTheProblems"), true);
      else setCode(r.source);
    });

  const openCode = () =>
    run(tr("studio:studioPage.openingTheCode"), async () => {
      const g = useStudio.getState().graph;
      if (!g) return;
      const r = await api.openAsCode(g);
      if (r.error || !r.name) return toast(r.error ? serverText(r) : tr("studio:studioPage.fixTheProblems"), true);
      setCode(null);
      go("tools", `plugins:${r.folder}/${r.name}`);
    });

  const removeInstalled = async () => {
    const g = useStudio.getState().graph;
    if (!g) return;
    if (!(await ask(tr("studio:studioPage.removeTheMode", { name: g.mode.name }), { ok: tr("studio:studioPage.remove"), danger: true }))) return;
    const r = await api.uninstall(g.mode.id);
    if (r.error) toast(serverText(r), true);
    else toast(tr("studio:studioPage.removedFromTheGame"));
    void refreshList();
  };

  const layout = () => {
    const g = useStudio.getState().graph;
    if (!g) return;
    const sizes = new Map(rf.getNodes().map((n) => [n.id, { w: n.measured?.width ?? 220, h: n.measured?.height ?? 100 }]));
    st.edit((x) => applyLayout(x, autoLayout(tabView(x, useStudio.getState().tab), sizes)));
    setTimeout(() => void rf.fitView({ padding: 0.2, duration: 300 }), 50);
  };

  const removeGraph = async (g: api.GraphInfo) => {
    if (!(await ask(g.installed ? tr("studio:studioPage.deleteGraphInstalled", { name: g.name }) : tr("studio:studioPage.deleteGraph", { name: g.name }), { ok: tr("studio:studioPage.delete"), danger: true }))) return;
    const r = await api.deleteGraph(g.id);
    if (r.error) toast(serverText(r), true);
    void refreshList();
  };

  const uninstall = async (g: api.GraphInfo) => {
    if (!(await ask(tr("studio:studioPage.removeTheMode", { name: g.name }), { ok: tr("studio:studioPage.remove"), danger: true }))) return;
    const r = await api.uninstall(g.id);
    if (r.error) toast(serverText(r), true);
    else toast(tr("studio:studioPage.removedFromTheGame"));
    void refreshList();
  };

  // the browser's own right-click menu never shows in the Studio or its dialogs (text boxes keep
  // theirs: copy, paste); our menus open from the items themselves
  useEffect(() => {
    const noNative = (e: MouseEvent) => {
      const t = e.target as HTMLElement | null;
      if (t?.closest?.(".st-page, .st-start, .sheet-backdrop, .st-ctx") && !nativeMenuOk(t)) e.preventDefault();
    };
    document.addEventListener("contextmenu", noNative);
    return () => document.removeEventListener("contextmenu", noNative);
  }, []);

  // keys anywhere on the page (the canvas has its own for the graph): never while typing
  const keyActions = useRef({ save, playtest, compileNow, errors: 0, working: false });
  keyActions.current = { save, playtest, compileNow, errors: problems.filter((p) => p.level === "error").length, working: !!working };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!useStudio.getState().graph) return;
      const t = e.target as HTMLElement | null;
      if (t?.closest("input, textarea, select, [contenteditable=true], .monaco-editor") || document.getElementById("root")?.hasAttribute("inert")) return;
      const mod = e.metaKey || e.ctrlKey;
      const k = e.key.toLowerCase();
      const st2 = useStudio.getState();
      if (e.key === "F1") {
        // help on the picked node (the list when none is picked)
        e.preventDefault();
        const g2 = st2.graph;
        const n = g2?.nodes.find((x) => x.id === st2.selected[0]);
        setHelpFor(n && nodeDef(n.type) ? n.type : "");
      } else if (mod && k === "s") {
        e.preventDefault();
        void keyActions.current.save();
      } else if ((mod && k === "b") || e.key === "F7") {
        e.preventDefault();
        void keyActions.current.compileNow();
      } else if (e.key === "F5") {
        e.preventDefault();
        // (a weapon's logic isn't a mode: nothing to play)
        if (!st2.graph?.mode.weapon && !keyActions.current.working && !keyActions.current.errors) void keyActions.current.playtest();
      } else if (mod && k === "f") {
        e.preventDefault();
        document.querySelector<HTMLInputElement>(".st-find input")?.focus({ preventScroll: true });
      } else if (mod && k === "w" && st2.tab) {
        e.preventDefault();
        st2.closeTab(st2.tab);
      } else if (e.ctrlKey && e.key === "Tab") {
        e.preventDefault();
        const all = ["", ...st2.tabs];
        const i = all.indexOf(st2.tab);
        st2.openTab(all[(i + (e.shiftKey ? all.length - 1 : 1)) % all.length]);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Playtest: the toolbar's button (beside the map and bots it plays with) with a mode open;
  // in the header, off, on the list of modes and for a weapon's logic (it plays in Weapon Studio)
  useRegisterStudioPlay(
    "studio",
    !graph
      ? { run: () => undefined, reason: tr("nav:crossLink.testInPlayNoMode") }
      : weaponLogic
        ? { run: () => undefined, reason: tr("studio:studioPage.weaponLogicRun") }
        : { run: () => void playtest(), inPage: true },
  );
  // the tour's offer (first visits) has its own Take the tour: the intro's shows once it's gone
  const tourOffered = useStudioTour((t) => t.offered || t.never);

  if (!graph) {
    // (someone with modes of their own wants them first: a short header, Your modes, then the
    // examples and templates; the intro and the tour's banner are for someone new. While the list
    // loads, the short layout, so a returning creator doesn't see the first-time page flash.)
    const returning = !list || list.length > 0;
    const yours = (
      <>
        <DraftBanner<{ graph: unknown }>
          tool="studio"
          onRecover={(d) => {
            const p = parseGraph(d.graph);
            if ("error" in p) return toast(serverText(p), true);
            // opened with its changes unsaved: Save keeps them
            st.open(p.graph, false);
          }}
        />
        <h3 className="st-start-head">{tr("studio:studioPage.yourModes")}</h3>
        {listError ? (
          <p className="st-bad-text">
            {listError}{" "}
            <button type="button" className="btn small" onClick={() => void refreshList()}>
              {tr("common:retry")}
            </button>
          </p>
        ) : !list ? (
          <Loading text={tr("studio:studioPage.readingYourModes")} />
        ) : list.length === 0 ? (
          <p className="st-muted">{tr("studio:studioPage.noneYetStartABlank")}</p>
        ) : (
          <YourGraphs list={list} none={tr("studio:studioPage.noneYetStartABlank")} onOpen={(g) => void openId(g.id)} onUninstall={(g) => void uninstall(g)} onDelete={(g) => void removeGraph(g)} />
        )}
      </>
    );
    return (
      <div className="st-start tl-page">
        {returning ? (
          <div className="st-start-top">
            {/* (the page's own header already names the Studio) */}
            <span className="st-start-actions">
              <button type="button" className="btn primary" onClick={() => void newGraph()}>
                {tr("studio:studioPage.blankMode")}
              </button>
              <button type="button" className="btn" onClick={() => void tour()}>
                {tr("studio:studioPage.takeTheTour")}
              </button>
            </span>
          </div>
        ) : (
          <>
            <Empty title={tr("studio:studioPage.gameModeStudioTitle")} text={tr("studio:studioPage.makeAGameModeOut")}>
              <button type="button" className="btn primary" onClick={() => void newGraph()}>
                {tr("studio:studioPage.blankMode")}
              </button>
              {/* (while the tour's offer shows below, its own Take the tour is the one) */}
              {tourOffered && (
                <button type="button" className="btn" onClick={() => void tour()}>
                  {tr("studio:studioPage.takeTheTour")}
                </button>
              )}
            </Empty>
            <TourOffer onStart={() => void tour()} />
          </>
        )}
        {returning && yours}
        <h3 className="st-start-head">{tr("studio:studioPage.exampleModes")}</h3>
        <p className="st-muted">{tr("studio:studioPage.smallFinishedModesWithNotes")}</p>
        <ul className="st-examples" data-testid="studio-examples">
          {EXAMPLES.map((t) => (
            <li key={t.id}>
              <button type="button" className="st-graph-open" onClick={() => void openExample(t)}>
                <strong>{t.name}</strong>
                <span className="st-muted">{t.blurb}</span>
              </button>
            </li>
          ))}
        </ul>
        <h3 className="st-start-head">{tr("studio:studioPage.startFromATemplate")}</h3>
        <ul className="st-examples" data-testid="studio-templates">
          {TEMPLATES.map((t) => (
            <li key={t.id}>
              <button type="button" className="st-graph-open" onClick={() => void newGraph(t)}>
                <strong>{t.label}</strong>
                <span className="st-muted">{t.blurb}</span>
              </button>
            </li>
          ))}
        </ul>
        {!returning && yours}
      </div>
    );
  }

  const errors = problems.filter((p) => p.level === "error").length;
  const mapNames = maps.map((m) => m.name).sort();
  // 1.0.1: in a narrow window (under 1200 px: the app's sidebar leaves the toolbar ~775 px) the
  // less-used controls sit in a More menu, so the toolbar is one row and the canvas keeps its
  // height. Each control is made once and placed in the row or in More, never both.
  const modeSettingsBtn = (
    <button
      type="button"
      className="btn"
      onClick={() => st.showMode()}
      aria-pressed={onMode}
      title={tr("studio:studioPage.theModesNameDescriptionGame")}
      data-testid="studio-mode-settings"
    >
      {tr("studio:studioPage.modeSettings")}
    </button>
  );
  const undoBtn = (
    <button type="button" className="btn" onClick={st.undo} disabled={!history.past.length} title={tr("studio:studioPage.undoKey", { mod: MODK() })}>
      {tr("studio:studioPage.undo")}
    </button>
  );
  const redoBtn = (
    <button type="button" className="btn" onClick={st.redo} disabled={!history.future.length} title={tr("studio:studioPage.redoShiftZ", { mod: MODK() })}>
      {tr("studio:studioPage.redo")}
    </button>
  );
  const viewMenu = <ViewMenu onTidy={layout} />;
  const versionsBtn = (
    <button type="button" className="btn" aria-pressed={versions} onClick={() => setVersions(!versions)} title={tr("studio:studioPage.theLast50SavesCompare")} data-testid="studio-versions-button">
      {tr("studio:studioPage.versions")}
    </button>
  );
  const helpMenu = <HelpMenu onNodeHelp={() => setHelpFor("")} onTour={() => void tour()} />;
  const testRunBtn =
    testRun?.phase === "running" ? (
      <span className="st-step" role="status" aria-live="polite" data-testid="studio-testing">
        <span className="spinner" /> {tr("studio:studioPage.testRun")}
      </span>
    ) : (
      <button type="button" className="btn" data-testid="studio-test" onClick={() => void startTest()} disabled={!!working} title={tr("studio:studioPage.playTheMode")}>
        {tr("studio:studioPage.testRun2")}
      </button>
    );
  const testStatusBtn = testRun && testRun.phase !== "running" && (
    <button
      type="button"
      className={`st-test-status ${testRun.phase === "done" && !testStale ? (testRun.result?.verdict ?? "") : ""}`}
      data-testid="studio-test-status"
      onClick={() => st.showResults("testrun")}
      title={tr("studio:studioPage.openTheTestRunsResults")}
    >
      {testText(testRun, testStale, testNow)}
    </button>
  );
  const onSaveBox = (
    <label className="st-check-auto" title={tr("studio:studioPage.compileOnSaveCompile")}>
      <input
        type="checkbox"
        aria-label={tr("studio:studioPage.compileOnSave")}
        checked={prefs.compileOnSave}
        onChange={(e) => {
          const p = { ...prefs, compileOnSave: e.target.checked };
          setPrefs(p);
          savePrefs(p);
        }}
      />
      {narrow ? tr("studio:studioPage.compileOnSave") : tr("studio:studioPage.save")}
    </label>
  );
  const mapPick = (
    <select className="st-field" value={prefs.map} onChange={(e) => (setPrefs({ ...prefs, map: e.target.value }), savePrefs({ ...prefs, map: e.target.value }))} aria-label={tr("studio:studioPage.map")}>
      {(mapNames.includes(prefs.map) ? mapNames : [prefs.map, ...mapNames]).map((m) => (
        <option key={m}>{m}</option>
      ))}
    </select>
  );
  const botsPick = (
    <label className="st-bots" title={tr("studio:studioPage.howManyBotsJoin")}>
      <NumInput
        className="st-field st-field-num"
        min={0}
        max={31}
        whole
        value={prefs.bots}
        aria-label={tr("studio:studioPage.bots")}
        onChange={(n) => {
          setPrefs({ ...prefs, bots: n });
          savePrefs({ ...prefs, bots: n });
        }}
      />
      {tr("studio:studioPage.bots2")}
    </label>
  );
  return (
    <div className={`st-page st-skin-${skin}${playing ? " playing" : ""}`}>
      <div className="st-toolbar tools-bar">
        <span className="st-tgroup">
        <button
          type="button"
          className="btn"
          onClick={async () => {
            if (dirty && !(await ask(tr("studio:studioPage.thisGraphHasChangesThat4"), { get ok() { return tr("studio:studioPage.closeWithoutSaving"); }, danger: true }))) return;
            st.close();
            // (a weapon's logic came from Weapon Studio: back to that weapon)
            if (weaponLogic) return useNav.getState().go("tools", `weapons:${graph.mode.weapon}`);
            void refreshList();
          }}
        >
          {weaponLogic ? tr("studio:studioPage.backToWeapon") : tr("studio:studioPage.modes")}
        </button>
        <strong className="st-name">
          {weaponLogic ? tr("studio:studioPage.logicFor", { name: graph.mode.weapon }) : graph.mode.name}
          {dirty ? " •" : ""}
        </strong>
        {!narrow && !weaponLogic && modeSettingsBtn}
        </span>
        <span className="st-tgroup">
        {!narrow && undoBtn}
        {!narrow && redoBtn}
        {!narrow && viewMenu}
        {!narrow && versionsBtn}
        <FindBox graph={graph} onPick={(id) => focusRef.current(id)} />
        {!narrow && helpMenu}
        </span>
        <span className="st-tgroup run">
        <span className="st-check">
          {full.state === "running" ? (
            <span className="st-step" role="status" aria-live="polite" data-testid="studio-compiling">
              <span className="spinner" /> {tr("studio:studioPage.compiling")}
            </span>
          ) : (
            <button type="button" className="btn" data-testid="studio-compile" onClick={() => void compileNow()} disabled={!!working} title={tr("studio:studioPage.runTheRealCompiler", { mod: MODK() })}>
              {tr("studio:studioPage.compile")}
            </button>
          )}
          {(() => {
            const shown = full.state === "running" ? "running" : fullStale || full.state === "none" ? "none" : full.state;
            const icon = shown === "ok" ? "\u2713" : shown === "warn" ? "!" : shown === "error" || shown === "failed" ? "\u2715" : shown === "running" ? "\u2026" : "\u2013";
            const text = withStop(fullText(full.state, fullStale) + (full.message ? `: ${full.message}` : "")) + " " + tr("studio:studioPage.clickForProblems");
            return (
              <button type="button" className={`st-check-icon ${shown}`} data-testid="studio-check-icon" data-state={shown} onClick={() => st.showResults("problems")} title={text} aria-label={text}>
                {icon}
              </button>
            );
          })()}
          {!narrow && !weaponLogic && testRunBtn}
          {!narrow && !weaponLogic && testStatusBtn}
          {!narrow && onSaveBox}
        </span>
        {!narrow && !weaponLogic && mapPick}
        {!narrow && !weaponLogic && botsPick}
        {weaponLogic ? (
          // (a weapon's logic isn't a mode to play: Compile installs it, the weapon shows it in game)
          <span className="st-step" data-testid="studio-weapon-logic">{tr("studio:studioPage.weaponLogicRun")}</span>
        ) : step ? (
          <>
            <span className="st-step" role="status" aria-live="polite" data-testid="studio-step">
              <span className="spinner" /> {step.label}… {Math.floor((Date.now() - step.at) / 1000)} s
            </span>
            <button
              type="button"
              className="btn"
              onClick={() => {
                cancelled.current = true;
                setStep(null);
              }}
              title={tr("studio:studioPage.stopAfterThisStep")}
            >
              {tr("studio:studioPage.cancel")}
            </button>
          </>
        ) : (
          <button type="button" className="btn primary st-playtest" data-testid="studio-playtest" onClick={() => void playtest()} disabled={!!working || errors > 0} title={errors > 0 ? tr("studio:studioPage.fixTheProblemsFirstResults") : tr("studio:studioPage.compileWithTheDebuggerThen")}>
            {tr("nav:crossLink.testInPlay")}
          </button>
        )}
        {narrow && (
          <MoreMenu>
            {!weaponLogic && modeSettingsBtn}
            <span className="st-more-row">
              {undoBtn}
              {redoBtn}
            </span>
            {versionsBtn}
            {viewMenu}
            <HelpMenu onNodeHelp={() => setHelpFor("")} onTour={() => void tour()} label={tr("studio:studioPage.help")} />
            {!weaponLogic && (
              <span className="st-more-row">
                {testRunBtn}
                {testStatusBtn}
              </span>
            )}
            {onSaveBox}
            {!weaponLogic && (
              <span className="st-more-row">
                {mapPick}
                {botsPick}
              </span>
            )}
          </MoreMenu>
        )}
        </span>
      </div>
      {exampleOpen && graph.mode.name === tr("studio:examples.exampleName", { name: exampleOpen }) && (
        <div className="banner st-example-bar" role="status" data-testid="studio-example-bar">
          <span>
            <strong>{exampleOpen}</strong> {tr("studio:studioPage.isAnExampleLookAround")}
          </span>
          <button type="button" className="btn small primary" onClick={() => void makeMine()}>
            {tr("studio:studioPage.makeItMine")}
          </button>
        </div>
      )}
      <div className={`st-main${panels.left ? "" : " no-left"}${panels.right ? "" : " no-right"}`}>
        {panels.left ? (
          <div className="st-panel">
            <div className="st-panel-head">
              <span>{weaponLogic ? tr("studio:studioPage.myWeaponLogic") : tr("studio:studioPage.myMode")}</span>
              <button type="button" className="st-panel-fold" onClick={() => panels.set({ left: false })} title={tr("studio:studioPage.foldMyModeAwayMore")} aria-label={tr("studio:studioPage.foldMyMode")}>
                ‹
              </button>
            </div>
            <MyBlueprint api={canvas} snippets={snippets} reloadSnippets={reloadSnippets} toast={toast} />
          </div>
        ) : (
          <button type="button" className="st-rail" onClick={() => panels.set({ left: true })} title={tr("studio:studioPage.showMyMode")} data-testid="studio-rail-left">
            <span>{tr("studio:studioPage.myMode")}</span>
          </button>
        )}
        <div className="st-center">
          <TabBar />
          {(graph.timelines ?? []).some((t) => t.id === tab) ? <TimelineEditor id={tab} /> : <Canvas toast={toast} snippets={snippets} onApi={onApi} />}
        </div>
        {panels.right ? (
          <div className="st-panel">
            <div className="st-panel-head">
              <button type="button" className="st-panel-fold" onClick={() => panels.set({ right: false })} title={tr("studio:studioPage.foldDetailsAwayMoreRoom")} aria-label={tr("studio:studioPage.foldDetails")}>
                ›
              </button>
            </div>
            <Inspector />
          </div>
        ) : (
          <button type="button" className="st-rail" onClick={() => panels.set({ right: true })} title={tr("studio:studioPage.showDetails")} data-testid="studio-rail-right">
            <span>{tr("studio:studioPage.details")}</span>
          </button>
        )}
      </div>
      <Results focus={(id) => focusRef.current(id)} onTestRun={() => void startTest()} />
      <StudioTour />
      <TableEditorHost toast={toast} />
      <DeleteDialogHost
        findUses={(ids) => {
          const g = useStudio.getState().graph;
          const first = g?.nodes.find((n) => n.id === ids[0]);
          if (!first) return;
          // (its tab, the view on the first; then all the uses on that tab picked at once: a delayed
          // pick could land after the user had already picked something else)
          focusRef.current(first.id);
          const home = first.graph ?? "";
          useStudio.getState().select(ids.filter((id) => (g!.nodes.find((n) => n.id === id)?.graph ?? "") === home));
        }}
      />
      {versions && <VersionHistory onClose={() => setVersions(false)} toast={toast} />}
      {helpFor !== null && <NodeHelp open={helpFor} onClose={() => setHelpFor(null)} canvas={canvas} toast={toast} />}
      <ActionBar
        dirty={dirty}
        errors={errors}
        working={working}
        where={tr("studio:studioPage.inStudioFolder")}
        info={tr("studio:studioPage.savingKeepsTheGraphInstall")}
        save={{ onClick: () => save() }}
        undo={saved ? () => st.edit(() => saved) : null}
        actions={[{ get label() { return tr("studio:studioPage.install"); }, get busyLabel() { return tr("studio:studioPage.compilingAndInstalling"); }, onClick: () => install(), disabled: errors > 0, get title() { return tr("studio:studioPage.compileAndAdd"); } }]}
        // (2.0, UX audit C: Publish… here as in every studio, saved first; a weapon's logic goes with its weapon)
        publish={{
          disabled: !graph || errors > 0 || !!graph.mode.weapon,
          title: !graph ? tr("toolsCommon:studio.pickFirst") : graph.mode.weapon ? tr("studio:studioPage.publishWeaponLogic") : errors > 0 ? tr("studio:studioPage.publishFixFirst") : undefined,
          onClick: () => void (async () => {
            const g = useStudio.getState().graph;
            // (after the save is seen: leaving at once would still ask about unsaved changes)
            if (g && (!dirty || (await save(false)))) setTimeout(() => go("tools", `community:publish:mode:${g.mode.id}`));
          })(),
        }}
        send={{ disabled: true, title: tr("studio:studioPage.sendNo"), onClick: () => undefined }}
        more={[
          { get label() { return tr("studio:studioPage.showCode"); }, onClick: () => showCode(), get note() { return tr("studio:studioPage.thePluginThisGraphBecomes"); } },
          { get label() { return tr("studio:studioPage.openInPluginStudio"); }, onClick: () => openCode(), get note() { return tr("studio:studioPage.readOnlySaveACopy"); } },
          { get label() { return tr("studio:studioPage.removeFromTheGame"); }, danger: true, onClick: () => removeInstalled(), get note() { return tr("studio:studioPage.takesTheModeOut"); } },
        ]}
        reset={false}
      />
      {playing && (
        <DebugPanel
          focus={(id) => focusRef.current(id)}
          onResume={() => void api.debugCommand({ mode: playing, resume: true, breakpoints: activeBreakpoints(useStudio.getState().graph, useStudio.getState().bpsOff) })}
          onBpsOff={(off) => st.setBpsOff(off)}
          onRefresh={() => void api.debugCommand({ mode: playing, vars: true })}
          onStop={() => st.stopPlaying()}
        />
      )}
      {code != null && (
        <Sheet label={tr("studio:studioPage.generatedCode")} onClose={() => setCode(null)}>
          <div className="st-code">
            <h3>{tr("studio:studioPage.thePluginThisGraphBecomes")}</h3>
            <p className="st-muted">{tr("studio:studioPage.madeFromTheGraphEach")}</p>
            <pre>{code}</pre>
            <div className="row">
              <button type="button" className="btn" onClick={() => void navigator.clipboard.writeText(code).then(() => toast(tr("studio:studioPage.copied")), () => toast(tr("studio:studioPage.couldntCopy"), true))}>
                {tr("studio:studioPage.copy")}
              </button>
              <button
                type="button"
                className="btn"
                disabled={!!working}
                title={tr("studio:studioPage.opensItReadOnly")}
                onClick={() => void openCode()}
              >
                {tr("studio:studioPage.openInPluginStudio")}
              </button>
              <button type="button" className="btn primary" onClick={() => setCode(null)}>
                {tr("studio:studioPage.close")}
              </button>
            </div>
          </div>
        </Sheet>
      )}
    </div>
  );
}

export default function StudioPage(props: ToolProps) {
  return (
    <ReactFlowProvider>
      {/* the browser's own right-click menu never shows in the Studio (text boxes keep theirs) */}
        <Studio {...props} />
    </ReactFlowProvider>
  );
}


/** True under a window width (1.0.1: the toolbar's More menu). */
function useNarrow(query = "(max-width: 1199px)") {
  const [narrow, setNarrow] = useState(() => typeof window !== "undefined" && window.matchMedia(query).matches);
  useEffect(() => {
    const m = window.matchMedia(query);
    const on = () => setNarrow(m.matches);
    m.addEventListener("change", on);
    on();
    return () => m.removeEventListener("change", on);
  }, [query]);
  return narrow;
}

/** The toolbar's overflow in a narrow window: the controls that didn't fit, one under another. */
function MoreMenu({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc);
    };
  }, [open]);
  return (
    <span className="st-more" ref={box}>
      <button type="button" className="btn" data-testid="studio-more" aria-haspopup="true" aria-expanded={open} onClick={() => setOpen(!open)} title={tr("studio:studioPage.theRestOfTheToolbar")}>
        {tr("studio:studioPage.more2")}
      </button>
      {open && (
        <div
          className="st-more-list"
          role="group"
          aria-label={tr("studio:studioPage.more")}
          onClickCapture={(e) => {
            // a pick that opens something else (a submenu's item, Mode settings, Versions, Test run)
            // closes More; Undo/Redo, the checkbox and the pickers keep it open
            const t = (e.target as HTMLElement).closest<HTMLElement>("button, a");
            if (!t || t.getAttribute("aria-haspopup")) return;
            if (t.getAttribute("role") === "menuitem" || ["studio-mode-settings", "studio-versions-button", "studio-test"].includes(t.dataset.testid ?? "")) setTimeout(() => setOpen(false), 0);
          }}
        >
          {children}
        </div>
      )}
    </span>
  );
}
