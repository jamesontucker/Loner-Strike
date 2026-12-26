// After the match (mockups v7 12, 9, 8, 2, 1): what tonight's game feel left behind, on the
// result page. Highlights cut into a Replay playlist (positions from the Career recording, not
// video), the match report as the game showed it, milestones and the looks they unlocked, the
// coach's goals and their rewards, the scrapbook card, and a Hall of Fame entry for a special
// round (Full; never a Custom world). Only what the night's settings had on shows.
import { useState } from "react";
import { postJson, useActions } from "../../../api";
import { hasText, useT } from "../../../i18n";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { LookPreview } from "../more/Cabinet";
import { openMore } from "../more/pages";
import type { TabProps } from "../tabProps";
import { failed, type Fail, type View } from "../types";
import { useReplay } from "../weekKit";
import { nightKind } from "../more/leagueKit";
import { goalText, reportUrl, scrapUrl, type Contract, type FeelNight, type Highlight } from "./types";
import "./feel.css";

const K = (s: string) => `gameFeel.after.${s}`;

export default function AfterMatch({ view, setView, openTab, night }: TabProps & { night: FeelNight }) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const { openList, opening } = useReplay();
  const [report, setReport] = useState(false);
  const c = view.career;
  const n = night;
  const r = n.result;
  const plan = n.feel;
  const on = (k: string) => !plan || (plan.features[k] ?? "off") !== "off";
  const hl = n.highlights ?? [];
  const rec = r?.recording ?? null;
  const name = (who: string) => (who === "you" ? t("lineup.you") : who);
  const hlLabel = (h: Highlight) => t(K(`hl.${h.kind}`), { who: name(h.who), n: h.n, round: h.round });
  // (each highlight in its own recording: a night that stopped and went on has one per try; N-03)
  const recOf = (h: Highlight) => h.rec ?? rec;
  const clipsOf = (file: string | null) => hl.filter((h) => h.at !== null && recOf(h) === file).map((h) => ({ t: h.at!, end: h.at! + (h.kind === "clutch" ? 28 : 14), label: `R${h.round} ${hlLabel(h)}` }));
  const looks = n.feelLooks ?? [];
  const crossed = (n.feelResult?.milestones ?? []).filter((m) => m.crossed?.length);
  const rewards = n.feelRewards ?? [];
  const goals = plan?.contracts ?? [];
  // (a goal's reason is about the night that set it, not tonight: say which night that was)
  const setAfter = (g: Contract) => {
    const from = g.after ? c.nights.find((x) => x.id === g.after) : undefined;
    if (!from) return goalText(g, "why");
    const vs = c.others.find((o) => o.id === from.vs)?.name ?? from.vs;
    return t(K("goalSetAfter"), { night: nightKind(t, from), vs, why: goalText(g, "why") });
  };
  const got = n.feelResult?.contracts ?? [];
  const pics = n.scrapbook ?? [];
  const hof = view.feel?.hof ? n.hof ?? [] : [];
  const playerName = (id: string) => (id === "you" ? t("lineup.you") : c.players.find((p) => p.id === id || p.name === id)?.name ?? id);
  if (!r || (!plan && !hl.length && !pics.length)) return null;
  const addHof = async (h: Highlight) => {
    if (!(await ask(t(K("hofAsk"), { round: h.round }), { ok: t(K("hofOk")) }))) return;
    await run(`feel:hof:${n.id}:${h.round}`, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/feel`, { do: "hof", night: n.id, round: h.round }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t(K("hofDone")));
    }, t(K("saving")));
  };
  return (
    <section className="feel-after" data-feel-after>
      <div className="wk-box" data-feel-highlights>
        <h3>{t(K("highlights"))}</h3>
        {hl.length ? (
          <>
            <div className="feel-hl">
              {hl.map((h, i) => (
                <button key={i} type="button" disabled={!recOf(h) || h.at === null || opening(`hl:${n.id}`)} onClick={() => {
                  const file = recOf(h);
                  if (!file) return;
                  const clips = clipsOf(file);
                  const k = clips.findIndex((x) => x.t === h.at);
                  openList(`hl:${n.id}`, file, t(K("playlist"), { vs: c.others.find((o) => o.id === n.vs)?.tag ?? n.vs }), clips.slice(k).concat(clips.slice(0, k)));
                }}>
                  <b>R{h.round}</b>{hlLabel(h)}
                </button>
              ))}
            </div>
            <div className="feel-row">
              <BusyButton className="btn primary" busy={opening(`hl:${n.id}`)} disabled={!rec || !clipsOf(rec).length} label={t(K("watchAll"), { count: clipsOf(rec).length })} busyLabel={t("result.opening")} onClick={() => rec && openList(`hl:${n.id}`, rec, t(K("playlist"), { vs: c.others.find((o) => o.id === n.vs)?.tag ?? n.vs }), clipsOf(rec))} />
              {!rec && <span className="mp-dim mp-sm">{t(K("noRecording"))}</span>}
            </div>
          </>
        ) : (
          <p className="mp-dim mp-sm">{t(K("noHighlights"))}</p>
        )}
        {hof.length > 0 && (
          <div className="feel-hof" data-feel-hof>
            <div className="feel-plaque"><b>{t(K("round"), { round: hof[0].round })}</b>{t(`seasons.${c.season.toLowerCase()}`)} {c.year}</div>
            <div>
              <p>{t(K("hofText"))}</p>
              <div className="feel-row">
                {hof.map((h) => (
                  <BusyButton key={h.round} className="btn" busy={busy(`feel:hof:${n.id}:${h.round}`)} label={t(K("hofAdd"), { round: h.round, what: hlLabel(h) })} busyLabel={t(K("saving"))} onClick={() => void addHof(h)} />
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
      <div className="wk-box">
        {on("report") && (
          <>
            <h3>{t(K("report"))}</h3>
            <p className="mp-dim mp-sm">{t(K("reportText"))}</p>
            <div className="feel-row">
              <button type="button" className="btn" aria-expanded={report} onClick={() => setReport((x) => !x)} data-feel-report>{report ? t(K("hideReport")) : t(K("showReport"))}</button>
            </div>
          </>
        )}
        {(looks.length > 0 || crossed.length > 0) && (
          <>
            <h3 style={{ marginTop: 12 }}>{t(K("milestones"))}</h3>
            <ul className="feel-list" data-feel-looks>
              {looks.map((l) => (
                <li key={l.id} className="done look">
                  <LookPreview kind={l.kind} args={l.args} name={playerName(l.who)} />
                  <span>
                    <b>{t(`gameFeel.looks.${hasText(`career:gameFeel.looks.${l.kind}`) ? l.kind : "other"}`)}</b>
                    <small>{playerName(l.who)}</small>
                  </span>
                </li>
              ))}
              {crossed.map((m, i) => (
                <li key={`m${i}`}>
                  {t(K("crossed"), { who: name(m.who), marks: m.crossed.join(", "), kind: t(`gameFeel.milestoneKinds.${m.kind.startsWith("w:") ? "w" : m.kind}`, { gun: m.kind.slice(2).toUpperCase() }) })}
                </li>
              ))}
            </ul>
            {looks.length > 0 && <button type="button" className="link inline" onClick={() => openMore(openTab as never, "m-cabinet")}>{t(K("toCabinet"))}</button>}
          </>
        )}
        {goals.length > 0 && (
          <>
            <h3 style={{ marginTop: 12 }}>{t(K("goals"))}</h3>
            <ul className="feel-list" data-feel-goals>
              {goals.map((g, i) => {
                const back = got.find((x) => x.kind === g.kind);
                const done = back?.done === 1;
                const reward = rewards.find((x) => x.kind === g.kind);
                return (
                  <li key={i} className={done ? "done" : ""}>
                    <b>{done ? t(K("goalDone"), { text: goalText(g, "done") }) : t(K("goalMissed"), { text: goalText(g, "text"), got: back?.count ?? 0, target: g.target })}</b>
                    <small>{done && reward ? goalText(reward, "rewardText") : setAfter(g)}</small>
                  </li>
                );
              })}
            </ul>
          </>
        )}
        {pics.length > 0 && (
          <>
            <h3 style={{ marginTop: 12 }}>{t(K("scrapbook"))}</h3>
            <button type="button" className="link" onClick={() => openMore(openTab as never, "m-scrapbook", view.feel?.scrapbook.find((b) => !b.past && b.id === n.id)?.night ?? n.id)} aria-label={t(K("toScrapbook"))}>
              <img className="feel-scrap-mini" src={scrapUrl(c.id, pics[0])} alt={t(K("scrapAlt"), { map: r.map })} />
            </button>
            <p className="mp-dim mp-sm">{t(K("scrapSaved"))}{pics.length > 1 ? ` ${t(K("scrapShots"), { count: pics.length - 1 })}` : ""}</p>
          </>
        )}
      </div>
      {report && (
        <div className="wk-box feel-report-box">
          <iframe className="feel-report" title={t(K("report"))} src={reportUrl(c.id, n.id)} sandbox="" />
        </div>
      )}
    </section>
  );
}
