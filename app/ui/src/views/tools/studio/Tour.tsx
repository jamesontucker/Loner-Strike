// The Studio tour: a short walk around the Studio on one of the example modes (Infection):
// the canvas, adding nodes, the notes, My mode and Details, the three checks, Playtest and
// Install, and the help. Offered once on the first visit ("Not now", "Don't show again"); the
// "?" menu's "Take the Studio tour" starts it any time. Each step rings the real control and
// says what it's for; Next, Back and Skip, or the arrow keys and Escape.

import { useEffect, useLayoutEffect, useState } from "react";
import { create } from "zustand";
import { tr } from "../../../i18n";
import { keyVars } from "../../../i18n/keys";

const KEY = "ls.studio.tour";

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

type TourState = Saved & {
  /** the step shown (-1: none) */
  step: number;
  set: (p: Partial<TourState>) => void;
};

export const useStudioTour = create<TourState>((set) => ({ ...read(), step: -1, set }));

/** A step: what it points at (a CSS selector; none: the middle of the screen), and what it says. */
export type TourStep = { at?: string; title: string; text: string };

export const TOUR_STEPS: TourStep[] = [
  { get title() { return tr("studio:tour.welcomeToTheGameMode"); }, get text() { return tr("studio:tour.thisIsInfectionOne"); } },
  { at: ".st-canvas", get title() { return tr("studio:tour.theCanvas"); }, get text() { return tr("studio:tour.eachBoxIsANode"); } },
  { at: ".st-canvas", get title() { return tr("studio:tour.addingNodes"); }, get text() { return tr("studio:tour.rightClickEmptySpacePress"); } },
  { at: ".st-mb", get title() { return tr("studio:tour.myMode"); }, get text() { return tr("studio:tour.theModesOwnPieces", keyVars()); } },
  { at: ".st-side", get title() { return tr("studio:tour.details"); }, get text() { return tr("studio:tour.pickANodeToSee"); } },
  { at: ".st-results", get title() { return tr("studio:tour.problems"); }, get text() { return tr("studio:tour.theQuickCheckRuns"); } },
  { at: "[data-testid=studio-compile]", get title() { return tr("studio:tour.compile"); }, get text() { return tr("studio:tour.runsTheRealCompiler"); } },
  { at: "[data-testid=studio-test]", get title() { return tr("studio:tour.testRun"); }, get text() { return tr("studio:tour.playsTheMode"); } },
  { at: "[data-testid=studio-playtest]", get title() { return tr("studio:tour.playtest"); }, get text() { return tr("studio:tour.startsTheGame"); } },
  { at: ".tl-actionbar", get title() { return tr("studio:tour.saveAndInstall"); }, get text() { return tr("studio:tour.saveKeepsTheGraphInstall"); } },
  { at: "[data-testid=studio-help-menu]", get title() { return tr("studio:tour.help"); }, get text() { return tr("studio:tour.nodeHelpExplainsEveryNode"); } },
];

/** "?" › Take the Studio tour, and the offer's Start. */
export function startStudioTour() {
  useStudioTour.getState().set({ step: 0 });
}

function finish(never = false) {
  const t = useStudioTour.getState();
  const saved = { offered: true, never: never || t.never };
  write(saved);
  t.set({ ...saved, step: -1 });
}

export function TourOffer({ onStart }: { onStart: () => void }) {
  const t = useStudioTour();
  if (t.offered || t.never) return null;
  return (
    <aside className="banner st-tour-offer" role="dialog" aria-label={tr("studio:tour.studioTour")} aria-modal="false" data-testid="studio-tour-offer">
      <span>
        <strong>{tr("studio:tour.newToTheStudio")}</strong> {tr("studio:tour.aOneMinuteTour")}
      </span>
      <span className="st-tour-actions">
        <button type="button" className="btn small primary" onClick={() => (write({ offered: true, never: false }), t.set({ offered: true }), onStart())}>
          {tr("studio:tour.takeTheTour")}
        </button>
        <button type="button" className="btn small" onClick={() => finish()}>
          {tr("studio:tour.notNow")}
        </button>
        <button type="button" className="btn small" onClick={() => finish(true)}>
          {tr("studio:tour.dontShowAgain")}
        </button>
      </span>
      <span className="st-muted">{tr("studio:tour.inHelpMenu")}</span>
    </aside>
  );
}

