// The editor's Compile panel: SDHLT downloaded on first use (asked first), a preset, an optional
// cordon around what's picked, the compile streamed with plain-language problems that point
// back into the map, the leak line in 3D, and Playtest: compile, put the map in the game, write
// its .res, optionally teach bots the map, and start the game on it with bots.
// Mounted by the editor as a side tab (`<CompilePanel />`); the leak line is drawn by LeakLine.tsx.

import { refreshPortals } from "./extrasStore"; // 2.0 (editor extras)
import { mapNameProblem, mapNameProblemText } from "./mapName"; // P5
import { goToLeak } from "./LeakTools"; // P5
import { useCallback, useEffect, useRef, useState } from "react";
import { BusyButton, SteamProgress, useConfirm, useToast } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import * as api from "./compileApi";
import { remixMap } from "../community/communityApi"; // Parity A: Remix it, from a Community map's clash
import { saveSettings } from "./editorApi";
import type { Job, Preset, Problem } from "./compileApi";
import { originOf, useEditor } from "./store";
import "./compile.css";
import { useNav } from "../../../store";
import { CordonPanel } from "./CordonPanel";
import { cameraPos, cordonOf } from "./extras";
import { fmtDate, fmtList, fmtNumber, hasText, serverList, serverText, tr, Trans } from "../../../i18n";

/** A job result's words: its sentences (`lines`, each translated) when it has them, else its message. */
const resultText = (r: { message?: string; lines?: string[] } | null | undefined): string => (r?.lines?.length ? serverList(r, "lines").join(" ") : serverText(r, "message"));
import { madeForOf } from "./kits"; // P5: the modes the map is made for come first
import { useP5 } from "./p5store"; // P5: Playtest from anywhere
import { budgetWarnings } from "./BudgetPanel"; // P5
import { modeName } from "../../../gameText";
import { ProfilePicker } from "./CompileProfiles"; // 2.0 (editor parity): saved compile profiles
import { keepProfile, profileFor } from "./parityApi";
import { NumInput } from "../../../numInput";
import { NoGameHelp } from "../../NoGameHelp";
import { openPage } from "../../../hubs"; // 2.0 (UX audit C): the compiled map's next steps

const PRESETS: { id: Preset; label: string; hint: string }[] = [
  { id: "fast", get label() { return tr("editor:compilePanel.fast"); }, get hint() { return tr("editor:compilePanel.quickLightingAndNoVisibility"); } },
  { id: "normal", get label() { return tr("editor:compilePanel.normal"); }, get hint() { return tr("editor:compilePanel.visibilityAndNormalLightingHow"); } },
  { id: "final", get label() { return tr("editor:compilePanel.final"); }, get hint() { return tr("editor:compilePanel.fullVisibilityAndExtraQuality"); } },
];

const KEEP_LINES = 3000;
const mb = (b: number) => tr("common:units.mb", { n: fmtNumber(b / 1_048_576, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) });
const secs = (s: number) => (s < 60 ? tr("common:units.sec", { n: s }) : s < 3600 ? tr("common:units.minSec", { min: Math.floor(s / 60), sec: s % 60 }) : tr("common:units.hMin", { h: Math.floor(s / 3600), min: Math.floor((s % 3600) / 60) }));
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
/** 1.0.1: "just now", "5 min ago", "3 h ago", else the date. */
function ago(when: number) {
  const s = Math.max(0, Math.round(Date.now() / 1000 - when));
  if (s < 60) return tr("editor:compilePanel.justNow");
  if (s < 3600) return tr("editor:compilePanel.minAgo", { minutes: Math.floor(s / 60) });
  if (s < 86400) return tr("common:units.hAgo", { n: Math.floor(s / 3600) });
  return fmtDate(when * 1000);
}

// 1.0.1: a playtest's steps, each timed, with what happened
type StepId = "compile" | "res" | "teach" | "game";
type StepState = "waiting" | "running" | "done" | "skipped" | "failed" | "stopped";
type PtStep = { id: StepId; label: string; state: StepState; started?: number; seconds?: number; note?: string };
const stepWord = (s: StepState) => tr(`editor:compilePanel.step.${s}`);
/** Maps this many brushes or more count as big when bots learn them (br_valley, 5,426 brushes, took 25 minutes). */
const BIG_MAP = 2000;

function pref<T extends string | number | boolean>(key: string, fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    if (v == null) return fallback;
    return (typeof fallback === "number" ? Number(v) : typeof fallback === "boolean" ? v === "1" : v) as T;
  } catch {
    return fallback;
  }
}
function keep(key: string, v: string | number | boolean) {
  try {
    localStorage.setItem(key, typeof v === "boolean" ? (v ? "1" : "0") : String(v));
  } catch {
    /* private window */
  }
}

/** Selects what a problem is about and points the camera at it. */
function goTo(p: Problem) {
  const s = useEditor.getState();
  const look = useTools.getState().look;
  if (p.brush != null && s.brushes.get(p.brush)) {
    const b = s.brushes.get(p.brush)!;
    s.select({ brushes: [p.brush], entities: [], face: null });
    look(b.min.map((x, k) => (x + b.max[k]) / 2) as Vec3, Math.max(64, ...b.max.map((x, k) => x - b.min[k])));
  } else if (p.entity != null) {
    s.select({ brushes: [], entities: [p.entity], face: null });
    const e = s.doc?.entities.find((x) => x.id === p.entity);
    const o = (e && originOf(e.keys)) ?? p.at ?? null;
    if (o) look(o, 64);
  } else if (p.at) {
    look(p.at, 96);
  }
}

