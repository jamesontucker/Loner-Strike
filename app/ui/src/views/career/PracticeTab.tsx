// The Practice tab (mockup v5 14-practice): the week's scrim night and #find-a-scrim, the
// practice to put on (a dry run, the booked scrim, or a sparring team playing a style), the plans
// to drill, how well each player knows each plan (knows.rs), and the coach on the last night.
import { useEffect, useRef, useState } from "react";
import { postJson, useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { Crest } from "./art";
import { Portrait } from "./models";
import { clockOf, gk, rulesLine, when } from "./parts";
import { goTo, nightOf, weekDays } from "./weekKit";
import type { TabProps } from "./tabProps";
import { failed, type Career as CareerData, type Fail, type Night, type View } from "./types";
import "./league.css";
import "./practice.css";
import { divName } from "./league/names";
import { EarlierButton, seasonName, useEarlier, withEarlier } from "./earlier";

/** What a round of practice teaches (knows.rs): a dry run 6, a scrim 5; plans not run that week fade 2 */
const RATE = { dryrun: 6, spar: 5 } as const;
const FADE = 2;
const FLOOR = 20;

type Kind = "dryrun" | "scrim" | "spar";

/** The plans your side ran since the last match night (knows.rs used_this_week, up to now) */
function usedThisWeek(c: CareerData) {
  const used = new Set<string>();
  for (const n of c.nights) {
    if (n.state !== "done") break;
    if (n.kind === "match") used.clear();
    for (const r of n.result?.log ?? []) {
      const yoursT = (r.w === 0 && r.side === "T") || (r.w === 1 && r.side === "CT");
      const p = r.plans?.[yoursT ? 0 : 1];
      if (p) used.add(p);
    }
  }
  return used;
}

export default function PracticeTab({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const k = view.knows;
  const name = (id: string) => (id === c.clan.id ? c.clan.name : c.others.find((o) => o.id === id)?.name ?? id);
  const clan = (id: string) => (id === c.clan.id ? c.clan : c.others.find((o) => o.id === id) ?? { id, name: id });
  const upcoming = c.nights.filter((n) => n.state !== "done");
  const nextMatch = upcoming.find((n) => n.kind === "match");
  // the week's scrim nights (up to the next match), and a practice night already on
  const scrims = upcoming.slice(0, nextMatch ? upcoming.indexOf(nextMatch) : 3).filter((n) => n.kind === "scrim" && !n.practice);
  const booked = scrims[0];
  const practiceOn = upcoming.find((n) => n.practice);
  const [kind, setKind] = useState<Kind>(booked ? "scrim" : "dryrun");
  const [findOpen, setFindOpen] = useState(false);
  const [style, setStyle] = useState(view.styles?.includes("rival") ? "rival" : view.styles?.[0] ?? "plain");
  const [drill, setDrill] = useState<string[]>([]);
  // the night's day as the Week tab shows it (own pace: the in-world week's calendar)
  const days = weekDays(c, view.clock).days;
  const day = (n?: Night) => {
    if (n && view.clock?.pace === "realtime" && n.starts) return when(n.starts).split(",")[0];
    const d = n && days.find((x) => x.items.some((i) => nightOf(i)?.id === n.id));
    return d?.date ? fmtDate(d.date, { weekday: "long" }) : t("practice2.thursday");
  };
  const map = nextMatch?.map ?? booked?.map ?? "";
  const key = `career:practice:${c.id}`;
  // Set up and go to the night: the night's own page, where it's played (Practice never starts one)
  const start = () => {
    if (kind === "scrim") return booked ? goTo(openTab, "night", booked.id) : openTab("week");
    run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/practice`, { what: kind, style: kind === "spar" ? style : "", drill }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("practice.added"));
      const night = v.career.nights.find((n) => n.practice && n.state !== "done");
      if (night) goTo(openTab, "night", night.id);
      else openTab("week");
    }, t("night.saving"));
  };
  const rival = c.league?.rival ? name(c.league.rival) : "";
  const sides = k?.sides ?? {};
  const used = usedThisWeek(c);
  const playing = new Set(c.players.filter((p) => p.clan === c.clan.id && !p.bench).map((p) => p.id));
  const bench = c.players.filter((p) => p.clan === c.clan.id && p.bench);
  /** what a plan should gain (ticked, for those who play) or lose (unused) this week */
  const delta = (id: string, plan: string, level: number) => {
    if (kind !== "scrim" && drill.includes(plan) && playing.has(id)) {
      const side = sides[plan] ?? "T";
      const same = drill.filter((d) => (sides[d] ?? "T") === side).length || 1;
      const rounds = (kind === "dryrun" ? 8 : 12) / 2 / same;
      return Math.min(100 - level, Math.round(rounds * RATE[kind]));
    }
    if (!used.has(plan) && !drill.includes(plan)) return -Math.min(FADE, Math.max(0, level - FLOOR));
    return 0;
  };
  return (
    <div className="stack pr">
      <section className="pr-hdr">
        <h2>{t("practice.title")}</h2>
        {/* (careerux: the steps' rules behind "How it works") */}
        <details className="pr-how">
          <summary>{t("practice2.howItWorks")}</summary>
          <p className="lg-dim">
            {t("practice2.headA", { day: day(booked) })} <abbr className="pr-term" title={t("practice2.scrimTerm")}>{t("practice2.scrim")}</abbr> {t("practice2.headB")}{" "}
            <b>1</b> {t("practice2.step1")} <b>2</b> {t("practice2.step2")} <b>3</b> {t("practice2.step3")} {t("practice2.headC")}
          </p>
        </details>
      </section>
      {/* (a scrim already booked: #find-a-scrim is one line; open it to post or look at offers) */}
      {booked && !findOpen ? (
        <p className="lg-box pr-booked">
          <span>{t("practice2.bookedLine", { clan: name(booked.vs), day: day(booked) })}</span>
          <button type="button" className="link inline" onClick={() => setFindOpen(true)}>{t("practice2.openFind")}</button>
        </p>
      ) : (
      <div className="pr-top">
        <FindScrim view={view} setView={setView} booked={booked} map={map} day={day(booked)} />
        <section className="lg-box pr-offs">
          <h2 className="lg-h2">{t("practice2.offers", { day: day(booked) })}</h2>
          <ul>
            {scrims.map((n) => <Offer key={n.id} c={c} n={n} clan={clan(n.vs)} />)}
            {practiceOn && <Offer c={c} n={practiceOn} clan={clan(practiceOn.vs)} />}
          </ul>
          {!scrims.length && !practiceOn && <p className="lg-dim">{t("practice2.noOffers")}</p>}
        </section>
      </div>
      )}
      <div className="pr-under">
        <section className="lg-box pr-setup">
          <h2 className="lg-h2">{t("practice2.setup")}</h2>
          <div className="pr-opts" role="radiogroup" aria-label={t("practice2.setup")}>
            {(["dryrun", "scrim", "spar"] as Kind[]).map((x) => (
              <button key={x} type="button" role="radio" aria-checked={kind === x} className="pr-opt" disabled={x === "scrim" && !booked} onClick={() => setKind(x)}>
                <b>{t(`practice2.kinds.${x}.name`)}</b>
                <span>{x === "scrim" ? (booked ? t("practice2.kinds.scrim.booked", { clan: name(booked.vs), day: day(booked), rounds: booked.maxrounds }) : t("practice2.kinds.scrim.noneWhy")) : t(`practice2.kinds.${x}.text`)}</span>
              </button>
            ))}
          </div>
          {kind === "spar" && (
            <div className="pr-rl">
              <span className="lg-dim lg-small" id="pr-style">{t("practice.styleLabel")}</span>
              <div className="pr-seg" role="radiogroup" aria-labelledby="pr-style">
                {(view.styles ?? []).map((s) => (
                  <button key={s} type="button" role="radio" aria-checked={style === s} onClick={() => setStyle(s)}>
                    {s === "rival" && rival ? t("practice2.like", { clan: rival }) : t(`practice.styles.${s}`)}
                    {s === "rival" && <small>{t("practice2.fromScouting")}</small>}
                  </button>
                ))}
              </div>
            </div>
          )}
          {map && (
            <div className="pr-rl">
              <span className="lg-dim lg-small">{t("practice2.map")}</span>
              <div className="pr-seg"><button type="button" aria-pressed="true" disabled>{map}</button></div>
              <span className="lg-dim lg-small">{t("practice2.mapNote")}</span>
            </div>
          )}
          {kind !== "scrim" && (
            <div className="pr-rl">
              <span className="lg-dim lg-small" id="pr-drill">{t("practice2.drill")}</span>
              {k && k.plans.length ? (
                <div className="pr-drills" role="group" aria-labelledby="pr-drill">
                  {k.plans.map((p) => (
                    <label key={p} className="pr-ck">
                      <input type="checkbox" checked={drill.includes(p)} onChange={(e) => setDrill(e.target.checked ? [...drill, p] : drill.filter((d) => d !== p))} />
                      <span className="pr-box" aria-hidden="true" />
                      <span>{p}</span>
                      {sides[p] && <small className={sides[p]}>{sides[p]}</small>}
                    </label>
                  ))}
                </div>
              ) : (
                <span className="lg-small lg-dim">{t("practice2.drillNone")}</span>
              )}
              {k && k.plans.length > 0 && <span className="lg-small lg-dim">{t("practice2.drillNote")}</span>}
            </div>
          )}
          {kind === "scrim" && <p className="lg-small lg-dim">{t("practice2.scrimPlans")}</p>}
          {practiceOn && <p className="lg-small career-warn">{t("practice.onNow")}</p>}
          <div className="pr-golive">
            <BusyButton className="lg-go" busy={busy(key)} label={t(`practice2.start.${kind}`)} busyLabel={t("night.saving")} disabled={kind !== "scrim" && !!practiceOn} onClick={start} />
          </div>
        </section>
        <section className="lg-box pr-knows">
          <h2 className="lg-h2">{t("practice2.knows")}</h2>
          <p className="lg-small lg-dim pr-note">{t("practice2.knowsNote")}</p>
          {k && k.plans.length ? (
            <div className="pr-kwrap">
              <table className="pr-kgrid" aria-label={t("practice.knowsTitle")}>
                <thead>
                  <tr>
                    <th scope="col"><span className="pr-hide">{t("result.cols.name")}</span></th>
                    {k.plans.map((p) => (
                      <th key={p} scope="col" className={drill.includes(p) ? "lg-sig" : ""}>
                        {p}
                        {sides[p] && <small className={sides[p]}>{sides[p]}</small>}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {k.rows.map((r) => (
                    <tr key={r.id}>
                      <th scope="row"><span className="pr-kn"><Portrait id={r.id} name={r.name} game={c.game} size={30} /><b>{r.name}</b></span></th>
                      {r.levels.map((v, i) => {
                        const d = delta(r.id, k.plans[i], v);
                        return (
                          <td key={i} title={`${r.name}, ${k.plans[i]}: ${v}`}>
                            <div className="pr-kc">
                              <u><i style={{ width: `${v}%`, background: v < 40 ? "var(--bad, #f2b09a)" : v < 65 ? "var(--signal)" : "var(--ok)" }} /></u>
                              <b>{v}</b>
                              <small className={d > 0 ? "ok" : d < 0 ? "bad" : "lg-dim"}>{d > 0 ? `+${d}` : d < 0 ? `−${-d}` : "·0"}</small>
                            </div>
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="lg-dim">{t("practice.knowsNone", { start: k?.start ?? 35 })}</p>
          )}
          <p className="lg-small lg-dim pr-note">
            {t("practice2.knowsLegend")}
            {bench.length > 0 && ` ${t("practice2.bench", { name: bench.map((p) => p.name).join(", "), count: bench.length })}`}
          </p>
        </section>
        <CoachBox c={c} name={name} />
      </div>
    </div>
  );
}

/** One offer for the week's scrim night: the clan, its region, when you play them in the league */
function Offer({ c, n, clan }: { c: CareerData; n: Night; clan: { id: string; name: string; tag?: string; colors?: string[]; logo?: unknown; region?: string } }) {
  const { t } = useT("career");
  const fx = c.league?.fixtures.find((f) => !f.score && f.stage === "league" && ((f.a === c.clan.id && f.b === n.vs) || (f.b === c.clan.id && f.a === n.vs)));
  return (
    <li className="pr-off acc">
      <Crest clan={clan} size={44} />
      <div>
        <b>{n.practice ? t(`practice2.kinds.${n.practice === "spar" ? "spar" : "dryrun"}.name`) : clan.name}</b>
        <span className="lg-small lg-dim">
          {n.practice ? (n.style ? rulesLine(n, c) : t("practice2.dryOn", { map: n.map })) : t("practice2.offerLine", { region: clan.region ? t(`regions.${clan.region}`) : "", map: n.map, rounds: n.maxrounds })}
        </span>
        {fx && <span className="lg-small lg-sig">{t("practice2.sameClan", { week: fx.week })}</span>}
      </div>
      <span className="lg-sig pr-acc2">{t("practice2.booked")}</span>
    </li>
  );
}

/** #find-a-scrim: the channel's log, and lines to post in it */
function FindScrim({ view, setView, booked, map, day }: { view: View; setView: (v: View) => void; booked?: Night; map: string; day: string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const chan = "#find-a-scrim";
  const now = c.messages.filter((m) => m.chan === chan);
  // (the channel in the seasons before, read when asked: earlier.tsx)
  const earlier = useEarlier(view);
  const lines = withEarlier(earlier.older, chan, now, seasonName(t, { season: c.season, year: c.year }));
  const log = useRef<HTMLDivElement>(null);
  useEffect(() => {
    log.current?.scrollTo({ top: log.current.scrollHeight });
  }, [now.length]);
  const nick = (who: string) => (who === "you" ? `[${c.clan.tag}]${t("locker.you")}` : c.players.find((p) => p.id === who)?.name ?? who);
  const nextMatch = c.nights.find((n) => n.state !== "done" && n.kind === "match");
  const foe = nextMatch ? (c.others.find((o) => o.id === nextMatch.vs)?.name ?? "").toLowerCase() : "";
  const division = divName(t, c, c.league?.division).toLowerCase();
  const posts = [
    foe ? t("practice2.post1", { tag: c.clan.tag, day: day.toLowerCase(), map, division, foe }) : t("practice2.post1Free", { tag: c.clan.tag, day: day.toLowerCase(), map, division }),
    ...(booked ? [t("practice2.post2", { clan: (c.others.find((o) => o.id === booked.vs)?.name ?? "").toLowerCase(), map: booked.map })] : []),
  ];
  const post = (text: string, i: number) =>
    run(`career:post:${i}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/say`, { chan, to: "", text, event: null, labels: [], history: [], memories: [] }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("practice2.posted"));
    }, t("locker.sending"));
  return (
    <section className="pr-fsc" aria-label={chan}>
      <div className="pr-ttl"><b>{chan}</b><span>{t("practice2.topic")}</span></div>
      <div className="pr-log" ref={log} role="log">
        <EarlierButton e={earlier} />
        {lines.map((l, i) => {
          if (l.kind === "season") return <div key={`s${i}`} className="pr-ln pr-sys career-irc-season">— {l.name} —</div>;
          const m = l.m;
          const text = t(gk(m.key, m.args?.g, m.args?.off), { ...(m.args as Record<string, string>), chan: chan.slice(1) });
          return (
            <div key={i} className="pr-ln">
              <time>[{clockOf(m.n)}]</time>
              {m.who === "*" ? <span className="pr-sys">* {text}</span> : <><b className={m.who === "you" ? "you" : ""} style={m.who === "you" ? undefined : { color: NICK[hashNick(m.who) % NICK.length] }}>&lt;{nick(m.who)}&gt;</b> {text}</>}
            </div>
          );
        })}
      </div>
      <div className="pr-talk">
        <p>{t("practice2.postIn", { chan })}</p>
        {posts.map((p, i) => (
          <button key={i} type="button" disabled={busy(`career:post:${i}`)} onClick={() => post(p, i)}>
            <kbd>{i + 1}</kbd>{busy(`career:post:${i}`) ? <><span className="spinner" aria-hidden="true" /> {t("locker.sending")}</> : p}
          </button>
        ))}
      </div>
    </section>
  );
}

const NICK = ["#8fd18f", "#e0a96d", "#b7a2e0", "#7fc4d8", "#e08f8f", "#d8cf7f", "#9fd8b8"];
const hashNick = (s: string) => [...s].reduce((h, ch) => (h * 31 + ch.charCodeAt(0)) >>> 0, 7);

/** The coach on your last night with notes */
function CoachBox({ c, name }: { c: CareerData; name: (id: string) => string }) {
  const { t } = useT("career");
  const last = [...c.nights].reverse().find((n) => n.state === "done" && (n.result?.coach?.length ?? 0) > 0);
  const r = last?.result;
  return (
    <section className="lg-box pr-coach">
      <h2 className="lg-h2">{last ? t(`practice2.coachTitle.${last.kind === "match" ? "match" : last.practice ? "practice" : "scrim"}`) : t("practice2.coachTitle.none")}</h2>
      {last && r ? (
        <>
          <p className="lg-small lg-dim pr-coach-sub">{t(r.score[0] > r.score[1] ? "practice2.coachWon" : r.score[0] < r.score[1] ? "practice2.coachLost" : "practice2.coachDrew", { clan: name(last.vs), map: r.map || last.map, us: r.score[0], them: r.score[1] })}</p>
          <ol className="pr-coachl">
            {r.coach!.slice(0, 4).map((n, i) => (
              <li key={i}>
                <span className={`pr-pin ${n.kind === "cost" ? "bad" : n.kind === "keep" ? "ok" : ""}`}>{i + 1}</span>
                <span><b>{t(`result.coachKind.${n.kind}`)}.</b> {t(n.key, n.args as Record<string, string>)}</span>
              </li>
            ))}
          </ol>
        </>
      ) : (
        <p className="lg-dim">{t("practice2.coachNone")}</p>
      )}
    </section>
  );
}
