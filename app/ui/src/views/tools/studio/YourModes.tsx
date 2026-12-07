// The start page's Your modes: a grid of cards like the example modes, each with its name, what it
// is, when it was last edited and whether it's installed. Open is the card itself; Remove from
// game and Delete are in its small menu (Delete asks first, in StudioPage's removeGraph). With
// more than a handful, a search box and a sort (last edited, newest first; or name).
import { useEffect, useMemo, useRef, useState } from "react";
import { useNav } from "../../../store";
import type { GraphInfo } from "./studioApi";
import { fmtDate, tr } from "../../../i18n";

/** Above this many, the search box and the sort show. */
export const FIND_ABOVE = 6;

/** "just now", "5 minutes ago", "3 hours ago", "yesterday", "4 days ago", else the date. */
export function edited(secs: number, now = Date.now()): string {
  if (!secs) return "";
  const s = Math.max(0, Math.round(now / 1000 - secs));
  if (s < 60) return tr("studio:yourModes.editedJustNow");
  if (s < 3600) return tr("studio:yourModes.editedMinutesAgo", { count: Math.round(s / 60) });
  if (s < 86400) return tr("studio:yourModes.editedHoursAgo", { count: Math.round(s / 3600) });
  const d = Math.floor(s / 86400);
  if (d === 1) return tr("studio:yourModes.editedYesterday");
  if (d < 14) return tr("studio:yourModes.editedDaysAgo", { count: d });
  return tr("studio:yourModes.edited", { date: fmtDate(secs * 1000, { year: "numeric", month: "short", day: "numeric" }) });
}

type Sort = "edited" | "name";

/** What the list shows: matching the search (name, description or id), sorted. */
export function shownModes(list: GraphInfo[], find: string, sort: Sort): GraphInfo[] {
  const q = find.trim().toLowerCase();
  const hit = (g: GraphInfo) => !q || [g.name, g.description ?? "", g.id].some((x) => x.toLowerCase().includes(q));
  const by = sort === "name" ? (a: GraphInfo, b: GraphInfo) => a.name.localeCompare(b.name, undefined, { sensitivity: "base" }) || b.modified - a.modified : (a: GraphInfo, b: GraphInfo) => b.modified - a.modified || a.name.localeCompare(b.name);
  return list.filter(hit).sort(by);
}

/** Opens a weapon in Weapon Studio. */
const toWeapon = (g: GraphInfo) => useNav.getState().go("tools", `weapons:${g.weapon}`);

/** Your modes, then the weapons' logic graphs under a heading of their own: those aren't modes. */
export function YourGraphs({ list, none, ...on }: { list: GraphInfo[]; /** said when there's no mode yet */ none: string; onOpen: (g: GraphInfo) => void; onUninstall: (g: GraphInfo) => void; onDelete: (g: GraphInfo) => void }) {
  const modes = list.filter((g) => !g.weapon), logic = list.filter((g) => g.weapon);
  return (
    <>
      {modes.length ? <YourModes list={modes} {...on} /> : <p className="st-muted">{none}</p>}
      {logic.length > 0 && (
        <section aria-label={tr("studio:yourModes.weaponLogic")} data-testid="studio-weapon-graphs">
          <h3 className="st-start-head">{tr("studio:yourModes.weaponLogic")}</h3>
          <p className="st-muted">{tr("studio:yourModes.weaponLogicNote")}</p>
          <YourModes list={logic} {...on} />
        </section>
      )}
    </>
  );
}

