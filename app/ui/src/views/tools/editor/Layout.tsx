// P5: the panes' DOM side: one box per pane (the 3D canvas draws into each box's place),
// the splitters between them and each pane's small header (what it shows, maximise).

import { useRef, type MutableRefObject } from "react";
import "./p5.css";
import { paneCount, toggleMaximise, usePanes, type LayoutId, type Split } from "./panes";
import { legendFor, modeFor, RENDER_MODES, setPaneMode, type RenderMode } from "./renderModes";

/** The information styles' key: a swatch and a word per color, in the pane's corner. */
function PaneLegend({ mode }: { mode: RenderMode }) {
  const cats = legendFor(mode);
  if (!cats) return null;
  return (
    <ul className="ed-pane-legend" aria-label={tr("editor:layout.whatTheColorsMean")}>
      {cats.map((c) => (
        <li key={c.id}>
          <span className="ed-swatch" style={{ background: c.color, opacity: Math.max(0.35, c.opacity ?? 1) }} />
          {c.label}
        </li>
      ))}
      {mode === "collision" && (
        <li>
          <span className="ed-swatch ed-swatch-wire" />
          {tr("editor:layout.modelBoxesOrangePlayersRed")}
        </li>
      )}
    </ul>
  );
}
import { useEffect, useState } from "react";
import { SPEEDS, useNav } from "./navigation";
import { AxisTriad } from "./AxisTriad";
import { LeakBar } from "./LeakTools"; // P5

/** How to move, in the corner of the 3D view until you've flown once (? brings it back). */
function NavHint() {
  const preset = useNav((s) => s.preset);
  const seen = useNav((s) => s.hintDone);
  if (seen) return null;
  const text = preset === "unreal" ? tr("editor:layout.holdRightMouseWasd") : preset === "hammer" ? tr("editor:layout.holdLeftMouseWasd") : tr("editor:layout.dragToOrbitRightDrag");
  return (
    <div className="ed-nav-hint" role="note">
      {text}
      <button type="button" aria-label={tr("editor:layout.hideThisHint")} title={tr("editor:layout.hideShowsTheKeysAgain")} onClick={() => useNav.getState().set({ hintDone: true })}>
        ×
      </button>
    </div>
  );
}

/** The camera speed note ("Speed 4 · 512 u/s") shown a moment after it changes, and while looking round. */
function NavHud({ slot }: { slot: number }) {
  const until = useNav((s) => s.hudUntil);
  const pane = useNav((s) => s.pane);
  const speed = useNav((s) => s.speed);
  const looking = useNav((s) => s.looking);
  const preset = useNav((s) => s.preset);
  const held = useNav((s) => s.held);
  const released = useNav((s) => s.released);
  const scale = useNav((s) => s.mapScale);
  const [, tick] = useState(0);
  useEffect(() => {
    const left = until - performance.now();
    if (left <= 0) return;
    const id = setTimeout(() => tick((n) => n + 1), left + 20);
    return () => clearTimeout(id);
  }, [until]);
  if (preset === "blender" || (!looking && performance.now() > until)) return null;
  if (looking && pane != null && pane !== slot) return null; // (two 3D panes: the one flying)
  return (
    <div className="ed-nav-hud" aria-live="polite">
      {tr("editor:layout.speedN", { speed: speed + 1 })} <span className="muted">· {tr("editor:layout.unitsPerSecond", { units: Math.round(SPEEDS[speed] * scale) })}</span>
      {looking && <span className="muted"> · {preset === "hammer" ? (held ? tr("editor:layout.letGoToStop") : released ? tr("editor:layout.clickOrPressAMove") : tr("editor:layout.zOrEscToStop")) : tr("editor:layout.scrollSpeed")}</span>}
    </div>
  );
}
import type { ViewId } from "./store";
import { tr } from "../../../i18n";

/** a view's name in the current language ("3D", "Top", ...) */
export const viewLabel = (v: ViewId) => tr(`editor:layout.view.${v === "3d" ? "v3d" : v}`);
const VIEW_IDS: ViewId[] = ["3d", "top", "front", "side"];

type Rect = [number, number, number, number]; // left, top, width, height (0-1)

/** Where each pane sits, for a layout and its splitters. */
export function paneRects(layout: LayoutId, s: Split): Rect[] {
  const { x, y, y2 } = s;
  switch (layout) {
    case "single":
      return [[0, 0, 1, 1]];
    case "two":
      return [
        [0, 0, x, 1],
        [x, 0, 1 - x, 1],
      ];
    case "quad":
      return [
        [0, 0, x, y],
        [x, 0, 1 - x, y],
        [0, y, x, 1 - y],
        [x, y, 1 - x, 1 - y],
      ];
    case "one3":
      return [
        [0, 0, x, 1],
        [x, 0, 1 - x, y],
        [x, y, 1 - x, y2 - y],
        [x, y2, 1 - x, 1 - y2],
      ];
  }
}

const pct = (n: number) => `${n * 100}%`;

