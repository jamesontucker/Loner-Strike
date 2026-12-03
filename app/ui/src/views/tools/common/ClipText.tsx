// A one-line span that may be cut with an ellipsis (status bars): when it is cut, its full text is
// its tooltip, so nothing is lost at narrow widths or in longer languages.

import { useLayoutEffect, useRef, type ReactNode } from "react";

export function ClipText({ className, children }: { className?: string; children: ReactNode }) {
  const el = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const e = el.current;
    if (!e) return;
    const sync = () => {
      const cut = e.scrollWidth > e.clientWidth + 1;
      const text = (e.textContent ?? "").replace(/\s+/g, " ").trim();
      if (cut && text) e.title = text;
      else e.removeAttribute("title");
    };
    sync();
    const ro = new ResizeObserver(sync);
    ro.observe(e);
    return () => ro.disconnect();
  });
  return (
    <span ref={el} className={className}>
      {children}
    </span>
  );
}
