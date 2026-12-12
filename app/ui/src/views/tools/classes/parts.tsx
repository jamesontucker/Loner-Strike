// What Class Studio's tabs are built from: a block with a title, a slider against a normal
// player, "More" (what few people need), and a gallery to pick one thing from.

import { useEffect, useId, useState, type ReactNode } from "react";
import { Sheet } from "../../../ui";
import type { Problem } from "./classesApi";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export function Problems({ list }: { list: Problem[] }) {
  if (!list.length) return null;
  return (
    <ul className="cs-problems">
      {list.map((p, i) => (
        <li key={i} className={p.error ? "cs-error" : "cs-warning"}>
          {serverText(p, "text")}
        </li>
      ))}
    </ul>
  );
}

/** One setting or a few that belong together: a title, a line about it, the controls. */
export function Block({ title, note, problems = [], children }: { title: ReactNode; note?: ReactNode; problems?: Problem[]; children: ReactNode }) {
  return (
    <div className="cl-block">
      <h4>{title}</h4>
      {note && <p className="cl-note">{note}</p>}
      {children}
      <Problems list={problems} />
    </div>
  );
}

/** A slider with its number. `normal`: where a normal player is, marked on it; `says`: the
 *  number in words. `scale` 100 shows a share as a percentage. */
export function Slide({ label, value, min, max, top, step = 1, scale = 1, unit, normal, says, problems = [], onChange }: {
  label: string;
  value: number;
  min: number;
  max: number;
  /** the slider's own end (the number box goes to max) */
  top?: number;
  step?: number;
  scale?: number;
  unit?: string;
  normal?: number;
  says?: string;
  problems?: Problem[];
  onChange: (v: number) => void;
}) {
  const id = useId();
  // (what's being typed stays as typed: "1." on the way to 1.5)
  const [typed, setTyped] = useState<string | null>(null);
  const end = top ?? max;
  const ok = Number.isFinite(value);
  // (0.1 * 3 is 0.30000000000000004: what's saved is the number shown)
  const tidy = (n: number) => Number((n / scale).toFixed(4));
  const shown = ok ? Number((value * scale).toFixed(2)) : "";
  const at = normal === undefined ? null : (normal - min) / (end - min);
  return (
    <div className="cl-slide">
      <div className="cl-slide-head">
        <label htmlFor={id}>{label}</label>
        {says && <span className="cl-says">{says}</span>}
        <span className="cl-num">
          <input className="search" type="number" min={Number((min * scale).toFixed(4))} max={Number((max * scale).toFixed(4))} step={step * scale} value={typed ?? shown} aria-label={tx("numberFor", { label })} onBlur={() => setTyped(null)} onChange={(e) => (setTyped(e.target.value), onChange(e.target.value === "" ? NaN : tidy(Number(e.target.value))))} />
          {unit && <span>{unit}</span>}
        </span>
      </div>
      <div className="cl-track">
        {at !== null && at >= 0 && at <= 1 && <i style={{ insetInlineStart: `calc(8px + ${at} * (100% - 16px))` }} title={tx("normalHere")} />}
        <input id={id} type="range" min={min * scale} max={end * scale} step={step * scale} value={ok ? Math.min(Math.max(value, min), end) * scale : min * scale} aria-valuetext={says} onChange={(e) => (setTyped(null), onChange(tidy(Number(e.target.value))))} />
      </div>
      <Problems list={problems} />
    </div>
  );
}

/** What few people need, folded away; it says what's set inside, and opens on something to fix. */
export function More({ label, hint, open: force = false, children }: { label?: string; hint?: string; open?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(force);
  useEffect(() => {
    if (force) setOpen(true);
  }, [force]);
  // (details: it opens in a read-only class's switched-off form too)
  return (
    <details className="cl-more" open={open} onToggle={(e) => setOpen(e.currentTarget.open)}>
      <summary className="cl-more-btn">
        <svg className="cl-chev" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M8 5l8 7-8 7z" fill="currentColor" />
        </svg>
        <strong>{label ?? tx("more")}</strong>
        {hint && !open && <span>{hint}</span>}
      </summary>
      {open && <div className="cl-more-in">{children}</div>}
    </details>
  );
}

/** A sheet with something to pick from. */
export function Gallery({ title, note, onClose, children }: { title: string; note?: ReactNode; onClose: () => void; children: ReactNode }) {
  return (
    <Sheet label={title} className="sheet wide cl-gallery" onClose={onClose}>
      <div className="sheet-body">
        <div className="cl-gallery-head">
          <h2>{title}</h2>
          <button type="button" className="btn small" onClick={onClose}>
            {tx("cancel")}
          </button>
        </div>
        {note && <p className="cl-note">{note}</p>}
        {children}
      </div>
    </Sheet>
  );
}