/** The pane boxes (tracked by the canvas), splitters and headers. */
export function PaneBoxes({ tracks }: { tracks: MutableRefObject<HTMLDivElement | null>[] }) {
  const layout = usePanes((s) => s.layout);
  const views = usePanes((s) => s.views);
  const split = usePanes((s) => s.splits[s.layout]);
  const active = usePanes((s) => s.active);
  const max = usePanes((s) => s.max);
  const modes = usePanes((s) => s.modes);
  const wrap = useRef<HTMLDivElement>(null);
  const rects = paneRects(layout, split);
  const firstThreeD = views.slice(0, paneCount(layout)).indexOf("3d");
  const n = paneCount(layout);
  const set = usePanes.getState().set;

  /** Drag a splitter: which split value it changes, along x or y. */
  const drag = (key: keyof Split) => (e: React.PointerEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const box = wrap.current?.getBoundingClientRect();
    if (!box) return;
    const move = (m: PointerEvent) => {
      const st = usePanes.getState();
      const cur = st.splits[st.layout];
      let v = key === "x" ? (m.clientX - box.left) / box.width : (m.clientY - box.top) / box.height;
      v = Math.max(0.1, Math.min(0.9, v));
      // 1+3: the two splits of the small column keep their order
      if (st.layout === "one3" && key === "y") v = Math.min(v, cur.y2 - 0.08);
      if (st.layout === "one3" && key === "y2") v = Math.max(v, cur.y + 0.08);
      st.set({ splits: { ...st.splits, [st.layout]: { ...cur, [key]: v } } });
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  return (
    <div ref={wrap} className="ed-panes-boxes">
      <LeakBar /> {/* P5 */}
      {Array.from({ length: 4 }, (_, i) => {
        const shown = i < n && (max == null || max === i);
        const r: Rect = max === i ? [0, 0, 1, 1] : rects[i] ?? [0, 0, 0, 0];
        return (
          <div
            key={i}
            ref={tracks[i]}
            data-pane={i}
            className={`ed-pane${n > 1 && active === i ? " active" : ""}`}
            style={shown ? { left: pct(r[0]), top: pct(r[1]), width: pct(r[2]), height: pct(r[3]) } : { display: "none" }}
            tabIndex={-1}
            onPointerDownCapture={(e) => {
              if (usePanes.getState().active !== i) set({ active: i });
              // a press in a view takes the keys from any text box (WebKit doesn't move focus on
              // a right-click, so a search box kept the keys and Right mouse + WASD did nothing)
              const el = e.currentTarget as HTMLElement;
              if (document.activeElement !== el && !(e.target as HTMLElement).closest(".ed-pane-head")) el.focus({ preventScroll: true });
            }}
            onPointerEnter={() => usePanes.setState({ hover: i })}
            onPointerLeave={() => usePanes.getState().hover === i && usePanes.setState({ hover: null })}
          >
            {shown && views[i] === "3d" && <NavHud slot={i} />}
            {shown && <AxisTriad slot={i} />}
            {shown && views[i] === "3d" && i === firstThreeD && <NavHint />}
            {shown && (
              // one pane: the view is picked in the top bar, so only the drawing style shows here
              <div className="ed-pane-head" onPointerDown={(e) => e.stopPropagation()} onDoubleClick={() => n > 1 && toggleMaximise(i)}>
                {n > 1 && (
                <select
                  value={views[i]}
                  aria-label={tr("editor:layout.paneShows", { number: i + 1 })}
                  onChange={(e) => {
                    const v = [...usePanes.getState().views];
                    v[i] = e.target.value as ViewId;
                    set({ views: v, active: i });
                  }}
                >
                  {VIEW_IDS.map((v) => (
                    <option key={v} value={v}>
                      {viewLabel(v)}
                    </option>
                  ))}
                </select>
                )}
                <select
                  className="ed-pane-mode"
                  value={modeFor(modes?.[i], views[i])}
                  aria-label={tr("editor:layout.paneDraws", { number: i + 1 })}
                  title={tr("editor:layout.texturedFlatColorsWireframeTextured")}
                  onChange={(e) => setPaneMode(i, e.target.value as RenderMode)}
                >
                  {RENDER_MODES.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.label}
                    </option>
                  ))}
                </select>
                <PaneLegend mode={modeFor(modes?.[i], views[i])} />
                {n > 1 && (
                <button type="button" className="ed-pane-max" title={max === i ? tr("editor:layout.putThePanesBackShift") : tr("editor:layout.fillTheSpace")} aria-label={max === i ? tr("editor:layout.restore") : tr("editor:layout.maximize")} onClick={() => toggleMaximise(i)}>
                  {max === i ? "▣" : "□"}
                </button>
                )}
              </div>
            )}
          </div>
        );
      })}
      {max == null && layout !== "single" && (
        <>
          <div className="ed-split v" style={{ left: pct(split.x) }} onPointerDown={drag("x")} role="separator" aria-orientation="vertical" aria-label={tr("editor:layout.resizeThePanes")} />
          {layout === "quad" && <div className="ed-split h" style={{ top: pct(split.y) }} onPointerDown={drag("y")} role="separator" aria-orientation="horizontal" aria-label={tr("editor:layout.resizeThePanes")} />}
          {layout === "one3" && (
            <>
              <div className="ed-split h" style={{ top: pct(split.y), left: pct(split.x), right: 0 }} onPointerDown={drag("y")} role="separator" aria-orientation="horizontal" aria-label={tr("editor:layout.resizeThePanes")} />
              <div className="ed-split h" style={{ top: pct(split.y2), left: pct(split.x), right: 0 }} onPointerDown={drag("y2")} role="separator" aria-orientation="horizontal" aria-label={tr("editor:layout.resizeThePanes")} />
            </>
          )}
        </>
      )}
    </div>
  );
}
