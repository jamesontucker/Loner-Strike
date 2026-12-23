// A cheating claim (mockup v6 08-cheating-claim, accuse.rs view): the case's steps, the demo
// (the Locker room question "claimDemo": answered here or there), what can happen, reputation,
// earlier cases, and claiming that a clan which beat you cheats (it backfires: said plainly).
// No claim: a calm empty state.
import { useState } from "react";
import { postJson, useActions } from "../../../api";
import { useT } from "../../../i18n";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { Crest } from "../art";
import { slug } from "../parts";
import type { TabProps } from "../tabProps";
import { failed, type View } from "../types";
import { clanName, clanOf } from "../weekKit";
import "../week.css";
import "./league-more.css";
import { useMoreAct } from "./api";
import { absWhen, posterName, postText, whenText } from "./leagueKit";
import { openMore } from "./pages";
import type { Claim as ClaimData, ForumThread } from "./types-league";
import { ShareButton } from "../../../share/ShareButton";
import { card } from "../../../share/cards";
import { FLAGS } from "./flags";

export default function Claim({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const ac = view.more?.accuse;
  const claim = ac?.claim ?? null;
  return (
    <div className="wk-page lgm" data-more="Claim">
      {claim ? (
        <Case claim={claim} view={view} setView={setView} openTab={openTab} />
      ) : (
        <>
          <section className="wk-hdr">
            <div>
              <h2>{t("moreLeague.claim.noneTitle")}</h2>
              <p className="wk-dim">{t("moreLeague.claim.noneSub")}</p>
            </div>
          </section>
          <div className="wk-box lg-empty" data-empty="claim">
            <p>{t("moreLeague.claim.none", { clan: c.clan.name })}</p>
          </div>
          <div className="lg-g2 lg-mt">
            <ClaimThem view={view} setView={setView} />
            <Earlier view={view} />
          </div>
        </>
      )}
    </div>
  );
}

function Case({ claim, view, setView, openTab }: { claim: ClaimData; view: View; setView: (v: View) => void; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const c = view.career;
  const ac = view.more!.accuse;
  const rep = view.more!.rep;
  const night = c.nights.find((n) => n.id === claim.night);
  const r = night?.result;
  const by = clanName(c, claim.by);
  const decided = claim.state !== "open";
  const events = Array.isArray(c.events) ? c.events : [];
  const qi = events.findIndex((e) => e.id === "claimDemo" && e.answer === null);
  const q = qi >= 0 ? events[qi] : undefined;
  const answered = !q && (claim.sent || events.some((e) => e.id === "claimDemo" && e.answer !== null) || decided);
  const thread = ((view.more!.site.forum ?? []) as unknown as ForumThread[]).find((x) => x.id === `claim${claim.week}`);
  const poster = thread?.posts[0] ? posterName(c, thread.posts[0].who) : by;
  const when = whenText(t, c, absWhen(c, claim.week));
  const answer = useAnswer(view, setView);
  const verdict = decided ? claim.verdict ?? "notProven" : "";
  const step = (k: string) => (k === "claim" ? "done" : k === "answer" ? (q && !decided ? "now" : answered ? "done" : "") : k === "review" ? (!q && !decided ? "now" : decided ? "done" : "") : decided ? "done" : "");
  return (
    <>
      <section className="wk-hdr">
        <div>
          <h2>{t("moreLeague.claim.title", { name: claim.name })}</h2>
          <p className="wk-dim">
            {r ? t("moreLeague.claim.sub", { by, name: claim.name, us: r.score[0], them: r.score[1] }) : t("moreLeague.claim.subNoScore", { by, name: claim.name })}
          </p>
        </div>
        <div className="lg-tags">
          {decided ? (
            <span className={`lg-tag ${verdict === "guilty" ? "bad" : verdict === "cleared" ? "ok" : ""}`}>{t(`moreLeague.claim.verdict.${verdict}`)}</span>
          ) : (
            <span className="lg-tag bad">{t("moreLeague.claim.underReview")}</span>
          )}
          {FLAGS.share && (
            <ShareButton
              card={() =>
                card("verdict", {
                  board: t("moreLeague.claim.shareBoard"),
                  accused: `${claim.name} [${c.clan.tag}]`,
                  accuser: by,
                  charge: t("moreLeague.claim.shareCharge"),
                  evidence: claim.sent ? t("moreLeague.claim.shareDemo") : undefined,
                  verdict: decided ? verdict : "pending",
                  note: decided ? t(`moreLeague.claim.verdictText.${verdict}`, { name: claim.name }) : undefined,
                })
              }
            />
          )}
        </div>
      </section>
      <ol className="lg-case" aria-label={t("moreLeague.claim.steps")}>
        <li className={step("claim")}>
          <b>{t("moreLeague.claim.step.claim")}</b>
          <span>{t("moreLeague.claim.step.claimText", { when, who: poster })}</span>
        </li>
        <li className={step("answer")} data-step="answer">
          <b>{t("moreLeague.claim.step.answer")}</b>
          <span>{answered ? t(claim.sent ? "moreLeague.claim.step.sent" : "moreLeague.claim.step.notSent") : t(ac.hasDemo ? "moreLeague.claim.step.answerText" : "moreLeague.claim.step.answerNoDemo")}</span>
        </li>
        <li className={step("review")}>
          <b>{t("moreLeague.claim.step.review")}</b>
          <span>{t("moreLeague.claim.step.reviewText")}</span>
        </li>
        <li className={step("verdict")}>
          <b>{t("moreLeague.claim.step.verdict")}</b>
          <span>{decided ? t(`moreLeague.claim.verdictText.${verdict}`, { name: claim.name }) : t("moreLeague.claim.step.verdictText")}</span>
        </li>
      </ol>
      <div className="lg-g2">
        <div className="wk-box">
          <h2>{t("moreLeague.claim.demoTitle")}</h2>
          <p className="wk-dim">{ac.hasDemo ? t("moreLeague.claim.demoText", { name: claim.name }) : t("moreLeague.claim.noDemo")}</p>
          {ac.hasDemo && night && r && (
            <div className={`lg-demo${answered && !claim.sent ? " none" : ""}`} data-demo={night.id}>
              <span className="ic">.DEM</span>
              <span>
                <b>{t("moreLeague.claim.demoName", { us: c.clan.name, them: by, map: night.map || r.map })}</b>
                <small>{t("moreLeague.claim.demoInfo", { rounds: r.log.length || r.score[0] + r.score[1] })}</small>
              </span>
              <span className={`lg-tag${claim.sent ? "" : " ok"}`}>{claim.sent ? t("moreLeague.claim.sentTag") : t("moreLeague.claim.bestProof")}</span>
            </div>
          )}
          {q && !decided && (
            <div className="wk-row lg-mt">
              <BusyButton className="wk-go" busy={answer.busy && answer.choice === 0} label={t("moreLeague.claim.send")} busyLabel={t("moreLeague.claim.sending")} disabled={!ac.hasDemo || answer.busy} onClick={() => answer.go(qi, 0)} />
              <BusyButton className="wk-btn" busy={answer.busy && answer.choice === 1} label={t("moreLeague.claim.dontSend")} busyLabel={t("night.saving")} disabled={answer.busy} onClick={() => answer.go(qi, 1)} />
            </div>
          )}
          {answered && !decided && <p className="wk-sm lg-mt8">{t(claim.sent ? "moreLeague.claim.waitSent" : "moreLeague.claim.waitNotSent")}</p>}
          <p className="lg-note lg-mt8">{t("moreLeague.claim.nobodyCheats", { name: claim.name })}</p>
          {q && !decided && (
            <div className="lg-event lg-mt" data-question="claimDemo">
              <div className="eh">
                <span>
                  <b>{posterName(c, q.who)}</b> · {q.chan === "#clan" ? `#${slug(c.clan.name)}` : t("moreLeague.claim.pm")}
                </span>
                <button type="button" className="lg-clan" onClick={() => openTab("locker")}>{t("moreLeague.claim.locker")}</button>
              </div>
              <div className="eb">
                {[0, 1].map((i) => (
                  <div key={i}>
                    <span className="nn">{`<${posterName(c, q.who)}>`}</span> {postText(`more.events.claimDemo.say.${i}`, q.args)}
                  </div>
                ))}
              </div>
              <div className="ec">
                {[0, 1].map((i) => (
                  <button key={i} type="button" disabled={answer.busy || (i === 0 && !ac.hasDemo)} aria-busy={answer.busy && answer.choice === i} onClick={() => answer.go(qi, i)}>
                    <kbd>{i + 1}</kbd>
                    {answer.busy && answer.choice === i ? <><span className="spinner" aria-hidden="true" /> {t("night.saving")}</> : postText(`more.events.claimDemo.choices.${i}.label`, q.args)}
                  </button>
                ))}
              </div>
            </div>
          )}
          {thread && (
            <button type="button" className="wk-btn wk-small lg-mt" onClick={() => openMore(openTab as never, "m-thread", thread.id)}>{t("moreLeague.claim.toThread")}</button>
          )}
        </div>
        <div className="wk-box">
          <h2>{t("moreLeague.claim.canTitle")}</h2>
          <div className="lg-verdict">
            {(["cleared", "notProven", "guilty"] as const).map((v) => (
              <div key={v} className={`${v === "cleared" ? "ok" : v === "guilty" ? "bad" : ""}${verdict === v ? " is" : ""}`}>
                <b>{t(`moreLeague.claim.verdict.${v}`)}</b>
                {/* (without a demo, how likely guilty is for a player far over the league: your name and a sponsor weigh in; accuse.rs guilty_pct) */}
                {t(`moreLeague.claim.can.${v}`, { by, pct: String(ac.guiltyPct ?? 80) })}
              </div>
            ))}
          </div>
          <RepMeter rep={rep.rep} word={rep.word} />
          <ul className="lg-deltas lg-mt8">
            <li><u>+</u>{t("moreLeague.claim.delta.cleared")}</li>
            <li><u>+</u>{t("moreLeague.claim.delta.notProven")}</li>
            <li className="m"><u>−</u>{t("moreLeague.claim.delta.yours")}</li>
          </ul>
          <Earlier view={view} inBox />
          <ClaimThem view={view} setView={setView} inBox />
        </div>
      </div>
    </>
  );
}

/** Reputation (rep.rs): shady, unknown, respected, famous */
export function RepMeter({ rep, word }: { rep: number; word: string }) {
  const { t } = useT("career");
  return (
    <>
      <h3 className="lg-mt">{t("moreLeague.rep.title")}</h3>
      <div className="lg-meter" role="meter" aria-label={t("moreLeague.rep.title")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={rep} aria-valuetext={t(`moreLeague.rep.word.${word}`)}>
        <i style={{ left: `${Math.max(0.5, Math.min(99.5, rep))}%` }} />
      </div>
      <div className="lg-meterl">
        {["shady", "unknown", "respected", "famous"].map((k) => <span key={k}>{t(`moreLeague.rep.word.${k}`)}</span>)}
      </div>
    </>
  );
}

/** Earlier cases: claims against yours (decided) and your own claims (they backfired) */
function Earlier({ view, inBox }: { view: View; inBox?: boolean }) {
  const { t } = useT("career");
  const c = view.career;
  const past = view.more?.accuse.past ?? [];
  const yours = ((view.more?.site.forum ?? []) as unknown as ForumThread[]).filter((x) => x.id.startsWith("yours"));
  const rows = [
    ...past.map((p, i) => ({ key: `p${i}`, when: whenText(t, c, absWhen(c, p.week)), who: t("moreLeague.claim.pastWho", { name: p.name, by: clanName(c, p.by) }), res: t(`moreLeague.claim.pastRes.${p.verdict ?? "notProven"}`), tone: p.verdict === "cleared" ? "lg-ok" : p.verdict === "guilty" ? "lg-bad" : "" })),
    ...yours.map((y) => ({ key: y.id, when: whenText(t, c, y.posts[0]?.when), who: t("moreLeague.claim.youAccused", { them: String(y.args.them ?? "") }), res: t("moreLeague.claim.backfired"), tone: "lg-bad" })),
  ];
  const body = (
    <>
      <h3 className={inBox ? "lg-mt" : ""}>{t("moreLeague.claim.earlier")}</h3>
      {rows.length ? (
        <table className="lg-tbl lg-mt8">
          <thead>
            <tr>
              <th>{t("moreLeague.claim.when")}</th>
              <th>{t("moreLeague.claim.who")}</th>
              <th>{t("moreLeague.claim.result")}</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((x) => (
              <tr key={x.key}>
                <td>{x.when}</td>
                <td>{x.who}</td>
                <td className={x.tone}>{x.res}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <p className="wk-sm wk-dim lg-mt8">{t("moreLeague.claim.noEarlier")}</p>
      )}
    </>
  );
  return inBox ? body : <div className="wk-box">{body}</div>;
}

/** "Claim they cheat": only a clan that beat you, once a season. Nobody in Career cheats, so it
 *  backfires: -6 reputation and the rivalry heats. Asks first. */
function ClaimThem({ view, setView, inBox }: { view: View; setView: (v: View) => void; inBox?: boolean }) {
  const { t } = useT("career");
  const c = view.career;
  const ask = useConfirm();
  const { act, busy } = useMoreAct(view, setView);
  const beat = [...new Set(c.nights.filter((n) => n.kind === "match" && n.state === "done" && n.result && n.result.score[0] < n.result.score[1]).map((n) => n.vs))].filter(Boolean);
  const used = ((view.more?.site.forum ?? []) as unknown as ForumThread[]).some((x) => x.id.startsWith("yours") && x.posts[0]?.when.year === c.year && x.posts[0]?.when.season === c.season);
  const claimThem = async (clan: string) => {
    const name = clanName(c, clan);
    if (!(await ask(t("moreLeague.claim.them.ask", { name }), { ok: t("moreLeague.claim.them.ok", { name }) }))) return;
    act({ do: "claimThem", clan }, `more:claimThem:${clan}`, t("moreLeague.claim.them.busy"));
  };
  const body = (
    <div data-claim-them="">
      <h3 className={inBox ? "lg-mt" : ""}>{t("moreLeague.claim.them.title")}</h3>
      <p className="wk-sm wk-dim lg-mt8">{t("moreLeague.claim.them.text")}</p>
      {used ? (
        <p className="wk-sm lg-mt8">{t("moreLeague.claim.them.used")}</p>
      ) : beat.length ? (
        <ul className="lg-against lg-mt8">
          {beat.map((id) => {
            const cl = clanOf(c, id);
            return (
              <li key={id}>
                {cl ? <Crest clan={cl} size={22} /> : <span />}
                <span>{clanName(c, id)}</span>
                <BusyButton className="wk-btn wk-small" busy={busy(`more:claimThem:${id}`)} label={t("moreLeague.claim.them.button")} busyLabel={t("moreLeague.claim.them.busy")} onClick={() => claimThem(id)} />
              </li>
            );
          })}
        </ul>
      ) : (
        <p className="wk-sm lg-mt8">{t("moreLeague.claim.them.nobody")}</p>
      )}
    </div>
  );
  return inBox ? body : <div className="wk-box">{body}</div>;
}

/** Answers the Locker room question here (POST answer {event, choice}, as the Locker room does) */
function useAnswer(view: View, setView: (v: View) => void) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [choice, setChoice] = useState(-1);
  const key = `career:answer:${view.career.id}`;
  const go = (event: number, pick: number) => {
    setChoice(pick);
    run(key, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(view.career.id)}/answer`, { event, choice: pick }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
    }, t("night.saving"));
  };
  return { go, busy: busy(key), choice };
}
