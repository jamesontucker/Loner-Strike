// The class being made, one step at a time: Look, Stats, Weapons, Abilities, Where it's used. Each
// tab has only its own few settings; a dot marks one with something to fix.

import { useEffect, useRef, type KeyboardEvent, type ReactNode } from "react";
import type { Act } from "../range/sim";
import { AbilitiesTab } from "./AbilitiesTab";
import type { Class, Limits, Problem } from "./classesApi";
import { LookTab } from "./LookTab";
import { StatsTab } from "./StatsTab";
import { TABS, tabOf, type TabId } from "./tabs";
import { WeaponsTab } from "./WeaponsTab";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export type TabProps = {
  c: Class;
  limits: Limits;
  /** this class's problems, and those of some fields */
  problems: Problem[];
  p: (...fields: string[]) => Problem[];
  set: <K extends keyof Class>(k: K, v: Class[K]) => void;
  change: (c: Class) => void;
  readOnly?: boolean;
};

export function Editor({ c, limits, problems, readOnly, tab, fresh, weapons, canPlay, top, where, onTab, onPlay, onChange }: {
  c: Class;
  limits: Limits;
  problems: Problem[];
  readOnly?: boolean;
  tab: TabId;
  fresh: boolean;
  weapons: string[];
  canPlay: boolean;
  /** above the tab's settings (an installed class: how to change it) */
  top?: ReactNode;
  /** the last tab */
  where: (t: TabProps) => ReactNode;
  onTab: (t: TabId) => void;
  onPlay: (a: Act) => void;
  onChange: (c: Class) => void;
}) {
  // (two changes in one go: the second starts from the first)
  const now = useRef(c);
  useEffect(() => {
    now.current = c;
  }, [c]);
  const change = (n: Class) => {
    now.current = n;
    onChange(n);
  };
  const t: TabProps = { c, limits, problems, p: (...f) => problems.filter((x) => f.includes(x.field)), set: (k, v) => change({ ...now.current, [k]: v }), change, readOnly };
  const keys = (e: KeyboardEvent<HTMLDivElement>) => {
    const at = TABS.indexOf(tab);
    const to = e.key === "ArrowRight" ? at + 1 : e.key === "ArrowLeft" ? at - 1 : e.key === "Home" ? 0 : e.key === "End" ? TABS.length - 1 : null;
    if (to === null) return;
    e.preventDefault();
    const next = TABS[(to + TABS.length) % TABS.length];
    onTab(next);
    e.currentTarget.querySelector<HTMLButtonElement>(`[data-tab="${next}"]`)?.focus();
  };
  return (
    <section className="panel cl-edit" aria-label={tx("editing")}>
      <div className="cl-tabs" role="tablist" aria-label={tx("steps")} onKeyDown={keys}>
        {TABS.map((x) => (
          <button key={x} type="button" role="tab" id={`cl-tab-${x}`} data-tab={x} aria-selected={x === tab} aria-controls="cl-panel" tabIndex={x === tab ? 0 : -1} onClick={() => onTab(x)}>
            {tx(`tab.${x}`)}
            {problems.some((q) => q.error && tabOf(q.field) === x) && (
              <span className="cs-dot err" title={tx("somethingToFix")}>
                <span className="sr-only">{tx("somethingToFix")}</span>
              </span>
            )}
          </button>
        ))}
      </div>
      <div className="cl-panel" role="tabpanel" id="cl-panel" aria-labelledby={`cl-tab-${tab}`} key={tab}>
        {top}
        {tab === "abilities" ? (
          <AbilitiesTab {...t} weapons={weapons} canPlay={canPlay} onPlay={onPlay} />
        ) : tab === "where" ? (
          where(t)
        ) : (
          <fieldset className="cl-plain" disabled={readOnly}>
            {tab === "look" ? <LookTab {...t} fresh={fresh} /> : tab === "stats" ? <StatsTab {...t} /> : <WeaponsTab {...t} />}
          </fieldset>
        )}
      </div>
    </section>
  );
}
