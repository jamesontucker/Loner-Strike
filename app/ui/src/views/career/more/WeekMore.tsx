// The Career additions on the Week (mockup v6 11-burnout-rest, 09 day card, 12 cup days): rest
// nights as day cards with their Rest button (own pace: one click, never a wait), the header's
// "Rest and go on to <the next real night>", cup nights' names, the expected HLTV crowd, "Rest
// instead" for a scrim when someone is worn out, and how tired everyone is. Week.tsx renders these.
import { postJson, useActions } from "../../../api";
import { fmtDate, useT } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import { slug } from "../parts";
import { recentClan } from "../earlier";
import type { TabProps } from "../tabProps";
import { failed, type Night, type View } from "../types";
import { goTo, weekDays, type Day } from "../weekKit";
import "./league-more.css";
import { useMoreAct } from "./api";
import { HltvLine } from "./Hltv";
import { kindOf, more, nextReal, nightKind, postText } from "./leagueKit";
import { featureOn } from "./Links";
import type { MoreReply } from "./api";

/** the day a night falls on this week ("Sunday"), or "" */
function dayOf(days: Day[], n: Night | undefined, style: "long" | "short" = "long") {
  const d = n ? days.find((x) => x.items.some((i) => i.kind === "night" && i.n.id === n.id)) : undefined;
  return d?.date ? fmtDate(d.date, { weekday: style }) : "";
}

/** a day card's class for a night of the Career additions (else the night's own kind) */
export const dayKind = (n: Night) => (kindOf(n) === "rest" ? `rest lg-rest ${n.state}` : kindOf(n) === "cup" ? "lg-cup" : n.kind);

/** A rest night on its day card */
export function RestNight({ n, view, setView, isNow }: { n: Night; view: View; setView: (v: View) => void; isNow: boolean }) {
  const { t } = useT("career");
  const c = view.career;
  const { act, busy } = useMoreAct(view, setView);
  const realtime = view.clock?.pace === "realtime";
  const { days } = weekDays(c, view.clock);
  const after = c.nights.slice(c.nights.indexOf(n) + 1).find((x) => x.state !== "done" && kindOf(x) !== "rest");
  const day = dayOf(days, after) || (after ? nightKind(t, after).toLowerCase() : "");
  return (
    <div className="wk-night lg-restn" data-rest={n.id}>
      <span className="wk-kind">{t("moreLeague.week.restNight")}</span>
      <span className="lg-zz" aria-hidden="true">zz</span>
      {n.state === "done" ? (
        <p className="wk-sm wk-dim">{t(more(n).wasScrim ? "moreLeague.week.restedInstead" : "moreLeague.week.rested")}</p>
      ) : realtime ? (
        <p className="wk-sm">{t("moreLeague.week.restClock")}</p>
      ) : isNow ? (
        <>
          <p className="wk-sm">{t("moreLeague.week.restNow")}</p>
          <div className="wk-row">
            <BusyButton className="wk-go lg-restb" busy={busy("more:rest")} label={t("moreLeague.week.rest")} busyLabel={t("moreLeague.week.resting")} onClick={() => act({ do: "rest" }, "more:rest", t("moreLeague.week.resting"))} />
          </div>
        </>
      ) : (
        <p className="wk-sm">{day ? t("moreLeague.week.restLater", { day }) : t("moreLeague.week.restLaterNone")}</p>
      )}
    </div>
  );
}

/** The header's call when tonight is a rest night. Own pace: "Rest and go on to Sunday" rests
 *  every rest night before the next real night (one click), then opens that night. Real time: the
 *  rest night passes on the clock; the button gets the next real night ready. */
