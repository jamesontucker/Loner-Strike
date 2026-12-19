// The Scouting tab (mockup v5 15-scouting): players looking for a clan and the next opponent's
// five, each next to your player in the same spot (known numbers exact, scouted ones a range, the
// role's needs marked), what decides between them; and the next opponent's habits (scouting.rs).
import { useState } from "react";
import { postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { cvdColor, useCvd } from "../../cvd";
import { BusyButton, useToast } from "../../ui";
import { Crest } from "./art";
import { Portrait } from "./models";
import { gk } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, STATS, type Career as CareerData, type Fail, type Player, type Scout, type View } from "./types";
import "./league.css";
import "./scouting.css";
import { inReady } from "./nav";
import { nextReal } from "./more/leagueKit";
import { LooksButton } from "./looksKit";

/** The rows here: the five bot settings, and Utility (grenades), ranged and worded the same way */
const ROWS = [...STATS, "utility"] as const;
type Stat = (typeof ROWS)[number];
/** What each spot needs (the mockup's role needs): a number to reach */
export const NEED: Record<string, Partial<Record<Stat, number>>> = {
  entry: { aim: 75, reflexes: 75, aggression: 70 },
  awp: { aim: 80, nerve: 75, reflexes: 70 },
  lurk: { nerve: 70, aim: 65 },
  support: { teamwork: 75 },
  anchor: { nerve: 75, teamwork: 70 },
};

/** A stat as you know it: exact, or a range */
type Known = number | [number, number];
const mid = (v: Known) => (Array.isArray(v) ? (v[0] + v[1]) / 2 : v);
const shown = (v: Known) => (Array.isArray(v) ? `${v[0]}–${v[1]}` : `${v}`);

/** How much you know of someone: a candidate's ranges until you've seen him; everyone else exact */
function known(p: Player, s: Stat): Known {
  if (p.clan !== "trial" || p.known === "seen") return p.stats[s];
  return p.range?.[s] ?? [0, 100];
}
const band = (v: number) => (v < 40 ? 0 : v < 60 ? 1 : v < 75 ? 2 : 3);

