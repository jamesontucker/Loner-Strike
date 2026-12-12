// The bar over a server's page (and your own game's): its sections across the top, the open
// section's one-line purpose under them, then its tabs. A section button shows only what needs
// a look (the yellow count); how many tabs it has is the tab row itself. The sections are a row
// of buttons (one is current); the tabs are a tablist. On a phone the sections scroll sideways,
// with faded edges where more are, and the tabs wrap under them. ← → move between the sections
// or tabs that have focus.

import { useEffect, useRef, useState, type KeyboardEvent } from "react";

export type BarTab = { id: string; label: string; /** dimmed, still opens (says whose it is) */ locked?: string; attn?: { n: number; why: string } };
export type BarSection = { id: string; label: string; why?: string; tabs: BarTab[]; /** a page of links, no tabs of its own */ links?: boolean };

const attnSum = (s: BarSection) => s.tabs.reduce((n, t) => n + (t.attn?.n ?? 0), 0);

function arrows(e: KeyboardEvent<HTMLElement>, sel: string) {
  if (e.key !== "ArrowRight" && e.key !== "ArrowLeft" && e.key !== "Home" && e.key !== "End") return;
  const items = [...e.currentTarget.querySelectorAll<HTMLButtonElement>(sel)];
  const i = items.indexOf(document.activeElement as HTMLButtonElement);
  if (i < 0) return;
  e.preventDefault();
  const rtl = getComputedStyle(e.currentTarget).direction === "rtl";
  const step = (e.key === "ArrowRight") !== rtl ? 1 : -1;
  const next = e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 : (i + step + items.length) % items.length;
  items[next]?.focus();
}

export function SectionBar({ label, sections, section, tab, onSection, onTab }: { label: string; sections: BarSection[]; section: string; tab: string; onSection: (id: string) => void; onTab: (id: string) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const [edges, setEdges] = useState({ left: false, right: false });
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const fit = () => setEdges({ left: el.scrollLeft > 2, right: el.scrollLeft + el.clientWidth < el.scrollWidth - 2 });
    fit();
    el.addEventListener("scroll", fit, { passive: true });
    const ro = new ResizeObserver(fit);
    ro.observe(el);
    return () => {
      el.removeEventListener("scroll", fit);
      ro.disconnect();
    };
  }, []);
  // the open section stays in view on a phone
  useEffect(() => {
    box.current?.querySelector<HTMLElement>('[aria-current="true"]')?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }, [section]);
  const open = sections.find((s) => s.id === section) ?? sections[0];
  return (
    <div className="sec-wrap">
      <div ref={box} className={`sec-bar${edges.left ? " more-left" : ""}${edges.right ? " more-right" : ""}`} role="group" aria-label={label} onKeyDown={(e) => arrows(e, "button")}>
        {sections.map((s) => {
          const n = attnSum(s);
          const allLocked = s.tabs.length > 0 && s.tabs.every((t) => t.locked);
          return (
            <button
              key={s.id}
              type="button"
              className={`sec-btn${allLocked ? " locked" : ""}`}
              aria-current={s.id === open?.id ? "true" : undefined}
              aria-controls="sec-tabs"
              data-section={s.id}
              title={s.why}
              onClick={() => onSection(s.id)}
            >
              <span className="sec-name">{s.label}</span>
              {n > 0 && <span className="attn" title={s.tabs.filter((t) => t.attn?.n).map((t) => t.attn!.why).join(" · ")}>{n}</span>}
            </button>
          );
        })}
      </div>
      {/* what the open section holds (also each button's tooltip, for the others) */}
      {open?.why && <p className="sec-why muted" id="sec-why">{open.why}</p>}
      {/* (a section with one tab: the section is the page, no row under it) */}
      {open && !open.links && open.tabs.length > 1 && (
        <div className="sec-tabs chips" id="sec-tabs" role="tablist" aria-label={open.label} aria-describedby={open.why ? "sec-why" : undefined} onKeyDown={(e) => arrows(e, '[role="tab"]')}>
          {open.tabs.map((t) => (
            <button
              key={t.id}
              type="button"
              role="tab"
              className={`chip${t.locked ? " locked" : ""}`}
              aria-selected={tab === t.id}
              aria-disabled={t.locked ? "true" : undefined}
              title={t.locked}
              data-tab={t.id}
              onClick={() => onTab(t.id)}
            >
              {t.label}
              {t.locked && <span className="chip-lock">{t.locked}</span>}
              {!!t.attn?.n && <span className="attn" title={t.attn.why} aria-label={t.attn.why}>{t.attn.n}</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
