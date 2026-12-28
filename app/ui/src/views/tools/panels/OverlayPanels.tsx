// The Inspector for the bots' data: a picked nav area (with what bots learned there) and a
// picked player in a replay (with the brain's "why" at that moment, from the trace).

import { useMemo } from "react";
import { copyText } from "../../../api";
import { useTools } from "../../../stores/tools";
import { useToast } from "../../../ui";
import { attrWords, stateAt, traceRow, type Jumps, type Know, type Nav, type Replay, type Trace } from "../overlays";
import { fmtVec } from "../viewer/coords";
import { knowFacts } from "../viewer/KnowLayer";
import { KIND_COLOURS, kindWord } from "../viewer/JumpLayer";
import { TEAM_COLOUR } from "../viewer/ReplayLayer";
import { fmtList, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "panels");

const DIRS = ["north", "east", "south", "west"];

export function AreaPanel({ nav, know, index }: { nav: Nav; know: Know | null; index: number }) {
  const { select, look } = useTools.getState();
  const toast = useToast();
  const a = nav.areas[index];
  if (!a) return null;
  const goTo = (id: number) => {
    const j = nav.index.get(id);
    if (j === undefined) return;
    select({ kind: "area", index: j });
    look(nav.centres[j], 200);
  };
  const oneWayOut = nav.oneWay.filter(([f]) => f === a.id).map(([, t]) => t);
  const oneWayIn = nav.oneWay.filter(([, t]) => t === a.id).map(([f]) => f);
  const moves = attrWords(nav, a.attr);
  const size = `${Math.round(a.se[0] - a.nw[0])} × ${Math.round(a.se[1] - a.nw[1])}`;
  const knowOk = know && know.count === nav.areas.length && know.keyMatches !== false;
  return (
    <section className="tools-panel" aria-label={tx("picked")}>
      <h3><Trans t={tx} k="navArea" vars={{ id: a.id }} /></h3>
      {a.place > 0 && <p className="small-note muted">{nav.places[a.place - 1]}</p>}
      <div className="row">
        <button className="btn small" onClick={() => look(nav.centres[index], 200)}>{tx("look")}</button>
        <button className="btn small" onClick={async () => toast((await copyText(fmtVec(nav.centres[index]))) ? tx("centerCopied", { xyz: fmtVec(nav.centres[index]) }) : tx("couldntCopy"))}>{tx("copyCenter")}</button>
        <button className="btn small" onClick={() => select(null)}>{tx("clear")}</button>
      </div>
      <dl className="tools-keys">
        <dt>{tx("size")}</dt>
        <dd>{tx("unitsValue", { n: size })}</dd>
        <dt>{tx("height")}</dt>
        <dd className="mono">{tx("range", { from: Math.round(Math.min(a.nw[2], a.se[2], a.neZ, a.swZ)), to: Math.round(Math.max(a.nw[2], a.se[2], a.neZ, a.swZ)) })}</dd>
        <dt>{tx("moves")}</dt>
        <dd>{moves.length ? fmtList(moves, "unit") : tx("moveWalk")}</dd>
        <dt>{tx("group")}</dt>
        <dd>{nav.island[index] === 0 ? tx("connectedRest") : <span className="tools-warn">{tx("cutOffRestAlt")}</span>}</dd>
        <dt>{tx("hidingSpots")}</dt>
        <dd>{a.hiding.length}</dd>
        {knowOk && knowFacts(know, index).map(([k, v]) => (
          <div key={k} className="tools-key">
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      <h4>{tx("leads")}</h4>
      <dl className="tools-keys">
        {a.conns.map((ids, d) => (
          <div key={d} className="tools-key">
            <dt>{tx(`dir.${DIRS[d]}`)}</dt>
            <dd className="mono">
              {ids.length ? ids.map((id, k) => (
                <span key={id}>
                  {k > 0 && " "}
                  <button type="button" className={`link inline${oneWayOut.includes(id) ? " tools-oneway" : ""}`} title={oneWayOut.includes(id) ? tx("oneWayTheresNo") : undefined} onClick={() => goTo(id)}>{id}</button>
                </span>
              )) : <span className="muted">—</span>}
            </dd>
          </div>
        ))}
      </dl>
      {oneWayIn.length > 0 && (
        <p className="small-note muted">
          {tx("oneWay")}{" "}
          {oneWayIn.map((id, k) => (
            <span key={id}>{k > 0 && ", "}<button type="button" className="link inline" onClick={() => goTo(id)}>{id}</button></span>
          ))}
          .
        </p>
      )}
    </section>
  );
}

export function BotPanel({ replay, trace, id }: { replay: Replay; trace: Trace | null; id: number }) {
  const time = useTools((s) => s.time);
  const { select, look, setFollow } = useTools.getState();
  const p = replay.players.find((x) => x.id === id);
  const s = p ? stateAt(replay, p, time) : null;
  const row = trace ? traceRow(trace, id, time) : null;
  const notes = useMemo(() => (trace ? trace.why.filter((w) => w.id === id && w.t <= time + trace.offset).slice(-5).reverse() : []), [trace, id, time]);
  if (!p) return null;
  const task = row && trace ? trace.tasks[Number(row.task)] : undefined;
  const fmtT = (t: number) => tx("sAgo", { max: Math.max(0, Math.round(time + (trace?.offset ?? 0) - t)) ?? "" });
  return (
    <section className="tools-panel" aria-label={tx("picked")}>
      <h3 style={{ color: TEAM_COLOUR[p.team] }}>{p.name}</h3>
      <p className="small-note muted">{p.bot ? tx("bot") : tx("player")} · {p.team === 1 ? tx("terrorist") : p.team === 2 ? "Counter-Terrorist" : tx("noTeam")}{s ? tx("hp", { hp: s.hp }) : tx("dead")}</p>
      <div className="row">
        {s && <button className="btn small" onClick={() => look(s.pos, 120)}>{tx("look")}</button>}
        {s && <button className="btn small" onClick={() => setFollow(id)}>{tx("follow")}</button>}
        <button className="btn small" onClick={() => select(null)}>{tx("clear")}</button>
      </div>
      {!trace ? (
        <p className="small-note muted">{replay.hasTrace ? tx("readingBotsThoughts") : tx("recordingNoBotTrace")}</p>
      ) : row ? (
        <>
          <h4>{tx("thinking")}</h4>
          <dl className="tools-keys">
            <dt>{tx("doing")}</dt>
            <dd>{String(row.state)}{task ? ` · ${task}` : ""}</dd>
            {row.why ? (
              <div className="tools-key">
                <dt>{tx("why")}</dt>
                <dd>{String(row.why)}{Number(row.why_ago) ? <span className="muted"> {" "}<Trans t={tx} k="sAgoAlt" vars={{ round: Math.round(Number(row.why_ago)) }} /></span> : null}</dd>
              </div>
            ) : null}
            {row.look ? (
              <div className="tools-key">
                <dt>{tx("looking")}</dt>
                <dd>{String(row.look)}</dd>
              </div>
            ) : null}
            {Number(row.enemy) > 0 && (
              <div className="tools-key">
                <dt>{tx("enemy")}</dt>
                <dd>{replay.players.find((x) => x.id === Number(row.enemy))?.name ?? `#${row.enemy}`}{Number(row.attacking) ? tx("attacking") : ""}</dd>
              </div>
            )}
          </dl>
          <p className="small-note muted">{tx("yellowLineHeadingYellow")}</p>
        </>
      ) : (
        <p className="small-note muted"><Trans t={tx} k="noTraceForThisMoment" vars={{ mismatch: trace.matches ? "" : tx("traceDoesntMatchRecording") }} /></p>
      )}
      {notes.length > 0 && (
        <>
          <h4>{tx("recentNotes")}</h4>
          <ul className="tools-links">
            {notes.map((n, i) => <li key={i}>{n.why} <span className="muted small">{fmtT(n.t)}</span></li>)}
          </ul>
        </>
      )}
    </section>
  );
}

/** A picked jump link: its kind, how sure it is, how far a miss falls, and its two areas. */
/** `look` and `pickArea`: what Look at and an area's id do (the Map Viewer's camera and pick when left out). */
export function JumpPanel({ jumps, nav, index, look: lookAt, pickArea }: { jumps: Jumps; nav: Nav | null; index: number; look?: (p: [number, number, number], size: number) => void; pickArea?: (id: number) => void }) {
  const { select } = useTools.getState();
  const look = lookAt ?? useTools.getState().look;
  const l = jumps.links[index];
  if (!l) return null;
  const mid: [number, number, number] = [(l.takeoff[0] + l.landing[0]) / 2, (l.takeoff[1] + l.landing[1]) / 2, (l.takeoff[2] + l.landing[2]) / 2];
  const across = Math.round(Math.hypot(l.landing[0] - l.takeoff[0], l.landing[1] - l.takeoff[1]));
  const up = Math.round(l.landing[2] - l.takeoff[2]);
  const area = (id: number) => {
    const j = nav?.index.get(id);
    return j === undefined ? <span className="mono">{id}</span> : (
      <button type="button" className="link inline mono" onClick={() => (pickArea ? pickArea(id) : (select({ kind: "area", index: j }), look(nav!.centres[j], 200)))}>{id}</button>
    );
  };
  const misfit = l.misfit === "noArea" ? tx("jumpMisfitNoArea") : l.misfit === "offArea" ? tx("jumpMisfitOffArea") : l.misfit === "walkable" ? tx("jumpMisfitWalkable") : null;
  return (
    <section className="tools-panel" aria-label={tx("picked")}>
      <h3>
        <span className="tools-swatch" style={{ background: KIND_COLOURS[l.kind] }} aria-hidden="true" />
        {tx("jumpLinkTitle", { kind: kindWord(l.kind) })}
      </h3>
      {misfit && <p className="small-note tools-warn">{misfit}</p>}
      {l.risky && <p className="small-note tools-warn">{l.miss >= 9999 ? tx("jumpRiskyDeadlyGround") : tx("jumpRiskyFall", { units: Math.round(l.miss) })}</p>}
      <div className="row">
        <button className="btn small" onClick={() => look(mid, Math.max(200, across * 1.5))}>{tx("look")}</button>
        {!lookAt && <button className="btn small" onClick={() => select(null)}>{tx("clear")}</button>}
      </div>
      <dl className="tools-keys">
        <dt>{tx("jumpReliability")}</dt>
        <dd>{tx("jumpWinsOf10", { wins: l.wins })}</dd>
        <dt>{tx("jumpAcross")}</dt>
        <dd>{up === 0 ? tx("jumpAcross", { count: across }) : tx(up > 0 ? "jumpAcrossUp" : "jumpAcrossDown", { count: across, height: Math.abs(up) })}</dd>
        <dt>{tx("jumpRunUp")}</dt>
        <dd>{tx("jumpRunUpValue", { count: Math.round(l.runup), speed: Math.round(l.speed) })}</dd>
        <dt>{tx("jumpGravity")}</dt>
        <dd>{l.gravity >= 0.999 ? tx("jumpGravityAny") : tx("jumpGravityLight", { g: l.gravity.toFixed(2) })}</dd>
        <dt>{tx("jumpMissFall")}</dt>
        <dd>{l.miss >= 9999 ? tx("jumpMissDeadlyGround") : l.miss > 0 ? tx("jumpMissUnits", { count: Math.max(1, Math.round(l.miss)) }) : tx("jumpMissNone")}</dd>
        <dt>{tx("jumpAreas")}</dt>
        <dd>{area(l.from)} → {area(l.to)}</dd>
        <dt>{tx("jumpTakeoff")}</dt>
        <dd className="mono">{fmtVec(l.takeoff)}</dd>
      </dl>
    </section>
  );
}