export default function Scouting({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const cands = c.players.filter((p) => p.clan === "trial");
  // (careerux: in Get ready it's about tonight: their five first, then who's looking for a clan.
  // Tonight's clan, a scrim's too, not the next match night's; F-02)
  const ready = inReady();
  const match = c.nights.find((n) => n.state !== "done" && (n.kind === "match" || n.kind === "lan"));
  const tonight = ready ? nextReal(c) : undefined;
  const next = tonight && c.others.some((o) => o.id === tonight.vs) ? tonight : match;
  const foe = next ? c.others.find((o) => o.id === next.vs) : undefined;
  // (the habits report is the match night's opponent's: said so when tonight is someone else)
  const matchFoe = match && match !== next ? c.others.find((o) => o.id === match.vs) : undefined;
  const order = view.next && next && view.next.id === next.id ? view.next.away : [];
  const theirs = foe ? c.players.filter((p) => p.clan === foe.id).sort((a, b) => (order.indexOf(a.id) + 1 || 99) - (order.indexOf(b.id) + 1 || 99)).slice(0, 5) : [];
  const [sel, setSel] = useState<string>((ready ? theirs[0]?.id ?? cands[0]?.id : cands[0]?.id ?? theirs[0]?.id) ?? "");
  const p = c.players.find((x) => x.id === sel) ?? (ready ? theirs[0] ?? cands[0] : cands[0] ?? theirs[0]);
  const pick = (x: Player) => (
    <button key={x.id} type="button" className={`sc-pers${p?.id === x.id ? " sel" : ""}`} aria-pressed={p?.id === x.id} onClick={() => setSel(x.id)}>
      <Portrait id={x.id} name={x.name} game={c.game} size={52} />
      <span>
        <b>{x.name}</b>
        <span className="lg-small lg-dim">{t("scout2.posAim", { pos: t(`lineup.pos.${x.pos}`), aim: shown(known(x, "aim")) })}</span>
        <span className={`lg-small ${x.clan === "trial" ? (x.known === "seen" ? "sc-ok" : x.known === "report" ? "lg-sig" : "lg-dim") : "sc-ok"}`}>
          {x.clan === "trial" ? t(`scout2.status.${x.known ?? "unknown"}`) : t("scout2.status.theirs", { clan: foe?.name ?? "" })}
        </span>
      </span>
    </button>
  );
  return (
    <div className="stack sc">
      <section className="pr-hdr sc-hdr">
        <h2>{t("tabs.scouting")}</h2>
        <p className="lg-dim">{t("scout2.lead")}</p>
      </section>
      <div className="sc-grid">
        <nav className="lg-box sc-cands" aria-label={t("scout2.people")}>
          {cands.length > 0 && !ready && (
            <>
              <h3>{t("scout2.looking")}</h3>
              {cands.map(pick)}
            </>
          )}
          {theirs.length > 0 && (
            <>
              <h3 className={ready ? "" : "sc-h3-gap"}>{t("scout2.theirFive", { clan: foe!.name })}</h3>
              {theirs.map(pick)}
            </>
          )}
          {cands.length > 0 && ready && (
            <>
              <h3 className="sc-h3-gap">{t("scout2.looking")}</h3>
              {cands.map(pick)}
            </>
          )}
          {view.tryouts && <p className="lg-small lg-dim sc-foot">{t("scout2.tryoutsOn", { count: view.tryouts.signed, need: view.tryouts.need })}</p>}
        </nav>
        {p ? <Compare view={view} setView={setView} p={p} foe={foe?.name ?? ""} openTab={openTab} /> : <section className="lg-box"><p className="lg-dim">{t("scout2.none")}</p></section>}
      </div>
      {view.scout && matchFoe && <p className="lg-small lg-dim" data-scout-match>{t("scout2.matchHabits", { clan: matchFoe.name })}</p>}
      {view.scout && <ScoutReport c={c} s={view.scout} />}
    </div>
  );
}

/** Someone next to your player in the same spot */
function Compare({ view, setView, p, foe, openTab }: { view: View; setView: (v: View) => void; p: Player; foe: string; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const cvd = useCvd();
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const mine = c.players.filter((x) => x.clan === c.clan.id);
  const o = mine.find((x) => x.pos === p.pos && !x.bench) ?? mine.find((x) => x.pos === p.pos) ?? mine[0];
  const need = NEED[p.pos] ?? {};
  const trial = p.clan === "trial";
  const k = (p.known ?? "unknown") as "unknown" | "report" | "seen";
  // what decides: the biggest gap, counting double where the spot needs it
  const gap = (s: Stat) => (o ? Math.abs(mid(known(p, s)) - o.stats[s]) * (need[s] ? 2 : 1) : 0);
  // (Aggression is a style, not a skill: never "the deciding difference"; K-12)
  const deciding = [...ROWS].filter((s) => s !== "aggression").sort((a, b) => gap(b) - gap(a))[0];
  const tryoutOn = c.nights.some((n) => n.kind === "tryout" && n.state !== "done");
  const info = view.tryouts;
  const act = (what: "report" | "night" | "sign") =>
    run(`career:tryout:${p.id}:${what}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/tryout`, { player: p.id, what }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      if (what === "sign") toast(t("tryouts.signed", { name: p.name }));
      if (what === "night") {
        toast(t("tryouts.nightOn", { name: p.name }));
        openTab("week");
      }
    }, what === "night" ? t("tryouts.settingUp") : t("night.saving"));
  const row = (who: Player, s: Stat, hi: boolean) => {
    const v = known(who, s);
    const r = Array.isArray(v);
    return (
      <div className={`sc-sv${hi ? " hi" : ""}`}>
        <div className="sc-strk" role="meter" aria-label={`${who.name}: ${t(`lineup.${s}`)}`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(mid(v))} aria-valuetext={shown(v)}>
          {r ? <i className="sc-rng" style={{ left: `${v[0]}%`, width: `${Math.max(2, v[1] - v[0])}%` }} /> : <i className="sc-ex" style={{ width: `${v}%` }} />}
          {need[s] && <s style={{ left: `${need[s]}%` }} title={t("scout2.needs", { n: need[s] })} />}
        </div>
        <b>{shown(v)}</b>
        <small>{t(`scout2.words.${s}.${band(mid(v))}`)}</small>
      </div>
    );
  };
  const form = (who: Player, color: string) => {
    const f = who.form ?? [];
    if (f.length < 2) return <div className="sc-sv"><small>{t("scout2.noForm")}</small></div>;
    const lo = Math.min(...f), hi = Math.max(...f), W = 120, H = 34;
    const pts = f.map((v, i) => [(i / (f.length - 1)) * (W - 6) + 3, H - 4 - ((v - lo) / (hi - lo || 1)) * (H - 8)]);
    const last = pts[pts.length - 1];
    return (
      <div className="sc-sv">
        <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} aria-hidden="true">
          <polyline points={pts.map((x) => x.join(",")).join(" ")} fill="none" stroke={color} strokeWidth="2" />
          <rect x={last[0] - 3} y={last[1] - 3} width="6" height="6" fill="#fff8cf" />
        </svg>
        <small>{t(f[f.length - 1] >= f[0] ? "scout2.rising" : "scout2.cooling")}</small>
      </div>
    );
  };
  const src = trial ? t(`scout2.src.${k}`) : t("scout2.src.theirs", { clan: foe });
  const aimClose = o && deciding !== "aim" && Math.abs(mid(known(p, "aim")) - o.stats.aim) <= 3;
  return (
    <section className="lg-box sc-cmpw" aria-label={t("scout2.compare", { a: p.name, b: o?.name ?? "" })}>
      <div className="sc-cmph">
        <div className="sc-who">
          <Portrait id={p.id} name={p.name} game={c.game} size={84} />
          <div>
            <b className="sc-mt">{p.name}</b>
            <span className="lg-dim">{t(`lineup.pos.${p.pos}`)}</span>
            <span className={`lg-small ${trial && k !== "seen" ? "lg-sig" : "sc-ok"}`}>{src}</span>
            <LooksButton c={view.career} setView={setView} who={p.id} />
          </div>
        </div>
        {o && (
          <>
            <em>{t("league.vs")}</em>
            <div className="sc-who r">
              <Portrait id={o.id} name={o.name} game={c.game} size={84} />
              <div>
                <b className="sc-mt">{o.name}</b>
                <span className="lg-dim">{t("scout2.yourPos", { pos: t(`lineup.pos.${o.pos}`) })}</span>
                <span className="lg-small sc-ok">{t("scout2.src.yours")}</span>
              </div>
            </div>
          </>
        )}
      </div>
      <p className="lg-small lg-dim sc-legend">
        <span className="sc-lgd"><i className="sc-ex" />{t("scout2.legend.known")}</span>
        <span className="sc-lgd"><i className="sc-rng" />{t("scout2.legend.range")}</span>
        <span className="sc-lgd"><s />{t("scout2.legend.needs")}</span>
      </p>
      <div className={`sc-cmp${o ? "" : " solo"}`}>
        <span className="sc-sh" />
        <span className="sc-sh">{p.name}</span>
        {o && <span className="sc-sh">{o.name}</span>}
        {ROWS.map((s) => {
          const hi = !!o && s === deciding;
          return (
            <div key={s} className="sc-row">
              <div className={`sc-sl${hi ? " hi" : ""}`}>
                <b>{t(`lineup.${s}`)}</b>
                <small className="lg-dim">{t(`scout2.what.${s}`)}{need[s] ? `. ${t("scout2.posNeeds", { pos: t(`lineup.pos.${p.pos}`), n: need[s] })}` : ""}</small>
              </div>
              {row(p, s, hi)}
              {o && row(o, s, hi)}
            </div>
          );
        })}
        <div className="sc-row">
          <div className="sc-sl"><b>{t("scout2.form")}</b><small className="lg-dim">{t("scout2.formNote")}</small></div>
          {form(p, cvdColor("t", "#d9cf8d", cvd))}
          {o && form(o, cvdColor("ct", "#a9cbe8", cvd))}
        </div>
      </div>
      {o && (
        <div className="sc-dec">
          <span className="lg-sig">{t("scout2.deciding")}</span>
          <p>
            {aimClose ? `${t("scout2.aimClose")} ` : ""}
            {t("scout2.decidingLine", { stat: t(`lineup.${deciding}`), a: shown(known(p, deciding)), name: o.name, b: o.stats[deciding] })}
          </p>
        </div>
      )}
      {trial && (
        <div className="row sc-actions">
          {k !== "seen" && <BusyButton className="lg-go" busy={busy(`career:tryout:${p.id}:night`)} label={t("scout2.invite")} busyLabel={t("tryouts.settingUp")} disabled={tryoutOn} onClick={() => act("night")} />}
          {k === "unknown" && <BusyButton className="btn sc-btn" busy={busy(`career:tryout:${p.id}:report`)} label={t("scout2.report")} busyLabel={t("night.saving")} onClick={() => act("report")} />}
          <BusyButton className="btn sc-btn" busy={busy(`career:tryout:${p.id}:sign`)} label={t(gk("tryouts.sign", p.g))} busyLabel={t("night.saving")} disabled={!!info && c.players.filter((x) => x.clan === c.clan.id).length >= info.max} onClick={() => act("sign")} />
        </div>
      )}
      {trial && tryoutOn && <p className="lg-small lg-dim">{t("tryouts.oneOn")}</p>}
    </section>
  );
}

