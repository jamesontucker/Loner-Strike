// Words a newcomer to 2004 Counter-Strike won't know (mockup v5): a dotted underline, and a tap
// or hover explains it. Any tab can use it: <Term k="scrim">Scrims</Term>. The texts are in
// career.json under "glossary".
import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { useT } from "../../i18n";
import { zoom } from "../../ui";
import "./glossary.css";

/** the words explained */
export const TERMS = ["scrim", "lo3", "ringer", "vent", "mr15", "open", "roster", "igl", "awp"] as const;
export type TermKey = (typeof TERMS)[number];

export function Term({ k, children, plain }: { k: TermKey; children?: ReactNode; /** inside a button (an option): the word with its meaning as a tooltip, not a button of its own (no button in a button) */ plain?: boolean }) {
  const { t } = useT("career");
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  const pop = useRef<HTMLSpanElement>(null);
  // kept inside the window: moved left when it would stick out on the right (a word near a
  // small screen's edge), and above the word when there's no room below
  useLayoutEffect(() => {
    const el = pop.current;
    if (!open || !el) return;
    el.style.left = "";
    el.style.top = "";
    el.style.bottom = "";
    const z = zoom(), r = el.getBoundingClientRect(), w = window.innerWidth, h = window.innerHeight;
    if (r.right > w - 8) el.style.left = `${Math.min(0, (w - 8 - r.right) / z)}px`;
    if (r.left < 8 && r.right <= w - 8) el.style.left = `${(8 - r.left) / z}px`;
    const word = box.current?.getBoundingClientRect();
    if (r.bottom > h - 8 && word && word.top - r.height - 6 > 8) {
      el.style.top = "auto";
      el.style.bottom = "calc(100% + 6px)";
    }
  }, [open]);
  const id = `term${useId().replace(/[^a-zA-Z0-9]/g, "")}`;
  const text = t(`glossary.${k}.text`);
  useEffect(() => {
    if (!open) return;
    const away = (e: Event) => !box.current?.contains(e.target as Node) && setOpen(false);
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    document.addEventListener("pointerdown", away);
    document.addEventListener("keydown", esc);
    return () => {
      document.removeEventListener("pointerdown", away);
      document.removeEventListener("keydown", esc);
    };
  }, [open]);
  if (plain) return <abbr className="gl-word gl-plain" title={text}>{children ?? t(`glossary.${k}.word`)}</abbr>;
  return (
    <span className="gl-term" ref={box}>
      <button type="button" className="gl-word" title={text} aria-expanded={open} aria-describedby={open ? id : undefined} onClick={() => setOpen((o) => !o)}>
        {children ?? t(`glossary.${k}.word`)}
      </button>
      {open && (
        <span className="gl-pop" role="tooltip" id={id} ref={pop}>
          {text}
        </span>
      )}
    </span>
  );
}
