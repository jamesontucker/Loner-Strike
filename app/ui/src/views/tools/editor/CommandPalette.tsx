// P5: the command palette (Ctrl+K / Ctrl+Shift+P: every command, with its key, plus the
// map's entities by name), the keys cheat sheet (?) and the key editor (Hammer-style and
// TrenchBroom-style key sets, or your own). 2.0: ⌘K is the app's Jump to everywhere else; here
// the editor's commands stay first, and the app's pages come after under "Go to", only once a
// page's name is being typed (HubNav.tsx pagesNamed).

import { useEffect, useMemo, useRef, useState } from "react";
import { useTools } from "../../../stores/tools";
import { afterSheetBack, Sheet, useConfirm } from "../../../ui";
import { openPage, type PageDef } from "../../../hubs";
import { jumpLabel, pageNote, pagesNamed } from "../../../HubNav";
import { commands, frame, menuName, selectIds, type Command, type Menu } from "./commands";
import { setLayout } from "./panes";
import { useP5 } from "./p5store";
import { NAV_HELP, NAV_PRESETS, useNav } from "./navigation";
import { clashes, keyName, keysOf, norm, PRESETS, showKey, useKeySet, type PresetId } from "./Shortcuts";
import { keyOf, originOf, useEditor } from "./store";
import { tr } from "../../../i18n";

const MENUS: Menu[] = ["File", "Edit", "Brush", "View", "Select", "Tools", "Map", "Help"];

type Item = { kind: "cmd"; c: Command } | { kind: "ent"; id: number; label: string; note: string } | { kind: "page"; p: PageDef };

function words(q: string) {
  return q.toLowerCase().split(/\s+/).filter(Boolean);
}

