// The map editor's Timings panel (tools/editor/insights.rs): seconds from each team's spawns to
// each bomb site, the hostages and where the teams first meet, at knife and rifle speed, with the
// T-minus-CT difference per site: the classic CS balance check, as you build. Worked out from the
// map's floors (no compile, no bots), again once edits settle; the routes can be drawn in the
// views. Other modes time their own route (the escape, the end, the builders' area).

import { Fragment, useEffect, useRef, useState } from "react";
import { Info, Switch } from "../../../ui";
import { useTools } from "../../../stores/tools";
import { fmtNumber, serverList, serverText, tr } from "../../../i18n";
import { selectionBounds, useEditor } from "./store";
import { CT_COLOR, getTimings, secs, T_COLOR, useInsights, type SideTimes, type TimingRow, type Timings } from "./insightsApi";
import type { Vec3 } from "../viewer/coords";
import "./insights.css";

const tx = (k: string, v?: Record<string, unknown>) => tr(`insights:${k}`, v as never);

function Times({ t, color, rifle }: { t: SideTimes | null | undefined; color: string; rifle: string | null }) {
  if (!t) return <td className="ins-t none">{tx("cantReach")}</td>;
  return (
    <td className="ins-t" title={tx("timesTitle", { knife: t.knife.toFixed(1), rifle: t.rifle?.toFixed(1) ?? "–", gun: rifle ?? "", slowest: t.slowest.toFixed(1), length: fmtNumber(t.length) })}>
      <span className="ins-knife" style={{ color }}>
        {secs(t.knife)} <span className="ins-tag">{tx("tagKnife")}</span>
      </span>
      {t.rifle != null && (
        <span className="ins-rifle mono">
          {secs(t.rifle)} <span className="ins-tag">{rifle}</span>
        </span>
      )}
    </td>
  );
}

function Diff({ d }: { d: number | undefined }) {
  if (d == null) return <td />;
  const words = Math.abs(d) < 0.5 ? tx("together") : d > 0 ? tx("ctSooner", { n: d.toFixed(1) }) : tx("tSooner", { n: (-d).toFixed(1) });
  return <td className={`ins-diff ${d >= 0 ? "ct" : "t"}`}>{words}</td>;
}

