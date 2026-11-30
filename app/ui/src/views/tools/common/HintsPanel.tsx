// The Hints layer's side panel, the same in the Nav fixer and the Map editor: what kind a click
// places, the picked hint's settings, Import from a waypoint file (shown before it's kept),
// and Save. The page's own view does the clicking (useHints().click).

import { useRef, useState } from "react";
import { BusyButton, Info, Sheet, useConfirm, useToast } from "../../../ui";
import { importWaypoints, isDirty, kindInfo, KINDS, useHints, type Hint, type Imported } from "./hints";
import "./hints.css";

const LIKE_WAYPOINTS =
  "Like waypoints, but only hints: the nav still decides where bots can walk, and these only tell them more (good spots, buttons, jumps, places to stay away from). One file for the map (next to its nav), used by the Nav fixer and the Map editor. No hints: bots play as they always have.";

export function HintsPanel({ map, where }: { map: string; where: "navfix" | "editor" }) {
  const s = useHints();
  const toast = useToast();
  const confirm = useConfirm();
  const fileBox = useRef<HTMLInputElement>(null);
  const [importing, setImporting] = useState(false);
  const [got, setGot] = useState<Imported | null>(null);
  const dirty = isDirty(s);
  const picked = s.sel != null ? s.hints[s.sel] : null;
  const info = kindInfo(s.kind);
  const counts = KINDS.map((k) => [k, s.hints.filter((h) => h.kind === k.kind).length] as const).filter(([, n]) => n > 0);

  const pick = async (f: File | undefined) => {
    if (!f) return;
    setImporting(true);
    try {
      setGot(await importWaypoints(map, f));
    } catch (e) {
      toast(e instanceof Error ? e.message : String(e), true);
    } finally {
      setImporting(false);
    }
  };
  const save = async () => {
    try {
      toast(await s.save());
    } catch (e) {
      toast(e instanceof Error ? e.message : String(e), true);
    }
  };
  const keep = async (replace: boolean) => {
    if (!got) return;
    if (replace && s.hints.length && !(await confirm(`Replace the ${s.hints.length} hints here with the ${got.hints.length} imported ones?`, { ok: "Replace", danger: true }))) return;
    s.take(got.hints, replace);
    toast(`Added ${got.hints.length} hints from the waypoints. Check them on the map, then Save hints.`);
    setGot(null);
  };

  return (
    <section className="tools-panel hints-panel" data-where={where}>
      <h3>
        Map hints <Info text={LIKE_WAYPOINTS} />
      </h3>
      <p className="small-note">Like waypoints, on top of the nav: click the map to place the kind picked below. Click a hint to pick it.</p>
      {s.error && <p className="small-note hints-error">{s.error}</p>}
      <div className="hints-kinds" role="group" aria-label="Hint to place">
        {KINDS.map((k) => (
          <button key={k.kind} type="button" aria-pressed={s.kind === k.kind} title={k.help} onClick={() => s.set({ kind: k.kind, route: [], armed: null })}>
            <span className="hints-dot" style={{ background: k.color }} aria-hidden="true" />
            {k.label}
          </button>
        ))}
      </div>
      <p className="small-note hints-help">{info.help}</p>
      {s.route.length > 0 && (
        <div className="hints-row">
          <span className="small-note">Route: {s.route.length} point{s.route.length === 1 ? "" : "s"}</span>
          <button type="button" className="btn small primary" disabled={s.route.length < 2} onClick={s.finishRoute} title="Enter">
            Finish route
          </button>
          <button type="button" className="btn small" onClick={() => s.set({ route: [] })}>
            Cancel
          </button>
        </div>
      )}
      {picked && s.sel != null && <Picked i={s.sel} h={picked} />}
      <div className="hints-row hints-counts" aria-label="Hints on this map">
        {counts.length ? counts.map(([k, n]) => (
          <span key={k.kind} className="hints-count" title={k.help}>
            <span className="hints-dot" style={{ background: k.color }} aria-hidden="true" />
            {n} {k.label.toLowerCase()}
            {n === 1 ? "" : "s"}
          </span>
        )) : <span className="small-note">No hints on this map yet.</span>}
      </div>
      <div className="hints-row">
        <BusyButton busy={importing} label="Import waypoints…" busyLabel="Reading…" className="btn small" title="YaPB .graph, PODBot / SyPB .pwf, E-Bot .ewp: their camp, sniper, button, jump and crouch marks become hints (never a nav)" onClick={() => fileBox.current?.click()} disabled={!!s.busy} />
        <input ref={fileBox} type="file" hidden accept=".graph,.pwf,.ewp,.wpt" aria-label="Waypoint file" onChange={(e) => void pick(e.target.files?.[0]).then(() => (e.target.value = ""))} />
        <button type="button" className="btn small" disabled={!s.past.length || !!s.busy} onClick={s.undo} title="Undo the last hint change">
          Undo
        </button>
        <button type="button" className="btn small" disabled={!s.future.length || !!s.busy} onClick={s.redo}>
          Redo
        </button>
        <span className="push" />
        <BusyButton busy={s.busy === "Saving…"} label="Save hints" busyLabel="Saving…" className="btn small primary" disabled={!dirty || !!s.busy} onClick={() => void save()} title={s.file ?? undefined} />
      </div>
      {s.file && <p className="small-note muted hints-file">{dirty ? "Not saved yet · " : ""}{s.file}</p>}
      {got && <ImportSheet got={got} have={s.hints.length} onKeep={(r) => void keep(r)} onClose={() => setGot(null)} />}
    </section>
  );
}

