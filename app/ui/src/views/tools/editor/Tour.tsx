// P5: the first-map tour: four steps that tick off as you do them, from what New map gives you (a
// ready room with a sun and two spawns a side, tools/editor.rs starter_map): add cover with the
// Box tool, add a light, place the spawns (move or add one), F5 Playtest. Offered once after the
// first New map ("Not now", "Don't show again"); Help > First map tour starts it any time. A slim
// strip under the bar, in the page's flow, so it never covers the views or a control: the steps
// as ticks, the next one spelled out.

import { useEffect, useMemo } from "react";
import { create } from "zustand";
import { useP5 } from "./p5store";
import { keyHint } from "./Shortcuts";
import { useEditor } from "./store";
import { tr } from "../../../i18n";

const KEY = "ls.editor.tour";

type Saved = { offered: boolean; never: boolean };
function read(): Saved {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return { offered: !!v.offered, never: !!v.never };
  } catch {
    return { offered: false, never: false };
  }
}
function write(v: Saved) {
  try {
    localStorage.setItem(KEY, JSON.stringify(v));
  } catch {
    /* private window: offered again next time */
  }
}

/** Where the map was when the tour started (steps compare against it). */
type Start = { docId: number; brushes: number; lights: number; playtests: number; spawns: string; bothSpawns: boolean };

type Ent = { id: number; classname: string; keys: [string, string][] };
const SPAWNS = ["info_player_start", "info_player_deathmatch"];
/** The spawns as they stand (which ones and where): moving or adding one changes it. */
const spawnSig = (ents: Ent[]) =>
  ents
    .filter((e) => SPAWNS.includes(e.classname))
    .map((e) => `${e.id}:${e.classname}@${e.keys.find(([k]) => k === "origin")?.[1] ?? ""}`)
    .sort()
    .join(" ");
const bothSpawns = (ents: Ent[]) => SPAWNS.every((c) => ents.some((e) => e.classname === c));

type TourState = Saved & {
  /** "offer": the one-time question; "on": the steps; null: nothing shown */
  mode: "offer" | "on" | null;
  folded: boolean;
  start: Start | null;
  set: (p: Partial<TourState>) => void;
};

export const useTour = create<TourState>((set) => ({ ...read(), mode: null, folded: false, start: null, set }));

function baseline(): Start | null {
  const s = useEditor.getState();
  const d = s.doc;
  if (!d) return null;
  return { docId: d.docId, brushes: s.brushes.size, lights: d.entities.filter((e) => e.classname.startsWith("light")).length, playtests: useP5.getState().playtestAsked, spawns: spawnSig(d.entities), bothSpawns: bothSpawns(d.entities) };
}

/** Help > First map tour (and the offer's Start). */
export function startTour() {
  useTour.getState().set({ mode: "on", folded: false, start: baseline() });
}

function finish(never = false) {
  const t = useTour.getState();
  const saved = { offered: true, never: never || t.never };
  write(saved);
  t.set({ ...saved, mode: null });
}

/** Mounted with the menu bar: offers the tour after the first New map, and shows it. */
// The first New map: "Starting a new map…" has just finished (watched from the start, as the
// start screen's New map runs before the editor and its bar are there).
useEditor.subscribe((now, before) => {
  if (before.fileBusy === tr("editor:store.busy.new") && !now.fileBusy && now.doc) {
    const t = useTour.getState();
    if (!t.offered && !t.never && t.mode === null) t.set({ mode: "offer" });
  }
});

export function FirstMapTour() {
  const mode = useTour((t) => t.mode);
  if (!mode) return null;
  return mode === "offer" ? <Offer /> : <Steps />;
}

