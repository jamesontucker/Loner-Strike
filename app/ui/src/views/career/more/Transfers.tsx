// Transfers (mockup v6 13, inside Team): your star (warnings first, then a bigger clan's offer:
// the "poachOffer" Locker room question), going after another clan's player (do "poach": quietly
// for free, or an offer from the fund), the roster lock, the roster max and this season's moves
// (transfers.rs view).
import { useState } from "react";
import { useT } from "../../../i18n";
import { BusyButton, useConfirm } from "../../../ui";
import { Crest } from "../art";
import { Portrait } from "../models";
import { memoryText } from "../parts";
import type { Player } from "../types";
import type { TabProps } from "../tabProps";
import { clanName } from "../weekKit";
import { useMoreAct } from "./api";
import { absWeek, Hdr, P, Question, seasonWeek } from "./peopleKit";
import { ShareButton } from "../../../share/ShareButton";
import { card } from "../../../share/cards";
import { clanOf, clanRef, crestImages } from "../shareCards";
import { FLAGS } from "./flags";

type Log = { who?: string; name?: string; from?: string; stayed?: boolean; choice?: number; approach?: string; clan?: string; quiet?: boolean; answer?: string };
type Offer = { who?: string; name?: string; from?: string; them?: string; fee?: number; pay?: number; week?: number };

const unhappy = (p: Player) => p.morale <= -2 || p.feel <= -2;
const pct = (v: number, max: number) => `${Math.max(0, Math.min(100, (v / max) * 100))}%`;

function Pulls({ rows }: { rows: { label: string; value: string; width: string; them?: boolean; title?: string }[] }) {
  return (
    <ul className="mp-pulls">
      {rows.map((r) => (
        <li key={r.label} title={r.title}>
          <span>{r.label}</span>
          <u><i className={r.them ? "th" : ""} style={{ width: r.width }} /></u>
          <b>{r.value}</b>
        </li>
      ))}
    </ul>
  );
}

