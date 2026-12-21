// The world on the League tab (career/regions.rs, Career phase B): the seven regions on the map with
// their leagues and best clans, this season's regional cups (yours as a bracket, the others as
// cards), who flies to the World Cyber Gathering and how, and the world's history. A first-time player gets
// the "how do I get there" line for where they stand now.
import { postJson, useActions } from "../../../api";
import { useT, type T } from "../../../i18n";
import { BusyButton, Info, SectionHead, useToast } from "../../../ui";
import { Crest } from "../art";
import { divName } from "./names";
import "./regions.css";
import { failed, type Career, type Fail, type View, type WorldClan, type WorldGame, type WorldView } from "../types";
import type { Tab } from "../parts";
import { goTo, howLabel, useReplay } from "../weekKit";
import { WorldBadge } from "../worldBadges";

/** The career view's World Cyber Gathering extras (regions.rs worlds_view): how you got into the field, your
 *  top division's and your region's cup's names, who goes if you stay home, and whether a trip
 *  waiting on the field is sure (else it hangs on your region's cup: the champion's name, and
 *  whether you can still win the cup yourself) */
export type WorldsMore = { how?: string | null; top?: string; cup?: string; instead?: string | null; waitingSure?: { sure: boolean; champion?: string; inCup?: boolean } | null };

type ClanLike = { id: string; name: string; tag?: string; colors?: string[]; logo?: unknown };
const clanOf = (c: Career, id: string): ClanLike => (id === c.clan.id ? c.clan : c.others.find((o) => o.id === id) ?? { id, name: id, tag: "" });

export const regionName = (t: T, id: string) => t(`league2.regions.${id}.name`);

/** How your region's clans get to the World Cyber Gathering, from where you stand now */
export function pathLine(t: T, view: View) {
  const w = view.world;
  const c = view.career;
  if (!w) return "";
  const cup = w.regions.find((r) => r.home)?.cup ?? "";
  if (w.path === "top") return t("worldView.path.top", { top: w.topName, cup });
  if (w.path === "wildcard") return t("worldView.path.wildcard", { division: divName(t, c, c.league?.division), cup, week: w.weeks.cut });
  return t("worldView.path.watch", { top: w.topName, cup });
}

/** A world game's state: its score and how, or where it is now */
function gameState(t: T, g: WorldGame) {
  if (g.score) return howLabel(g.how);
  if (g.mine) return t("worldView.yourNight");
  if (g.running) return t("league.playingNow");
  if (g.queued) return g.goesOn > 0 ? t("league.goesOn", { round: g.goesOn }) : t("league.queued");
  return t("league.toPlay");
}

/** A cup's or the World Cyber Gathering's game; with `openTab`, Watch live while it's on the hidden server and
 *  Replay once its recording is in (the live match page: career/live/) */
export function GameRow({ c, g, label, openTab }: { c: Career; g: WorldGame; label: string; openTab?: (t: Tab) => void }) {
  const { t } = useT("career");
  const replay = useReplay();
  const won = (side: 0 | 1) => !!g.score && g.score[side] > g.score[1 - side];
  return (
    <li className={`rg-game${g.mine ? " mine" : ""}${g.score ? "" : " open"}`} data-stage={g.stage}>
      <span className="rg-game-lab">{label}</span>
      <span className={`rg-game-team a${won(0) ? " won" : ""}`} title={clanOf(c, g.a).name}><Crest clan={clanOf(c, g.a)} size={22} /><span className="rg-nm">{clanOf(c, g.a).name}</span></span>
      <b className="rg-game-score">{g.score ? `${g.score[0]} : ${g.score[1]}` : t("league.vs")}</b>
      <span className={`rg-game-team b${won(1) ? " won" : ""}`} title={clanOf(c, g.b).name}><span className="rg-nm">{clanOf(c, g.b).name}</span><Crest clan={clanOf(c, g.b)} size={22} /></span>
      <span className="rg-game-how" data-how={g.score ? g.how || "quick" : g.mine ? "mine" : g.running ? "running" : g.queued ? "queued" : "open"}>
        {gameState(t, g)}
        {openTab && g.running && g.match && <button type="button" className="wk-btn wk-small lg-fx-act" onClick={() => goTo(openTab, "night", `match:${g.q}:${g.match}`)}>{t("week2.watchLive")}</button>}
        {openTab && g.score && g.recording && <BusyButton className="wk-btn wk-small lg-fx-act" busy={replay.opening(`f${g.q}`)} label={t("week2.replay")} busyLabel={t("result.opening")} onClick={() => replay.open(`f${g.q}`, g.recording!)} />}
      </span>
    </li>
  );
}

