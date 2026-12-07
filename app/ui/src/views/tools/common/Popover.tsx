// A panel of choices that opens at a button. It's drawn over the page (in document.body), flips above
// the button and shifts sideways to stay inside the window, so it can't be cut off by a column or
// make the page wider. Esc or a click elsewhere closes it, and the button has the focus again.

import { useEffect, useLayoutEffect, useRef, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { placePopup } from "../../../ui";
import "./popover.css";

/** Put it beside its button, in a wrapper of the two. */
export function Popover({ open, onClose, children, label, className = "" }: { className?: string; open: boolean; onClose: () => void; children: ReactNode; label: string }) {
  const mark = useRef<HTMLSpanElement>(null);
  const pop = useRef<HTMLDivElement>(null);
  const close = useRef(onClose);
  close.current = onClose;
  useLayoutEffect(() => {
    const anchor = mark.current?.parentElement, el = pop.current;
    if (!open || !anchor || !el) return;
    const place = () => placePopup(anchor.getBoundingClientRect(), el, "bottom", "start", 4);
    place();
    // (its list arrives, or the page scrolls or changes size)
    const grown = new ResizeObserver(place);
    grown.observe(el);
    const moved = (e: Event) => {
      if (e.target instanceof Node && el.contains(e.target)) return;
      const r = anchor.getBoundingClientRect();
      if (r.bottom < 0 || r.top > window.innerHeight) close.current();
      else place();
    };
    document.addEventListener("scroll", moved, true);
    window.addEventListener("resize", moved);
    return () => {
      grown.disconnect();
      document.removeEventListener("scroll", moved, true);
      window.removeEventListener("resize", moved);
    };
  }, [open]);
  useEffect(() => {
    if (!open) return;
    const anchor = mark.current?.parentElement;
    const down = (e: MouseEvent) => {
      const t = e.target as Element;
      // (a question or the sprite maker opened from it: it waits behind)
      if (t.closest?.('[role="alertdialog"], .sheet-backdrop')) return;
      // (its own button opens and closes it)
      if (!pop.current?.contains(t) && !anchor?.contains(t)) close.current();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || document.querySelector('[role="alertdialog"]')) return;
      e.stopPropagation();
      close.current();
      anchor?.querySelector<HTMLElement>("button")?.focus();
    };
    document.addEventListener("mousedown", down);
    document.addEventListener("keydown", key, true);
    return () => {
      document.removeEventListener("mousedown", down);
      document.removeEventListener("keydown", key, true);
    };
  }, [open]);
  return (
    <span ref={mark} hidden>
      {open &&
        createPortal(
          <div ref={pop} className={`cs-pop panel ${className}`} role="dialog" aria-label={label}>
            {children}
          </div>,
          document.body,
        )}
    </span>
  );
}
