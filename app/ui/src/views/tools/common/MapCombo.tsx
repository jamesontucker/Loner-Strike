// One map picker for a form row (the map simulator, Mode balance): a box you type into that lists
// the maps under it, with the badges and problem line the map tools' MapBrowser shows (so a map
// that can't be used says why before you pick it). Arrow keys move, Enter picks, Escape closes;
// the tool's recent maps come first while nothing is typed. The browser's own helpers (facts,
// recent maps, problems, search) are shared with MapBrowser.
//
//   <MapCombo tool="health" maps={maps} value={map} onPick={setMap} label="Map"
//     badges={(m) => (m.nav ? [{ text: "Has bot nav", tone: "ok" }] : [{ text: "No bot nav", tone: "bad" }])} />

import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent } from "react";
import type { MapInfo } from "../../../types";
import { COLLATOR } from "../../Maps";
import { defaultProblem, recentMaps, rememberMap, useMapFacts, type MapBadge, type MapFacts } from "./MapBrowser";
import { matches, searchWords } from "./search";
import "./ux.css";
import { tr, type Vars } from "../../../i18n";
import { focusLeft } from "../../../ui";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

/** how many rows the list draws (more: type to narrow it) */
const SHOWN = 200;

export function MapCombo({ tool, maps, value, onPick, label, placeholder, badges, problem = defaultProblem }: {
  /** the tool's id (recent maps are per tool, as in MapBrowser) */
  tool: string;
  maps: MapInfo[];
  value: string;
  onPick: (name: string) => void;
  /** the box's name for screen readers ("Map") */
  label: string;
  placeholder?: string;
  /** the tool's own badges on each map */
  badges?: (m: MapInfo, f: MapFacts | undefined) => MapBadge[];
  /** a problem line (default: missing textures, nav out of date); null for none */
  problem?: (m: MapInfo, f: MapFacts | undefined) => string | null;
}) {
  const facts = useMapFacts().data;
  const factOf = (m: MapInfo) => facts?.get(m.name.toLowerCase());
  /** what's typed (null: nothing since it opened, so the box shows the picked map) */
  const [q, setQ] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const box = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const uid = useId();

  const all = useMemo(() => maps.filter((m) => !m.hidden).sort((a, b) => COLLATOR.compare(a.name, b.name)), [maps]);
  const query = (q ?? "").trim();
  const groups = useMemo((): [string, MapInfo[]][] => {
    if (query) {
      const w = searchWords(query);
      const first = query.toLowerCase();
      // (names that start with what's typed first; sort is stable, so each part stays in name order)
      const found = all.filter((m) => matches(w, m.name, m.title)).sort((a, b) => Number(!a.name.toLowerCase().startsWith(first)) - Number(!b.name.toLowerCase().startsWith(first)));
      return [["", found]];
    }
    const byName = new Map(all.map((m) => [m.name, m]));
    const recent = recentMaps(tool).map((n) => byName.get(n)).filter((m): m is MapInfo => !!m).slice(0, 5);
    return recent.length ? [[tx("recentlyUsed"), recent], [tx("allMaps"), all]] : [["", all]];
    // (recent maps are read again each time it opens)
  }, [all, query, tool, open]); // eslint-disable-line react-hooks/exhaustive-deps
  const total = groups.reduce((n, [, l]) => n + l.length, 0);
  let left = SHOWN;
  const shown = groups.map(([g, l]) => {
    const part = l.slice(0, Math.max(0, left));
    left -= part.length;
    return [g, part] as [string, MapInfo[]];
  });
  const flat = shown.flatMap(([, l]) => l);
  /** the row the keys are on: the one moved to, else the first match, else the picked map */
  const cur = active >= 0 ? Math.min(active, flat.length - 1) : query ? 0 : flat.findIndex((m) => m.name === value);
  const optId = (i: number) => `${uid}-o${i}`;

  // a click outside closes it
  useEffect(() => {
    if (!open) return;
    const away = (e: Event) => !box.current?.contains(e.target as Node) && close();
    document.addEventListener("pointerdown", away);
    return () => document.removeEventListener("pointerdown", away);
  }, [open]);
  // the row moved to stays in view
  useEffect(() => {
    if (open && cur >= 0) list.current?.querySelector(`[id="${optId(cur)}"]`)?.scrollIntoView({ block: "nearest" });
  }, [cur, open]); // eslint-disable-line react-hooks/exhaustive-deps

  const close = () => {
    setOpen(false);
    setQ(null);
    setActive(-1);
  };
  const show = () => {
    if (open) return;
    setOpen(true);
    setActive(-1);
  };
  const choose = (name: string) => {
    rememberMap(tool, name);
    onPick(name);
    close();
  };
  const keys = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) return show();
      setActive(Math.max(0, Math.min(flat.length - 1, cur + (e.key === "ArrowDown" ? 1 : -1))));
    } else if (e.key === "PageDown" || e.key === "PageUp") {
      if (!open) return;
      e.preventDefault();
      setActive(Math.max(0, Math.min(flat.length - 1, cur + (e.key === "PageDown" ? 8 : -8))));
    } else if (e.key === "Enter") {
      if (!open) return show();
      e.preventDefault();
      const m = flat[cur];
      if (m) choose(m.name);
    } else if (e.key === "Escape") {
      if (!open) return;
      // (closes it and puts the picked map back, instead of the browser emptying the box)
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  };

  let n = -1;
  return (
    <div
      className={`tl-mc${open ? " open" : ""}`}
      ref={box}
      onBlur={(e) => {
        // Tab out of it closes it (a click outside is the pointerdown above)
        if (open && focusLeft(box.current, e.relatedTarget)) close();
      }}
    >
      <input
        className="search tl-mc-box"
        type="search"
        role="combobox"
        aria-label={label}
        aria-expanded={open}
        aria-controls={`${uid}-list`}
        aria-autocomplete="list"
        aria-activedescendant={open && flat[cur] ? optId(cur) : undefined}
        autoComplete="off"
        spellCheck={false}
        placeholder={placeholder}
        value={q ?? value}
        onFocus={(e) => e.currentTarget.select()}
        onClick={show}
        onChange={(e) => {
          setQ(e.target.value);
          setOpen(true);
          setActive(-1);
        }}
        onKeyDown={keys}
      />
      {open && (
        <ul ref={list} className="tl-mc-list" id={`${uid}-list`} role="listbox" aria-label={label}>
          {all.length === 0 ? (
            <li className="tl-mc-none muted" role="presentation">
              {tx("noMapsYet")}
            </li>
          ) : flat.length === 0 ? (
            <li className="tl-mc-none muted" role="presentation">
              {tx("noMapsMatch", { query })}
            </li>
          ) : (
            shown.map(([g, l]) => [
              g && (
                <li key={`g:${g}`} className="tl-mc-group" role="presentation">
                  {g}
                </li>
              ),
              ...l.map((m) => {
                n++;
                const i = n;
                const f = factOf(m);
                const bad = problem(m, f);
                return (
                  <li
                    key={`${g}:${m.name}`}
                    id={optId(i)}
                    role="option"
                    aria-selected={m.name === value}
                    className={`tl-mc-opt${i === cur ? " on" : ""}${m.name === value ? " picked" : ""}`}
                    title={m.title && m.title !== m.name ? `${m.name}: ${m.title}` : m.name}
                    // (the box keeps the focus)
                    onMouseDown={(e) => e.preventDefault()}
                    onMouseMove={() => i !== cur && setActive(i)}
                    onClick={() => choose(m.name)}
                  >
                    <span className="tl-mc-name">{m.name}</span>
                    <span className="tl-mc-badges">
                      {(badges?.(m, f) ?? []).map((b, k) => (
                        <span key={k} className={`tl-badge${b.tone ? ` ${b.tone}` : ""}`} title={b.title}>
                          {b.text}
                        </span>
                      ))}
                      {bad && <span className="tl-badge warn">{bad}</span>}
                    </span>
                  </li>
                );
              }),
            ])
          )}
          {total > flat.length && (
            <li className="tl-mc-none muted" role="presentation">
              {tx("typeForMoreMaps", { count: total - flat.length })}
            </li>
          )}
        </ul>
      )}
    </div>
  );
}
