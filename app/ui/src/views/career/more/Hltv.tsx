// HLTV viewers (mockup v6 09-hltv-viewers, rep.rs view): the next big night with its expected
// crowd and why it's that big, the season's crowds, reputation and the local sponsor. The Week's
// day card shows the same expected crowd (HltvLine).
import { fmtDate, useT } from "../../../i18n";
import { localName } from "../Fund";
import { Crest } from "../art";
import type { TabProps } from "../tabProps";
import type { Night, View } from "../types";
import { clanName, clanOf, goTo, roundName, timeOf, weekDays } from "../weekKit";
import "../week.css";
import "./league-more.css";
import { RepMeter } from "./Claim";
import { featureOn } from "./Links";
import { kindOf, more, nightKind, num } from "./leagueKit";
import { divName } from "../league/names";

/** "HLTV: about 1,000 expected" on the next big night's day card (Week) */
export function HltvLine({ n, view }: { n: Night; view: View }) {
  const { t } = useT("career");
  const ex = view.more?.rep.expected;
  if (!view.more || !featureOn(view, "hltv") || !ex || ex.night !== n.id || n.state === "done") return null;
  return (
    <span className="lg-hltv wk-sm" data-hltv={n.id}>
      <span className="lg-dot" aria-hidden="true" />
      {t("moreLeague.hltv.expectedLine", { n: num(roundTo(ex.viewers)) })}
    </span>
  );
}
/** "about 1,000": rounded to a friendly number */
const roundTo = (v: number) => (v >= 1000 ? Math.round(v / 100) * 100 : v >= 200 ? Math.round(v / 10) * 10 : v);

/** a night's name in a crowd list: "vs Rampage Gaming", "Go4Frags Cup semifinal" */
function crowdName(t: ReturnType<typeof useT>["t"], view: View, n: Night) {
  if (kindOf(n) === "cup") return `${more(n).cupName ?? ""} ${nightKind(t, n).toLowerCase()}`.trim();
  return t("moreLeague.hltv.vs", { clan: clanName(view.career, n.vs) });
}

