// The weekend cup (mockup v6 12-weekend-cup, cups.rs view): the offer (join: the entry from the
// fund; or let it go), the bracket (quarterfinals, semifinals, final; your rounds are nights on
// the Week), the prize, your cups so far, and how a cup day works.
import { useT } from "../../../i18n";
import { BusyButton } from "../../../ui";
import type { TabProps } from "../tabProps";
import type { Night } from "../types";
import { clanName, howLine, timeOf } from "../weekKit";
import "../week.css";
import "./league-more.css";
import { useMoreAct } from "./api";
import { kindOf, more, whenText } from "./leagueKit";
import type { Cup as CupData, CupGame } from "./types-league";
import { ShareButton } from "../../../share/ShareButton";
import { card } from "../../../share/cards";
import { FLAGS } from "./flags";
import { WorldBadge } from "../worldBadges";

type Slot = { a: string; b: string; sa?: number; sb?: number; win?: string };

/** The bracket's three rounds: played games with scores, the round being played from who's
 *  still in, and later rounds as "Winner semi 1" */
export function bracket(cup: CupData): Slot[][] {
  const games = cup.games ?? [];
  const pairs = (xs: string[]) => Array.from({ length: Math.ceil(xs.length / 2) }, (_, i) => ({ a: xs[2 * i] ?? "", b: xs[2 * i + 1] ?? "" }));
  const out: Slot[][] = [];
  for (let r = 1; r <= 3; r++) {
    const gs = games.filter((g) => g.r === r);
    const next = new Set(games.filter((g) => g.r === r + 1).flatMap((g) => [g.a, g.b]).concat(cup.round === r + 1 || cup.state === "done" ? cup.alive ?? [] : []));
    if (gs.length) {
      out.push(gs.map((g: CupGame) => ({ a: g.a, b: g.b, sa: g.sa, sb: g.sb, win: g.sa > g.sb ? g.a : g.sb > g.sa ? g.b : next.has(g.a) ? g.a : g.b })));
    } else if (r === 1) {
      out.push(pairs(cup.slots ?? []));
    } else if (cup.round === r && cup.alive?.length) {
      out.push(pairs(cup.alive));
    } else {
      out.push(Array.from({ length: 8 >> r }, () => ({ a: "", b: "" })));
    }
  }
  return out;
}

