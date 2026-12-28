// The Hints layer's side panel, the same in the Nav fixer and the Map editor: what kind a click
// places, the picked hint's settings, Import from a waypoint file (shown before it's kept),
// and Save. The page's own view does the clicking (useHints().click).

import { useRef, useState } from "react";
import { BusyButton, Info, Sheet, useConfirm, useToast } from "../../../ui";
import { canEdit, importWaypoints, isDirty, kindInfo, KINDS, PLOT_SIZE, useHints, type Hint, type Imported } from "./hints";
import { DocsLink } from "../../DocsLink";
import "./hints.css";
import type { Vec3 } from "../viewer/coords";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

const LIKE_WAYPOINTS = () => tx("likeWaypoints");

/** `onJumps`: the Nav Fixer's: adds an import's suggested jump links (the points each was tried from) */
export function HintsPanel({ map, where, onJumps }: { map: string; where: "navfix" | "editor"; onJumps?: (picks: [Vec3, Vec3][]) => void }) {
  const s = useHints();
  const toast = useToast();
  const confirm = useConfirm();
  const fileBox = useRef<HTMLInputElement>(null);
  const [importing, setImporting] = useState(false);
  const [got, setGot] = useState<Imported | null>(null);
  const dirty = isDirty(s);
  const picked = s.sel != null ? s.hints[s.sel] : null;
  const info = kindInfo(s.kind);
  const counts = KINDS().map((k) => [k, s.hints.filter((h) => h.kind === k.kind).length] as const).filter(([, n]) => n > 0);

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
    if (replace && s.hints.length && !(await confirm(tx("replaceHintsImportedOnes", { count: s.hints.length, count2: got.hints.length }), { ok: tx("replace"), danger: true }))) return;
    s.take(got.hints, replace);
    toast(tx("addedHintsWaypointsCheck", { count: got.hints.length }));
    setGot(null);
  };

  return (
    <section className="tools-panel hints-panel" data-where={where}>
      <h3>
        {tx("mapHints")} <Info text={LIKE_WAYPOINTS()} />
        <DocsLink to="map-hints" what={tx("mapHints")} />
      </h3>
      <p className="small-note">{tx("likeWaypointsTopNav")}</p>
      {s.error && (
        <div className="hints-row" role="alert">
          <p className="small-note hints-error">{s.error}</p>
          {s.failed && (
            <button type="button" className="btn small" onClick={() => void s.load(map, true)}>
              {tr("common:retry")}
            </button>
          )}
        </div>
      )}
      <div className="hints-kinds" role="group" aria-label={tx("hintPlace")}>
        {KINDS().map((k) => (
          <button key={k.kind} type="button" aria-pressed={s.kind === k.kind} title={k.help} onClick={() => s.set({ kind: k.kind, route: [], armed: null })}>
            <span className="hints-dot" style={{ background: k.color }} aria-hidden="true" />
            {k.label}
          </button>
        ))}
      </div>
      <p className="small-note hints-help">{info.help}</p>
      {s.route.length > 0 && (
        <div className="hints-row">
          <span className="small-note"><Trans t={tx} k="routePoint" vars={{ count: s.route.length }} /></span>
          <button type="button" className="btn small primary" disabled={s.route.length < 2} onClick={s.finishRoute} title={tx("enter")}>
            {tx("finishRoute")}
          </button>
          <button type="button" className="btn small" onClick={() => s.set({ route: [] })}>
            {tx("cancel")}
          </button>
        </div>
      )}
      {picked && s.sel != null && <Picked i={s.sel} h={picked} />}
      <div className="hints-row hints-counts" aria-label={tx("hintsMap")}>
        {counts.length ? counts.map(([k, n]) => (
          <span key={k.kind} className="hints-count" title={k.help}>
            <span className="hints-dot" style={{ background: k.color }} aria-hidden="true" />
            {tx(`hintCount.${k.kind}`, { count: n })}
          </span>
        )) : <span className="small-note">{tx("noHintsMapYet")}</span>}
      </div>
      <div className="hints-row">
        <BusyButton busy={importing} label={tx("importWaypoints")} busyLabel={tx("reading")} className="btn small" title={tx("yapbGraphPodbotSypb")} onClick={() => fileBox.current?.click()} disabled={!canEdit(s)} />
        <input ref={fileBox} type="file" hidden accept=".graph,.pwf,.ewp,.wpt" aria-label={tx("waypointFile")} onChange={(e) => void pick(e.target.files?.[0]).then(() => (e.target.value = ""))} />
        <button type="button" className="btn small" disabled={!s.past.length || !!s.busy} onClick={s.undo} title={tx("undoLastHintChange")}>
          {tx("undo")}
        </button>
        <button type="button" className="btn small" disabled={!s.future.length || !!s.busy} onClick={s.redo}>
          {tx("redo")}
        </button>
        <span className="push" />
        <BusyButton busy={s.busy === tx("saving")} label={tx("saveHints")} busyLabel={tx("saving")} className="btn small primary" disabled={!dirty || !canEdit(s)} onClick={() => void save()} title={s.file ?? undefined} />
      </div>
      {s.file && <p className="small-note muted hints-file">{dirty ? `${tx("notSavedYet")} · ` : ""}{s.file}</p>}
      {got && <ImportSheet got={got} have={s.hints.length} onKeep={(r) => void keep(r)} onClose={() => setGot(null)} onJumps={onJumps && ((p) => (onJumps(p), setGot({ ...got, jumps: undefined })))} />}
    </section>
  );
}