function Offer() {
  return (
    <aside className="banner p5-tour" role="dialog" aria-label={tr("editor:tour.firstMapTour")} aria-modal="false">
      <span>
        <strong>{tr("editor:tour.newToMakingMaps")}</strong> {tr("editor:tour.aShortTourCover")}
      </span>
      <div className="p5-tour-actions">
        <button type="button" className="btn small primary" onClick={() => (write({ offered: true, never: false }), startTour())}>
          {tr("editor:tour.startTheTour")}
        </button>
        <button type="button" className="btn small" onClick={() => finish()}>
          {tr("editor:tour.notNow")}
        </button>
        <button type="button" className="btn small" onClick={() => finish(true)}>
          {tr("editor:tour.dontShowAgain")}
        </button>
      </div>
      <span className="small-note muted">{tr("editor:tour.helpFirstMapTourAny")}</span>
    </aside>
  );
}

function Steps() {
  const t = useTour();
  const doc = useEditor((s) => s.doc);
  const brushes = useEditor((s) => s.brushes);
  const asked = useP5((p) => p.playtestAsked);
  // another map opened: the steps start over from it
  useEffect(() => {
    if (doc && t.start && doc.docId !== t.start.docId) t.set({ start: baseline() });
  }, [doc?.docId]); // eslint-disable-line react-hooks/exhaustive-deps
  const st = t.start;
  const ents = doc?.entities ?? [];
  // (New map's room is already there: the first step puts something in it, not a second room.
  // Its spawns are there too: the step ticks once one is moved or added, or, on a map that had
  // none, once both teams have one.)
  const steps = useMemo(
    () => [
      { short: tr("editor:tour.cover"), done: !!st && brushes.size > st.brushes, text: tr("editor:tour.addCoverTheBox", { keys: keyHint("tool.box") }) },
      { short: tr("editor:tour.light"), done: !!st && ents.filter((e) => e.classname.startsWith("light")).length > st.lights, text: tr("editor:tour.addALightTheEntity", { entity: keyHint("tool.entity") }) },
      { short: tr("editor:tour.spawns"), done: !!st && bothSpawns(ents) && (!st.bothSpawns || spawnSig(ents) !== st.spawns), text: tr("editor:tour.placeTheSpawns", { entity: keyHint("tool.entity") }) },
      { short: tr("editor:tour.play"), done: !!st && asked > st.playtests, text: tr("editor:tour.playItPlaytestCompiles", { keys: keyHint("map.playtest") }) },
    ],
    [st, brushes, ents, asked], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const n = steps.filter((s) => s.done).length;
  const all = n === steps.length;
  const next = steps.find((s) => !s.done);
  return (
    <aside className="banner p5-tour p5-tour-on" role="complementary" aria-label={tr("editor:tour.firstMapTour")}>
      <strong>{tr("editor:tour.firstMapTour")}</strong>
      <span className="muted">
        {n} of {steps.length}
      </span>
      <ol className="p5-tour-steps">
        {steps.map((s, i) => (
          <li key={i} className={s.done ? "done" : s === next ? "next" : undefined} aria-checked={s.done} role="checkbox" aria-readonly="true" title={s.text}>
            <span className="p5-tour-tick" aria-hidden="true">
              {s.done ? "✓" : i + 1}
            </span>
            <span className="p5-tour-short">{s.short}</span>
          </li>
        ))}
      </ol>
      {!t.folded && <span className="p5-tour-next">{all ? tr("editor:tour.thatsAMapSave") : next?.text}</span>}
      <span className="p5-tour-actions">
        <button type="button" className="btn small icon" aria-label={t.folded ? tr("editor:tour.showTheNextStep") : tr("editor:tour.hideTheNextStep")} title={t.folded ? tr("editor:tour.showWhatToDoNext") : tr("editor:tour.justTheTicks")} onClick={() => t.set({ folded: !t.folded })}>
          {t.folded ? "▸" : "◂"}
        </button>
        <button type="button" className="btn small icon" aria-label={tr("editor:tour.closeTheTour")} title={tr("editor:tour.closeHelpFirstMapTour")} onClick={() => finish()}>
          ×
        </button>
      </span>
    </aside>
  );
}