export function RestUpNext({ view, setView, openTab, tonight }: { view: View; setView: (v: View) => void; openTab: TabProps["openTab"]; tonight: Night }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const { days } = weekDays(c, view.clock);
  const real = nextReal(c);
  const realDay = dayOf(days, real) || (real ? nightKind(t, real).toLowerCase() : "");
  const realtime = view.clock?.pace === "realtime";
  const key = `more:restOn:${c.id}`;
  const restOn = () =>
    run(key, async () => {
      let v: View = view;
      // (each rest night before the next real one; the server says when the next isn't one)
      for (let i = 0; i < 7; i++) {
        const next = v.career.nights.find((x) => x.state !== "done");
        if (!next || kindOf(next) !== "rest") break;
        const r = await postJson<MoreReply | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/more`, { do: "rest" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
        if (failed(r)) return toast(r.error, true);
        v = r;
        setView(r);
      }
      const go = v.career.nights.find((x) => x.state !== "done");
      if (go) goTo(openTab, "night", go.id);
    }, t("moreLeague.week.resting"));
  return (
    <div className="wk-row wk-upnext" data-rest-cta="">
      <span className="wk-dim wk-sm">{t("week2.upNext", { day: dayOf(days, tonight), kind: t("moreLeague.week.restNight").toLowerCase() })}</span>
      {realtime ? (
        real && <button type="button" className="wk-go" onClick={() => goTo(openTab, "night", real.id)}>{t("week2.getReadyFor", { day: realDay })}</button>
      ) : (
        <BusyButton className="wk-go" busy={busy(key)} label={real ? t("moreLeague.week.restOn", { day: realDay }) : t("moreLeague.week.rest")} busyLabel={t("moreLeague.week.resting")} onClick={restOn} />
      )}
    </div>
  );
}

/** Under a night's kind on its card: a cup night's cup, the expected HLTV crowd, and "Rest instead"
 *  for the next scrim when someone of yours is worn out */
export function MoreNightLine({ n, view, setView }: { n: Night; view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const c = view.career;
  const { act, busy } = useMoreAct(view, setView);
  if (!view.more) return null;
  const worn = view.more.rest.restHint;
  const firstScrim = c.nights.find((x) => x.state !== "done" && kindOf(x) !== "rest");
  const restInstead = kindOf(n) === "scrim" && n.state === "next" && firstScrim?.id === n.id && worn.length > 0 && featureOn(view, "burnout");
  const names = worn.map((id) => c.players.find((p) => p.id === id)?.name ?? id);
  return (
    <>
      {kindOf(n) === "cup" && more(n).cupName && <span className="lg-cupname">{more(n).cupName}</span>}
      <HltvLine n={n} view={view} />
      {restInstead && (
        <span className="wk-row" data-rest-instead={n.id}>
          <span className="lg-worn">{t("moreLeague.week.wornOut", { names: names.join(", "), count: names.length })}</span>
          <BusyButton className="wk-btn wk-small" busy={busy("more:restInstead")} label={t("moreLeague.week.restInstead")} busyLabel={t("night.saving")} onClick={() => act({ do: "restInstead", night: n.id }, "more:restInstead", t("night.saving"))} />
        </span>
      )}
    </>
  );
}

/** How tired they are, what makes them tired, what a rest night does, and the clan's chatter */
export function RestPanels({ view }: { view: View }) {
  const { t } = useT("career");
  const c = view.career;
  const rest = view.more?.rest;
  // (careerux: on Home only when someone is tired; fresh bars say nothing)
  if (!rest || !featureOn(view, "burnout") || !rest.players.some((p) => p.word === "tired" || p.word === "worn")) return null;
  const realtime = view.clock?.pace === "realtime";
  const { days } = weekDays(c, view.clock);
  const nextRest = c.nights.find((x) => x.state !== "done" && kindOf(x) === "rest");
  const restDay = dayOf(days, nextRest);
  const name = (id: string) => c.players.find((p) => p.id === id)?.name ?? id;
  // (a new season's first week: the last lines before it, with their season: earlier.tsx)
  const chat = recentClan(view, t, 3, (m) => !!m.who && m.who !== "*");
  const line = (p: { id: string; tired: number; word: string }) =>
    p.word === "worn" ? t(restDay ? "moreLeague.tired.wornDay" : "moreLeague.tired.worn", { day: restDay }) : p.word === "tired" ? t("moreLeague.tired.tired") : p.tired < 20 ? t("moreLeague.tired.fresh") : t("moreLeague.tired.fine");
  return (
    <div className="lgm lg-week" data-rest-panels="">
      {realtime && <p className="lg-note">{t("moreLeague.week.realtimeNote")}</p>}
      <div className="wk-box">
        <h2>{t("moreLeague.tired.title")}</h2>
        <div className="lg-tired">
          <div data-tired="you">
            <b>{t("locker.you")}</b>
            <div className="m" aria-hidden="true"><i style={{ width: "0%" }} /></div>
            <small>{t("moreLeague.tired.you")}</small>
          </div>
          {rest.players.map((p) => (
            <div key={p.id} data-tired={p.id}>
              <b>{name(p.id)}</b>
              <div className="m" role="meter" aria-label={t("moreLeague.tired.meter", { name: name(p.id) })} aria-valuemin={0} aria-valuemax={100} aria-valuenow={p.tired}>
                <i className={p.word === "worn" ? "h" : p.word === "tired" ? "w" : ""} style={{ width: `${Math.max(0, Math.min(100, p.tired))}%` }} />
              </div>
              <small className={p.word === "worn" ? "bad" : ""}>{line(p)}</small>
            </div>
          ))}
        </div>
      </div>
      <details className="hm-how">
        <summary>{t("home.howTired")}</summary>
      <div className="lg-g3">
        <div className="wk-box">
          <h2>{t("moreLeague.tired.makesTitle")}</h2>
          <ul className="lg-lst">{[0, 1, 2].map((i) => <li key={i}>{t(`moreLeague.tired.makes.${i}`)}</li>)}</ul>
        </div>
        <div className="wk-box">
          <h2>{t("moreLeague.tired.restTitle")}</h2>
          <ul className="lg-lst">{[0, 1, 2].map((i) => <li key={i}>{t(`moreLeague.tired.rest.${i}${realtime && i === 1 ? "rt" : ""}`)}</li>)}</ul>
        </div>
        <div className="wk-box lg-chat">
          <h2>{t("moreLeague.tired.chatTitle", { chan: `#${slug(c.clan.name)}` })}</h2>
          {chat.length ? (
            <div className="lg-event plain">
              <div className="eb">
                {chat.map((x, i) => x.kind === "season" ? (
                  <div key={`s${i}`} className="wk-dim" data-season>— {x.name} —</div>
                ) : (
                  <div key={x.m.n}>
                    <span className="nn">{`<${x.m.who === "you" ? t("locker.you") : name(x.m.who)}>`}</span> {postText(x.m.key, x.m.args)}
                  </div>
                ))}
              </div>
            </div>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.tired.chatNone")}</p>
          )}
          <p className="lg-note lg-mt8">{t("moreLeague.tired.chatNote")}</p>
        </div>
      </div>
      </details>
    </div>
  );
}
