// The lettering font picker: a button showing the font in its own face, opening a list with a
// search box: "Built-in" (the app's fonts, first) then "On this computer" (installed families,
// each shown in itself). Up/Down move, Enter picks, Esc closes. The list goes in document.body
// so the settings column's scrolling never cuts it off.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { placePopup } from "../../../ui";
import { FONTS, fontCss } from "./doc";
import { FALLBACK, fontState, isBuiltIn, listSystemFonts, loadSystemFont } from "./sysfonts";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "spray");

type Item = { value: string; label: string; group: "builtin" | "system" };

const BUILT_IN: Item[] = FONTS.map(([value, label]) => ({ value, label, group: "builtin" }));

export function FontPicker({ value, onPick }: { value: string; onPick: (font: string) => void }) {
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");
  const [at, setAt] = useState(0);
  const button = useRef<HTMLButtonElement>(null);
  const pop = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const id = useId();
  const fonts = useQuery({ queryKey: ["tools", "spray", "fonts"], queryFn: listSystemFonts, staleTime: Infinity, enabled: open || !isBuiltIn(value) });
  const system = fonts.data?.fonts ?? [];

  // an installed family the design uses: load it (the canvas needs the file), or learn it's missing
  const [, redraw] = useState(0);
  useEffect(() => {
    if (!isBuiltIn(value)) void loadSystemFont(value).then(() => redraw((n) => n + 1));
  }, [value]);
  const missing = !isBuiltIn(value) && fontState(value) === "missing";

  const items = useMemo(() => {
    const words = q.trim().toLowerCase();
    const hit = (i: Item) => !words || i.label.toLowerCase().includes(words);
    return [...BUILT_IN.filter(hit), ...system.map((f): Item => ({ value: f.family, label: f.family, group: "system" })).filter(hit)];
  }, [q, system]);

  const label = isBuiltIn(value) ? BUILT_IN.find((b) => b.value === value)!.label : value;

  useLayoutEffect(() => {
    if (!open || !pop.current || !button.current) return;
    const place = () => pop.current && button.current && placePopup(button.current.getBoundingClientRect(), pop.current, "bottom", "start", 4);
    place();
    window.addEventListener("resize", place);
    window.addEventListener("scroll", place, true);
    return () => {
      window.removeEventListener("resize", place);
      window.removeEventListener("scroll", place, true);
    };
  }, [open, items.length]);

  // start on the font in use
  useEffect(() => {
    if (!open) return;
    setQ("");
    setAt(Math.max(0, [...BUILT_IN, ...system.map((f) => ({ value: f.family }))].findIndex((i) => i.value === value)));
  }, [open]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    list.current?.querySelector<HTMLElement>(`[data-i="${at}"]`)?.scrollIntoView({ block: "nearest" });
  }, [at, open]);

  // each installed family is shown in itself once it's near the list's view: setting all of them at
  // once looked up every face together and froze the page for seconds on a computer with 400
  // families (WebKit and Chromium both)
  const [near, setNear] = useState<ReadonlySet<string>>(() => new Set());
  useEffect(() => {
    const root = list.current;
    if (!open || !root || typeof IntersectionObserver === "undefined") return;
    const io = new IntersectionObserver(
      (seen) => {
        const add = seen.filter((e) => e.isIntersecting).map((e) => (e.target as HTMLElement).dataset.font ?? "");
        setNear((had) => (add.some((f) => f && !had.has(f)) ? new Set([...had, ...add.filter(Boolean)]) : had));
      },
      { root, rootMargin: "240px 0px" },
    );
    root.querySelectorAll<HTMLElement>("[data-font]").forEach((el) => io.observe(el));
    return () => io.disconnect();
  }, [open, items]);
  const faceOf = (i: Item) => (i.group === "builtin" || near.has(i.value) || typeof IntersectionObserver === "undefined" ? fontCss(i.value) : undefined);

  // a click outside closes it; Esc closes only the list (caught before the composer's keys,
  // wherever focus is), and focus goes into the search box
  useEffect(() => {
    if (!open) return;
    pop.current?.querySelector("input")?.focus();
    const down = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!pop.current?.contains(t) && !button.current?.contains(t)) setOpen(false);
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
      button.current?.focus();
    };
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("keydown", esc, true);
    return () => {
      window.removeEventListener("pointerdown", down, true);
      window.removeEventListener("keydown", esc, true);
    };
  }, [open]);

  const pick = (i: Item | undefined) => {
    if (!i) return;
    onPick(i.value);
    setOpen(false);
    button.current?.focus();
  };

  const onKey = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") (e.preventDefault(), setAt((a) => Math.min(items.length - 1, a + 1)));
    else if (e.key === "ArrowUp") (e.preventDefault(), setAt((a) => Math.max(0, a - 1)));
    else if (e.key === "Enter") (e.preventDefault(), pick(items[at]));
  };

  const firstSystem = items.findIndex((i) => i.group === "system");
  return (
    <>
      <button
        ref={button}
        type="button"
        className="search sc-font-button"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={tx("font", { label })}
        onClick={() => setOpen((o) => !o)}
        style={{ fontFamily: fontCss(value) }}
      >
        <span className="sc-font-name">{label}</span>
        <span className="caret" aria-hidden="true">
          ▾
        </span>
      </button>
      {missing && (
        <small className="sc-font-missing" role="note">
          <Trans t={tx} k="isnTInstalledOnThis" vars={{ value, FALLBACK }} />
        </small>
      )}
      {open &&
        createPortal(
          <div ref={pop} className="sc-font-pop" style={{ visibility: "hidden" }} onKeyDown={onKey}>
            <input
              className="search"
              autoFocus
              placeholder={tx("searchFonts")}
              aria-label={tx("searchFonts")}
              role="combobox"
              aria-expanded="true"
              aria-controls={`${id}-list`}
              aria-activedescendant={items[at] ? `${id}-${at}` : undefined}
              value={q}
              onChange={(e) => (setQ(e.target.value), setAt(0))}
            />
            <div ref={list} id={`${id}-list`} className="sc-font-list" role="listbox" aria-label={tx("fonts")}>
              {items.map((i, n) => (
                <div key={i.group + i.value} role="presentation">
                  {(n === 0 && i.group === "builtin") || n === firstSystem ? (
                    <div className="sc-font-group" role="presentation">
                      {i.group === "builtin" ? tx("builtIn") : tx("computer")}
                    </div>
                  ) : null}
                  <div
                    id={`${id}-${n}`}
                    data-i={n}
                    data-font={i.group === "system" ? i.value : undefined}
                    role="option"
                    aria-selected={i.value === value}
                    className={`sc-font-item${n === at ? " at" : ""}`}
                    style={{ fontFamily: faceOf(i) }}
                    onPointerMove={() => setAt(n)}
                    onClick={() => pick(i)}
                  >
                    {i.label}
                  </div>
                </div>
              ))}
              {firstSystem < 0 && (
                <>
                  <div className="sc-font-group" role="presentation">
                    {tx("computer")}
                  </div>
                  <p className="muted sc-font-note" role="status">
                    {fonts.isPending ? (
                      <>
                        <span className="spinner" aria-hidden="true" /> {tx("lookingFonts")}
                      </>
                    ) : fonts.data?.error || fonts.isError ? (
                      tx("couldntListComputersFonts")
                    ) : q ? (
                      tx("noInstalledFontMatches")
                    ) : (
                      tx("noOtherFontsFound")
                    )}
                  </p>
                </>
              )}
            </div>
          </div>,
          document.body,
        )}
    </>
  );
}