function Picked({ i, h }: { i: number; h: Hint }) {
  const s = useHints();
  const info = kindInfo(h.kind);
  const num = (v: string) => (v.trim() === "" || !Number.isFinite(Number(v)) ? undefined : Number(v));
  const p = h.pts[0];
  return (
    <div className="hints-picked" aria-label={tx("pickedHint")}>
      <div className="hints-row">
        <strong>
          <span className="hints-dot" style={{ background: info.color }} aria-hidden="true" />
          {info.label}
        </strong>
        <span className="mono small-note">
          {Math.round(p[0])} {Math.round(p[1])} {Math.round(p[2])}
          {h.kind === "route" ? ` · ${tx("points", { count: h.pts.length })}` : ""}
        </span>
      </div>
      <div className="hints-fields">
        {info.sized && (
          <label>
            {tx("size")}
            <input type="number" min={8} max={4096} step={8} value={h.r ?? ""} placeholder={String(info.r)} onChange={(e) => s.update(i, { r: num(e.target.value) })} />
          </label>
        )}
        {h.kind === "base" &&
          (["w", "l"] as const).map((k) => (
            <label key={k} title={tx("basePlotSize")}>
              {tx(k === "w" ? "basePlotWidth" : "basePlotLength")}
              <input type="number" min={128} max={512} step={16} value={h[k] ?? ""} placeholder={h.w != null || h.l != null ? String(PLOT_SIZE) : tx("basePlotNone")} onChange={(e) => s.update(i, { [k]: num(e.target.value) })} />
            </label>
          ))}
        {info.faces && (
          <label title={h.kind === "base" ? tx("baseDoorFacesHelp") : undefined}>
            {h.kind === "base" ? tx("baseDoorFaces") : tx("facing")}
            <input type="number" min={0} max={359} step={h.kind === "base" ? 90 : 15} value={h.yaw ?? ""} placeholder={tx("hintFacingAny")} onChange={(e) => s.update(i, { yaw: num(e.target.value) })} />
          </label>
        )}
        {h.kind !== "use" && h.kind !== "jump" && h.kind !== "duck" && h.kind !== "avoid" && h.kind !== "base" ? (
          <label>
            {tx("team")}
            <select value={h.team ?? ""} onChange={(e) => s.update(i, { team: (e.target.value || undefined) as Hint["team"] })}>
              <option value="">{tx("both")}</option>
              <option value="t">{tx("t")}</option>
              <option value="ct">{tx("ct")}</option>
            </select>
          </label>
        ) : null}
        {h.kind === "use" && (
          <label title={tx("leaveEmptyButtonNearest")}>
            {tx("button")}
            <input value={h.ent ?? ""} placeholder={tx("hintButtonNearest")} maxLength={64} spellCheck={false} onChange={(e) => s.update(i, { ent: e.target.value.replace(/[^A-Za-z0-9*_.-]/g, "") || undefined })} />
          </label>
        )}
        <label className="hints-note-field">
          {tx("note")}
          <input value={h.note ?? ""} maxLength={120} placeholder={tx("peopleBotsSkip")} onChange={(e) => s.update(i, { note: e.target.value || undefined })} />
        </label>
      </div>
      <div className="hints-row">
        <button type="button" className="btn small" aria-pressed={s.armed === "move"} onClick={() => s.set({ armed: s.armed === "move" ? null : "move" })} title={tx("thenClickWhereGoes")}>
          {s.armed === "move" ? tx("clickGoes") : tx("move")}
        </button>
        {info.faces && (
          <button type="button" className="btn small" aria-pressed={s.armed === "face"} onClick={() => s.set({ armed: s.armed === "face" ? null : "face" })} title={tx("clickLooks")}>
            {s.armed === "face" ? tx("clickFaces") : tx("faceSpot")}
          </button>
        )}
        <span className="push" />
        <button type="button" className="btn small danger" onClick={() => s.remove(i)} title={tx("deleteDel")}>
          {tx("delete")}
        </button>
      </div>
    </div>
  );
}