export function CommandPalette({ onClose }: { onClose: () => void }) {
  const [q, setQ] = useState("");
  const [at, setAt] = useState(0);
  const list = useRef<HTMLUListElement>(null);
  const all = useMemo(() => commands(), []);
  const doc = useEditor((s) => s.doc);
  const items: Item[] = useMemo(() => {
    const w = words(q);
    const cmds = all.filter((c) => {
      const text = `${c.label} ${c.hint ?? ""} ${menuName(c.menu)}`.toLowerCase();
      return w.every((x) => text.includes(x));
    });
    // commands whose label starts with what's typed come first
    cmds.sort((a, b) => Number(!a.label.toLowerCase().startsWith(q.toLowerCase())) - Number(!b.label.toLowerCase().startsWith(q.toLowerCase())));
    const out: Item[] = cmds.map((c) => ({ kind: "cmd", c }));
    if (w.length && q.trim().length >= 2 && doc) {
      const ents = doc.entities
        .filter((e) => {
          const text = `${e.classname} ${keyOf(e.keys, "targetname") ?? ""} ${e.id}`.toLowerCase();
          return w.every((x) => text.includes(x));
        })
        .slice(0, 8)
        .map((e): Item => ({ kind: "ent", id: e.id, label: keyOf(e.keys, "targetname") ? tr("editor:iOPanel.entityNamed", { classname: e.classname, name: keyOf(e.keys, "targetname") }) : e.classname, note: tr("editor:commandPalette.entityNumber", { id: e.id }) }));
      out.push(...ents);
    }
    // the app's pages last ("Go to"), and only for a page's name
    out.push(...pagesNamed(q).map((p): Item => ({ kind: "page", p })));
    return out;
  }, [q, all, doc]);
  useEffect(() => setAt(0), [q]);
  useEffect(() => {
    list.current?.querySelector<HTMLElement>(`[data-i="${at}"]`)?.scrollIntoView({ block: "nearest" });
  }, [at]);

  const ask = useConfirm();
  const go = (it: Item | undefined) => {
    if (!it) return;
    if (it.kind === "page") {
      onClose();
      void afterSheetBack().then(() => openPage(it.p.key, ask));
    } else if (it.kind === "cmd") {
      if (it.c.when && !it.c.when()) return;
      onClose();
      void it.c.run();
    } else {
      onClose();
      selectIds({ brushes: [], entities: [it.id] });
      const e = useEditor.getState().doc?.entities.find((x) => x.id === it.id);
      const o = e && originOf(e.keys);
      if (o) useTools.getState().look(o, 64);
      else frame(false);
    }
  };

  return (
    <Sheet label={tr("editor:commandPalette.findACommand")} onClose={onClose} className="sheet ed-palette">
      <input
        className="ed-palette-input"
        autoFocus
        type="search"
        placeholder={tr("editor:commandPalette.typeACommand")}
        value={q}
        aria-label={tr("editor:commandPalette.findACommand")}
        onChange={(e) => setQ(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            setAt((i) => Math.min(items.length - 1, i + 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            setAt((i) => Math.max(0, i - 1));
          } else if (e.key === "Enter") {
            e.preventDefault();
            go(items[at]);
          }
        }}
      />
      <ul className="ed-palette-list" ref={list} role="listbox" aria-label={tr("editor:commandPalette.commands")}>
        {items.length === 0 && <li className="muted ed-palette-empty">{tr("editor:commandPalette.nothingMatches", { search: q })}</li>}
        {items.map((it, i) => {
          if (it.kind === "page") {
            return [
              items[i - 1]?.kind !== "page" && <li key="go-to" className="ed-palette-head" role="presentation">{tr("nav:jump.goTo")}</li>,
              <li key={`p:${it.p.key}`} data-i={i} role="option" aria-selected={i === at}>
                <button type="button" className={i === at ? "on" : undefined} onPointerMove={() => setAt(i)} onClick={() => go(it)}>
                  <span className="ed-palette-label">
                    {jumpLabel(it.p)}
                    <span className="muted small-note"> · {it.p.desc()}</span>
                  </span>
                  <span className="ed-palette-side">
                    <span className="muted small-note">{pageNote(it.p)}</span>
                  </span>
                </button>
              </li>,
            ];
          }
          const off = it.kind === "cmd" && it.c.when ? !it.c.when() : false;
          const k = it.kind === "cmd" ? keysOf(it.c.id)[0] : undefined;
          return (
            <li key={it.kind === "cmd" ? it.c.id : `e${it.id}`} data-i={i} role="option" aria-selected={i === at} aria-disabled={off}>
              <button type="button" className={i === at ? "on" : undefined} disabled={off} onPointerMove={() => setAt(i)} onClick={() => go(it)}>
                <span className="ed-palette-label">
                  {it.kind === "cmd" ? it.c.label : it.label}
                  <span className="muted small-note"> {it.kind === "cmd" ? (it.c.hint ? `· ${it.c.hint}` : "") : `· ${it.note}`}</span>
                </span>
                <span className="ed-palette-side">
                  <span className="muted small-note">{it.kind === "cmd" ? menuName(it.c.menu) : tr("editor:commandPalette.go")}</span>
                  {k && <kbd>{showKey(k)}</kbd>}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
      <p className="small-note muted">{tr("editor:commandPalette.toChooseEnterToRun")}</p>
    </Sheet>
  );
}

/** Keys the old handler does that aren't commands (they can't be changed). */
const FIXED = (): [string, string][] => [
  [tr("editor:cheatSheet.fixed.arrowsPageUpDown"), tr("editor:cheatSheet.fixed.nudgeWhatsPickedOne")],
  [tr("editor:cheatSheet.fixed.altHold"), tr("editor:cheatSheet.fixed.ignoreTheGridWhile")],
  [tr("editor:cheatSheet.fixed.esc"), tr("editor:cheatSheet.fixed.clearWhatsPicked")],
  [tr("editor:cheatSheet.fixed.cameraMarkKeys"), tr("editor:cheatSheet.fixed.goToKeep")],
  [tr("editor:cheatSheet.fixed.tabEnter"), tr("editor:cheatSheet.fixed.clipToolWhichSide")],
  [tr("editor:cheatSheet.fixed.shiftDragTheGizmo"), tr("editor:cheatSheet.fixed.dragCopiesLeave")],
  [tr("editor:cheatSheet.fixed.doubleClickAPanes"), tr("editor:cheatSheet.fixed.maximizeItPut")],
  // P4: box select, prefabs and components
  [tr("editor:cheatSheet.fixed.dragOnEmptySpace"), tr("editor:cheatSheet.fixed.boxSelectFlatViews")],
  [tr("editor:cheatSheet.fixed.shiftCtrlBox"), tr("editor:cheatSheet.fixed.addToTakeAway")],
  [tr("editor:cheatSheet.fixed.escWhileBoxing"), tr("editor:cheatSheet.fixed.cancelTheBox")],
  [tr("editor:cheatSheet.fixed.textureToolBox"), tr("editor:cheatSheet.fixed.pickFaces")],
  [tr("editor:cheatSheet.fixed.dragAContent"), tr("editor:cheatSheet.fixed.placeAModelSprite")],
  [tr("editor:cheatSheet.fixed.shiftClickPlace"), tr("editor:cheatSheet.fixed.keepPlacingEscStops")],
  [tr("editor:cheatSheet.fixed.vertexTool"), tr("editor:cheatSheet.fixed.dragCornersYellowEdges")],
];

export function CheatSheet({ onClose }: { onClose: () => void }) {
  const st = useKeySet();
  // ? brings the view's "how to move" hint back too
  useEffect(() => useNav.getState().set({ hintDone: false }), []);
  const nav = useNav((s) => s.preset);
  const all = commands();
  const preset = PRESETS.find((p) => p.id === st.preset);
  return (
    <Sheet label={tr("editor:commandPalette.keys")} onClose={onClose} className="sheet ed-cheats">
      <h2>{tr("editor:commandPalette.keysMapEditor")}</h2>
      <p className="small-note muted">
        {tr("editor:commandPalette.keySet2")}{" "}{preset?.label}
        {Object.keys(st.mine).length ? tr("editor:commandPalette.yourOwnChanges") : ""}.{" "}
        <button type="button" className="linklike" onClick={() => useP5Set("keys")}>
          {tr("editor:commandPalette.changeKeys2")}
        </button>
      </p>
      <div className="ed-cheats-cols">
        {MENUS.map((m) => {
          const rows = all.filter((c) => c.menu === m && keysOf(c.id).length);
          if (!rows.length) return null;
          return (
            <section key={m}>
              <h3>{menuName(m)}</h3>
              <dl>
                {rows.map((c) => (
                  <div key={c.id}>
                    <dt>
                      {keysOf(c.id).map((k, i) => (
                        <span key={k}>
                          {i > 0 && <span className="muted"> {tr("editor:commandPalette.or")} </span>}
                          <kbd>{showKey(k)}</kbd>
                        </span>
                      ))}
                    </dt>
                    <dd>{c.label}</dd>
                  </div>
                ))}
              </dl>
            </section>
          );
        })}
        <section>
          <h3>{tr("editor:commandPalette.cameraMovesLike")}{" "}{NAV_PRESETS.find((n) => n.id === nav)?.label}</h3>
          <dl>
            {NAV_HELP()[nav].map(([k, what]) => (
              <div key={k}>
                <dt>
                  <kbd>{k}</kbd>
                </dt>
                <dd>{what}</dd>
              </div>
            ))}
          </dl>
        </section>
        <section>
          <h3>{tr("editor:commandPalette.always")}</h3>
          <dl>
            {FIXED().map(([k, what]) => (
              <div key={k}>
                <dt>
                  <kbd>{k}</kbd>
                </dt>
                <dd>{what}</dd>
              </div>
            ))}
          </dl>
        </section>
      </div>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small" onClick={() => window.print()}>
          {tr("editor:commandPalette.print")}
        </button>
        <button type="button" className="btn small primary" onClick={onClose}>
          {tr("editor:commandPalette.done")}
        </button>
      </div>
    </Sheet>
  );
}

const useP5Set = (d: "keys") => useP5.getState().set({ dialog: d });

export function KeyEditor({ onClose }: { onClose: () => void }) {
  const st = useKeySet();
  const [q, setQ] = useState("");
  const [grab, setGrab] = useState<string | null>(null);
  const all = commands();
  const clash = clashes(st);
  const w = words(q);
  const rows = all.filter((c) => w.every((x) => `${c.label} ${menuName(c.menu)} ${keysOf(c.id, st).join(" ")}`.toLowerCase().includes(x)));

  // the next key pressed becomes the command's key
  useEffect(() => {
    if (!grab) return;
    const on = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopImmediatePropagation();
      if (e.key === "Escape") return setGrab(null);
      const k = keyName(e);
      if (!k) return;
      const cur = keysOf(grab, useKeySet.getState());
      if (!cur.map(norm).includes(norm(k))) useKeySet.getState().setMine(grab, [...cur, k]);
      setGrab(null);
    };
    window.addEventListener("keydown", on, true);
    return () => window.removeEventListener("keydown", on, true);
  }, [grab]);

  const pick = (p: PresetId) => {
    st.setPreset(p);
    // Hammer people expect the four views
    if (p === "hammer") setLayout("quad");
  };

  return (
    <Sheet label={tr("editor:commandPalette.changeKeys")} onClose={grab ? undefined : onClose} className="sheet ed-keyedit">
      <h2>{tr("editor:commandPalette.keys")}</h2>
      <div className="row wrap">
        <span className="muted">{tr("editor:commandPalette.start")}</span>
        <div className="seg" role="group" aria-label={tr("editor:commandPalette.keySet")}>
          {PRESETS.map((p) => (
            <button key={p.id} type="button" aria-pressed={st.preset === p.id} title={p.tip} onClick={() => pick(p.id)}>
              {p.label}
            </button>
          ))}
        </div>
        <button type="button" className="btn small" disabled={!Object.keys(st.mine).length} onClick={() => st.reset()} title={tr("editor:commandPalette.forgetYourOwnChanges")}>
          {tr("editor:commandPalette.putBackPresetKeys", { preset: PRESETS.find((p) => p.id === st.preset)?.label ?? "" })}
        </button>
      </div>
      <p className="small-note muted">{PRESETS.find((p) => p.id === st.preset)?.tip}{tr("editor:commandPalette.pickingHammerStyleAlsoSwitches")}</p>
      <input type="search" placeholder={tr("editor:commandPalette.findACommandOrKey")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:commandPalette.findACommandOrKey")} />
      {clash.size > 0 && (
        <p className="small-note ed-keyedit-clash">
          {tr("editor:commandPalette.clash", { count: clash.size, keys: [...clash.keys()].slice(0, 4).map(showKey).join(", ") })}
        </p>
      )}
      <div className="ed-keyedit-list">
        {rows.map((c) => {
          const ks = keysOf(c.id, st);
          return (
            <div key={c.id} className="ed-keyedit-row">
              <span>
                <span className="muted ed-keyedit-menu">{menuName(c.menu)} › </span>
                {c.label}
              </span>
              <span className="ed-keyedit-keys">
                {ks.map((k) => (
                  <span key={k} className={`ed-keychip${clash.has(norm(k)) ? " clash" : ""}`}>
                    <kbd>{showKey(k)}</kbd>
                    <button type="button" aria-label={tr("editor:commandPalette.removeKey", { key: showKey(k) })} title={tr("editor:commandPalette.removeThisKey")} onClick={() => st.setMine(c.id, ks.filter((x) => x !== k))}>
                      ×
                    </button>
                  </span>
                ))}
                <button type="button" className="btn small" aria-pressed={grab === c.id} onClick={() => setGrab(grab === c.id ? null : c.id)}>
                  {grab === c.id ? tr("editor:commandPalette.pressAKeyEscStop") : tr("editor:commandPalette.addKey")}
                </button>
                {st.mine[c.id] && (
                  <button type="button" className="linklike small-note" title={tr("editor:commandPalette.backToTheKeySets")} onClick={() => st.setMine(c.id, null)}>
                    {tr("editor:commandPalette.reset")}
                  </button>
                )}
              </span>
            </div>
          );
        })}
      </div>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small primary" disabled={!!grab} onClick={onClose}>
          {tr("editor:commandPalette.done")}
        </button>
      </div>
    </Sheet>
  );
}
