// Node help: a searchable panel beside the canvas (the "?" menu next to Find, or F1 on a picked
// node). Everything in it comes from nodehelp.json, which node_help.py makes from the node
// registry each time the registry is made, so it can't fall out of step with the nodes.

import { categoryLabel, englishOf, localizeHelp } from "./nodeLang";
import { useEffect, useMemo, useRef, useState } from "react";
import { CATEGORIES, NODE_DEFS, nodeDef, typeColor, PIN_TYPES } from "./registry";
import type { Snippet } from "./graphOps";
import type { CanvasApi } from "./Canvas";
import type { Graph } from "./schema";
import { QUICK_ADD, quickAddList } from "./tidyOps";
import { dragHint } from "./dropOps";
import { tr } from "../../../i18n";

/** Ways to add a node without the list: a quick-add key, or a drag from My mode. */
export function addTip(type: string): string | null {
  const k = Object.entries(QUICK_ADD).find(([, q]) => q.type === type)?.[0];
  if (k) return tr("studio:nodeHelp.quickAddHoldAndClick", { key: k.toUpperCase() });
  const from: Record<string, string> = { "var.get": "var", "var.set": "var", "event.call": "cevent", "event.custom": "cevent", "timer.by_event": "cevent", "table.get_row": "table", "table.for_each": "table", "flow.switch_enum": "enum", "enum.value": "enum", "struct.make": "struct", "struct.break": "struct", "timeline.play": "tline" };
  return from[type] ? tr("studio:nodeHelp.fromMyMode", { hint: dragHint(from[type], true) }) : null;
}

export type HelpPin = { id: string; dir: "in" | "out"; help: string };
export type HelpEntry = {
  title: string;
  category: string;
  what: string;
  more?: string;
  needs?: string;
  pins: HelpPin[];
  settings: { id: string; help: string }[];
  related: string[];
  cost?: string;
  risk?: string;
  example?: { caption: string; nodes: Graph["nodes"]; edges: Graph["edges"] };
};

let cache: Promise<Record<string, HelpEntry>> | null = null;
/** The help text, loaded the first time it's asked for (it's big, and most visits never open it). */
export function loadHelp(): Promise<Record<string, HelpEntry>> {
  cache ??= import("./nodehelp.json?raw").then((m) => localizeHelp((JSON.parse(m.default) as { help: Record<string, HelpEntry> }).help));
  return cache;
}

/** Words a question has that say nothing about the node ("how do I end the round"). */
const STOP = new Set("a an the do does did i me my you your we how what which when where who why can could should would will to of in on at for with from into by is are be it its this that and or so just somewhere someone something some any every want need make get".split(" "));
/** A word's stem, so "moves", "moving" and "moved" meet "move" (a rough cut, for search only). */
const stem = (w: string) => (w.length > 4 ? w.replace(/(ing|ed|es|s)$/, "") : w);

/** Help entries that match the words: title first, then category, pins and text. A question in
 *  plain words works too ("move a player somewhere"): the words that say nothing are left out and
 *  words match by their stem (QA4-B F6.6). */
export function searchHelp(help: Record<string, HelpEntry>, query: string): string[] {
  const all = NODE_DEFS.map((d) => d.type).filter((t) => help[t]);
  const raw = query.toLowerCase().split(/[\s,.?!]+/).filter(Boolean);
  if (!raw.length) return all;
  const meaningful = raw.filter((w) => !STOP.has(w));
  const words = (meaningful.length ? meaningful : raw).map(stem);
  const scored: [string, number, number][] = [];
  for (const t of all) {
    const h = help[t];
    const d = nodeDef(t);
    const title = h.title.toLowerCase();
    const titleWords = title.split(/\s+/);
    const body = `${englishOf(h, "title") ?? ""} ${englishOf(h, "what") ?? ""} ${h.category} ${h.what} ${h.more ?? ""} ${d?.keywords ?? ""} ${d?.cvar ?? ""} ${h.pins.map((p) => p.help).join(" ")} ${[...(d?.inputs ?? []), ...(d?.outputs ?? [])].map((p) => p.label).join(" ")} ${t}`.toLowerCase();
    let score = 0;
    let matched = 0;
    for (const w of words) {
      // (at a word's start: "move" isn't in "remove"; a long word anywhere, as before)
      const at = new RegExp(`(^|[^a-z0-9])${w.replace(/[^a-z0-9]/g, "\\$&")}`);
      let s = 0;
      if (title.startsWith(w)) s = 4;
      else if (titleWords.some((x) => x.startsWith(w))) s = 3;
      else if (w.length > 4 && title.includes(w)) s = 2;
      else if (at.test(body) || (w.length > 4 && body.includes(w))) s = 1;
      if (s) matched++;
      score += s;
    }
    // the title is the question's words in order ("end round"): first
    if (words.length > 1 && titleWords.map(stem).join(" ") === words.join(" ")) score += 6;
    if (matched === words.length) scored.push([t, matched, score]);
  }
  return scored.sort((a, b) => b[1] - a[1] || b[2] - a[2]).map(([t]) => t);
}