function ImportSheet({ got, have, onKeep, onClose, onJumps }: { got: Imported; have: number; onKeep: (replace: boolean) => void; onClose: () => void; onJumps?: (picks: [Vec3, Vec3][]) => void }) {
  const j = got.jumps;
  return (
    <Sheet label={tx("importWaypointsAlt")} onClose={onClose}>
      <div className="hints-import">
        <h3>{tx("waypointsHints")}</h3>
        <p className="small-note">
          <Trans t={tx} k="versionWaypoints" vars={{ format: got.format, version: got.version, map: got.map ? tx("for", { map: got.map }) : "", author: got.author ? tx("byAlt", { author: got.author }) : "", count: got.nodes }} />
        </p>
        {got.hints.length ? (
          <ul className="hints-import-list">
            {got.counts.map(([k, n]) => {
              const info = kindInfo(k as Hint["kind"]);
              return (
                <li key={k}>
                  <span className="hints-dot" style={{ background: info.color }} aria-hidden="true" />
                  {tx(`hintCount.${k}`, { count: n })}
                </li>
              );
            })}
          </ul>
        ) : (
          <p>{tx("nothingTurnsHintNo")}</p>
        )}
        <details>
          <summary>{tx("leftOut")}</summary>
          <ul className="small-note">
            {got.skipped.map((t) => (
              <li key={t}>{t}</li>
            ))}
          </ul>
        </details>
        {j && j.tried > 0 && (
          <div className="hints-jumps" data-testid="import-jumps">
            <h4>{tx("jumpMarksTitle")}</h4>
            <p className="small-note">
              {j.noNav ? tx("jumpMarksNoNav") : tx("jumpMarksLand", { count: j.links.length, tried: j.tried })}
            </p>
            {j.links.length > 0 && (
              onJumps ? (
                <button type="button" className="btn" onClick={() => onJumps(j.links.map((l) => l.pick))}>{tx("addJumpLinks", { count: j.links.length })}</button>
              ) : (
                <p className="small-note muted">{tx("jumpMarksInNavFixer")}</p>
              )
            )}
          </div>
        )}
        <p className="small-note">{tx("theyreAddedMapsHints")}</p>
        <div className="hints-row">
          <button type="button" className="btn" onClick={onClose}>
            {tx("cancel")}
          </button>
          <span className="push" />
          {have > 0 && (
            <button type="button" className="btn" disabled={!got.hints.length} onClick={() => onKeep(true)}>
              <Trans t={tx} k="replaceHints" vars={{ count: have }} />
            </button>
          )}
          <button type="button" className="btn primary" disabled={!got.hints.length} onClick={() => onKeep(false)} autoFocus>
            <Trans t={tx} k="addHints" vars={{ count: got.hints.length }} />
          </button>
        </div>
      </div>
    </Sheet>
  );
}