export default function Transfers({ view, setView }: TabProps) {
  const { t } = useT("career");
  const ask = useConfirm();
  const { act, busy } = useMoreAct(view, setView);
  const c = view.career;
  const m = view.more;
  const others = c.players.filter((p) => p.clan && p.clan !== c.clan.id && p.clan !== "trial" && c.others.some((o) => o.id === p.clan));
  // the default target: the unhappiest player in another clan (then the best aim)
  const [pick, setPick] = useState<string>(() => [...others].sort((a, b) => a.morale + a.feel - (b.morale + b.feel) || b.stats.aim - a.stats.aim)[0]?.id ?? "");
  const [said, setSaid] = useState<{ who: string; answer: string } | null>(null);
  if (!m) return <section className="mp mp-box mp-off" data-more="Transfers">{t(P("notHere"))}</section>;
  const tr = m.transfers as typeof m.transfers & { loyalty?: number | null; pull?: number | null };
  const offer = tr.offer as Offer | null;
  const ours = c.players.filter((p) => p.clan === c.clan.id);
  const max = (m.budget.custom ? 11 : 7) + 1;
  const full = ours.length + 1 >= max;
  const left = tr.lockWeek - c.week + 1;
  const star = c.players.find((p) => p.id === tr.star);
  const target = c.players.find((p) => p.id === pick && others.includes(p)) ?? others[0];
  const targetClan = target ? c.others.find((o) => o.id === target.clan) : undefined;
  const cold = (clan: string) => {
    const until = (tr.cold as Record<string, number> | null)?.[clan];
    return typeof until === "number" && absWeek(c) < until;
  };
  const blocked = !tr.on ? t(P("tx.off")) : tr.locked ? t(P("tx.locked"), { week: tr.lockWeek }) : tr.approachedThisWeek ? t(P("tx.once")) : full ? t(P("tx.full"), { n: max }) : "";
  const approach = async (quiet: boolean) => {
    if (!target) return;
    if (!quiet && !(await ask(t(P("tx.confirm"), { name: target.name, cost: tr.costs.approach }), { ok: t(P("tx.confirmOk"), { cost: tr.costs.approach }) }))) return;
    const who = target.id;
    act({ do: "poach", player: who, quiet }, `more:poach:${quiet ? "quiet" : "offer"}`, t(P("tx.asking")), (r) => {
      const a = (r.did as { answer?: string } | undefined)?.answer;
      if (a) setSaid({ who, answer: a });
    });
  };
  const memSum = star ? Math.max(-6, Math.min(6, star.memories.reduce((n, x) => n + x.weight, 0))) : 0;
  const warnedAt = typeof tr.warned === "number" ? seasonWeek(c, tr.warned) : null;
  const offerAt = offer?.week ? seasonWeek(c, offer.week) : null;
  const log = ((tr.log ?? []) as Log[]).slice().reverse();
  const busyAny = busy("more:poach:quiet") || busy("more:poach:offer");
  return (
    <div className="mp mp-tx-page" data-more="Transfers">
      <Hdr title={t(P("tx.title"))} sub={t(P("tx.sub"))}>
        <span className="mp-tag" data-roster>{t(P("tx.roster"), { n: ours.length + 1, max })}</span>
        <span className="mp-tag">{tr.locked ? t(P("tx.lockedTag"), { week: tr.lockWeek }) : t(P("tx.lockTag"), { week: tr.lockWeek, count: left })}</span>
      </Hdr>
      <div className="mp-tx">
        <section className="mp-box" data-star={star?.id ?? ""}>
          <h2>{star ? (offer ? t(P("tx.want"), { name: star.name }) : t(P("tx.star"), { name: star.name })) : t(P("tx.noStar"))}</h2>
          {star && (
            <>
              <div className="mp-pcard">
                <div className="mp-face"><Portrait id={star.id} name={star.name} game={c.game} size={96} /></div>
                <div>
                  <h3>{star.name}</h3>
                  <p className="mp-dim">{t(P("tx.who"), { pos: t(`lineup.pos.${star.pos}`), age: star.age })} {unhappy(star) ? <span className="mp-bad">{t(P("tx.unhappy"))}</span> : <span className="mp-ok">{t(P("tx.happy"))}</span>}</p>
                  {offer && (
                    <p className="mp-mt8">
                      {(() => { const o = c.others.find((x) => x.id === offer.from); return o ? <Crest clan={o} size={22} className="mp-inline-crest" /> : null; })()}{" "}
                      <b>{offer.them ?? clanName(c, offer.from ?? "")}</b> {t(P("tx.offered"))}
                    </p>
                  )}
                </div>
              </div>
              <Pulls
                rows={[
                  ...(typeof tr.loyalty === "number" ? [{ label: t(P("tx.loyalty")), value: String(tr.loyalty), width: pct(tr.loyalty, 20), title: t(P("tx.loyaltyTip")) }] : []),
                  { label: t(P("tx.memories")), value: memSum > 0 ? `+${memSum}` : String(memSum), width: pct(memSum + 6, 12) },
                  ...(typeof tr.pull === "number" ? [{ label: t(P("tx.pull")), value: String(tr.pull), width: pct(tr.pull, 20), them: true, title: t(P("tx.pullTip")) }] : []),
                  ...(offer ? [{ label: t(P("tx.money")), value: `$${tr.costs.pay}`, width: pct(c.fund, tr.costs.pay), title: t(P("tx.moneyTip"), { cost: tr.costs.pay, fund: c.fund }) }] : []),
                ]}
              />
              {(warnedAt !== null || offerAt !== null) && (
                <ol className="mp-case" data-timeline>
                  {warnedAt !== null && <li className="cdone"><b>{t(P("tx.weekN"), { week: warnedAt })}</b><span>{t(P("tx.warned"), { name: star.name })}</span></li>}
                  {offerAt !== null ? (
                    <li className="cnow"><b>{t(P("tx.weekN"), { week: offerAt })}</b><span>{t(P("tx.offerCame"))}</span></li>
                  ) : (
                    warnedAt !== null && <li><b>{t(P("tx.weekN"), { week: warnedAt + 1 })}</b><span>{t(P("tx.maybeOffer"))}</span></li>
                  )}
                </ol>
              )}
              <p className="mp-note mp-mt8">
                {t(P("tx.neverHappy"))}
                {star.memories.length > 0 && ` ${t(P("tx.remembers"), { what: star.memories.slice(-2).map(memoryText).join(", ") })}`}
              </p>
              <div className="mp-mt">
                <Question view={view} setView={setView} id="poachOffer" hints={[t(P("tx.hints.0")), t(P("tx.hints.1"), { cost: tr.costs.pay }), t(P("tx.hints.2"), { fee: offer?.fee ?? tr.costs.fee })]} />
              </div>
            </>
          )}
        </section>
        <section className="mp-box" aria-busy={busyAny || undefined}>
          <h2>{t(P("tx.theirs"))}</h2>
          <div className="mp-target">
            <label className="mp-fld">
              <span>{t(P("tx.clan"))}</span>
              <select value={target?.clan ?? ""} onChange={(e) => setPick(others.find((p) => p.clan === e.target.value)?.id ?? "")} data-target-clan>
                {c.others.filter((o) => others.some((p) => p.clan === o.id)).map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}
              </select>
            </label>
            <label className="mp-fld">
              <span>{t(P("tx.player"))}</span>
              <select value={target?.id ?? ""} onChange={(e) => setPick(e.target.value)} data-target>
                {others.filter((p) => p.clan === target?.clan).map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
              </select>
            </label>
          </div>
          {target && (
            <>
              <div className="mp-pcard">
                <div className="mp-face"><Portrait id={target.id} name={target.name} game={c.game} size={96} /></div>
                <div>
                  <h3>{target.name}</h3>
                  <p className="mp-dim">{t(P("tx.theirWho"), { pos: t(`lineup.pos.${target.pos}`), age: target.age, clan: targetClan?.name ?? target.clan })}</p>
                  <p className="mp-mt8">{unhappy(target) ? <b className="mp-ok">{t(P("tx.theirUnhappy"))}</b> : t(P("tx.theirHappy"))}</p>
                  {cold(target.clan) && <p className="mp-bad mp-mt8">{t(P("tx.cold"), { clan: targetClan?.name ?? "" })}</p>}
                </div>
              </div>
              <Pulls
                rows={[
                  { label: t(P("tx.happyThere")), value: String(Math.round((target.morale + target.feel + 10) * 5)), width: pct(target.morale + target.feel + 10, 20), them: true },
                  { label: t(P("tx.rep")), value: String(m.rep.rep), width: pct(m.rep.rep, 100) },
                ]}
              />
              <div className="mp-row mp-mt">
                <BusyButton className="btn mp-go" busy={busy("more:poach:offer")} label={t(P("tx.approach"), { cost: tr.costs.approach })} busyLabel={t(P("tx.asking"))} disabled={!!blocked || busyAny || c.fund < tr.costs.approach} title={c.fund < tr.costs.approach ? t(P("fundShort")) : undefined} onClick={() => approach(false)} />
                <BusyButton className="btn" busy={busy("more:poach:quiet")} label={t(P("tx.quiet"))} busyLabel={t(P("tx.asking"))} disabled={!!blocked || busyAny} onClick={() => approach(true)} />
              </div>
              {blocked && <p className="mp-warn" data-blocked>{blocked}</p>}
              {said && <p className="mp-answer mp-mt8" data-answer={said.answer}>{t(P(`tx.answers.${said.answer}`), { name: c.players.find((p) => p.id === said.who)?.name ?? said.who, clan: clanName(c, (log.find((l) => l.approach === said.who)?.clan) ?? "") })}</p>}
              <p className="mp-note mp-mt8">{t(P("tx.note"), { clan: targetClan?.name ?? "", weeks: 2 })}</p>
              <p className="mp-note mp-mt8" data-no-chem>{t("team2.noChem")}</p>
            </>
          )}
          <h3 className="mp-mt">{t(P("tx.moves"))}</h3>
          {log.length ? (
            <table className="mp-tbl mp-mt8" data-moves>
              <thead><tr><th>{t(P("tx.cols.player"))}</th><th>{t(P("tx.cols.from"))}</th><th>{t(P("tx.cols.to"))}</th>{FLAGS.share && <th><span className="sr-only">{t(P("tx.cols.share"))}</span></th>}</tr></thead>
              <tbody>
                {log.map((l, i) => {
                  // (a real move: a player who said yes, or your star who left)
                  const move = l.approach ? (l.answer === "yes" ? { kind: "signed", from: l.clan ?? "", to: c.clan.id } : null) : !l.stayed ? { kind: "poached", from: c.clan.id, to: l.from ?? "" } : null;
                  const share = FLAGS.share && (
                    <td>
                      {move && (
                        <ShareButton
                          card={async () => {
                            const from = clanOf(c, move.from) ?? { id: move.from, name: clanName(c, move.from), tag: "", region: "" };
                            const to = clanOf(c, move.to) ?? { id: move.to, name: clanName(c, move.to), tag: "", region: "" };
                            const imgs = await crestImages(from, to);
                            return card("transfer", { kind: move.kind, player: String(l.name ?? ""), from: clanRef(from), to: clanRef(to) }, { images: imgs });
                          }}
                        />
                      )}
                    </td>
                  );
                  return l.approach ? (
                    <tr key={i}><td>{l.name}</td><td>{clanName(c, l.clan ?? "")}</td><td className={l.answer === "yes" ? "mp-ok" : "mp-dim"}>{t(P(`tx.moveAnswers.${l.answer ?? "no"}`))}</td>{share}</tr>
                  ) : (
                    <tr key={i}><td>{l.name}</td><td>{c.clan.name}</td><td className={l.stayed ? "mp-dim" : ""}>{l.stayed ? t(P("tx.stayed"), { clan: clanName(c, l.from ?? "") }) : clanName(c, l.from ?? "")}</td>{share}</tr>
                  );
                })}
              </tbody>
            </table>
          ) : (
            <p className="mp-dim mp-sm mp-mt8">{t(P("tx.noMoves"))}</p>
          )}
        </section>
      </div>
    </div>
  );
}
