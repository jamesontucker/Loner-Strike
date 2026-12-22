// Play > Practice (2.0.0): drills for grenades, prefire, retakes, aim and executes, the lineup
// library with your record, your sessions with the mistakes list and trends, and the builder.
// Everything here is your own game (practiceApi.ts); the game side is gm_practice (F3 in game).

import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { getJsonAt } from "../../api";
import { useAppInfo } from "../../queries";
import { NoGameHelp } from "../NoGameHelp";
import { serverText, useT } from "../../i18n";
import { BusyButton, LoadError, SectionHead, Segmented, Skeleton, Switch } from "../../ui";
import type { MapInfo } from "../../types";
import { Build } from "./Build";
import { Lineups } from "./Lineups";
import { doAction, loadOverview, loadPlans, loadSessions, type Action, type DrillCard, type Kind, type Overview, type StartOpts } from "./practiceApi";
import { Review } from "./Review";
import { ANY, kindLabel, MapSelect, PQ, sourceLabel, StatTiles, useStart, when } from "./shared";
import "./practice.css";

type Mode = "grenades" | "prefire" | "retake" | "aim" | "execute" | "review" | "build";
const MODES: Mode[] = ["grenades", "prefire", "retake", "aim", "execute", "review", "build"];
const MODE_KINDS: Record<Mode, Kind[]> = { grenades: ["grenades"], prefire: ["prefire"], retake: ["retake"], aim: ["aim", "targets", "dm"], execute: ["execute"], review: [], build: [] };

const MODE_KEY = "ls.practice.mode";
function savedMode(): Mode {
  try {
    const v = localStorage.getItem(MODE_KEY) as Mode | null;
    return v && MODES.includes(v) ? v : "grenades";
  } catch {
    return "grenades";
  }
}

export default function Practice() {
  const { t } = useT("practice");
  const appQ = useAppInfo();
  const ov = useQuery({ queryKey: [...PQ, "overview"], queryFn: loadOverview, refetchInterval: 15000, enabled: !appQ.data || !!appQ.data.game });
  const mapsQ = useQuery({ queryKey: ["maps", null], queryFn: ({ signal }) => getJsonAt<MapInfo[]>("/api/maps", null, signal).then((m) => (Array.isArray(m) ? m : [])) });
  const [mode, setModeState] = useState<Mode>(savedMode);
  const setMode = (m: Mode) => {
    setModeState(m);
    try {
      localStorage.setItem(MODE_KEY, m);
    } catch {
      /* (private window: the page still works) */
    }
  };
  const [map, setMap] = useState("");
  const d = ov.data;
  const maps = useMemo(() => {
    const s = new Set<string>((mapsQ.data ?? []).map((m) => m.name));
    for (const m of d?.maps ?? []) s.add(m.map);
    return [...s].sort();
  }, [mapsQ.data, d?.maps]);
  // the map to start on: the last session's, else de_dust2, else the first one there is
  useEffect(() => {
    if (map || !d) return;
    const last = d.last?.map;
    setMap(last && maps.includes(last) ? last : maps.includes("de_dust2") ? "de_dust2" : (maps[0] ?? ""));
  }, [d, maps, map]);

  // no Counter-Strike found: the help every other page gives (Steam, Look again, Choose the game
  // folder), not a load error with Try again (r5 V-008)
  if (appQ.data && !appQ.data.game) {
    return (
      <div className="prac">
        <SectionHead docs="practice" title={t("title")} note={t("lead")} />
        <NoGameHelp />
      </div>
    );
  }
  if (ov.isLoading) return <Skeleton rows={6} />;
  if (ov.isError || !d || d.error) return <LoadError text={d ? serverText(d) : t("loadFailed")} onRetry={() => void ov.refetch()} />;

  const count = (m: Mode) => d.drills.filter((x) => MODE_KINDS[m].includes(x.kind)).length;
  return (
    <div className="prac">
      <SectionHead docs="practice" title={t("title")} note={t("lead")} />
      {d.last && (
        <p className="prac-last">
          {t("last", { kind: kindLabel(d.last.kind), map: d.last.map, when: when(d.last.started), minutes: d.last.minutes })}{" "}
          <button type="button" className="btn small" onClick={() => setMode("review")}>
            {t("history")}
          </button>
        </p>
      )}
      {d.running && <LiveBar />}
      <div className="prac-modes" role="group" aria-label={t("modes.label")}>
        {MODES.map((m) => (
          <button key={m} type="button" className="prac-mode" aria-pressed={mode === m} onClick={() => setMode(m)}>
            <b>{t(`modes.${m}.name`)}</b>
            <span>{t(`modes.${m}.line`)}</span>
            {MODE_KINDS[m].length > 0 && <em>{t("modes.count", { count: count(m) })}</em>}
          </button>
        ))}
      </div>
      {mode === "grenades" && <Lineups overview={d} maps={maps} map={map} setMap={setMap} />}
      {(mode === "prefire" || mode === "retake" || mode === "aim" || mode === "execute") && <DrillPane key={mode} mode={mode} overview={d} maps={maps} map={map} setMap={setMap} />}
      {mode === "review" && <Review overview={d} />}
      {mode === "build" && <Build overview={d} maps={maps} map={map} setMap={setMap} />}
    </div>
  );
}

