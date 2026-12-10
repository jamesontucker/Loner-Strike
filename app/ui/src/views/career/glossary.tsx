// Words a newcomer to 2004 Counter-Strike won't know (mockup v5): a dotted underline, and a tap
// or hover explains it. Any tab can use it: <Term k="scrim">Scrims</Term>. The texts are in
// career.json under "glossary".
import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { useT } from "../../i18n";
import "./glossary.css";

/** the words explained */
export const TERMS = ["scrim", "lo3", "ringer", "vent", "mr15", "open", "roster", "igl", "awp"] as const;
export type TermKey = (typeof TERMS)[number];

export function Term({ k, children }: { k: TermKey; children?: ReactNode }) {
  const { t } = useT("career");
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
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
  return (
    <span className="gl-term" ref={box}>
      <button type="button" className="gl-word" title={text} aria-expanded={open} aria-describedby={open ? id : undefined} onClick={() => setOpen((o) => !o)}>
        {children ?? t(`glossary.${k}.word`)}
      </button>
      {open && (
        <span className="gl-pop" role="tooltip" id={id}>
          {text}
        </span>
      )}
    </span>
  );
}
