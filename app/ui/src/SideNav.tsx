// A page's parts as a list down its left (ui-sidenav-120): Settings' list, shared by every page
// with many parts (Settings, Bots, Rules, Rotation & extras, Sounds, Bot people, a server's page).
// Small headings with a rule beside them group the items, the open item is lit, items can carry a
// count or a "new"; the list stays in view as the page scrolls, and in a narrow window it becomes a
// select above the part (its headings as optgroups). Opening an item opens its part at the top.
//
// A page shown inside another page's list (Rotation & extras, Rules or Sounds as a server's tab)
// doesn't get a second list beside the first: its parts go into the outer list, indented under the
// open item (SideNavHost). Every way in still works: the items call the page's own setters.
import { createContext, Fragment, useContext, useEffect, useId, useRef, type KeyboardEvent, type ReactNode, type Ref } from "react";

export type SideNavItem = {
  id: string;
  label: string;
  /** after the label: a count, a dot, "new" */
  badge?: ReactNode;
  /** the narrow window's select says what the badge shows ("Updates (new)") */
  optionLabel?: string;
  /** dimmed, still opens; the tooltip says why (a shared server's tab that's someone else's) */
  muted?: string;
};
export type SideNavGroup = { id: string; label?: string; items: SideNavItem[] };
/** a page's own parts, shown in an outer list under the open item */
export type SubNav = { label: string; groups: SideNavGroup[]; current: string; onPick: (id: string) => void };

/** Given by a page whose list takes the parts of the page shown inside it */
export const SideNavHost = createContext<((sub: SubNav | null) => void) | null>(null);

const SUB = "sub:";
const OPTION_INDENT = "    ";

export function SideNav({
  label,
  groups,
  current,
  onPick,
  children,
  sub,
  className = "",
  viewClassName = "",
  viewRef,
  wide = true,
  toTop = true,
}: {
  label: string;
  groups: SideNavGroup[];
  current: string;
  onPick: (id: string) => void;
  children: ReactNode;
  /** the open item's own parts (from a page inside this one), indented under it */
  sub?: SubNav | null;
  className?: string;
  viewClassName?: string;
  viewRef?: Ref<HTMLDivElement>;
  /** the part takes the rest of the width (Settings keeps a reading width) */
  wide?: boolean;
  /** opening an item scrolls its part to the top (off where the page scrolls to a place itself) */
  toTop?: boolean;
}) {
  const host = useContext(SideNavHost);
  const id = useId();
  const view = useRef<HTMLDivElement | null>(null);
  // (the outer list calls the newest onPick)
  const pick = useRef(onPick);
  pick.current = onPick;
  const shape = JSON.stringify([label, current, groups.map((g) => [g.id, g.label, g.items.map((i) => [i.id, i.label, i.muted])])]);
  useEffect(() => {
    if (host) host({ label, groups, current, onPick: (x) => pick.current(x) });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [host, shape]);
  useEffect(() => () => host?.(null), [host]);
  // the part opened from its top, its title in sight
  useEffect(() => {
    if (host || !toTop) return;
    const v = view.current;
    const main = v?.closest("main");
    if (main && v && v.getBoundingClientRect().top < main.getBoundingClientRect().top) main.scrollTop = 0;
  }, [current, sub?.current, host, toTop]);
  if (host) return viewClassName ? <div className={viewClassName}>{children}</div> : <>{children}</>;

  const subs = (it: SideNavItem) => (sub && current === it.id ? sub.groups.flatMap((g) => g.items) : []);
  const setView = (n: HTMLDivElement | null) => {
    view.current = n;
    if (typeof viewRef === "function") viewRef(n);
    else if (viewRef) (viewRef as { current: HTMLDivElement | null }).current = n;
  };
  const option = (it: SideNavItem) => [
    <option key={it.id} value={it.id}>{it.optionLabel ?? it.label}</option>,
    ...subs(it).map((s) => <option key={SUB + s.id} value={SUB + s.id}>{OPTION_INDENT + (s.optionLabel ?? s.label)}</option>),
  ];
  return (
    <div className={`settings-split side-nav${wide ? " side-nav-wide" : ""}${className ? ` ${className}` : ""}`}>
      <nav className="settings-nav" aria-label={label} onKeyDown={arrows}>
        {groups.map((g) => (
          <div key={g.id} className="settings-nav-group" role="group" aria-labelledby={g.label ? `${id}-${g.id}` : undefined} aria-label={g.label ? undefined : label}>
            {g.label && (
              <div className="settings-nav-head" id={`${id}-${g.id}`}>
                <span>{g.label}</span>
              </div>
            )}
            {g.items.map((it) => {
              const inner = subs(it);
              return (
                <Fragment key={it.id}>
                  <button
                    type="button"
                    className={`settings-nav-item${it.muted ? " muted" : ""}`}
                    data-part={it.id}
                    // (with its own parts open under it, the item is where you are and the part is the page)
                    aria-current={current === it.id ? (inner.length ? "location" : "page") : undefined}
                    title={it.muted}
                    onClick={() => onPick(it.id)}
                  >
                    <span className="settings-nav-label">{it.label}</span>
                    {it.badge}
                  </button>
                  {inner.length > 0 && (
                    <div className="settings-nav-subs" role="group" aria-label={sub!.label}>
                      {inner.map((s) => (
                        <button key={s.id} type="button" className={`settings-nav-item settings-nav-sub${s.muted ? " muted" : ""}`} data-sub={s.id} aria-current={sub!.current === s.id ? "page" : undefined} title={s.muted} onClick={() => sub!.onPick(s.id)}>
                          <span className="settings-nav-label">{s.label}</span>
                          {s.badge}
                        </button>
                      ))}
                    </div>
                  )}
                </Fragment>
              );
            })}
          </div>
        ))}
      </nav>
      {/* a narrow window: the same list as a select above the part */}
      <div className="settings-nav-select">
        <select
          value={sub && sub.groups.some((g) => g.items.length) ? SUB + sub.current : current}
          aria-label={label}
          onChange={(e) => (e.target.value.startsWith(SUB) ? sub?.onPick(e.target.value.slice(SUB.length)) : onPick(e.target.value))}
        >
          {groups.map((g) =>
            g.label ? (
              <optgroup key={g.id} label={g.label}>
                {g.items.flatMap(option)}
              </optgroup>
            ) : (
              g.items.flatMap(option)
            ),
          )}
        </select>
      </div>
      <div className={`settings-view${viewClassName ? ` ${viewClassName}` : ""}`} ref={setView}>
        {children}
      </div>
    </div>
  );
}

/** ↑ ↓ Home End move along the list's items (Tab leaves it) */
function arrows(e: KeyboardEvent<HTMLElement>) {
  if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(e.key)) return;
  const items = [...e.currentTarget.querySelectorAll<HTMLButtonElement>("button")];
  const i = items.indexOf(document.activeElement as HTMLButtonElement);
  if (i < 0) return;
  e.preventDefault();
  const n = e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 : Math.max(0, Math.min(items.length - 1, i + (e.key === "ArrowDown" ? 1 : -1)));
  items[n]?.focus();
}

/** Scrolls a place on a long page (a settings group) to the top once it's there (it may be on a
 *  tab that's still opening). */
export function scrollToPart(sel: string) {
  let n = 0;
  const go = () => {
    const el = document.querySelector(sel);
    if (el) return el.scrollIntoView({ block: "start" });
    if (++n < 30) setTimeout(go, 50);
  };
  requestAnimationFrame(go);
}
