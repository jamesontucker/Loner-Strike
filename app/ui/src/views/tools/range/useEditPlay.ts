// Plays what an edit changed, a moment after the typing stops, and lights the picture's edge so it's
// seen to be the edit's doing. Not when another weapon or class is picked, and not at all for people
// who asked for less motion.

import { useEffect, useRef, useState } from "react";

export function useEditPlay<T, E>(now: T, what: (was: T, now: T) => E | null, play: (e: E) => void, wait = 450): boolean {
  const was = useRef(now);
  const go = useRef(play);
  go.current = play;
  const [cue, setCue] = useState(0);
  const key = JSON.stringify(now);
  useEffect(() => {
    if (key === JSON.stringify(was.current)) return;
    const e = what(was.current, now);
    const other = (was.current as { name?: string }).name !== (now as { name?: string }).name;
    if (!e) {
      // (an edit that shows nothing doesn't lose the one before it, still waiting)
      was.current = now;
      if (other) setCue(0);
      return;
    }
    const id = setTimeout(() => {
      was.current = now;
      if (typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches) return;
      setCue((n) => n + 1);
      go.current(e);
    }, wait);
    return () => clearTimeout(id);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!cue) return;
    const id = setTimeout(() => setCue(0), 900);
    return () => clearTimeout(id);
  }, [cue]);
  return cue > 0;
}
