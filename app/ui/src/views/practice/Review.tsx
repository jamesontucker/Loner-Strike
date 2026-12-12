// Practice > Review: what to practice next (the mistakes list), weekly trends, and your sessions
// with their numbers; a session of 10+ active minutes can count as a Career off-night.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { fmtDate, serverText, useT } from "../../i18n";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { countOffnight, loadSessions, type CareerInfo, type Mistake, type Overview, type Summary, type Trend, weekStart } from "./practiceApi";
import { kindLabel, PQ, StatTiles, useStart, when } from "./shared";

export function Review({ overview }: { overview: Overview }) {
  const { t } = useT("practice");
  const q = useQuery({ queryKey: [...PQ, "sessions", ""], queryFn: () => loadSessions() });
  if (q.isLoading) return <p className="panel empty">…</p>;
  if (q.isError || !q.data || q.data.error) return <p className="panel err-text">{q.data ? serverText(q.data) : t("review.loadFailed")}</p>;
  const { sessions, mistakes, trends, career } = q.data;
  const names = new Map(overview.drills.map((d) => [d.id, d.name]));
  return (
    <div className="prac-pane">
      <div className="prac-stack">
        <div className="panel">
          <h3>{t("review.mistakes")}</h3>
          {mistakes.length === 0 ? <p className="empty">{t("review.noMistakes")}</p> : <Mistakes list={mistakes} names={names} running={overview.running} />}
        </div>
        <div className="panel">
          <h3>{t("review.trends")}</h3>
          {trends.length === 0 ? <p className="empty">{t("review.noTrends")}</p> : <Trends list={trends} />}
        </div>
      </div>
      <div className="panel">
        <h3>{t("review.list")}</h3>
        {sessions.length === 0 ? (
          <p className="empty">{t("review.none")}</p>
        ) : (
          <ul className="prac-sessions">
            {sessions.map((s) => (
              <SessionRow key={s.id} s={s} name={s.name || names.get(s.drill) || s.drill} career={career} />
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

function Mistakes({ list, names, running }: { list: Mistake[]; names: Map<string, string>; running: boolean }) {
  const { t } = useT("practice");
  const { busy, run } = useStart();
  return (
    <ol className="prac-mistakes">
      {list.map((m, i) => {
        let text = "";
        let again: (() => void) | null = null;
        const key = `m${i}`;
        switch (m.type) {
          case "lineup":
            text = t("review.mistake.lineup", { map: m.map, id: m.id, landed: m.landed, tries: m.tries });
            again = () => void run(key, "grenades", { map: m.map, lineup: m.id });
            break;
          case "spot": {
            const name = `${m.name} (${names.get(m.drill) ?? m.drill})`;
            text = m.best_ms >= 0 ? t("review.mistake.spot", { name, map: m.map, deaths: m.deaths, best: (m.best_ms / 1000).toFixed(2) }) : t("review.mistake.spotNoBest", { name, map: m.map, deaths: m.deaths });
            again = () => void run(key, m.drill, {});
            break;
          }
          case "retake_time":
            text = m.median_secs_left != null ? t("review.mistake.retake_time", { lost: m.lost, secs: m.median_secs_left }) : t("review.mistake.retake_timeNoSecs", { lost: m.lost });
            break;
          case "moving_shots":
            text = t("review.mistake.moving_shots", { pct: m.pct, shots: m.shots });
            break;
          case "headshots":
            text = t("review.mistake.headshots", { pct: m.pct, kills: m.kills, era: m.era_pct });
            break;
          case "spraying":
            text = t("review.mistake.spraying", { taps: m.taps, bursts: m.bursts });
            break;
        }
        return (
          <li key={key}>
            <span>{text}</span>
            {again && <BusyButton className="btn small" busy={busy === key} disabled={busy !== null} label={t("review.practiceIt")} busyLabel={running ? t("switching") : t("starting")} onClick={again} />}
          </li>
        );
      })}
    </ol>
  );
}

function Trends({ list }: { list: Trend[] }) {
  const { t } = useT("practice");
  const most = Math.max(1, ...list.map((w) => w.active_minutes));
  return (
    <table className="prac-trends">
      <thead>
        <tr>
          <th>{t("review.week")}</th>
          <th>{t("review.activeMin")}</th>
          <th>{t("review.sessions")}</th>
          <th>{t("review.kills")}</th>
          <th>{t("review.hsPct")}</th>
          <th>{t("review.throws")}</th>
          <th>{t("review.landedPct")}</th>
        </tr>
      </thead>
      <tbody>
        {list.map((w) => (
          <tr key={w.week}>
            <td>{fmtDate(weekStart(w.week), { month: "short", day: "numeric" })}</td>
            <td>
              <span className="prac-bar" style={{ width: `${Math.round((w.active_minutes / most) * 60)}px` }} aria-hidden="true" />
              {w.active_minutes}
            </td>
            <td>{w.sessions}</td>
            <td>{w.kills}</td>
            <td>{w.kills ? `${w.hs_pct}%` : "–"}</td>
            <td>{w.throws}</td>
            <td>{w.throws ? `${w.landed_pct}%` : "–"}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

function SessionRow({ s, name, career }: { s: Summary; name: string; career: CareerInfo }) {
  const { t } = useT("practice");
  const ask = useConfirm();
  const toast = useToast();
  const qc = useQueryClient();
  const [busy, setBusy] = useState<string | null>(null);
  const what = s.kind === "grenades" ? t("review.offnightUtility") : t("review.offnightAim");
  const count = async (clan: string, joined?: string) => {
    const text = joined ? t("review.offnightAskJoined", { clan, active: s.active_minutes, what }) : t("review.offnightAsk", { clan, active: s.active_minutes, what, left: career.host?.left ?? 0 });
    if (!(await ask(text, { ok: t("review.offnightOk") }))) return;
    setBusy(joined ?? "host");
    const r = await countOffnight(s.id, joined).catch(() => ({ error: t("failed") }) as { error: string; clan?: string });
    setBusy(null);
    if (r.error) toast(serverText(r), true);
    else toast(t("review.offnightDone", { clan: r.clan || clan }));
    void qc.invalidateQueries({ queryKey: PQ });
  };
  const careers = [...(career.host ? [{ id: "", clan: career.host.clan, left: career.host.left }] : []), ...career.joined.map((j) => ({ id: j.id, clan: j.clan, left: 1 }))];
  return (
    <li className="prac-session">
      <div className="prac-drill-top">
        <b>{name}</b>
        <span className="muted small-note">
          {kindLabel(s.kind)} · {s.map} · {when(s.started)}
        </span>
      </div>
      <small className="muted">{t("review.active", { active: s.active_minutes, minutes: s.minutes })}</small>
      <StatTiles s={s} />
      {s.counted ? (
        <small className="prac-ok">{t("review.counted")}</small>
      ) : s.offnight_ok ? (
        careers.length > 0 && (
          <div className="row prac-actions">
            {careers.map((c) => (
              <BusyButton
                key={c.id || "host"}
                className="btn small"
                busy={busy === (c.id || "host")}
                disabled={busy !== null || c.left <= 0}
                label={careers.length > 1 ? t("review.offnightFor", { clan: c.clan }) : t("review.offnight")}
                busyLabel={t("saving")}
                onClick={() => void count(c.clan, c.id || undefined)}
              />
            ))}
          </div>
        )
      ) : (
        careers.length > 0 && <small className="muted">{t("review.tooShort", { minutes: career.min_active_minutes })}</small>
      )}
    </li>
  );
}
