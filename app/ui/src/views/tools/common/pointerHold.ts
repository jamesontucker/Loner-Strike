// A press-and-drag in the views that always ends, however the press ends: the button let go
// (pointerup), the pointer taken away (pointercancel: a touch the system takes over on the Deck, a
// pen out of range), the view losing the pointer (lostpointercapture), the window losing focus
// (Alt+Tab: a button let go in another window never comes back here as a pointerup) or the page
// being hidden. Without this a lost pointerup leaves the drag running with the camera locked.
//
// The pressed element captures the pointer, so the drag keeps its moves over the panels too
// (capture: false for a press the view's own camera controls still take, such as a click that
// may turn out to be a drag of the view, or a press the pointer lock may take: they capture it
// themselves). `early`: the window hears the moves and the let-go before anything on the page can
// stop them (capture phase). `end` runs once: with the pointerup when the button was let go, null
// when the press was lost. Every editor and studio canvas drag goes through here.

export type Hold = {
  /** ends the drag now, as a lost press (no pointerup) */
  cancel: () => void;
};

export type HoldOptions = { move?: (e: PointerEvent) => void; end: (up: PointerEvent | null) => void; capture?: boolean; early?: boolean };

export function holdPointer(down: PointerEvent | { pointerId: number; target: EventTarget | null }, h: HoldOptions): Hold {
  const id = down.pointerId;
  const el = h.capture !== false && down.target instanceof Element ? down.target : null;
  const phase = !!h.early;
  let over = false;
  const mine = (e: PointerEvent) => e.pointerId === id;
  const move = (e: PointerEvent) => {
    if (mine(e)) h.move?.(e);
  };
  const up = (e: PointerEvent) => {
    if (mine(e)) finish(e);
  };
  const lost = (e: PointerEvent) => {
    if (mine(e)) finish(null);
  };
  const blur = () => finish(null);
  const hidden = () => {
    if (document.visibilityState === "hidden") finish(null);
  };
  function finish(e: PointerEvent | null) {
    if (over) return;
    over = true;
    window.removeEventListener("pointermove", move, phase);
    window.removeEventListener("pointerup", up, phase);
    window.removeEventListener("pointercancel", lost, phase);
    window.removeEventListener("blur", blur);
    document.removeEventListener("visibilitychange", hidden);
    el?.removeEventListener("lostpointercapture", lost as EventListener);
    try {
      if (el?.hasPointerCapture(id)) el.releasePointerCapture(id);
    } catch {
      /* the element is gone */
    }
    h.end(e);
  }
  try {
    // (not while the pointer is locked, or for a pointer that isn't down any more: then the
    // window's own events still end it)
    el?.setPointerCapture(id);
  } catch {
    /* see above */
  }
  window.addEventListener("pointermove", move, phase);
  window.addEventListener("pointerup", up, phase);
  window.addEventListener("pointercancel", lost, phase);
  window.addEventListener("blur", blur);
  document.addEventListener("visibilitychange", hidden);
  el?.addEventListener("lostpointercapture", lost as EventListener);
  return { cancel: () => finish(null) };
}