type Box = { x: number; y: number; w: number; h: number } | null;

/** Where a step's control is on screen (null: none, or not shown). 1.0.1: a toolbar control that a
 *  narrow window keeps under More (StudioPage.tsx MoreMenu) points at More instead. */
function boxOf(sel?: string): Box {
  if (!sel) return null;
  const el = document.querySelector(sel) ?? (sel.startsWith("[data-testid=studio-") ? document.querySelector("[data-testid=studio-more]") : null);
  if (!el) return null;
  const r = el.getBoundingClientRect();
  return r.width && r.height ? { x: r.left, y: r.top, w: r.width, h: r.height } : null;
}

export function StudioTour() {
  const step = useStudioTour((t) => t.step);
  const set = useStudioTour((t) => t.set);
  const [box, setBox] = useState<Box>(null);
  const [size, setSize] = useState({ w: window.innerWidth, h: window.innerHeight });
  const s = step >= 0 ? TOUR_STEPS[step] : null;
  // follow the control (the window resized, a panel opened)
  useLayoutEffect(() => {
    if (!s) return;
    const update = () => {
      setBox(boxOf(s.at));
      setSize({ w: window.innerWidth, h: window.innerHeight });
    };
    update();
    const t = setInterval(update, 400);
    window.addEventListener("resize", update);
    return () => {
      clearInterval(t);
      window.removeEventListener("resize", update);
    };
  }, [s]);
  useEffect(() => {
    if (!s) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") finish();
      else if (e.key === "ArrowRight" || e.key === "Enter") next();
      else if (e.key === "ArrowLeft") back();
      else return;
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }); // eslint-disable-line react-hooks/exhaustive-deps
  if (!s) return null;
  const last = step === TOUR_STEPS.length - 1;
  const next = () => (last ? finish() : set({ step: step + 1 }));
  const back = () => step > 0 && set({ step: step - 1 });
  // the card: beside the control where there's room (below, above, then the left), else the middle
  const W = Math.min(360, size.w - 32);
  const H = 190;
  let left = (size.w - W) / 2;
  let top = (size.h - H) / 2;
  if (box) {
    const big = box.w > size.w * 0.5 && box.h > size.h * 0.4;
    if (big) {
      left = box.x + 24;
      top = box.y + 24;
    } else if (box.y + box.h + 12 + H < size.h) {
      top = box.y + box.h + 12;
      left = box.x + box.w / 2 - W / 2;
    } else if (box.y - 12 - H > 0) {
      top = box.y - 12 - H;
      left = box.x + box.w / 2 - W / 2;
    } else if (box.x + box.w + 12 + W < size.w) {
      top = Math.max(16, box.y);
      left = box.x + box.w + 12;
    } else {
      top = Math.max(16, box.y);
      left = box.x - W - 12;
    }
    left = Math.max(16, Math.min(left, size.w - W - 16));
    top = Math.max(16, Math.min(top, size.h - H - 16));
  }
  return (
    <div className="st-tour" data-testid="studio-tour">
      {box ? <div className="st-tour-ring" style={{ left: box.x - 4, top: box.y - 4, width: box.w + 8, height: box.h + 8 }} aria-hidden /> : <div className="st-tour-dim" aria-hidden />}
      <div className="st-tour-card" role="dialog" aria-modal="false" aria-labelledby="st-tour-title" style={{ left, top, width: W }}>
        <p className="st-muted st-tour-count">
          {tr("studio:tour.stepOf", { step: step + 1, total: TOUR_STEPS.length })}
        </p>
        <h3 id="st-tour-title">{s.title}</h3>
        <p>{s.text}</p>
        <div className="st-tour-actions">
          <button type="button" className="btn small" onClick={() => finish()}>
            {last ? tr("studio:tour.close") : tr("studio:tour.skipTheTour")}
          </button>
          <span className="st-grow" />
          {step > 0 && (
            <button type="button" className="btn small" onClick={back}>
              {tr("studio:tour.back")}
            </button>
          )}
          <button type="button" className="btn small primary" onClick={next} autoFocus>
            {last ? tr("studio:tour.done") : tr("studio:tour.next")}
          </button>
        </div>
      </div>
    </div>
  );
}
