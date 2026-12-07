// A 3D view that keeps going when its WebGL context goes away (a driver reset, sleep, too many views
// open). It waits for the browser to give the context back, makes the view again if it doesn't, and
// stops with a Try again button when that keeps happening.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { tr } from "../../../i18n";
import "./context3d.css";

/** how long the browser has to give the context back before the view is made again */
const WAIT = 1200;
/** this many losses inside a minute and the view stays off until asked for again */
const MAX = 4;

export type Revive = {
  /** changes when the view must be made again (its key) */
  round: number;
  /** it keeps going away: show <Stopped/> in its place */
  stopped: boolean;
  retry: () => void;
  /** watches a canvas until it leaves the page; `back` runs when its own context came back */
  watch: (canvas: HTMLCanvasElement, back: () => void, lost?: () => void) => () => void;
};

export function useRevive(): Revive {
  const [round, setRound] = useState(0);
  const [stopped, setStopped] = useState(false);
  const times = useRef<number[]>([]);
  const timer = useRef(0);
  const off = useRef<(() => void) | null>(null);
  useEffect(
    () => () => {
      clearTimeout(timer.current);
      off.current?.();
    },
    [],
  );
  const watch = useCallback((canvas: HTMLCanvasElement, back: () => void, lost?: () => void) => {
    off.current?.();
    let live = true;
    const gone = (e: Event) => {
      // A view that was taken off the page loses its context too: React Three Fiber and our own
      // dispose() drop it on purpose. Answering that with a new view made one a second, forever.
      if (!live || !canvas.isConnected) return;
      e.preventDefault();
      lost?.();
      const now = Date.now();
      times.current = [...times.current.filter((t) => now - t < 60_000), now];
      clearTimeout(timer.current);
      if (times.current.length >= MAX) return setStopped(true);
      timer.current = window.setTimeout(() => setRound((n) => n + 1), WAIT);
    };
    const restored = () => {
      if (!live || !canvas.isConnected) return;
      clearTimeout(timer.current);
      back();
    };
    canvas.addEventListener("webglcontextlost", gone);
    canvas.addEventListener("webglcontextrestored", restored);
    const end = () => {
      live = false;
      canvas.removeEventListener("webglcontextlost", gone);
      canvas.removeEventListener("webglcontextrestored", restored);
    };
    off.current = end;
    return end;
  }, []);
  const retry = useCallback(() => {
    times.current = [];
    setStopped(false);
    setRound((n) => n + 1);
  }, []);
  return useMemo(() => ({ round, stopped, retry, watch }), [round, stopped, retry, watch]);
}

/** In the view's place once it stopped. */
export function Stopped({ onRetry }: { onRetry: () => void }) {
  return (
    <div className="v3d-stopped" role="alert">
      <p>{tr("assets:view3dStopped")}</p>
      <button type="button" className="btn small" onClick={onRetry}>
        {tr("assets:tryAgain")}
      </button>
    </div>
  );
}