function Picked({ i, h }: { i: number; h: Hint }) {
  const s = useHints();
  const info = kindInfo(h.kind);
  const num = (v: string) => (v.trim() === "" || !Number.isFinite(Number(v)) ? undefined : Number(v));
  const p = h.pts[0];
  return (
    <div className="hints-picked" aria-label="Picked hint">
      <div className="hints-row">
        <strong>
          <span className="hints-dot" style={{ background: info.color }} aria-hidden="true" />
          {info.label}
        </strong>
        <span className="mono small-note">
          {Math.round(p[0])} {Math.round(p[1])} {Math.round(p[2])}
          {h.kind === "route" ? ` · ${h.pts.length} points` : ""}
        </span>
      </div>
      <div className="hints-fields">
        {info.sized && (
          <label>
            Size
            <input type="number" min={8} max={4096} step={8} value={h.r ?? ""} placeholder={String(info.r)} onChange={(e) => s.update(i, { r: num(e.target.value) })} />
          </label>
        )}
        {info.faces && (
          <label>
            Facing
            <input type="number" min={0} max={359} step={15} value={h.yaw ?? ""} placeholder="any" onChange={(e) => s.update(i, { yaw: num(e.target.value) })} />
          </label>
        )}
        {h.kind !== "use" && h.kind !== "jump" && h.kind !== "duck" && h.kind !== "avoid" ? (
          <label>
            Team
            <select value={h.team ?? ""} onChange={(e) => s.update(i, { team: (e.target.value || undefined) as Hint["team"] })}>
              <option value="">Both</option>
              <option value="t">T only</option>
              <option value="ct">CT only</option>
            </select>
          </label>
        ) : null}
        {h.kind === "use" && (
          <label title="Leave empty for the button nearest the mark, or name it (its model like *12, or its name)">
            Button
            <input value={h.ent ?? ""} placeholder="nearest" maxLength={64} spellCheck={false} onChange={(e) => s.update(i, { ent: e.target.value.replace(/[^A-Za-z0-9*_.-]/g, "") || undefined })} />
          </label>
        )}
        <label className="hints-note-field">
          Note
          <input value={h.note ?? ""} maxLength={120} placeholder="for people (bots skip it)" onChange={(e) => s.update(i, { note: e.target.value || undefined })} />
        </label>
      </div>
      <div className="hints-row">
        <button type="button" className="btn small" aria-pressed={s.armed === "move"} onClick={() => s.set({ armed: s.armed === "move" ? null : "move" })} title="Then click where it goes">
          {s.armed === "move" ? "Click where it goes…" : "Move"}
        </button>
        {info.faces && (
          <button type="button" className="btn small" aria-pressed={s.armed === "face"} onClick={() => s.set({ armed: s.armed === "face" ? null : "face" })} title="Then click what it looks at">
            {s.armed === "face" ? "Click what it faces…" : "Face a spot"}
          </button>
        )}
        <span className="push" />
        <button type="button" className="btn small danger" onClick={() => s.remove(i)} title="Delete (Del)">
          Delete
        </button>
      </div>
    </div>
  );
}

function ImportSheet({ got, have, onKeep, onClose }: { got: Imported; have: number; onKeep: (replace: boolean) => void; onClose: () => void }) {
  return (
    <Sheet label="Import waypoints" onClose={onClose}>
      <div className="hints-import">
        <h3>Waypoints to hints</h3>
        <p className="small-note">
          {got.format} (version {got.version}){got.map ? ` for ${got.map}` : ""}
          {got.author ? `, by ${got.author}` : ""}: {got.nodes} waypoints.
        </p>
        {got.hints.length ? (
          <ul className="hints-import-list">
            {got.counts.map(([k, n]) => {
              const info = kindInfo(k as Hint["kind"]);
              return (
                <li key={k}>
                  <span className="hints-dot" style={{ background: info.color }} aria-hidden="true" />
                  <strong>{n}</strong> {info.label.toLowerCase()}
                  {n === 1 ? "" : "s"}
                </li>
              );
            })}
          </ul>
        ) : (
          <p>Nothing in it turns into a hint (no camp, sniper, button, jump or crouch marks).</p>
        )}
        <details>
          <summary>Left out</summary>
          <ul className="small-note">
            {got.skipped.map((t) => (
              <li key={t}>{t}</li>
            ))}
          </ul>
        </details>
        <p className="small-note">They're added to the map's hints here, not saved yet: look them over on the map, then Save hints.</p>
        <div className="hints-row">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <span className="push" />
          {have > 0 && (
            <button type="button" className="btn" disabled={!got.hints.length} onClick={() => onKeep(true)}>
              Replace {have} hints
            </button>
          )}
          <button type="button" className="btn primary" disabled={!got.hints.length} onClick={() => onKeep(false)} autoFocus>
            Add {got.hints.length} hints
          </button>
        </div>
      </div>
    </Sheet>
  );
}