export function CompilePanel() {
  const toast = useToast();
  const ask = useConfirm();
  const [status, setStatus] = useState<api.CompileStatus | null>(null);
  const [preset, setPreset] = useState<Preset>(() => pref<string>("ls.compile.preset", "normal") as Preset);
  // 2.0 (editor parity): a saved profile ("": the preset), kept per map; Playtest uses it too
  const uid = useEditor((s) => s.doc?.editor?.mapName || s.doc?.name || null);
  const [profile, setProfileHere] = useState<string>(() => profileFor(uid));
  useEffect(() => setProfileHere(profileFor(uid)), [uid]);
  const setProfile = (name: string) => {
    setProfileHere(name);
    keepProfile(uid, name);
  };
  const [name, setName] = useState("");
  const [job, setJobHere] = useState<Job | null>(null);
  const [lines, setLines] = useState<string[]>([]);
  const [partial, setPartial] = useState("");
  // the playtest's own steps after the compile ("Teaching bots the map…"), null when idle
  const [phase, setPhase] = useState<string | null>(null);
  const [starting, setStartingHere] = useState(false);
  const [playing, setPlayingHere] = useState(false);
  // (also told to the Compile tab: it shows a running dot, the panel folded or not; the async
  // steps keep calling these after the panel closes, so the tab stays right)
  const setJob = (j: Job) => {
    setJobHere(j);
    api.useCompileRun.setState({ job: j.running });
  };
  const setStarting = (v: boolean) => {
    setStartingHere(v);
    api.useCompileRun.setState({ starting: v });
  };
  const setPlaying = (v: boolean) => {
    setPlayingHere(v);
    api.useCompileRun.setState({ playing: v });
  };
  const [stopping, setStopping] = useState(false);
  const [modes, setModes] = useState<api.Mode[]>([]);
  const [mode, setMode] = useState<string>(() => pref<string>("ls.compile.mode", "classic"));
  const [bots, setBots] = useState<number>(() => pref<number>("ls.compile.bots", 8));
  const [teach, setTeach] = useState<boolean>(() => pref<boolean>("ls.compile.teach", true));
  // the compiler leaves two cores free (and runs below normal priority) unless asked
  const [allCores, setAllCores] = useState<boolean>(() => pref<boolean>("ls.compile.allCores", false));
  // Parity A: a Community map's name refused, with the two ways on
  const [clash, setClash] = useState<api.CommunityClash | null>(null);
  // Parity A: "Teach bots and send to my servers": the step running, and the summary at the end
  const [outStep, setOutStepText] = useState<string | null>(null);
  // (C10) when the send-out's step began, and the app job's own detail for it ("step 2 of 3: ...")
  const [outStarted, setOutStarted] = useState(0);
  const [outDetail, setOutDetail] = useState("");
  const setOutStep = (s: string | null) => {
    setOutStepText(s);
    setOutStarted(Date.now());
    setOutDetail("");
  };
  const [outSummary, setOutSummary] = useState<string[] | null>(null);
  const outStop = useRef(false);
  // 1.0.1: the playtest's steps (kept on screen after it ends, until the next one), Stop and Skip
  const [steps, setSteps] = useState<PtStep[] | null>(null);
  const stepsRef = useRef<PtStep[]>([]);
  const ptStop = useRef<null | "stop" | "skip">(null);
  const [ptAsked, setPtAsked] = useState<null | "stop" | "skip">(null);
  const [teachDetail, setTeachDetail] = useState("");
  const [choice, setChoice] = useState<{ text: string; yes: string; no: string; done: (yes: boolean) => void } | null>(null);
  const [now, setNow] = useState(() => Date.now());
  // 1.0.1: the map's last compile and playtest, from their logs on disk
  const [last, setLast] = useState<{ map: string; compile?: api.LastCompile | null; playtest?: api.LastPlaytest | null } | null>(null);
  const following = useRef(false);
  // (the last compile asked for got going: not refused before it started)
  const compileStarted = useRef(false);
  const logBox = useRef<HTMLPreElement>(null);
  const leak = api.useLeak();

  const loadStatus = useCallback(async () => {
    const s = await api.getStatus();
    setStatus(s);
    return s;
  }, []);

  /** Follows the job to its end, streaming its output; the finished job (null: lost the app). */
  const follow = useCallback(async (fresh: boolean): Promise<Job | null> => {
    if (following.current) return null;
    following.current = true;
    let next = 0;
    if (fresh) {
      setLines([]);
      setPartial("");
    }
    let misses = 0;
    try {
      for (;;) {
        const p = await api.getProgress(next);
        if (p.error || !p.job) {
          if (++misses >= 10) return null;
        } else {
          misses = 0;
          const add = p.lines ?? [];
          if (add.length) setLines((old) => [...old, ...add].slice(-KEEP_LINES));
          next = p.next ?? next;
          setPartial(p.partial ?? "");
          setJob(p.job);
          if (p.job.leak) {
            api.useLeak.getState().set(p.job.leak.points);
            void api.useLeak.getState().refresh(); // P5: the hole and the brushes round it
          }
          if (!p.job.running) {
            void refreshPortals(); // 2.0: the portals of this compile, for the portal view
            return p.job;
          }
        }
        await new Promise((r) => setTimeout(r, 500));
      }
    } finally {
      following.current = false;
    }
  }, []);

  // on opening: the status, the modes, and a job already running (from before the panel opened)
  useEffect(() => {
    void loadStatus().then((s) => {
      if (s.busy) void follow(true);
    });
    void api.getModes().then((r) => {
      if (r.modes?.length) setModes([...r.modes].sort((a, b) => modeName(a).localeCompare(modeName(b))));
    });
  }, [loadStatus, follow]);

  // P5: the modes the map is made for (Gameplay > Mode kits) first, and picked when the last
  // used mode isn't one of them
  // (the game's mode list has short ids)
  // 1.0.1: how big the map is, for how long teaching bots may take
  const brushCount = useEditor((s) => s.brushes.size);
  const madeKey = useEditor((s) => madeForOf(s.doc?.world).map((m) => m.id).join(" "));
  const made = madeKey ? madeKey.split(" ") : [];
  const rank = (id: string) => (made.includes(id) ? made.indexOf(id) : made.length);
  const shownModes = [...modes].sort((a, b) => rank(a.id) - rank(b.id));
  useEffect(() => {
    const first = made.find((m) => modes.some((x) => x.id === m));
    if (first && !made.includes(mode)) setMode(first);
  }, [madeKey, modes]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!name && status?.suggestName) setName(status.suggestName);
  }, [status?.suggestName]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const el = logBox.current;
    if (el && el.scrollHeight - el.scrollTop - el.clientHeight < 80) el.scrollTop = el.scrollHeight;
  }, [lines, partial]);

  const running = !!job?.running || starting || playing;

  // 1.0.1: the running step or stage kept in sight (under the sticky row) as the playtest goes on
  useEffect(() => {
    document.querySelector(".compile-panel .compile-step.is-running, .compile-panel .compile-stage.is-running")?.scrollIntoView({ block: "nearest" });
  }, [steps, job?.stage]);

  const refreshLast = useCallback(async (map: string) => {
    if (!map || mapNameProblem(map)) return setLast(null);
    const r = await api.lastLogs(map);
    setLast(r.error ? null : { map, compile: r.compile, playtest: r.playtest });
  }, []);
  // (the name being typed: asked once it settles)
  const logName = (name.trim() || status?.suggestName || "").trim();
  useEffect(() => {
    const t = setTimeout(() => void refreshLast(logName), 400);
    return () => clearTimeout(t);
  }, [logName, refreshLast]);

  // the steps' times tick while something runs
  const ticking = playing || !!job?.running || !!outStep;
  useEffect(() => {
    if (!ticking) return;
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, [ticking]);

  const setStep = (id: StepId, patch: Partial<PtStep>) => {
    stepsRef.current = stepsRef.current.map((x) => (x.id === id ? { ...x, ...patch } : x));
    setSteps(stepsRef.current);
  };
  const startStep = (id: StepId) => setStep(id, { state: "running", started: Date.now() });
  const endStep = (id: StepId, state: StepState, note?: string) => {
    const x = stepsRef.current.find((y) => y.id === id);
    setStep(id, { state, note, seconds: x?.started ? Math.round((Date.now() - x.started) / 1000) : undefined });
  };

  const download = async () => {
    setStarting(true);
    const r = await api.setUpCompiler();
    setStarting(false);
    if (r.error) return toast(serverText(r), true);
    if (r.installed) return void loadStatus();
    const j = await follow(true);
    await loadStatus();
    if (j?.error) toast(serverText(j), true);
    else if (j && !j.stopped) toast(tr("editor:compilePanel.sdhltIsReadyYouCan"));
  };

  /** Starts a compile and follows it; the finished job when it compiled. */
  /** (2.0, UX audit C: `ifCan`, a plain Compile, puts the map in the game too when it can) */
  const compile = async (install: boolean, as?: string, ifCan = false): Promise<Job | null> => {
    compileStarted.current = false;
    const n = (as ?? name).trim();
    const why = mapNameProblem(n);
    if (why) {
      toast(mapNameProblemText(why), true);
      return null;
    }
    api.useLeak.getState().set(null);
    // P4: the cordon (boxes kept in the project); a playtest spawns inside it
    const cd = cordonOf(useEditor.getState().doc);
    const cordoned = cd.on && cd.boxes.length > 0;
    const cam = install ? cameraPos() : null;
    setStarting(true);
    const r = await api.startCompile({
      preset,
      ...(profile ? { profile } : {}),
      name: n || undefined,
      install,
      ...(ifCan && !install ? { installIfCan: true } : {}),
      allCores,
      ...(cordoned ? { cordons: cd.boxes, cordonOptions: { seal: cd.seal, keepLights: cd.keepLights, spawn: install, ...(cam ? { spawnAt: cam } : {}) } } : {}),
    });
    setStarting(false);
    if (r.community) {
      setClash(r.community);
      return null;
    }
    if (r.error) {
      toast(serverText(r), true);
      return null;
    }
    setClash(null);
    compileStarted.current = true;
    if (r.map && r.map !== name) setName(r.map);
    const j = await follow(true);
    void refreshLast(r.map || n);
    if (!j) {
      toast(tr("editor:compilePanel.lostTouchWithTheCompiler"), true);
      return null;
    }
    if (j.stopped) {
      toast(tr("editor:compilePanel.compileStopped"));
      return null;
    }
    if (j.error) {
      toast(serverText(j), true);
      return null;
    }
    return j;
  };

  const onCompile = async () => {
    const j = await compile(false, undefined, true);
    const map = j?.result?.map;
    if (!map) return null;
    // (in the game: its .res too, as a playtest writes it, so the download list is right)
    if (j.result?.installed) await api.writeRes(map);
    toast(tr(j.result?.installed ? "editor:compilePanel.mapInTimeInGame" : "editor:compilePanel.mapInTime", { map, time: secs(j.seconds) }));
    return j;
  };

  /** 1.0.1: bots taught the map, following the app's job; Stop and Skip end it early. */
  const teachBots = async (map: string, hadNav: boolean): Promise<{ state: StepState; note: string }> => {
    const lr = await api.learnNav(map);
    if (lr.error) return { state: "failed", note: tr("editor:compilePanel.botsDidntLearnTheyllFind", { map, error: lr.error }) };
    let seen = false;
    let asked = -1;
    let idle = 0;
    let misses = 0;
    const early = (want: "stop" | "skip") =>
      want === "skip"
        ? { state: "skipped" as const, note: hadNav ? tr("editor:compilePanel.skippedBotsUse") : tr("editor:compilePanel.skippedBotsWillWanderUntil") }
        : { state: "stopped" as const, get note() { return tr("editor:compilePanel.stoppedWhileBotsWereLearning"); } };
    for (let i = 0; ; i++) {
      await sleep(800);
      const want = ptStop.current;
      if (want && asked < 0) {
        asked = i;
        void api.learnStop();
      }
      // (stopped: a few seconds for the hidden server to close, then on)
      if (want && i - asked > 15) return early(want);
      const j = await api.setupJob();
      if (!j.state) {
        if (++misses >= 10) return { state: "failed", note: tr("editor:compilePanel.botsDidntLearnBefore", { map }) };
        continue;
      }
      misses = 0;
      if (j.state === "running") {
        seen = true;
        const d = j.steps?.find((x) => x.state === "running")?.detail;
        // (its own "(3 min so far)": the step shows the time)
        if (d) setTeachDetail(d.replace(/\s*\(\d+ min so far\)$/, ""));
      }
      if (j.state === "done" || j.state === "error") {
        if (want) return early(want);
        if (j.state === "done") return { state: "done", get note() { return tr("editor:compilePanel.botsLearnedTheMap"); } };
        const said = await api.learnResult();
        // P5: say why (the run's own summary, else the job's error), never a bare "couldn't"
        return { state: "failed", note: tr("editor:compilePanel.botsDidntLearn", { map, reason: resultText(said.result) || (j.error ? serverText(j) : "") || tr("editor:compilePanel.theHiddenServerStoppedWithout") }) };
      }
      if (j.state === "idle" && (seen || ++idle > 10)) {
        if (want) return early(want);
        return { state: "failed", note: tr("editor:compilePanel.botsDidntLearnBefore", { map }) };
      }
    }
  };

  // 2.0 (UX audit C): Playtest saves the project first. A map with a project file is saved as it
  // is; a map never saved asks once (Save first, or play without saving: it's in the recovery copy)
  const askedUnsaved = useRef<number | null>(null);
  const saveBeforePlay = async (): Promise<boolean> => {
    const ed = useEditor.getState();
    const d = ed.doc;
    if (!d?.dirty) return true;
    if (d.saved) {
      await ed.file("save");
      return true;
    }
    if (askedUnsaved.current === d.docId) return true;
    askedUnsaved.current = d.docId;
    return ask(tr("editor:compilePanel.saveBeforePlaytest", { name: d.name || tr("editor:mapEditor.untitled") }), {
      ok: tr("editor:compilePanel.playWithoutSaving"),
      save: {
        label: () => tr("editor:compilePanel.saveFirst"),
        busy: () => tr("editor:store.busy.save"),
        failed: () => tr("editor:compilePanel.notSavedYet"),
        run: async () => {
          await useEditor.getState().file("save");
          return !!useEditor.getState().doc?.saved;
        },
      },
    });
  };

  const onPlaytest = async () => {
    // P5: a limit over 90% (Budget panel) is said first, never a silent block
    const over = await budgetWarnings();
    if (over.length && !(await ask(tr("editor:compilePanel.nearTheEnginesLimits", { over: over.join("; ") }), { ok: tr("editor:compilePanel.playtestAnyway") }))) return;
    if (!(await saveBeforePlay())) return;
    ptStop.current = null;
    setPtAsked(null);
    setTeachDetail("");
    stepsRef.current = [
      { id: "compile", get label() { return tr("editor:compilePanel.compile"); }, state: "waiting" },
      { id: "res", get label() { return tr("editor:compilePanel.writeTheMapsResFile"); }, state: "waiting" },
      { id: "teach", get label() { return tr("editor:compilePanel.teachBotsTheMap"); }, state: "waiting" },
      { id: "game", get label() { return tr("editor:compilePanel.startTheGame"); }, state: "waiting" },
    ];
    setSteps(stepsRef.current);
    setPlaying(true);
    const began = Date.now();
    let map = name.trim();
    let outcome: "ok" | "failed" | "stopped" = "failed";
    let learner = false;
    let keepLog = true;
    const stopNow = () => ptStop.current === "stop";
    try {
      startStep("compile");
      const j = await compile(true);
      if (!j?.result?.map) {
        // (refused before it started: a Community map's name, a bad name; its box says why)
        if (!compileStarted.current) {
          keepLog = false;
          setSteps(null);
          return;
        }
        if (stopNow()) {
          outcome = "stopped";
          endStep("compile", "stopped");
        } else endStep("compile", "failed", tr("editor:compilePanel.theCompileDidntFinish"));
        return;
      }
      map = j.result.map;
      endStep("compile", "done");
      if (stopNow()) return void (outcome = "stopped");

      startStep("res");
      setPhase(tr("editor:compilePanel.writingTheMapsResFile"));
      const rr = await api.writeRes(map);
      if (rr.error) {
        endStep("res", "failed", tr("editor:compilePanel.theResFileWasntWritten", { error: serverText(rr) }));
        toast(tr("editor:compilePanel.theResFileWasntWritten", { error: serverText(rr) }), true);
      } else endStep("res", "done");

      // bots' knowledge: taught when asked for, unless they know this version already; offered when
      // the layout changed since they learned it and teaching is off
      const nav = j.result.nav?.state;
      const hadNav = !!j.result.hasNav;
      let doTeach = teach;
      let skipNote = "";
      if (teach && nav === "current") {
        doTeach = false;
        skipNote = tr("editor:compilePanel.botsAlreadyKnowThisVersion");
      } else if (!teach && (nav === "changed" || (nav === "unknown" && hadNav))) {
        // (C10) "unknown": the bots' file came from elsewhere or the map was replaced, so what they
        // know may not be this map: asked too
        setPhase(tr("editor:compilePanel.waitingForYourAnswer"));
        const unknown = nav === "unknown";
        doTeach = await new Promise<boolean>((done) =>
          setChoice({
            get text() { return tr(unknown ? "editor:compilePanel.botsKnowAnotherVersion" : "editor:compilePanel.youChangedTheMapsLayout"); },
            yes: tr("editor:compilePanel.teachBots"),
            no: tr("editor:compilePanel.playNow"),
            done,
          }),
        );
        setChoice(null);
        if (stopNow()) return void (outcome = "stopped");
        if (!doTeach) skipNote = tr("editor:compilePanel.skippedBotsUse");
      } else if (!teach) {
        skipNote = nav === "none" || !hadNav ? tr("editor:compilePanel.skippedTeachBotsIsOff") : tr("editor:compilePanel.skippedTeachBots");
      }
      if (doTeach) {
        learner = true;
        startStep("teach");
        setPhase(tr("editor:compilePanel.teachingBotsTheMap"));
        const t = await teachBots(map, hadNav);
        endStep("teach", t.state, serverText(t, "note"));
        setTeachDetail("");
        if (t.state === "stopped") return void (outcome = "stopped");
        if (t.state === "failed") toast(serverText(t, "note"), true);
      } else setStep("teach", { state: "skipped", note: skipNote });
      if (stopNow()) return void (outcome = "stopped");

      startStep("game");
      setPhase(tr("editor:compilePanel.startingTheGame"));
      const st = await api.gameState();
      const open = !!st.online || !!st.game_open;
      if (open && !(await ask(tr("editor:compilePanel.theGameIsOpenClose", { map }), { get ok() { return tr("editor:compilePanel.restartAndPlaytest"); } }))) {
        endStep("game", "stopped", tr("editor:compilePanel.theGameWasLeftOpen"));
        return void (outcome = "stopped");
      }
      if (stopNow()) {
        endStep("game", "stopped");
        return void (outcome = "stopped");
      }
      const lr = await api.launchGame({ map, bots, mode: modes.length ? mode : undefined, restart: open || undefined });
      if (lr.error) {
        endStep("game", "failed", lr.error);
        return toast(serverText(lr), true);
      }
      setPhase(tr("editor:compilePanel.joining"));
      endStep("game", "done", tr("editor:compilePanel.withBots", { count: bots }));
      outcome = "ok";
      toast(tr("editor:compilePanel.startingWithBots", { map, count: bots }));
      await sleep(2500);
    } finally {
      setPhase(null);
      setPlaying(false);
      setChoice(null);
      setPtAsked(null);
      ptStop.current = null;
      if (keepLog && map && !mapNameProblem(map)) {
        const lines = stepsRef.current.map((x) => `${x.label}: ${x.state === "waiting" ? tr("editor:compilePanel.notRunLower") : stepWord(x.state).toLowerCase()}${x.seconds != null ? ` (${secs(x.seconds)})` : ""}${x.note ? `. ${x.note}` : ""}`);
        void api.keepPlaytestLog({ map, outcome, lines, learner, seconds: Math.round((Date.now() - began) / 1000) }).then(() => refreshLast(map));
      }
    }
  };

  const openLog = async (map: string, which: "compile" | "playtest") => {
    const r = await api.openLog(map, which);
    if (r.error) toast(serverText(r), true);
  };

  /** 1.0.1: Stop, through every step of a playtest (the compile, teaching bots, before the game starts). */
  const stopPlaytest = async () => {
    ptStop.current = "stop";
    setPtAsked("stop");
    if (choice) choice.done(false);
    if (job?.running) {
      const r = await api.cancelCompile();
      if (r.error) toast(serverText(r), true);
    }
  };
  const skipTeaching = () => {
    ptStop.current = "skip";
    setPtAsked("skip");
  };

  const stop = async () => {
    setStopping(true);
    const r = await api.cancelCompile();
    setStopping(false);
    if (r.error) toast(serverText(r), true);
  };

  // Parity A: your own copy under a free name: the name set, then the same compile and playtest
  const saveAsEdit = async () => {
    const c = clash;
    if (!c) return;
    setClash(null);
    setName(c.editName);
    // kept in the project, so opening it again compiles to the new name (saved now when it has a file)
    const sr = await saveSettings({ mapName: c.editName });
    if (sr.error) toast(serverText(sr), true);
    else if (useEditor.getState().doc?.saved) await useEditor.getState().file("save");
    toast(tr("editor:compilePanel.yourVersionIsStays", { editName: c.editName, map: c.map }));
    setPlaying(true);
    try {
      const j = await compile(true, c.editName);
      if (j?.result?.map) toast(tr("editor:compilePanel.compiledIntoTheGamePlaytest", { map: j.result.map }));
    } finally {
      setPlaying(false);
    }
  };
  const remixIt = async () => {
    const c = clash;
    if (!c) return;
    const r = await remixMap(c.model, c.gb);
    if (r.error) return toast(serverText(r), true);
    setClash(null);
    toast(tr("editor:compilePanel.isYoursToChange", { name: r.name, original: c.name }));
  };

  // Parity A: after a Final compile: the map in the game, bots taught, then onto every server
  const sendOut = async () => {
    const map = job?.result?.map;
    if (!map) return;
    outStop.current = false;
    setOutSummary(null);
    const said: string[] = [];
    const stopped = () => outStop.current;
    try {
      if (!job?.result?.installed) {
        setOutStep(tr("editor:compilePanel.puttingTheMap"));
        const ir = await api.installLast();
        if (ir.error) {
          if (/came from Community/.test(ir.error)) return void (await compile(true));
          said.push(`Stopped: ${ir.error}`);
          return;
        }
        await api.writeRes(map);
      }
      if (stopped()) return void said.push(tr("editor:compilePanel.stoppedBeforeTeachingBots"));
      setOutStep(tr("editor:compilePanel.teachingBots"));
      const lr = await api.learnNav(map);
      if (lr.error) said.push(tr("editor:compilePanel.botsWerentTaught", { map, error: serverText(lr) }));
      else {
        const end = await followJob();
        const r = await api.learnResult();
        if (stopped()) said.push(tr("editor:compilePanel.teachingBotsWasStopped"));
        else if (!end || end.state === "error") said.push(tr("editor:compilePanel.botsNotTaught", { map, reason: resultText(r.result) || (end?.error ? serverText(end) : "") || tr("editor:compilePanel.theHiddenServerStoppedWithout") }));
        else said.push(tr("editor:compilePanel.botsLearned", { map }));
      }
      said.push(tr("editor:compilePanel.mapKnowledgeTheBotsBuild"));
      if (stopped()) return;
      const list = await api.copyServers(map);
      const to = (list.servers ?? []).filter((x) => !x.missing);
      if (list.error) return void said.push(tr("editor:compilePanel.notSentToServers", { error: list.error }));
      if (!to.length) return void said.push(tr("editor:compilePanel.youHaveNoServersSet"));
      setOutStep(tr("editor:compilePanel.sendingToServers", { count: to.length }));
      const cr = await api.copyToServers(map, to.map((x) => x.id));
      if (cr.error) return void said.push(tr("editor:compilePanel.notSentToServers", { error: cr.error }));
      await followJob();
      const out = (await api.copyResult()).result;
      if (out?.message) said.push(out.message);
      for (const f of out?.failed ?? []) said.push(`${f.server}: ${f.why}.`);
    } finally {
      setOutStep(null);
      setOutSummary(said);
    }
  };
  /** The app's setup job (nav learning, a copy) to its end; stops it when asked. Big maps take
   *  25 minutes or more to learn under Wine, so it follows a running job for up to 4 hours (it
   *  ends sooner when the job stops answering). */
  const followJob = async (): Promise<api.SetupJob | null> => {
    let seen = false;
    let asked = -1;
    let misses = 0;
    for (let i = 0; i < 18000; i++) {
      await new Promise((r) => setTimeout(r, 800));
      if (outStop.current && asked < 0) {
        asked = i;
        void api.learnStop();
        void api.copyStop();
      }
      // (stopped: a few seconds for the job to wind down, then on to the summary)
      if (asked >= 0 && i - asked > 12) return null;
      const j = await api.setupJob();
      if (!j.state) {
        if (++misses >= 10) return null;
        continue;
      }
      misses = 0;
      if (j.state === "running") {
        seen = true;
        const d = j.steps?.find((x) => x.state === "running")?.detail;
        if (d) setOutDetail(d.replace(/\s*\(\d+ min so far\)$/, ""));
      }
      if (j.state === "done" || j.state === "error") return j;
      if (j.state === "idle" && (seen || i > 10)) return null;
    }
    return null;
  };

  // 2.0 (UX audit C): Publish asked for a map that isn't in the game: compile it in, then Publish
  const publishAsked = useP5((x) => x.publishAsked);
  useEffect(() => {
    const p = useP5.getState();
    if (!status || status.error || publishAsked <= p.publishDone) return;
    p.set({ publishDone: publishAsked });
    if (running) return toast(tr("editor:compilePanel.aCompileIsRunningAlready"), true);
    void onCompile().then((j) => {
      if (j?.result?.installed && j.result.map) useNav.getState().go("tools", `community:publish:${j.result.map}`);
      else if (j?.result?.map) toast(tr("editor:compilePanel.notInGameSoNoPublish", { map: j.result.map }), true);
    });
  }, [publishAsked, status]); // eslint-disable-line react-hooks/exhaustive-deps

  // P5: Playtest asked for from anywhere (F5, Map > Playtest, the editor bar's button)
  const asked = useP5((x) => x.playtestAsked);
  useEffect(() => {
    const p = useP5.getState();
    if (!status || status.error || asked <= p.playtestDone) return;
    p.set({ playtestDone: asked });
    if (running) return toast(tr("editor:compilePanel.aCompileIsRunningAlready"), true);
    void onPlaytest();
    // (its progress shows in the Playtest box: bring it into sight)
    requestAnimationFrame(() => document.querySelector(".compile-playtest")?.scrollIntoView({ block: "nearest" }));
  }, [asked, status]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!status) {
    return (
      <section className="tools-panel">
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:compilePanel.checkingTheMapCompiler")}
        </p>
      </section>
    );
  }
  if (status.error) {
    return (
      <section className="tools-panel">
        <p className="small-note">{status.error}</p>
        <button type="button" className="btn small" onClick={() => void loadStatus()}>{tr("editor:compilePanel.tryAgain")}</button>
        <CordonPanel />
      </section>
    );
  }

  const settingUp = job?.kind === "setup" && job.running;
  if (!status.installed) {
    return (
      <section className="tools-panel compile-panel">
        {/* (the game first: without it, SDHLT's download can't start either: B-W4) */}
        {status.noGame && <NoGameHelp className="no-game-help compile-nogame" level={3} title={tr("editor:compilePanel.noGameTitle")} need={tr("editor:compilePanel.noGameNeed")} compact />}
        <p>
          <Trans t={tr} k="editor:compilePanel.needsSdhlt" vars={{ size: mb(status.bytes) }} components={{ b: <strong /> }} />
        </p>
        <p className="small-note muted">{serverText(status, "licence")}</p>
        {settingUp ? (
          <SteamProgress value={job!.fraction} title={tr("editor:compilePanel.gettingTheMapCompiler")} text={serverText(job!, "label")} foot={tr("editor:compilePanel.onlyThisOnce")} />
        ) : (
          <div className="editor-row wrap">
            <BusyButton className="btn" busy={starting} label={tr("editor:compilePanel.downloadSdhlt", { size: mb(status.bytes) })} busyLabel={tr("editor:compilePanel.starting")} disabled={!status.canRun} onClick={() => void download()} />
            <a className="small-note" href="https://github.com/seedee/SDHLT" target="_blank" rel="noreferrer">{tr("editor:compilePanel.aboutSdhlt")}</a>
          </div>
        )}
        {!status.noGame && !status.canRun && status.cantRun && <p className="small-note">{status.cantRun}</p>}
        {job?.kind === "setup" && !job.running && job.error && <p className="small-note compile-bad">{job.error}</p>}
        <CordonPanel />
      </section>
    );
  }

  const compiling = job?.kind === "compile" && job.running;
  const stages = job?.kind === "compile" ? job.stages ?? [] : [];
  const teaching = !!steps?.some((x) => x.id === "teach" && x.state === "running");
  // 1.0.1: the sticky row's words: the running step (a playtest) or stage (a compile), and its time
  const runStep = playing ? steps?.find((x) => x.state === "running") : undefined;
  const runStage = stages.find((r) => r.state === "running");
  const liveName = ptAsked === "stop" || stopping ? tr("editor:compilePanel.stopping") : ptAsked === "skip" ? tr("editor:compilePanel.skipping") : runStep && runStep.id !== "compile" ? runStep.label : runStage ? (playing ? tr("editor:compilePanel.compileStage", { stage: runStage.name }) : runStage.name) : playing ? phase ?? tr("editor:compilePanel.compile") : (job?.label ? serverText(job, "label") : tr("editor:compilePanel.compiling"));
  const liveSecs = runStep && runStep.id !== "compile" ? (runStep.started ? Math.max(0, Math.round((now - runStep.started) / 1000)) : null) : runStage?.seconds ?? (compiling ? job?.seconds ?? null : null);
  const nameWhy = mapNameProblem(name.trim());
  const nameBad = !!nameWhy;
  const problems = job?.kind === "compile" ? job.problems : [];
  const errors = problems.filter((p) => p.level === "error");
  const warnings = problems.filter((p) => p.level === "warning");
  const done = job?.kind === "compile" && !job.running && job.result?.map ? job.result : null;

  return (
    <section className="tools-panel compile-panel">
      {(compiling || playing) && (
        // 1.0.1: what's running and its Stop (and Skip teaching) always in sight, however short the dock
        <div className="compile-live" role="status" aria-label={tr("editor:compilePanel.runningNow")}>
          <span className="compile-live-name">
            <span className="spinner" aria-hidden="true" />
            {liveName}
          </span>
          {liveSecs != null && <span className="compile-live-time">{secs(liveSecs)}</span>}
          <span className="compile-live-actions">
            {playing ? (
              <>
                {teaching && <BusyButton className="btn small" busy={ptAsked === "skip"} label={tr("editor:compilePanel.skipTeachingPlayNow")} busyLabel={tr("editor:compilePanel.skipping")} disabled={!!ptAsked} title={tr("editor:compilePanel.startsTheGameNowBots")} onClick={skipTeaching} />}
                <BusyButton className="btn small" busy={ptAsked === "stop"} label={tr("editor:compilePanel.stop")} busyLabel={tr("editor:compilePanel.stopping")} disabled={!!ptAsked} onClick={() => void stopPlaytest()} />
              </>
            ) : (
              <BusyButton className="btn small" busy={stopping} label={tr("editor:compilePanel.stop")} busyLabel={tr("editor:compilePanel.stopping")} onClick={() => void stop()} />
            )}
          </span>
        </div>
      )}
      {status.noGame ? <NoGameHelp className="no-game-help compile-nogame" level={3} title={tr("editor:compilePanel.noGameTitle")} need={tr("editor:compilePanel.noGameNeed")} compact /> : !status.canRun && status.cantRun && <p className="small-note compile-bad">{status.cantRun}</p>}

      {/* 2.0 (UX audit C): after a compile, one quiet row: where the map is, and the next steps */}
      {done && !running && <CompiledNext done={done} />}

      <h4 className="compile-head">{tr("editor:compilePanel.compile")}</h4>
      <label className={`editor-field${nameBad ? " compile-field-bad" : ""}`}>
        {tr("editor:compilePanel.mapName")}
        <input value={name} maxLength={31} spellCheck={false} placeholder={status.suggestName ?? "my_map"} disabled={running} aria-invalid={nameBad} onChange={(e) => setName(e.target.value.replace(/\s/g, "_"))} />
        {nameBad && <span className="compile-bad small-note" role="alert">{mapNameProblemText(nameWhy)}</span>}
      </label>

      <ProfilePicker
        presets={PRESETS}
        preset={preset}
        profile={profile}
        disabled={running}
        onPreset={(id) => {
          setPreset(id);
          keep("ls.compile.preset", id);
        }}
        onProfile={setProfile}
      />

      <CordonPanel disabled={running} />

      <label className="editor-check compile-check" title={tr("editor:compilePanel.offTheCompilerLeavesTwo")}>
        <input
          type="checkbox"
          checked={allCores}
          disabled={running}
          onChange={(e) => {
            setAllCores(e.target.checked);
            keep("ls.compile.allCores", e.target.checked);
          }}
        />
        {tr("editor:compilePanel.useAllCoresFaster")}
      </label>
      {status.cores != null && (
        <p className="small-note muted">
          {allCores ? tr("editor:compilePanel.usesAllCores", { count: status.cores }) : tr("editor:compilePanel.usesSomeCores", { threads: status.threads ?? Math.max(1, status.cores - 2), count: status.cores })}
        </p>
      )}

      <div className="editor-row wrap">
        <BusyButton className="btn primary" busy={starting && !playing} label={tr("editor:compilePanel.compile")} busyLabel={tr("editor:compilePanel.starting")} disabled={running || !status.canRun || nameBad} onClick={() => void onCompile()} />
      </div>

      <fieldset className="compile-playtest" disabled={running || !status.canRun}>
        <legend>{tr("editor:compilePanel.playtest")}</legend>
        <div className="editor-row wrap">
          {modes.length > 0 && (
            <label className="editor-field compile-inline">
              {tr("editor:compilePanel.mode")}
              <select
                value={modes.some((m) => m.id === mode) ? mode : shownModes[0].id}
                onChange={(e) => {
                  setMode(e.target.value);
                  keep("ls.compile.mode", e.target.value);
                }}
              >
                {shownModes.map((m) => (
                  <option key={m.id} value={m.id}>
                    {modeName(m)}
                    {made.includes(m.id) ? tr("editor:compilePanel.made") : ""}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label className="editor-field compile-inline">
            {tr("editor:compilePanel.bots")}
            <NumInput
              min={0}
              max={31}
              whole
              value={bots}
              onChange={(n) => {
                setBots(n);
                keep("ls.compile.bots", n);
              }}
            />
          </label>
        </div>
        <label className="editor-check compile-check" title={tr("editor:compilePanel.aHiddenServerLoads")}>
          <input
            type="checkbox"
            checked={teach}
            onChange={(e) => {
              setTeach(e.target.checked);
              keep("ls.compile.teach", e.target.checked);
            }}
          />
          {tr("editor:compilePanel.teachBotsTheMapFirst")}
        </label>
        <BusyButton className="btn launch" busy={playing} label={tr("editor:compilePanel.playtest")} busyLabel={phase ?? (compiling ? serverText(job!, "label") : tr("editor:compilePanel.starting"))} onClick={() => void onPlaytest()} />
        <p className="small-note muted">{tr("editor:compilePanel.compilesPutsTheMap")}</p>
      </fieldset>

      {compiling && (
        <SteamProgress
          value={job?.fraction ?? 0}
          title={playing ? tr("editor:compilePanel.playtestName", { name }) : tr("editor:compilePanel.compilingName", { name })}
          text={stopping || ptAsked === "stop" ? tr("editor:compilePanel.stopping") : job ? serverText(job, "label") : undefined}
          foot={job ? tr("editor:compilePanel.soFar", { time: secs(job.seconds) }) : ""}
        />
      )}
      {stages.length > 0 && (
        <div className="compile-stages-box">
          <ol className="compile-stages" aria-label={tr("editor:compilePanel.compileStages")}>
            {stages.map((r) => (
              <li key={r.id} className={`compile-stage is-${r.state}`}>
                <span className="compile-stage-name">
                  {r.state === "running" && <span className="spinner" aria-hidden="true" />}
                  {r.name}
                </span>
                <span className="compile-stage-state">{stepWord(r.state)}</span>
                <span className="compile-stage-time">{r.seconds != null ? secs(r.seconds) : ""}</span>
                {/* (C10) what the running stage is doing, in plain words; VIS says it can be the long one */}
                {r.state === "running" && <span className="compile-stage-what small-note muted">{hasText(`editor:compilePanel.stageWhat.${r.id}`) ? tr(`editor:compilePanel.stageWhat.${r.id}`) : r.label}</span>}
              </li>
            ))}
          </ol>
          {compiling && <p className="small-note muted">{tr("editor:compilePanel.eachStageCanTake")}</p>}
        </div>
      )}

      {steps && (
        <div className="compile-steps-box" aria-live="polite">
          <strong className="small-note">{playing ? tr("editor:compilePanel.playtestName", { name }) : tr("editor:compilePanel.playtestSteps")}</strong>
          <ol className="compile-steps" aria-label={tr("editor:compilePanel.playtestSteps")}>
            {steps.map((x) => {
              const t = x.state === "running" && x.started ? Math.max(0, Math.round((now - x.started) / 1000)) : x.seconds;
              return (
                <li key={x.id} className={`compile-step is-${x.state}`}>
                  <div className="compile-step-line">
                    <span className="compile-step-name">
                      {x.state === "running" && <span className="spinner" aria-hidden="true" />}
                      {x.label}
                    </span>
                    <span className="compile-step-state">{x.state === "waiting" && !playing ? tr("editor:compilePanel.notRun") : stepWord(x.state)}</span>
                    <span className="compile-step-time">{t != null ? secs(t) : ""}</span>
                  </div>
                  {x.id === "teach" && x.state === "running" && (
                    <div className="small-note muted compile-step-note">
                      {ptAsked === "skip" ? tr("editor:compilePanel.skipping") : ptAsked === "stop" ? tr("editor:compilePanel.stopping") : teachDetail || tr("editor:compilePanel.gettingAHiddenServerReady")}
                      {". "}
                      {brushCount >= BIG_MAP ? tr("editor:compilePanel.bigMapsLikeThisOne", { count: brushCount, brushes: fmtNumber(brushCount) }) : tr("editor:compilePanel.usuallyAFewMinutesBigger")}
                    </div>
                  )}
                  {x.note && x.state !== "running" && <div className="small-note muted compile-step-note">{x.note}</div>}
                </li>
              );
            })}
          </ol>
          {choice && (
            <div className="compile-clash" role="alertdialog" aria-labelledby="compile-choice-text">
              <p id="compile-choice-text">{choice.text}</p>
              <div className="editor-row wrap">
                <button type="button" className="btn small primary" onClick={() => choice.done(true)}>
                  {choice.yes}
                </button>
                <button type="button" className="btn small" onClick={() => choice.done(false)}>
                  {choice.no}
                </button>
              </div>
            </div>
          )}
          {playing && teaching && !ptAsked && <p className="small-note muted">{tr("editor:compilePanel.skipStartsTheGameNow")}</p>}
        </div>
      )}

      {/* (the row at the top says "Compiled <map>"; this line only adds the time, the size and the backup) */}
      {done && (
        <p className="small-note compile-stats">
          {tr("editor:compilePanel.compiledStats", { size: mb(done.bytes ?? 0), time: secs(job!.seconds) })}
          {done.backup ? tr("editor:compilePanel.theMap") : ""}
        </p>
      )}

      {clash && (
        <div className="compile-clash" role="alertdialog" aria-labelledby="compile-clash-text">
          <p id="compile-clash-text">
            <strong>{tr("editor:compilePanel.cameFromCommunity", { map: clash.map })}</strong> {tr("editor:compilePanel.itsUpdatesWouldReplace")}
          </p>
          <div className="editor-row wrap">
            <button type="button" className="btn small primary" onClick={() => void saveAsEdit()}>
              {tr("editor:compilePanel.save")}{" "}{clash.editName}
            </button>
            <button type="button" className="btn small" onClick={() => void remixIt()} title={clash.remixable ? tr("editor:compilePanel.aRemixOfCredited", { name: clash.name, author: clash.author }) : tr("editor:compilePanel.sharedWithoutItsEditable", { name: clash.name })}>
              {tr("editor:compilePanel.remix")}
            </button>
            <button type="button" className="btn small" onClick={() => setClash(null)}>
              {tr("editor:compilePanel.cancel")}
            </button>
          </div>
        </div>
      )}

      {done && done.preset === "final" && !running && (
        <div className="compile-sendout">
          {outStep ? (
            <div className="editor-row wrap" aria-live="polite">
              <span className="small-note">
                <span className="spinner" aria-hidden="true" /> {outStep}
                {outStarted > 0 && <span className="muted"> {tr("editor:compilePanel.soFar", { time: secs(Math.max(0, Math.round((now - outStarted) / 1000))) })}</span>}
                {outDetail && <span className="muted compile-step-note"> {outDetail}</span>}
                {outStep === tr("editor:compilePanel.teachingBots") && (
                  <span className="muted"> {brushCount >= BIG_MAP ? tr("editor:compilePanel.bigMapsLikeThisOne", { count: brushCount, brushes: fmtNumber(brushCount) }) : tr("editor:compilePanel.usuallyAFewMinutesBigger")}</span>
                )}
              </span>
              <button type="button" className="btn small" onClick={() => (outStop.current = true)}>
                {tr("editor:compilePanel.cancel")}
              </button>
            </div>
          ) : (
            <button type="button" className="btn small" title={tr("editor:compilePanel.teachesBotsTheMapThen")} onClick={() => void sendOut()}>
              {tr("editor:compilePanel.teachBotsAndSend")}
            </button>
          )}
          {outSummary && !outStep && (
            <ul className="small-note compile-sendout-summary" aria-live="polite">
              {outSummary.map((l, i) => (
                <li key={i}>{l}</li>
              ))}
            </ul>
          )}
        </div>
      )}

      {problems.length > 0 && (
        <div className="editor-checks compile-problems">
          <strong className="small-note">
            {fmtList([errors.length ? tr("editor:compilePanel.problemCount", { count: errors.length }) : "", warnings.length ? tr("editor:compilePanel.warningCount", { count: warnings.length }) : ""].filter(Boolean), "unit")}
          </strong>
          <ul>
            {[...errors, ...warnings].map((p, i) => (
              <li key={i} className={`editor-issue ${p.level}`}>
                <button type="button" className="linklike" disabled={p.brush == null && p.entity == null && !p.at} title={p.detail} onClick={() => goTo(p)}>
                  {serverText(p, "message")}
                </button>
                {p.help && <div className="small-note muted">{serverText(p, "help")}</div>}
                {p.kind === "leak" && leak.points && (
                  <div className="editor-row wrap compile-leak">
                    <button type="button" className="btn small primary" title={tr("editor:compilePanel.flyAlongTheLine")} onClick={() => goToLeak()}>
                      {tr("editor:compilePanel.goToLeak")}
                    </button>
                    <button type="button" className="btn small" onClick={() => leak.toggle()}>
                      {leak.visible ? tr("editor:compilePanel.hideTheLeakLine") : tr("editor:compilePanel.showTheLeakLine")}
                    </button>
                    <button type="button" className="btn small" onClick={() => useTools.getState().look(leak.points![0], 128)}>
                      {tr("editor:compilePanel.goToItsStart")}
                    </button>
                    <button type="button" className="btn small" onClick={() => useTools.getState().look(leak.points![leak.points!.length - 1], 128)}>
                      {tr("editor:compilePanel.goToItsEnd")}
                    </button>
                  </div>
                )}
              </li>
            ))}
          </ul>
        </div>
      )}

      {last && (last.compile || last.playtest) && !running && (
        <div className="compile-last" data-testid="compile-last">
          {last.compile && (
            <div className="compile-last-line">
              <span className="small-note">
                <Trans t={tr} k={last.compile.outcome === "ok" ? "editor:compilePanel.lastCompileOk" : last.compile.outcome === "stopped" ? "editor:compilePanel.lastCompileStopped" : "editor:compilePanel.lastCompileFailed"} vars={{ map: last.compile.map, when: ago(last.compile.when) }} components={{ b: <strong /> }} />
                {last.compile.seconds ? ` ${tr("editor:compilePanel.took", { time: secs(last.compile.seconds) })}` : ""}
                {last.compile.errors ? ` ${tr("editor:compilePanel.problems", { count: last.compile.errors })}` : ""}
                {last.compile.warnings ? ` ${tr("editor:compilePanel.warnings", { count: last.compile.warnings })}` : ""}
              </span>
              <button type="button" className="linklike small-note" onClick={() => void openLog(last.map, "compile")}>
                {tr("editor:compilePanel.openTheFullLog")}
              </button>
            </div>
          )}
          {last.compile && !(job?.kind === "compile") && (last.compile.error || (last.compile.problems ?? []).some((p) => p.level === "error")) && (
            <ul className="compile-last-errors small-note">
              {last.compile.error && !(last.compile.problems ?? []).some((p) => p.message === last.compile!.error) && <li className="compile-bad">{serverText(last.compile, "error")}</li>}
              {(last.compile.problems ?? [])
                .filter((p) => p.level === "error")
                .slice(0, 5)
                .map((p, i) => (
                  <li key={i} className="compile-bad">
                    {serverText(p, "message")}
                  </li>
                ))}
            </ul>
          )}
          {last.playtest && (
            <div className="compile-last-line">
              <span className="small-note">
                <Trans t={tr} k={last.playtest.outcome === "ok" ? "editor:compilePanel.lastPlaytestOk" : last.playtest.outcome === "stopped" ? "editor:compilePanel.lastPlaytestStopped" : "editor:compilePanel.lastPlaytestFailed"} vars={{ when: ago(last.playtest.when) }} components={{ b: <strong /> }} />
              </span>
              <button type="button" className="linklike small-note" onClick={() => void openLog(last.map, "playtest")}>
                {tr("editor:compilePanel.openThePlaytestLog")}
              </button>
            </div>
          )}
        </div>
      )}

      {(lines.length > 0 || partial) && (
        <details className="compile-log" open={compiling || undefined}>
          <summary>{tr("editor:compilePanel.compilerOutput")}</summary>
          <pre ref={logBox}>
            {lines.join("\n")}
            {partial ? `\n${partial}` : ""}
          </pre>
        </details>
      )}

      <p className="small-note muted compile-foot">
        SDHLT {status.version} ·{" "}
        <a href="https://github.com/seedee/SDHLT" target="_blank" rel="noreferrer">
          {tr("editor:compilePanel.itsOwnLicense")}
        </a>
      </p>
    </section>
  );
}

export default CompilePanel;


/** 2.0 (UX audit C): after a compile, one quiet row at the top of the panel: the map, whether it's
 *  in the game and the bots know it, and what's next (play it with a friend, host it, publish it). */
function CompiledNext({ done }: { done: Partial<api.CompileResult> & { installed?: boolean } }) {
  const ask = useConfirm();
  const map = done.map ?? "";
  // (the panel was scrolled to the Compile button or the running stage: the row comes into sight)
  const row = useRef<HTMLParagraphElement>(null);
  useEffect(() => {
    row.current?.scrollIntoView({ block: "nearest" });
  }, [map, done.installed]);
  const bots = done.nav?.state === "current" ? "botsKnowIt" : done.nav?.state === "changed" ? "botsKnowOlder" : "botsDontKnowIt";
  return (
    <p ref={row} className="compile-next small-note" role="status">
      <span className="compile-next-facts">
        <span className="ok">{tr("editor:compilePanel.next.compiled", { map })}</span>
        {done.installed ? (
          <span className="ok">{tr("editor:compilePanel.next.inGame")}</span>
        ) : (
          <span className="no" title={done.notInGame ?? undefined}>
            {done.notInGame ? tr("editor:compilePanel.next.notInGameWhy", { why: done.notInGame }) : tr("editor:compilePanel.next.notInGame")}
          </span>
        )}
        {done.installed && <span className={bots === "botsKnowIt" ? "ok" : "no"}>{tr(`editor:compilePanel.next.${bots}`)}</span>}
      </span>
      {done.installed && (
        <span className="compile-next-actions">
          <button type="button" className="linklike" title={tr("editor:compilePanel.next.friendTitle")} onClick={() => void openPage("friends", ask)}>
            {tr("editor:compilePanel.next.friend")}
          </button>
          <button type="button" className="linklike" title={tr("editor:compilePanel.next.hostTitle")} onClick={() => useNav.getState().go("servers", "new")}>
            {tr("editor:compilePanel.next.host")}
          </button>
          <button type="button" className="linklike" title={tr("editor:compilePanel.makeAPackageToShare")} onClick={() => useNav.getState().go("tools", `community:publish:${map}`)}>
            {tr("editor:compilePanel.next.publish")}
          </button>
        </span>
      )}
    </p>
  );
}