function stageLabel(t: T, g: WorldGame, i: number) {
  return g.stage === "semi" ? t("worldView.semi", { n: i + 1 }) : t(`worldView.${g.stage}`);
}

/** A cup's state in a word: drawn, semifinals, the final next, its winner */
function cupLine(t: T, c: Career, cup: WorldView["cups"][number]) {
  if (cup.places.length) return t("worldView.cupWon", { clan: clanOf(c, cup.places[0]).name });
  if (cup.games.length > 2) return t("worldView.cupFinalOn");
  if (cup.games.length) return t("worldView.cupSemisOn");
  return t("worldView.cupDrawn");
}

function ClanRow({ c, k, how }: { c: Career; k: WorldClan; how?: string }) {
  const { t } = useT("career");
  return (
    <li className={`rg-clan${k.id === c.clan.id ? " you" : ""}`}>
      <Crest clan={clanOf(c, k.id)} size={24} />
      <span className="rg-clan-name">
        <b>{k.name}</b>
        <span className="lg-dim">{[k.country ? t(`regions.${k.country}`) : "", k.star ? t("worldView.star", { name: k.star.name }) : ""].filter(Boolean).join(" · ")}</span>
      </span>
      {how && <span className={`rg-how rg-how-${how}`}>{t(`worldView.how.${how}`)}</span>}
      <span className="rg-str" title={t("worldView.strengthTip")}>{k.strength.toFixed(0)}</span>
    </li>
  );
}

/** The map's caption for the region picked: its league, its best clans you know, its cup now */
export function RegionCaption({ view, sel }: { view: View; sel: string }) {
  const { t } = useT("career");
  const c = view.career;
  const w = view.world;
  const r = w?.regions.find((x) => x.id === sel);
  if (!w || !r) return null;
  const cup = w.cups.find((k) => k.region === sel);
  const known = [...r.clans].sort((a, b) => b.strength - a.strength);
  const best = r.home ? null : known[0];
  return (
    <div className="lg-wcap rg-cap" data-region={sel}>
      <p>
        <b className="lg-sig"><WorldBadge name={r.home ? c.league?.name ?? r.league : r.league} size={22} />{r.home ? c.league?.name ?? r.league : r.league}.</b> {/* (a league of your own isn't the region's story league: no note under it; K-43) */}{!(r.home && c.customLeague) && t(`league2.regions.${sel}.note`)}
        {best && <> {t("worldView.toBeat", { clan: best.name })}</>}
        {!r.home && !best && <> {t("worldView.unknown", { cup: r.cup, week: w.weeks.cut })}</>}
      </p>
      {r.home ? <span className="lg-dim">{t("league2.home")}</span> : cup && <span className="lg-dim">{r.cup}: {cupLine(t, c, cup)}</span>}
      {!r.home && known.length > 0 && (
        <ul className="rg-clans" aria-label={t("worldView.bestOf", { region: regionName(t, sel) })}>
          {known.map((k) => <ClanRow key={k.id} c={c} k={k} />)}
        </ul>
      )}
    </div>
  );
}

