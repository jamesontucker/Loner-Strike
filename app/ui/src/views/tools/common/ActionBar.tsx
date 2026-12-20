// The one save bar for every tool that saves something. Pinned to the bottom of the tool's
// area (sticky: it sits after the content at the end of the page, so it never hides the last
// field, and a field focused behind it scrolls clear). One compact row: what's
// going on at the left (unsaved changes / saved ✓ / things to fix / working…), the actions at
// the right, Save last, everything else in a "More" menu, with "Reset to Loner-Strike's
// default…" at the end of it (the safety net's restore, with a sheet listing the files).
// The studios (2.0, UX audit C) share one set of verbs, always in this order at the right:
// [the studio's own actions] · Publish… · Send to servers… · More · Save, and Cmd/Ctrl+S saves.
// A studio passes `publish` and `send` even where they don't apply, disabled with the reason as
// the title, so every studio's bar reads the same.
//
//   <ActionBar
//     dirty={dirty} errors={errors.length} working={working}
//     where="people.ini for cstrike" info="Saved into the game's people.ini…"
//     save={{ onClick: save }} undo={() => reset(st)}
//     actions={[{ label: "Apply to game", busyLabel: "Applying…", onClick: apply }]}
//     more={[{ label: "Import…", onClick: doImport }, { label: "Export…", onClick: doExport }]}
//     reset={{ tool: "people" }}
//   >
//     {errors.length > 0 && <ProblemList list={errors} />}   (shown under the row)
//   </ActionBar>

import { useEffect, useRef, useState, type ReactNode } from "react";
import { Info } from "../../../ui";
import { MenuButton, type MenuItem } from "./Menu";
import { useResetDefaults } from "./resetDefaults";
import "./ux.css";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type BarAction = {
  label: ReactNode;
  onClick: () => unknown;
  /** shown with a spinner while `working` equals it */
  busyLabel?: string;
  disabled?: boolean;
  danger?: boolean;
  title?: string;
  hidden?: boolean;
  /** (menu only) a line under the label */
  note?: ReactNode;
};

/** Publish… or Send to servers…: the label is the bar's own (the same in every studio) */
export type StudioVerb = { onClick: () => unknown; disabled?: boolean; title?: string; busyLabel?: string };

export type ActionBarProps = {
  /** there are changes not saved yet */
  dirty: boolean;
  /** how many things must be fixed before saving (Save is off while > 0) */
  errors?: number;
  /** the tool's useBusy() label while something runs: shown with a spinner, buttons wait */
  working?: string | null;
  /** where it saves, after the status ("people.ini for cstrike") */
  where?: ReactNode;
  /** a "?" with more about saving */
  info?: ReactNode;
  /** replaces the status words */
  status?: ReactNode;
  save?: { label?: ReactNode; busyLabel?: string; onClick: () => unknown; disabled?: boolean; title?: string } | null;
  /** Cmd/Ctrl+S saves */
  saveKey?: boolean;
  /** "Undo changes", shown while dirty */
  undo?: (() => unknown) | null;
  /** buttons before Save (keep it to one or two) */
  actions?: BarAction[];
  /** the studios' Publish… (to Community), after `actions` */
  publish?: StudioVerb | null;
  /** the studios' Send to servers…, after Publish… */
  send?: StudioVerb | null;
  /** the "More" menu */
  more?: BarAction[];
  /** "Reset to Loner-Strike's default…" at the end of More. `match`: the files (default: History's list for the tool) */
  reset?: { tool: string; match?: string[]; label?: string } | false;
  /** shown under the row (a list of problems) */
  children?: ReactNode;
  className?: string;
};