export default function Hltv({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const rep = view.more?.rep;
  const ex = rep?.expected ?? null;
  const night = ex?.night ? c.nights.find((x) => x.id === ex.night) : undefined;
  const done = c.nights.filter((x) => x.state === "done" && (more(x).viewers ?? 0) > 0);
  const last = done[done.length - 1];
  const record = Math.max(0, ...done.map((x) => more(x).viewers ?? 0));
  const division = divName(t, c, c.league?.division);
  const { days } = weekDays(c, view.clock);
  const day = night ? days.find((d) => d.items.some((x) => x.kind === "night" && x.n.id === night.id)) : undefined;
  const dayName = day?.date ? fmtDate(day.date, { weekday: "long" }) : "";
  const vs = night ? clanOf(c, night.vs) : undefined;
  const live = night && (night.state === "playing" || night.state === "simulating") && view.live?.phase === "live" ? view.live : null;
  const sub = night ? [roundName(c, night) || nightKind(t, night), night.map, night.at ? timeOf(night.at) : ""].filter(Boolean).join(", ") : "";
  return (
    <div className="wk-page lgm" data-more="Hltv">
      <section className="wk-hdr">
        <div>
          <h2>{night ? t("moreLeague.hltv.title", { day: dayName || nightKind(t, night), clan: vs?.name ?? night.vs }) : t("moreLeague.hltv.titleNone")}</h2>
          <p className="wk-dim">{night ? `${sub}. ${t("moreLeague.hltv.sub", { n: num(roundTo(ex!.viewers)) })}` : t("moreLeague.hltv.subNone")}</p>
        </div>
      </section>
      <div className="lg-mcard">
        <div className="ms">
          {night ? (
            <div className="lg-mvs">
              <div>
                <Crest clan={c.clan} size={70} />
                <b>{c.clan.name}</b>
              </div>
              <span className="lg-sc">{live ? `${live.score[0]} : ${live.score[1]}` : t("moreLeague.hltv.versus")}</span>
              <div className="r">
                {vs && <Crest clan={vs} size={70} />}
                <b>{vs?.name ?? night.vs}</b>
              </div>
            </div>
          ) : (
            <p className="wk-dim">{t("moreLeague.hltv.noNext")}</p>
          )}
          <div className="lg-tv">
            <span className="dot" aria-hidden="true" />
            <b>{num(ex?.viewers ?? (last ? more(last).viewers ?? 0 : 0))}</b>
            <span>
              {[ex ? t("moreLeague.hltv.expected") : t("moreLeague.hltv.lastCrowd"), ex && last ? t("moreLeague.hltv.lastTime", { n: num(more(last).viewers ?? 0) }) : "", record > 0 ? t("moreLeague.hltv.record", { division, n: num(record) }) : ""].filter(Boolean).join(" · ")}
            </span>
          </div>
          <Spark nights={done} />
          <p className="lg-note">{t("moreLeague.hltv.note")}</p>
        </div>
        <div className="lg-side2">
          <h2>{t("moreLeague.hltv.whyTitle")}</h2>
          {ex ? (
            <ul className="lg-why2">
              {ex.why.map(([k, v]) => (
                <li key={k} data-why={k}>
                  {t(`moreLeague.hltv.why.${k}`, { division, clan: vs?.name ?? "", word: t(`moreLeague.rep.word.${rep!.word}`) })}
                  <b>{`+${num(v)}`}</b>
                </li>
              ))}
            </ul>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.hltv.whyNone")}</p>
          )}
          <div className="lg-offer">
            <span className="lg-tag ct" style={{ justifySelf: "start" }}>{t("moreLeague.hltv.after")}</span>
            <b>{t("moreLeague.hltv.bigTitle")}</b>
            <span className="wk-sm wk-dim">{t("moreLeague.hltv.big", { n: num(rep?.bigCrowd ?? 1000) })}</span>
          </div>
        </div>
      </div>
      <div className="lg-g3 lg-mt">
        <div className="wk-box">
          <h2>{t("moreLeague.hltv.sponsorTitle")}</h2>
          <p>
            {rep && rep.seasonAvg > 0 ? (
              <>
                {t("moreLeague.hltv.avg")} <b>{t("moreLeague.hltv.avgN", { n: num(rep.seasonAvg) })}</b>.{" "}
              </>
            ) : (
              <>{t("moreLeague.hltv.avgNone")} </>
            )}
            {view.money?.sponsor ? t("moreLeague.hltv.realSponsor") : view.money?.sponsorGone ? t("money.sponsorGoneText", { need: view.money.sponsorGone.winsNeeded ?? 3, run: view.money.sponsorGone.winRun ?? 0 }) : t("moreLeague.hltv.sponsorText", { division })}
          </p>
          {!view.money?.sponsor && !view.money?.sponsorGone && (
            <div className="lg-offer lg-mt8">
              <b>{rep?.localSponsor ? localName("moreLeague.hltv.sponsors", rep.localSponsor.who) : t("moreLeague.hltv.localName")}</b>
              <span className="wk-sm">{rep?.localSponsor ? t("moreLeague.hltv.localHas", { pays: rep.localSponsor.pays }) : t("moreLeague.hltv.localWants", { pays: 6, n: num(rep?.sponsorAvg ?? 360) })}</span>
            </div>
          )}
          {rep && <RepMeter rep={rep.rep} word={rep.word} />}
        </div>
        <div className="wk-box">
          <h2>{t("moreLeague.hltv.dayTitle")}</h2>
          {night ? (
            <div className="lg-dayc">
              <header>
                <b>{day?.date ? fmtDate(day.date, { weekday: "short" }) : ""}</b>
                <span className="wk-dim">{day?.date ? fmtDate(day.date, { month: "short", day: "numeric" }) : ""}</span>
              </header>
              <span className="wk-kind lg-sig">{nightKind(t, night)}</span>
              <span>{[vs?.name ?? night.vs, night.map, night.at ? timeOf(night.at) : ""].filter(Boolean).join(", ")}</span>
              <HltvLine n={night} view={view} />
              <button type="button" className="wk-btn wk-small" style={{ justifySelf: "start" }} onClick={() => goTo(openTab, "night", night.id)}>{t("week2.getReady")}</button>
            </div>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.hltv.noNext")}</p>
          )}
        </div>
        <div className="wk-box">
          <h2>{t("moreLeague.hltv.crowdsTitle")}</h2>
          {night || done.length ? (
            <table className="lg-tbl">
              <thead>
                <tr>
                  <th>{t("moreLeague.hltv.match")}</th>
                  <th className="n">{t("moreLeague.hltv.viewers")}</th>
                </tr>
              </thead>
              <tbody>
                {night && ex && (
                  <tr>
                    <td>{`${crowdName(t, view, night)} ${t("moreLeague.hltv.next")}`}</td>
                    <td className="n lg-sig">{t("moreLeague.hltv.about", { n: num(roundTo(ex.viewers)) })}</td>
                  </tr>
                )}
                {[...done].reverse().slice(0, 8).map((x) => (
                  <tr key={x.id}>
                    <td>{crowdName(t, view, x)}</td>
                    <td className="n">{num(more(x).viewers ?? 0)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.hltv.crowdsNone")}</p>
          )}
        </div>
      </div>
    </div>
  );
}

/** The season's crowds night by night (a line, filled under) */
function Spark({ nights }: { nights: Night[] }) {
  const { t } = useT("career");
  const vs = nights.map((n) => more(n).viewers ?? 0);
  if (vs.length < 2) return null;
  const max = Math.max(...vs) || 1;
  const pts = vs.map((v, i) => `${((i / (vs.length - 1)) * 600).toFixed(1)} ${(64 - (v / max) * 56).toFixed(1)}`);
  const line = `M${pts.join(" L")}`;
  return (
    <svg className="lg-spark" viewBox="0 0 600 70" preserveAspectRatio="none" role="img" aria-label={t("moreLeague.hltv.sparkLabel", { from: num(vs[0]), to: num(vs[vs.length - 1]), count: vs.length })}>
      <path d={`${line} L600 70 L0 70Z`} fill="rgba(217,207,141,.18)" />
      <path d={line} fill="none" stroke="#d9cf8d" strokeWidth="2" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}