/** "Don't wait": every world game still waiting played by the quick model now */
function SettleButton({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const key = `career:regions:${c.id}`;
  const settle = () =>
    run(key, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/regions`, { do: "settle" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("worldView.settled"));
    }, t("worldView.settling"));
  return <BusyButton className="btn" busy={busy(key)} label={t("worldView.settle", { count: view.world?.waiting ?? 0 })} busyLabel={t("worldView.settling")} onClick={settle} />;
}

/** This season's regional cups: how your region's clans get to the World Cyber Gathering, your cup as a
 * bracket, the other six as cards, and who flies once it's known */
export function RegionalCups({ view, setView, openTab }: { view: View; setView: (v: View) => void; openTab?: (t: Tab) => void }) {
  const { t } = useT("career");
  const c = view.career;
  const w = view.world;
  if (!w || !c.league) return null;
  const mine = w.cups.find((k) => k.region === w.home);
  const others = w.cups.filter((k) => k.region !== w.home);
  const inIt = !!mine?.clans.some((k) => k.id === c.clan.id);
  return (
    <section className="lg-box rg-cups" data-regional-cups={w.drawn ? "drawn" : "soon"}>
      <h2 className="lg-h2">{t("worldView.title")}<Info text={t("worldView.info")} /></h2>
      <p className="lg-small">{pathLine(t, view)}</p>
      {!w.drawn && <p className="lg-dim lg-small">{t("worldView.drawnAfter", { week: w.weeks.cut, semi: w.weeks.semi })}</p>}
      {mine && (
        <div className="rg-home" data-cup={mine.region}>
          <h3>{mine.name}{inIt && <span className="career-rival">{t("worldView.youreIn")}</span>}</h3>
          {mine.clans.length > 0 && (
            <ul className="rg-clans">
              {mine.clans.map((k, i) => <ClanRow key={k.id} c={c} k={k} how={mine.how[i]} />)}
            </ul>
          )}
          {mine.games.length > 0 && (
            <ol className="rg-games" aria-label={mine.name}>
              {mine.games.map((g, i) => <GameRow key={g.q} c={c} g={g} label={stageLabel(t, g, i)} openTab={openTab} />)}
            </ol>
          )}
          {mine.places.length > 0 && <p className="rg-won">{t("worldView.cupWonLine", { clan: clanOf(c, mine.places[0]).name, cup: mine.name, second: clanOf(c, mine.places[1] ?? "").name })}</p>}
        </div>
      )}
      {w.drawn && (
        <ul className="rg-others" aria-label={t("worldView.othersLabel")}>
          {others.map((k) => (
            <li key={k.region} className="rg-other" data-cup={k.region}>
              <header><b>{k.name}</b><span className="lg-dim">{regionName(t, k.region)}</span></header>
              <span className="rg-other-state">{cupLine(t, c, k)}</span>
              {k.places.length === 0 && k.games.some((g) => !g.score && (g.queued || g.running)) && <span className="lg-dim lg-small">{t("worldView.onServer")}</span>}
              <ol className="rg-games compact">
                {k.games.filter((g) => g.stage !== "third").map((g, i) => <GameRow key={g.q} c={c} g={g} label={stageLabel(t, g, i)} openTab={openTab} />)}
              </ol>
            </li>
          ))}
        </ul>
      )}
      <Field view={view} setView={setView} />
    </section>
  );
}

/** Who flies to the World Cyber Gathering (once it's known), and the trip waiting on the last cups */
function Field({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const c = view.career;
  const w = view.world;
  if (!w) return null;
  const waitingField = !!view.worlds?.waitingField;
  // (lost the top division's final while your region's cup is still on: maybe, not sure, U-055)
  const maybe = (view.worlds as WorldsMore | undefined)?.waitingSure;
  const cupName = (view.worlds as WorldsMore | undefined)?.cup ?? w.regions.find((r) => r.home)?.cup ?? "";
  return (
    <div className="rg-field" data-field={w.field.length}>
      <h3>{t("worldView.fieldTitle")}</h3>
      {w.field.length === 8 ? (
        <ol className="rg-clans">
          {w.field.map((e) => (
            <li key={e.clan} className={`rg-clan${e.clan === c.clan.id ? " you" : ""}`}>
              <Crest clan={clanOf(c, e.clan)} size={24} />
              <span className="rg-clan-name"><b>{e.name}</b><span className="lg-dim">{regionName(t, e.region)}</span></span>
              <span className={`rg-how rg-how-${e.how}`}>{t(`worldView.field.${e.how}`, { cup: w.cups.find((k) => k.region === e.region)?.name ?? "", top: w.topName })}</span>
            </li>
          ))}
        </ol>
      ) : (
        <p className="lg-dim lg-small">{t("worldView.fieldSoon")}</p>
      )}
      {waitingField && maybe && !maybe.sure ? (
        <p className="career-warn" role="status">{t(maybe.inCup ? "worldView.waitingFieldMaybeInCup" : "worldView.waitingFieldMaybe", { champion: maybe.champion ?? "", cup: cupName })}</p>
      ) : (
        waitingField && <p className="career-warn" role="status">{t("worldView.waitingField", { count: w.waiting })}</p>
      )}
      {w.waiting > 0 && (waitingField || (c.league?.ended && !w.away)) && <SettleButton view={view} setView={setView} />}
    </div>
  );
}

/** The World Cyber Gathering and the regional cups of seasons past */
export function WorldHistory({ view }: { view: View }) {
  const { t } = useT("career");
  const h = view.world?.history ?? [];
  if (!h.length) return null;
  return (
    <section className="rg-history" data-world-history={h.length}>
      <SectionHead title={t("worldView.historyTitle")} />
      <ul className="panel career-history">
        {[...h].reverse().slice(0, 8).map((x, i) => (
          <li key={i}>
            {t("worldView.historyLine", { season: t(`seasons.${x.season}`), year: x.year, clan: x.name || "-", second: x.runnerUp || "-" })}
            {x.you && <span className="muted"> {t(`worldView.youThere.${x.you}`)}</span>}
            <span className="muted"> {t("worldView.historyCups", { cups: x.cups.map((k) => `${k.name}: ${k.champion || "-"}`).join(", ") })}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