export function TimingsPanel() {
  const revision = useEditor((s) => s.doc?.revision);
  const docId = useEditor((s) => s.doc?.docId);
  const sel = useEditor((s) => s.sel);
  const t = useInsights((s) => s.timings);
  const routes = useInsights((s) => s.routes);
  const { setFor, setRoutes, pointAt, toggleFocus, clearFocus } = useInsights.getState();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const seq = useRef(0);

  // again once edits settle, and when what's picked changes (it's timed too)
  useEffect(() => {
    const n = ++seq.current;
    const id = window.setTimeout(async () => {
      const b = sel.brushes.length || sel.entities.length ? selectionBounds() : null;
      const at: Vec3 | null = b ? [(b[0][0] + b[1][0]) / 2, (b[0][1] + b[1][1]) / 2, b[0][2] + 1] : null;
      setBusy(true);
      const doc = docId ?? null;
      const r: Timings = await getTimings(at);
      if (n !== seq.current) return;
      setBusy(false);
      if (r.error) setError(serverText(r));
      else {
        setError(null);
        setFor(doc, { timings: r });
      }
    }, t ? 600 : 0);
    return () => clearTimeout(id);
  }, [revision, docId, sel]); // eslint-disable-line react-hooks/exhaustive-deps
  // (answers still on their way when the panel closes are dropped; the ring it put up goes with it)
  useEffect(
    () => () => {
      seq.current++;
      clearFocus("timings");
    },
    [], // eslint-disable-line react-hooks/exhaustive-deps
  );

  // a row looked at again lets it go: all the routes again, and no ring
  const look = (r: TimingRow) => {
    const again = routes.row === r.id;
    setRoutes({ row: again ? null : r.id });
    if (again) clearFocus("timings");
    else {
      pointAt(r.at, "timings");
      useTools.getState().look(r.at, 768);
    }
  };

  if (!t) {
    return (
      <section className="tools-panel ins-panel">
        <p className={`small-note ${error ? "tools-warn" : "muted"}`} role="status">
          {!error && <span className="spinner" aria-hidden="true" />} {error ?? tx("working")}
        </p>
      </section>
    );
  }
  const sides = t.sides;
  const two = sides.some((s) => s.id === "t") && sides.some((s) => s.id === "ct");
  const rifleOf = (id: string) => sides.find((s) => s.id === id)?.rifle?.name ?? null;
  return (
    <section className="tools-panel ins-panel" aria-label={tx("timings")}>
      <div className="ins-row">
        <p className="small-note">{t.scheme === "teams" ? tx("timingsIntro") : tx(`intro_${t.scheme}`)}</p>
        <span className="push" />
        {busy && <span className="spinner" aria-label={tx("working")} />}
      </div>
      {/* (the last answer stays shown, so a refresh that failed says so) */}
      {error && (
        <p className="small-note tools-warn" role="status" data-testid="timings-error">
          {error}
        </p>
      )}
      {!t.ok && <p className="small-note tools-warn" role="status">{serverText(t, "why")}</p>}
      {t.ok && (
        <>
          <table className="ins-table">
            <thead>
              <tr>
                <th scope="col">{tx("to")}</th>
                {sides.map((s) => (
                  <th scope="col" key={s.id} style={{ color: s.id === "t" ? T_COLOR : s.id === "ct" ? CT_COLOR : undefined }}>
                    {s.id === "t" ? tx("colT") : s.id === "ct" ? tx("colCT") : serverText(s, "label")}
                    <span className="ins-colsub">{s.rifle ? tx("colSub", { rifle: s.rifle.name }) : tx("tagKnife")}</span>
                  </th>
                ))}
                {two && (
                  <th scope="col">
                    {tx("difference")}
                    <Info text={tx("differenceHelp")} />
                  </th>
                )}
              </tr>
            </thead>
            <tbody>
              {t.rows.map((r) => {
                const on = routes.row === r.id ? " on" : "";
                const more = !!(r.meet || r.note);
                return (
                  <Fragment key={r.id}>
                    <tr className={`ins-main${on}${more ? " has-more" : ""}`}>
                      <th scope="row">
                        <button type="button" className="ins-target" onClick={() => look(r)} title={tx("lookTitle")}>
                          {serverText(r, "label")}
                        </button>
                      </th>
                      {sides.map((s) => <Times key={s.id} t={r[s.id]} color={s.id === "t" ? T_COLOR : s.id === "ct" ? CT_COLOR : "inherit"} rifle={rifleOf(s.id)} />)}
                      {two && <Diff d={r.diff} />}
                    </tr>
                    {more && (
                      // (on a line of its own, the whole width: it's a sentence, not a number)
                      <tr className={`ins-more${on}`}>
                        <td colSpan={1 + sides.length + (two ? 1 : 0)}>
                          {r.meet && (
                            <button
                              type="button"
                              className="ins-meet"
                              // (again: the ring goes)
                              onClick={() => toggleFocus(r.meet!.at, "timings") && useTools.getState().look(r.meet!.at, 640)}
                              title={tx("meetTitle")}
                            >
                              {tx("meet", { t: r.meet.t.toFixed(1), ct: r.meet.ct.toFixed(1) })}
                            </button>
                          )}
                          {r.note && <span className="ins-note">{r.notes ? serverList(r, "notes").join(" ") : serverText(r, "note")}</span>}
                        </td>
                      </tr>
                    )}
                  </Fragment>
                );
              })}
            </tbody>
          </table>
          <p className="small-note muted">
            {sides.some((s) => s.rifle) ? tx("speedsNote", { knife: t.speeds.knife, ak: t.speeds.ak47, m4: t.speeds.m4a1 }) : tx("speedsKnife", { knife: t.speeds.knife })}
          </p>
          {serverList(t, "notes").map((n, i) => <p key={i} className="small-note tools-warn">{n}</p>)}
          <div className="ins-row">
            <span className="small-note">{tx("showRoutes")}</span>
            <Switch on={routes.on} label={tx("showRoutes")} onChange={(on) => setRoutes({ on })} />
            {routes.row && (
              <button
                type="button"
                className="btn small"
                onClick={() => {
                  setRoutes({ row: null });
                  clearFocus("timings");
                }}
              >
                {tx("allRoutes")}
              </button>
            )}
          </div>
          <p className="small-note muted">{tx("howWorkedOut", { places: fmtNumber(t.places ?? 0), grid: t.grid ?? 16 })}</p>
        </>
      )}
    </section>
  );
}