/** An example as a snippet that drops into the graph. */
export function exampleSnippet(type: string, h: HelpEntry): Snippet | null {
  if (!h.example) return null;
  return {
    id: `help_${type}`,
    name: tr("studio:nodeHelp.exampleName", { title: h.title }),
    description: h.example.caption,
    part: { schema: "loner-strike/graph", version: 3, mode: { id: "help_example", name: tr("studio:nodeHelp.exampleMode") }, variables: [], nodes: h.example.nodes, edges: h.example.edges, comments: [] } as unknown as Graph,
  };
}

function pinLabel(type: string, id: string, dir: "in" | "out"): { label: string; color: string; kind: string } {
  const d = nodeDef(type);
  const p = (dir === "in" ? d?.inputs : d?.outputs)?.find((x) => x.id === id);
  const t = p?.type ?? "any";
  const kind = t === "exec" ? tr("studio:typePicker.flow") : (PIN_TYPES[t]?.label ?? t.replace(/^\$\w$/, tr("studio:nodeHelp.matchesItsSetting")).replace(/<\$\w(,\$\w)?>/, ""));
  return { label: p?.label || (t === "exec" ? (dir === "in" ? tr("studio:nodeHelp.pinRun") : tr("studio:nodeHelp.pinThen")) : id), color: typeColor(t), kind };
}