// ---- the running game ---------------------------------------------------------------------

const LIVE: Action[] = ["rethrow", "back", "prev", "next", "reset", "preview", "flashcheck", "noclip", "end"];

function LiveBar() {
  const { t } = useT("practice");
  const [busy, setBusy] = useState<Action | null>(null);
  const [said, setSaid] = useState<{ text: string; err: boolean } | null>(null);
  const run = async (a: Action) => {
    setBusy(a);
    const r = await doAction(a).catch(() => ({ error: t("failed") }) as { error: string; reply?: string[] });
    setBusy(null);
    setSaid(r.error ? { text: serverText(r), err: true } : r.reply?.length ? { text: r.reply.join(" · "), err: false } : null);
  };
  return (
    <section className="panel prac-live" aria-label={t("live.title")}>
      <div>
        <b>{t("live.title")}</b>
        <span className="muted"> · {t("live.note")}</span>
      </div>
      <div className="prac-live-btns">
        {LIVE.map((a) => (
          <BusyButton key={a} className={`btn small${a === "end" ? " danger" : ""}`} busy={busy === a} disabled={busy !== null} label={t(`live.${a}`)} busyLabel={t("live.sending")} onClick={() => void run(a)} />
        ))}
      </div>
      {said && (
        <p className={`small-note ${said.err ? "err-text" : "muted"}`} role="status">
          {said.text}
        </p>
      )}
    </section>
  );
}

// ---- prefire, retakes, aim and executes: a drill list and its start --------------------------

function DrillPane({ mode, overview, maps, map, setMap }: { mode: Mode; overview: Overview; maps: string[]; map: string; setMap: (m: string) => void }) {
  const { t } = useT("practice");
  const kinds = MODE_KINDS[mode];
  const list = overview.drills
    .filter((x) => kinds.includes(x.kind) && (x.map === ANY || x.map === map))
    .sort((a, b) => Number(a.map === ANY) - Number(b.map === ANY) || kinds.indexOf(a.kind) - kinds.indexOf(b.kind) || a.name.localeCompare(b.name));
  const [pick, setPick] = useState<string>("");
  const drill = list.find((x) => x.id === pick) ?? list[0];
  return (
    <div className="prac-pane">
      <div className="panel">
        <MapSelect maps={maps} value={map} onChange={setMap} />
        {list.length === 0 ? (
          <p className="empty">{t("drills.none", { map })}</p>
        ) : (
          <ul className="prac-drills" role="listbox" aria-label={t(`modes.${mode}.name`)}>
            {list.map((x) => (
              <li key={x.id} role="option" aria-selected={x.id === drill?.id} tabIndex={0} onClick={() => setPick(x.id)} onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && setPick(x.id)}>
                <div className="prac-drill-top">
                  <b>{x.name}</b>
                  {x.map === ANY ? <span className="tag">{t("anyMap")}</span> : <span className={`prac-src ${x.source || "mine"}`}>{sourceLabel(x.source, x.builtin)}</span>}
                </div>
                <small>{x.description}</small>
                {kinds.length > 1 && <small className="prac-kind">{kindLabel(x.kind)}</small>}
                {x.spots > 0 && <small className="prac-kind">{t("drills.spots", { count: x.spots })}</small>}
              </li>
            ))}
          </ul>
        )}
      </div>
      <div className="prac-stack">{drill ? <DrillStart key={drill.id} mode={mode} drill={drill} overview={overview} map={map} /> : <p className="panel empty">{t("drills.pick")}</p>}</div>
    </div>
  );
}