export function ActionBar({ dirty, errors = 0, working, where, info, status, save, saveKey, undo, actions = [], publish, send, more = [], reset, children, className = "" }: ActionBarProps) {
  const [saved, setSaved] = useState(false);
  useEffect(() => {
    if (dirty) setSaved(false);
  }, [dirty]);
  const resetter = useResetDefaults(reset ? reset.tool : "", { match: reset ? reset.match : [], dirty, label: reset ? reset.label : undefined });
  const busy = !!working || !!resetter.working;
  const bar = useRef<HTMLDivElement>(null);
  // a field focused behind the bar (Tab, a search) scrolls up clear of it
  useEffect(() => {
    const onFocus = (e: FocusEvent) => {
      const t = e.target;
      const b = bar.current;
      if (!b || !(t instanceof HTMLElement) || b.contains(t)) return;
      requestAnimationFrame(() => {
        const r = t.getBoundingClientRect();
        const br = b.getBoundingClientRect();
        if (r.bottom > br.top && r.top < br.bottom) {
          let sc: HTMLElement | null = b.parentElement;
          while (sc && !/(auto|scroll)/.test(getComputedStyle(sc).overflowY)) sc = sc.parentElement;
          (sc ?? window).scrollBy({ top: r.bottom - br.top + 12 });
        }
      });
    };
    document.addEventListener("focusin", onFocus);
    return () => document.removeEventListener("focusin", onFocus);
  }, []);
  // toasts sit above the bar, never over Save: --tl-ab-h is how far the bar's top is from the
  // window's bottom (ux.css)
  useEffect(() => {
    const b = bar.current;
    const root = document.documentElement;
    if (!b) return;
    let frame = 0;
    const measure = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const up = Math.max(0, Math.min(window.innerHeight, window.innerHeight - b.getBoundingClientRect().top));
        root.style.setProperty("--tl-ab-h", `${Math.ceil(up)}px`);
      });
    };
    measure();
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    ro?.observe(b);
    window.addEventListener("resize", measure);
    document.addEventListener("scroll", measure, { capture: true, passive: true });
    return () => {
      cancelAnimationFrame(frame);
      ro?.disconnect();
      window.removeEventListener("resize", measure);
      document.removeEventListener("scroll", measure, { capture: true });
      root.style.removeProperty("--tl-ab-h");
    };
  }, []);
  const saveNow = async () => {
    if (!save) return;
    await save.onClick();
    setSaved(true);
  };
  const saveOff = !save || busy || (save.disabled ?? (!dirty || errors > 0));
  const key = useRef({ saveNow, saveOff });
  key.current = { saveNow, saveOff };
  useEffect(() => {
    if (!saveKey) return;
    const onKey = (e: KeyboardEvent) => {
      if (!(e.metaKey || e.ctrlKey) || e.shiftKey || e.altKey || e.key.toLowerCase() !== "s") return;
      // (Plugin Studio's code editor saves on its own Cmd/Ctrl+S; the window guards (windowsGuards.ts)
      // stop the browser's own Save page for every key, so defaultPrevented can't tell)
      if ((e.target as Element | null)?.closest?.(".monaco-editor")) return;
      e.preventDefault();
      // (a dialog open over the page is answered first)
      if (e.repeat || key.current.saveOff || document.querySelector(".sheet-backdrop")) return;
      void key.current.saveNow();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [saveKey]);
  const saving = save?.busyLabel ?? tx("saving");

  const words = status ?? (
    busy ? (
      <span className="tl-ab-state working" role="status">
        <span className="spinner" aria-hidden="true" />
        {working || resetter.working}
      </span>
    ) : errors > 0 ? (
      <span className="tl-ab-state error">
        <Trans t={tx} k="thingToFixBeforeSaving" vars={{ errors, count: errors }} />
      </span>
    ) : dirty ? (
      <span className="tl-ab-state dirty">
        <span className="tl-ab-dot" aria-hidden="true" />
        {tx("unsavedChanges")}
      </span>
    ) : saved ? (
      <span className="tl-ab-state saved">
        <Tick /> {tx("saved")}
      </span>
    ) : (
      <span className="tl-ab-state">{tx("noUnsavedChanges")}</span>
    )
  );

  const menu: MenuItem[] = more
    .filter((a) => !a.hidden)
    .map((a) => ({ label: a.label, onClick: a.onClick, disabled: a.disabled || busy, danger: a.danger, title: a.title, note: a.note }));
  if (reset && resetter.available) menu.push({ label: resetter.label, onClick: resetter.open, disabled: busy, danger: true, separator: menu.length > 0 });

  return (
    <div ref={bar} className={`tl-actionbar ${className}`} role="region" aria-label={tx("save")}>
      <div className="tl-ab-row">
        <div className="tl-ab-status" aria-live="polite">
          {words}
          {where && <span className="tl-ab-where muted">{where}</span>}
          {info && <Info text={info} />}
        </div>
        <div className="tl-ab-actions">
          {undo && dirty && (
            <button type="button" className="btn" disabled={busy} onClick={() => undo()}>
              {tx("undoChanges")}
            </button>
          )}
          {actions
            .filter((a) => !a.hidden)
            .map((a, i) => (
              <BarButton key={i} a={a} working={working} busy={busy} />
            ))}
          {publish && <BarButton a={{ label: tx("studio.publish"), title: verbTitle(publish, tx("studio.publishTitle"), dirty), disabled: publish.disabled, busyLabel: publish.busyLabel, onClick: publish.onClick }} working={working} busy={busy} />}
          {send && <BarButton a={{ label: tx("studio.send"), title: verbTitle(send, tx("studio.sendTitle"), dirty), disabled: send.disabled, busyLabel: send.busyLabel, onClick: send.onClick }} working={working} busy={busy} />}
          {menu.length > 0 && <MenuButton label={tx("more")} items={menu} side="top" align="end" title={tx("moreActions")} />}
          {save && (
            <BarButton
              primary
              a={{
                label: save.label ?? tx("save"),
                busyLabel: saving,
                title: save.title,
                disabled: save.disabled ?? (!dirty || errors > 0),
                onClick: saveNow,
              }}
              working={working}
              busy={busy}
            />
          )}
        </div>
      </div>
      {children && <div className="tl-ab-more">{children}</div>}
      {resetter.sheet}
    </div>
  );
}

/** a studio verb's title: its own (or the usual), and "Saves first." while there are unsaved changes */
const verbTitle = (v: StudioVerb, usual: string, dirty: boolean) => {
  const own = v.title ?? usual;
  return dirty && !v.disabled ? `${own} ${tx("studio.savesFirst")}` : own;
};

function BarButton({ a, working, busy, primary }: { a: BarAction; working?: string | null; busy: boolean; primary?: boolean }) {
  const mine = !!a.busyLabel && working === a.busyLabel;
  return (
    <button type="button" className={`btn${primary ? " primary" : ""}${a.danger ? " danger" : ""}`} disabled={busy || a.disabled} aria-busy={mine || undefined} title={a.title} onClick={() => a.onClick()}>
      {mine ? (
        <>
          <span className="spinner" aria-hidden="true" />
          {a.busyLabel}
        </>
      ) : (
        a.label
      )}
    </button>
  );
}

const Tick = () => (
  <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M4.5 12.5l5 5 10-11" />
  </svg>
);