/** What the next opponent ran before (their plans by side, from your nights and their league
 *  matches), and the coach's read of it */
export function ScoutReport({ c, s }: { c: CareerData; s: Scout }) {
  const { t } = useT("career");
  const clan = c.others.find((o) => o.id === s.clan);
  const name = clan?.name ?? s.clan;
  const side = (picks: Scout["t"], rounds: number, label: string, cls: string) =>
    rounds > 0 && (
      <div className="career-scout-side sc-side">
        <h3 className={cls}>{label}</h3>
        <ul>
          {picks.slice(0, 3).map((p) => (
            <li key={p.plan}>
              <span className="sc-pbar"><i style={{ width: `${Math.round((p.runs / rounds) * 100)}%` }} /></span>
              <b>{p.plan}</b> <span className="lg-dim lg-small">{t("scout.runs", { runs: p.runs, of: rounds, won: p.won })}</span>
            </li>
          ))}
        </ul>
      </div>
    );
  return (
    <section className="lg-box career-scout sc-habits">
      <div className="sc-habits-head">
        {clan && <Crest clan={clan} size={46} />}
        <div>
          <h2 className="lg-h2">{t("scout2.habits", { clan: name })}</h2>
          <p className="lg-small lg-dim">{t("scout.note", { nights: s.nights, matches: s.matches })}</p>
        </div>
      </div>
      <div className="career-scout-sides sc-sides">
        {side(s.t, s.t_rounds, t("scout.onT"), "T")}
        {side(s.ct, s.ct_rounds, t("scout.onCT"), "CT")}
      </div>
      {s.t_site && <p className="sc-read">{t("scout.read", { site: s.t_site, clan: name })}</p>}
    </section>
  );
}