export default function Cup({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const cv = view.more?.cups;
  const cup = cv?.cup ?? null;
  const { act, busy } = useMoreAct(view, setView);
  const showing = cup && (cup.state === "offer" || cup.state === "on" || cup.state === "done") ? cup : null;
  const nights = c.nights.filter((n) => kindOf(n) === "cup" && more(n).cup === cup?.id);
  const placeLine = cup?.state === "done" && cup.place ? t(`moreLeague.cup.place.${cup.place}`, { name: cup.name, winner: clanName(c, cup.winner ?? "") }) : "";
  return (
    <div className="wk-page lgm" data-more="Cup">
      <section className="wk-hdr">
        <div>
          <h2>{showing && <WorldBadge name={showing.name} size={44} />}{showing ? showing.name : t("moreLeague.cup.title")}</h2>
          <p className="wk-dim">{showing ? `${t("moreLeague.cup.sub")}${placeLine ? ` ${placeLine}` : ""}` : t("moreLeague.cup.subNone")}</p>
        </div>
        {showing && (
          <div className="lg-tags">
            {FLAGS.share && showing.state !== "offer" && (
              <ShareButton
                card={() =>
                  card("cup_bracket", {
                    cup: showing.name,
                    sub: placeLine || undefined,
                    champion: showing.state === "done" && showing.winner ? clanName(c, showing.winner) : undefined,
                    rounds: bracket(showing).map((round) => round.map((g) => ({ a: g.a ? clanName(c, g.a) : "", b: g.b ? clanName(c, g.b) : "", sa: g.sa, sb: g.sb }))),
                  })
                }
              />
            )}
            <span className="lg-tag">{showing.state === "offer" ? t("moreLeague.cup.entry", { n: showing.entry }) : t("moreLeague.cup.entryPaid", { n: showing.entry })}</span>
            <span className="lg-tag ok">{t("moreLeague.cup.prizeTag", { n: showing.prize })}</span>
          </div>
        )}
      </section>
      {!cv?.on ? (
        <div className="wk-box lg-empty" data-empty="cup">
          <p>{t("moreLeague.cup.off")}</p>
        </div>
      ) : showing?.state === "offer" ? (
        <div className="wk-box lg-cupoffer" data-offer={showing.id}>
          <Trophy />
          <div>
            <b className="lg-big">{t("moreLeague.cup.prizeBig", { n: showing.prize })}</b>
            <p className="lg-mt8">{t("moreLeague.cup.offerText", { entry: showing.entry, prize: showing.prize, runner: Math.floor(showing.prize / 3), fund: c.fund })}</p>
            <div className="wk-row lg-mt">
              <BusyButton className="wk-go" busy={busy("more:cupJoin")} label={t("moreLeague.cup.join", { n: showing.entry })} busyLabel={t("moreLeague.cup.joining")} disabled={busy("more:cupSkip") || c.fund < showing.entry} onClick={() => act({ do: "cupJoin", cup: showing.id }, "more:cupJoin", t("moreLeague.cup.joining"))} />
              <BusyButton className="wk-btn" busy={busy("more:cupSkip")} label={t("moreLeague.cup.skip")} busyLabel={t("night.saving")} disabled={busy("more:cupJoin")} onClick={() => act({ do: "cupSkip", cup: showing.id }, "more:cupSkip", t("night.saving"))} />
            </div>
            {c.fund < showing.entry && <p className="wk-sm lg-bad lg-mt8">{t("moreLeague.cup.noFund", { n: showing.entry, fund: c.fund })}</p>}
          </div>
        </div>
      ) : showing ? (
        <div className="wk-box" data-bracket={showing.id}>
          <Bracket cup={showing} nights={nights} name={(id) => clanName(c, id)} />
        </div>
      ) : (
        <div className="wk-box lg-empty" data-empty="cup">
          <p>{t("moreLeague.cup.none", { every: cv.every })}</p>
        </div>
      )}
      <div className="lg-g2 lg-mt">
        <div className="wk-box">
          <h2>{t("moreLeague.cup.yoursTitle")}</h2>
          {cv?.history.length ? (
            <ul className="lg-cuplist">
              {[...cv.history].reverse().map((h, i) => (
                <li key={i}>
                  <b>{h.name}</b>
                  <span className={`lg-tag${h.place === "won" ? " ok" : ""}`}>{t(`moreLeague.cup.placeShort.${h.place}`)}</span>
                  <small>{whenText(t, c, h)}</small>
                </li>
              ))}
            </ul>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.cup.noHistory")}</p>
          )}
          <p className="lg-note lg-mt8">{t("moreLeague.cup.every", { every: cv?.every ?? 3, wins: cv?.wins ?? 0 })}</p>
          {nights.some((n) => n.state !== "done") && (
            <button type="button" className="wk-btn wk-small lg-mt8" onClick={() => openTab("week")}>{t("moreLeague.cup.toWeek")}</button>
          )}
        </div>
        <div className="wk-box">
          <h2>{t("moreLeague.cup.howTitle")}</h2>
          <ul className="lg-lst">
            {[0, 1, 2, 3].map((i) => <li key={i}>{t(`moreLeague.cup.how.${i}`)}</li>)}
          </ul>
        </div>
      </div>
    </div>
  );
}

function Bracket({ cup, nights, name }: { cup: CupData; nights: Night[]; name: (id: string) => string }) {
  const { t } = useT("career");
  const rounds = bracket(cup);
  const me = cup.slots?.[0] ?? "";
  const nightOf = (r: number) => nights.find((n) => (more(n).round ?? 1) === r);
  return (
    <div className="lg-brk">
      {rounds.map((games, ri) => {
        const r = ri + 1;
        const mine = nightOf(r);
        const at = mine?.at ? timeOf(mine.at) : "";
        // (named by the rounds left: a small cup starts at its semifinals; K-26)
        const label = t(`moreLeague.cup.round.${Math.max(1, r + 3 - rounds.length)}`);
        return (
          <div key={r} className="lg-rnd" data-round={r}>
            <h3>{at ? t("moreLeague.cup.roundAt", { round: label, time: at }) : label}</h3>
            {games.map((g, gi) => (
              <Game key={gi} g={g} r={r} gi={gi} me={me} name={name} mine={g.a === me || g.b === me ? mine : undefined} />
            ))}
          </div>
        );
      })}
      <div className="lg-rnd">
        <div className="lg-trophy">
          <Trophy />
          <b>{t("moreLeague.cup.prizeBig", { n: cup.prize })}</b>
          <span className="lg-note">{t("moreLeague.cup.prizeNote", { runner: Math.floor(cup.prize / 3) })}</span>
        </div>
      </div>
    </div>
  );
}

function Game({ g, r, gi, me, name, mine }: { g: Slot; r: number; gi: number; me: string; name: (id: string) => string; mine?: Night }) {
  const { t } = useT("career");
  const live = !!mine && (mine.state === "playing" || mine.state === "simulating");
  const played = g.sa !== undefined;
  const side = (id: string, s: number | undefined, k: number) => {
    const cls = [played ? (g.win === id ? "wn" : "ls") : "", id && id === me ? "usr" : ""].filter(Boolean).join(" ");
    return (
      <div className={cls}>
        <span>{id ? name(id) : t(`moreLeague.cup.winnerOf.${r}`, { n: 2 * gi + k + 1 })}</span>
        <b>{s ?? ""}</b>
      </div>
    );
  };
  const how = mine ? (mine.state === "done" ? howLine(mine) : live ? t("moreLeague.cup.live") : t("moreLeague.cup.yourNight")) : played ? t("moreLeague.cup.bots") : "";
  const note = [mine?.map, how].filter(Boolean).join(" · ");
  return (
    <div className={`lg-mt2${live ? " lv" : played ? " won" : ""}`} data-game={`${r}-${gi}`}>
      {side(g.a, g.sa, 0)}
      {side(g.b, g.sb, 1)}
      {note && <small>{note}</small>}
    </div>
  );
}

function Trophy() {
  return (
    <svg width="70" height="94" viewBox="0 0 70 94" aria-hidden="true" style={{ color: "#d9cf8d" }}>
      <path d="M14 6h42v14c0 16-8 28-21 30C22 48 14 36 14 20Z" fill="currentColor" />
      <path d="M14 12H4c0 14 6 22 14 24M56 12h10c0 14-6 22-14 24" fill="none" stroke="currentColor" strokeWidth="5" />
      <rect x="30" y="50" width="10" height="18" fill="currentColor" />
      <rect x="18" y="68" width="34" height="8" fill="currentColor" />
      <rect x="12" y="78" width="46" height="10" fill="#8f874f" />
    </svg>
  );
}