function DrillStart({ mode, drill, overview, map }: { mode: Mode; drill: DrillCard; overview: Overview; map: string }) {
  const { t } = useT("practice");
  const { busy, run } = useStart();
  const [site, setSite] = useState<"" | "a" | "b">("");
  const [side, setSide] = useState<"t" | "ct">("t");
  const [plan, setPlan] = useState("");
  const [style, setStyle] = useState("plain");
  const [dryrun, setDryrun] = useState(false);
  const onMap = drill.map === ANY ? map : drill.map;
  const plans = useQuery({ queryKey: [...PQ, "plans", onMap], queryFn: () => loadPlans(onMap), enabled: mode === "execute" && !!onMap });
  // this drill's last session (for "Last time")
  const sessions = useQuery({ queryKey: [...PQ, "sessions", ""], queryFn: () => loadSessions() });
  const lastTime = sessions.data?.sessions?.find((s) => s.drill === drill.id && s.map === onMap);

  const opts: StartOpts = { map: drill.map === ANY ? map : undefined };
  if (mode === "retake" || (mode === "prefire" && drill.map === ANY)) opts.site = site || undefined;
  if (mode === "execute") Object.assign(opts, { side, plan: plan || undefined, style, dryrun });
  const sidePlans = plans.data && !plans.data.error ? plans.data[side] : [];
  const styles = plans.data?.styles?.length ? plans.data.styles : ["plain", "rush", "awp", "slow", "fakes"];

  return (
    <>
      <div className="panel">
        <h3>{drill.name}</h3>
        <p className="muted prac-desc">{drill.description}</p>
        {drill.map === ANY && !map && <p className="err-text">{t("drills.needsMap")}</p>}
        {(mode === "retake" || (mode === "prefire" && drill.map === ANY)) && (
          <div className="field prac-field">
            <span>{t("drills.site")}</span>
            <Segmented label={t("drills.site")} current={site} onPick={(v) => setSite(v as "" | "a" | "b")} options={[["", t("drills.siteRandom")], ["a", t("drills.siteA")], ["b", t("drills.siteB")]]} />
          </div>
        )}
        {mode === "execute" && (
          <>
            <div className="field prac-field">
              <span>{t("drills.side")}</span>
              <Segmented label={t("drills.side")} current={side} onPick={(v) => { setSide(v as "t" | "ct"); setPlan(""); }} options={[["t", "T"], ["ct", "CT"]]} />
            </div>
            <label className="field prac-field">
              <span>{t("drills.plan")}</span>
              <select value={plan} onChange={(e) => setPlan(e.target.value)} disabled={plans.isLoading}>
                <option value="">{t("drills.planDefault")}</option>
                {sidePlans.map((p) => (
                  <option key={p} value={p}>
                    {p}
                  </option>
                ))}
              </select>
              {plans.data?.error ? <small className="err-text">{serverText(plans.data)}</small> : plans.data && sidePlans.length === 0 && <small>{t("drills.noPlans")}</small>}
            </label>
            <div className="field prac-field">
              <span>{t("drills.style")}</span>
              <Segmented label={t("drills.style")} current={style} onPick={setStyle} options={styles.map((s) => [s, t(`drills.styles.${s}`)] as const)} />
            </div>
            <div className="setting">
              <span>
                <span className="name">{t("drills.dryrun")}</span>
                <span className="note">{t("drills.dryrunNote")}</span>
              </span>
              <Switch on={dryrun} onChange={setDryrun} label={t("drills.dryrun")} />
            </div>
          </>
        )}
        <div className="row prac-actions">
          <BusyButton
            className="btn primary"
            busy={busy === "start"}
            disabled={busy !== null || !onMap}
            label={overview.running ? t("switch") : t("start")}
            busyLabel={overview.running ? t("switching") : t("starting")}
            onClick={() => void run("start", drill.id, opts)}
          />
          <span className="muted small-note">{onMap}</span>
        </div>
      </div>
      {lastTime && (
        <div className="panel">
          <b>{t("drills.lastTime")}</b> <span className="muted small-note">{when(lastTime.started)}</span>
          <StatTiles s={lastTime} />
        </div>
      )}
      {mode === "aim" && <p className="prac-career">{t("drills.aimCareer", { minutes: overview.career.min_active_minutes, perWeek: overview.career.per_week })}</p>}
      {mode === "execute" && <p className="prac-career">{t("drills.executeCareer")}</p>}
    </>
  );
}
