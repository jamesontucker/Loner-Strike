// The classes there are, as small cards: yours, then the ones that came with something installed.

import { useMemo, useState, type KeyboardEvent } from "react";
import { matches, searchWords } from "../common/search";
import { modelPath, type Class, type ClassRow, type Problem } from "./classesApi";
import { ownTeam, shownModel } from "./ClassStage";
import { Portrait } from "./portraits";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

/** a search box, once there are this many */
const MANY = 9;

/** A line about a class: what its maker wrote, else what it has. */
export function lineOf(c: Class): string {
  if (c.desc.trim()) return c.desc;
  const powers = c.abilities.filter((a) => a.behaviors.trim() && a.name.trim()).map((a) => a.name);
  return [tx("hp", { n: Number.isFinite(c.health) ? c.health : "?" }), ...powers].join(", ");
}

export function Face({ c }: { c: Class }) {
  return <Portrait path={modelPath(shownModel(c, ownTeam(c)).name)} />;
}

export function ClassList({ own, installed, saved, problems, sel, inst, max, onPick, onInstalled, onNew }: {
  own: Class[];
  installed: ClassRow[];
  /** names that are in the game's file */
  saved: string[];
  problems: Problem[];
  sel: number;
  inst: string | null;
  max: number;
  onPick: (i: number) => void;
  onInstalled: (name: string) => void;
  onNew: () => void;
}) {
  const [q, setQ] = useState("");
  const w = useMemo(() => searchWords(q), [q]);
  const mine = own.map((x, i) => ({ x, i })).filter(({ x }) => matches(w, x.name, x.display, x.desc));
  const theirs = installed.filter((x) => matches(w, x.name, x.display, x.desc));
  const total = own.length + installed.length;
  const keys = (e: KeyboardEvent<HTMLElement>) => {
    const all = [...e.currentTarget.querySelectorAll<HTMLButtonElement>("[role=option]")];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const to = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? at - 1 : e.key === "Home" ? 0 : e.key === "End" ? all.length - 1 : null;
    if (at < 0 || to === null) return;
    e.preventDefault();
    const next = all[Math.max(0, Math.min(all.length - 1, to))];
    next.focus();
    next.click();
  };
  const card = (x: Class, on: boolean, pick: () => void, key: string, tab: boolean, tag?: JSX.Element | null) => (
    <li key={key} role="none">
      <button type="button" role="option" aria-selected={on} tabIndex={on || tab ? 0 : -1} className={`cl-card${on ? " on" : ""}`} onClick={pick}>
        <Face c={x} />
        <span className="cl-card-text">
          <strong>{x.display || x.name}</strong>
          <small>{lineOf(x)}</small>
        </span>
        {tag}
      </button>
    </li>
  );
  // (something in each list can be reached with Tab)
  const none = !mine.some(({ i }) => !inst && i === sel);
  return (
    <div className="cl-list" onKeyDown={keys}>
      <button type="button" className="btn cl-new" disabled={total >= max} title={total >= max ? tx("full", { max }) : undefined} onClick={onNew}>
        {tx("newClass")}
      </button>
      {total >= MANY && <input className="search cl-find" type="search" placeholder={tx("search")} aria-label={tx("search")} value={q} onChange={(e) => setQ(e.target.value)} />}
      {installed.length > 0 && own.length > 0 && <h4>{tx("yoursHead")}</h4>}
      {own.length > 0 && (
        <ul role="listbox" aria-label={tx("yoursHead")}>
          {mine.map(({ x, i }, k) =>
            card(x, !inst && i === sel, () => onPick(i), x.name + i, none && k === 0, problems.some((p) => p.error && p.at === x.name) ? <span className="cs-dot err" title={tx("somethingToFix")} /> : !saved.includes(x.name) ? <span className="cs-tag own">{tx("tagNew")}</span> : null),
          )}
        </ul>
      )}
      {installed.length > 0 && (
        <>
          <h4>{tx("installedHead")}</h4>
          <ul role="listbox" aria-label={tx("installedHead")}>
            {theirs.map((x, k) => card(x, inst === x.name, () => onInstalled(x.name), x.name, !theirs.some((y) => y.name === inst) && k === 0))}
          </ul>
        </>
      )}
      {q && !mine.length && !theirs.length && <p className="muted cl-note">{tx("noMatch")}</p>}
      {total >= max - 8 && <p className="cl-note">{tx("countOfMax", { count: total, max })}</p>}
    </div>
  );
}
