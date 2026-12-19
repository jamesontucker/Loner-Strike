// #pickup (mockup v6 14, inside the Locker room): the channel where your players join PUGs between
// matches (pickup.rs: this week's PUG, a talent who stood out: do "pickupInvite" brings him to
// Tryouts) and who other clans have noticed. The Locker room's IRC furniture, the other channels
// lead back to the Locker room.
import { fmtList, useT } from "../../../i18n";
import { BusyButton } from "../../../ui";
import { nickColor } from "../LockerTab";
import { clockOf, gk, nickOf, slug } from "../parts";
import type { Player } from "../types";
import type { TabProps } from "../tabProps";
import { useMoreAct } from "./api";
import { absWeek, Hdr, P, seasonWeek } from "./peopleKit";
import "../rooms.css";
import { EarlierButton, seasonName, useEarlier, withEarlier } from "../earlier";

const noticed = (p: Player) => Number((p as Player & { noticed?: number }).noticed ?? 0);

export default function Pickup({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const { act, busy } = useMoreAct(view, setView);
  const c = view.career;
  const m = view.more;
  // (#pickup in the seasons before, read when asked: earlier.tsx)
  const earlier = useEarlier(view);
  if (!m) return <section className="mp mp-box mp-off" data-more="Pickup">{t(P("notHere"))}</section>;
  const pk = m.pickup;
  const lines = withEarlier(earlier.older, "#pickup", c.messages.filter((x) => x.chan === "#pickup"), seasonName(t, { season: c.season, year: c.year }));
  const ours = c.players.filter((p) => p.clan === c.clan.id);
  const went = (pk.who ?? []).map((id) => c.players.find((p) => p.id === id)?.name ?? id);
  const thisWeek = pk.week === absWeek(c);
  const pugWeek = typeof pk.week === "number" ? seasonWeek(c, pk.week) : null;
  const seen = ours.filter((p) => noticed(p) > 0).sort((a, b) => noticed(b) - noticed(a));
  const toLocker = () => openTab("locker");
  return (
    <div className="mp mp-pickup" data-more="Pickup">
      <Hdr title={t(P("pug.title"))} sub={t(P("pug.sub"))} />
      {!pk.on && <p className="mp-box mp-note" style={{ marginBottom: 14 }} data-pickup-off>{t(P("pug.off"))}</p>}
      <section className="career-irc mp-pug">
        <nav className="career-irc-chans" aria-label={t("locker.network")}>
          <div className="career-irc-net">{t("locker.network")}</div>
          <div><button type="button" className="career-irc-chan" onClick={toLocker}>#{slug(c.clan.name)}</button></div>
          <div><button type="button" className="career-irc-chan" onClick={toLocker}>#find-a-scrim</button></div>
          <div><button type="button" className="career-irc-chan" aria-current="true">#pickup</button></div>
          <div className="career-irc-head">{t("locker.messages")}</div>
          <div><button type="button" className="career-irc-chan" onClick={toLocker}>{t(P("pug.back"))}</button></div>
        </nav>
        <div className="career-irc-main" style={{ gridTemplateRows: "auto minmax(0, 1fr)" }}>
          <div className="career-irc-topic"><b>#pickup</b><span>{t(P("pug.topic"))}</span></div>
          <div className="career-irc-log" role="log" aria-label="#pickup">
            <EarlierButton e={earlier} />
            {lines.length === 0 && <p className="muted">{t(P("pug.empty"))}</p>}
            {lines.map((l, i) => {
              if (l.kind === "season") return <p key={`s${i}`} className="career-irc-line system career-irc-season">— {l.name} —</p>;
              const x = l.m;
              const text = t(gk(x.key, x.args?.g), x.args as Record<string, string>);
              return x.who === "*" ? (
                <p key={x.n} className="career-irc-line system"><span className="career-irc-time">[{clockOf(x.n)}]</span> * {text}</p>
              ) : (
                <p key={x.n} className="career-irc-line">
                  <span className="career-irc-time">[{clockOf(x.n)}]</span> <span className="career-irc-who" style={{ color: nickColor(x.who) }}>&lt;{nickOf(c, x.who)}&gt;</span> {text}
                </p>
              );
            })}
          </div>
        </div>
        <aside className="mp-prt">
          <div>
            <h2>{t(P(thisWeek ? "pug.thisWeek" : "pug.lastPug"))}</h2>
            {went.length ? (
              <div className="mp-teams2 mp-mt8" data-pug-who>
                <div>
                  <b>{pugWeek ? t(P("pug.weekN"), { week: pugWeek }) : t(P("pug.ours"))}</b>
                  {went.map((n) => <span key={n} className="y" style={{ display: "block" }}>{n}</span>)}
                </div>
              </div>
            ) : (
              <p className="mp-sm mp-dim mp-mt8">{t(P("pug.nobody"))}</p>
            )}
          </div>
          {pk.find && (
            <div className="mp-offer" data-find={pk.find.id}>
              <span className="mp-tag ok">{t(P("pug.found"))}</span>
              <b>{pk.find.name}</b>
              <span className="mp-sm">{t(P("pug.findText"), { pos: t(`lineup.pos.${pk.find.pos}`) })}</span>
              <div className="mp-row">
                <BusyButton className="btn mp-go" busy={busy("more:pickupInvite")} label={t(P("pug.invite"))} busyLabel={t(P("pug.inviting"))} onClick={() => act({ do: "pickupInvite", player: pk.find!.id }, "more:pickupInvite", t(P("pug.inviting")))} />
              </div>
            </div>
          )}
          {seen.length > 0 && (
            <div className="mp-offer" data-noticed>
              <span className="mp-tag bad">{t(P("pug.noticed"))}</span>
              <b>{t(P("pug.seen"), { names: fmtList(seen.slice(0, 2).map((p) => p.name)) })}</b>
              <span className="mp-sm">{t(P("pug.seenText"))}</span>
            </div>
          )}
          <div>
            <h3>{t(P("pug.whoPlays"))}</h3>
            <p className="mp-sm mp-dim mp-mt8">
              {seen.length ? seen.map((p) => t(P("pug.count"), { name: p.name, count: noticed(p) })).join(", ") + ". " : ""}
              {t(P("pug.tired"))}
            </p>
          </div>
        </aside>
      </section>
    </div>
  );
}