export function NodeHelp({ open, onClose, canvas, toast }: { open: string; onClose: () => void; canvas: CanvasApi | null; toast: (m: string, bad?: boolean) => void }) {
  const [help, setHelp] = useState<Record<string, HelpEntry> | null>(null);
  const [failed, setFailed] = useState(false);
  const [query, setQuery] = useState("");
  const [cur, setCur] = useState(open);
  const [hi, setHi] = useState(0);
  const search = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    loadHelp().then(setHelp, () => setFailed(true));
  }, []);
  // a new node asked for (F1 on another node) shows that one
  useEffect(() => {
    setCur(open);
    if (!open) setTimeout(() => search.current?.focus({ preventScroll: true }), 0);
  }, [open]);
  const found = useMemo(() => (help ? searchHelp(help, query) : []), [help, query]);
  useEffect(() => setHi(0), [query]);
  useEffect(() => {
    list.current?.querySelector(".cur")?.scrollIntoView({ block: "nearest" });
  }, [hi]);
  const h = cur && help ? help[cur] : undefined;

  const byCat = useMemo(() => {
    if (query.trim()) return null;
    const m = new Map<string, string[]>();
    for (const t of found) {
      const c = help?.[t]?.category ?? "";
      m.set(c, [...(m.get(c) ?? []), t]);
    }
    return [...m.entries()].sort((a, b) => CATEGORIES.indexOf(a[0]) - CATEGORIES.indexOf(b[0]));
  }, [found, query, help]);

  return (
    <aside
      className="st-help"
      role="complementary"
      aria-label={tr("studio:nodeHelp.nodeHelp")}
      data-testid="studio-help"
      tabIndex={-1}
      ref={(el) => {
        // (the panel has the keyboard when it opens, so Escape closes it: UX review L2)
        if (el && !el.contains(document.activeElement)) el.focus({ preventScroll: true });
      }}
      onKeyDown={(e) => e.key === "Escape" && (e.stopPropagation(), cur && !open ? setCur("") : onClose())}>
      <div className="st-help-head">
        {cur ? (
          <button type="button" className="btn small" onClick={() => setCur("")} aria-label={tr("studio:nodeHelp.backToAllNodes")}>
            {tr("studio:nodeHelp.allNodes")}
          </button>
        ) : (
          <strong>{tr("studio:nodeHelp.nodeHelp")}</strong>
        )}
        <span className="st-grow" />
        <button type="button" className="btn small" onClick={onClose} aria-label={tr("studio:nodeHelp.closeNodeHelp")} title={tr("studio:nodeHelp.closeEscape")}>
          ✕
        </button>
      </div>
      {failed ? (
        <p className="st-bad-text st-help-pad">{tr("studio:nodeHelp.theHelpCouldntBeLoaded")}</p>
      ) : !help ? (
        <p className="st-help-pad st-muted" role="status">
          <span className="spinner" /> {tr("studio:nodeHelp.loadingTheHelp")}
        </p>
      ) : h ? (
        <article className="st-help-body" data-testid="studio-help-entry">
          <h3>{h.title}</h3>
          <p className="st-muted">{categoryLabel(h.category)}</p>
          <p>{h.what}</p>
          {h.more && <p>{h.more}</p>}
          {h.needs && <p className="st-help-note">{h.needs}</p>}
          {h.pins.length > 0 && (
            <>
              <h4>{tr("studio:nodeHelp.pins")}</h4>
              <ul className="st-help-pins">
                {h.pins.map((p) => {
                  const l = pinLabel(cur, p.id, p.dir);
                  return (
                    <li key={`${p.dir}${p.id}`}>
                      <span className="st-help-dot" style={{ background: l.color }} aria-hidden />
                      <strong>{l.label}</strong> <span className="st-muted">({p.dir === "in" ? "in" : "out"}, {l.kind})</span>
                      <div>{p.help}</div>
                    </li>
                  );
                })}
              </ul>
            </>
          )}
          {h.settings.length > 0 && (
            <>
              <h4>{tr("studio:nodeHelp.settings")}</h4>
              <ul className="st-help-pins">
                {h.settings.map((s) => (
                  <li key={s.id}>
                    <strong>{nodeDef(cur)?.params.find((p) => p.id === s.id)?.label ?? s.id}</strong>
                    <div>{s.help}</div>
                  </li>
                ))}
              </ul>
            </>
          )}
          {addTip(cur) && <p className="st-help-note">{addTip(cur)}</p>}
          {h.cost && (
            <p className="st-help-note cost">
              <strong>{tr("studio:nodeHelp.cost")} </strong>
              {h.cost}
            </p>
          )}
          {h.risk && (
            <p className="st-help-note risk">
              <strong>{tr("studio:nodeHelp.takeCare")} </strong>
              {h.risk}
            </p>
          )}
          {h.example && (
            <>
              <h4>{tr("studio:nodeHelp.example")}</h4>
              <p>{h.example.caption}</p>
              <p className="st-muted">{h.example.nodes.map((n) => nodeDef(n.type)?.title ?? n.type).join(" → ")}</p>
            </>
          )}
          <div className="row st-help-actions">
            <button
              type="button"
              className="btn"
              disabled={!canvas}
              onClick={() => {
                canvas?.addAtCenter(cur);
                toast(tr("studio:nodeHelp.addedName", { name: h.title }));
              }}
            >
              {tr("studio:nodeHelp.addThisNode")}
            </button>
            {h.example && (
              <button
                type="button"
                className="btn"
                disabled={!canvas}
                data-testid="studio-help-example"
                onClick={() => {
                  const sn = exampleSnippet(cur, h);
                  if (sn) canvas?.snippetAtCenter(sn);
                }}
              >
                {tr("studio:nodeHelp.addTheExample")}
              </button>
            )}
          </div>
          {h.related.length > 0 && (
            <>
              <h4>{tr("studio:nodeHelp.seeAlso")}</h4>
              <p className="st-help-related">
                {h.related.map((r) => (
                  <button key={r} type="button" className="btn small" onClick={() => setCur(r)}>
                    {help[r]?.title ?? r}
                  </button>
                ))}
              </p>
            </>
          )}
        </article>
      ) : (
        <>
          <input
            ref={search}
            className="st-palette-search"
            type="search"
            placeholder={tr("studio:nodeHelp.searchTheNodes")}
            aria-label={tr("studio:nodeHelp.searchTheNodes")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown" || e.key === "ArrowUp") {
                e.preventDefault();
                if (found.length) setHi((k) => (k + (e.key === "ArrowDown" ? 1 : found.length - 1)) % found.length);
              } else if (e.key === "Enter" && found[hi]) {
                e.preventDefault();
                setCur(found[hi]);
              }
            }}
          />
          <p className="st-help-pad st-muted st-help-quick">
            {tr("studio:nodeHelp.quickAddHoldAKey")}{" "}{quickAddList().map((q) => `${q.key} ${q.title}`).join(" · ")}.
          </p>
          <div className="st-help-list" ref={list} role="listbox" aria-label={tr("studio:nodeHelp.nodes")}>
            {found.length === 0 && <div className="st-palette-none">{tr("studio:nodeHelp.noNodeMatches")}</div>}
            {(byCat ?? [["", found] as [string, string[]]]).map(([c, ts]) => (
              <div key={c || "found"}>
                {c && <div className="st-palette-cat">{categoryLabel(c)}</div>}
                {ts.map((t) => {
                  const k = found.indexOf(t);
                  return (
                    <button key={t} type="button" role="option" aria-selected={k === hi} className={`st-palette-item${k === hi ? " cur" : ""}`} onMouseEnter={() => setHi(k)} onClick={() => setCur(t)}>
                      <span className="st-palette-title">
                        {help[t].title}
                        {!byCat && <span className="st-muted"> · {categoryLabel(help[t].category)}</span>}
                      </span>
                      <span className="st-palette-help">{help[t].what}</span>
                    </button>
                  );
                })}
              </div>
            ))}
          </div>
        </>
      )}
    </aside>
  );
}