function YourModes({ list, onOpen, onUninstall, onDelete }: { list: GraphInfo[]; onOpen: (g: GraphInfo) => void; onUninstall: (g: GraphInfo) => void; onDelete: (g: GraphInfo) => void }) {
  const [find, setFind] = useState("");
  const [sort, setSort] = useState<Sort>("edited");
  const [menu, setMenu] = useState("");
  const many = list.length > FIND_ABOVE;
  const shown = useMemo(() => shownModes(list, many ? find : "", sort), [list, find, sort, many]);
  return (
    <div className="st-your-modes" data-testid={list[0]?.weapon ? undefined : "studio-your-modes"}>
      {many && (
        <div className="st-your-tools">
          <input className="search" type="search" placeholder={tr("studio:yourModes.findAMode")} aria-label={tr("studio:yourModes.findAMode")} value={find} onChange={(e) => setFind(e.target.value)} />
          <label className="st-your-sort">
            <span className="st-muted">{tr("studio:yourModes.sort")}</span>
            <select aria-label={tr("studio:yourModes.sortYourModes")} value={sort} onChange={(e) => setSort(e.target.value as Sort)}>
              <option value="edited">{tr("studio:yourModes.lastEdited")}</option>
              <option value="name">{tr("studio:yourModes.name")}</option>
            </select>
          </label>
          <span className="st-muted" aria-live="polite">
            {shown.length === list.length ? tr("studio:yourModes.countAll", { count: list.length }) : tr("studio:yourModes.countShown", { shown: shown.length, count: list.length })}
          </span>
        </div>
      )}
      {shown.length === 0 ? (
        <p className="st-muted">{tr("studio:yourModes.noModeMatches", { search: find.trim() })}</p>
      ) : (
        <ul className="st-examples st-mode-cards">
          {shown.map((g) => (
            <li key={g.id} className="st-mode-card">
              <button type="button" className="st-graph-open" disabled={g.damaged} onClick={() => onOpen(g)} aria-label={tr("studio:a11y.openName", { name: g.name })}>
                <strong>{g.name}</strong>
                <span className="st-muted st-mode-what">{g.damaged ? tr("studio:yourModes.thisFileIsDamaged") : g.description || tr("studio:yourModes.nodes", { count: g.nodes ?? 0 })}</span>
                <span className="st-mode-foot">
                  <span className="st-muted">{edited(g.modified)}</span>
                  {g.weapon && <span className="st-tag weapon">{tr("studio:yourModes.forWeapon", { name: g.weapon })}</span>}
                  {g.installed && <span className="st-tag">{tr("studio:yourModes.installed")}</span>}
                </span>
              </button>
              <ModeMenu g={g} open={menu === g.id} setOpen={(on) => setMenu(on ? g.id : "")} onUninstall={onUninstall} onDelete={onDelete} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function ModeMenu({ g, open, setOpen, onUninstall, onDelete }: { g: GraphInfo; open: boolean; setOpen: (on: boolean) => void; onUninstall: (g: GraphInfo) => void; onDelete: (g: GraphInfo) => void }) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => !box.current?.contains(e.target as Node) && setOpen(false);
    const key = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("pointerdown", away);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("pointerdown", away);
      window.removeEventListener("keydown", key);
    };
  }, [open, setOpen]);
  const pick = (f: (g: GraphInfo) => void) => () => {
    setOpen(false);
    f(g);
  };
  return (
    <div className="st-mode-more" ref={box}>
      <button type="button" className="btn small st-mode-more-btn" aria-haspopup="menu" aria-expanded={open} aria-label={tr("studio:yourModes.moreForName", { name: g.name })} title={tr("studio:yourModes.more")} onClick={() => setOpen(!open)}>
        ⋯
      </button>
      {open && (
        <div className="st-mode-menu" role="menu" aria-label={`${g.name}`}>
          {g.weapon && (
            <button type="button" role="menuitem" onClick={pick(toWeapon)}>
              {tr("studio:yourModes.openWeapon")}
            </button>
          )}
          {g.installed && (
            <button type="button" role="menuitem" onClick={pick(onUninstall)}>
              {tr("studio:yourModes.removeFromGame")}
            </button>
          )}
          <button type="button" role="menuitem" className="danger" onClick={pick(onDelete)}>
            {tr("studio:yourModes.delete")}
          </button>
        </div>
      )}
    </div>
  );
}
