// Gear (mockup v6 10, inside Clan): the shop (gear.rs ITEMS: per player, or the clan's spare parts
// box), who has what (their gear and old PCs), and a broken PC: the "pcBroke" Locker room question
// (the fund repairs it for gear.repair), or the spares on the shelf when nothing is broken.
import { useState, type ReactNode } from "react";
import { fmtList, useT } from "../../../i18n";
import { BusyButton, useConfirm } from "../../../ui";
import type { TabProps } from "../tabProps";
import { useMoreAct } from "./api";
import { Hdr, openQuestion, P, playerName, Question } from "./peopleKit";

const ART: Record<string, ReactNode> = {
  crt: (
    <svg viewBox="0 0 120 84" aria-hidden="true"><rect x="18" y="6" width="84" height="62" rx="6" fill="#d8d2bf" /><rect x="26" y="13" width="68" height="46" fill="#1d2a33" /><path d="M30 18h30" stroke="#5a7a8a" strokeWidth="3" /><path d="M46 68h28l6 10H40Z" fill="#c2bba6" /></svg>
  ),
  mouse: (
    <svg viewBox="0 0 120 84" aria-hidden="true"><path d="M60 8c18 0 26 14 26 34s-8 36-26 36-26-16-26-36S42 8 60 8Z" fill="#cfcfcf" /><path d="M60 8v26M34 34h52" stroke="#8a8a8a" strokeWidth="2" /><circle cx="60" cy="58" r="5" fill="#e0785a" /></svg>
  ),
  headset: (
    <svg viewBox="0 0 120 84" aria-hidden="true"><path d="M28 50c0-26 14-40 32-40s32 14 32 40" fill="none" stroke="#3a3a36" strokeWidth="7" /><rect x="18" y="44" width="20" height="30" rx="6" fill="#3a3a36" /><rect x="82" y="44" width="20" height="30" rx="6" fill="#3a3a36" /><path d="M28 70c8 8 18 8 26 6" fill="none" stroke="#3a3a36" strokeWidth="3" /></svg>
  ),
  spares: (
    <svg viewBox="0 0 120 84" aria-hidden="true"><rect x="20" y="10" width="44" height="66" fill="#c9c3ad" /><rect x="26" y="18" width="32" height="6" fill="#8a8470" /><circle cx="42" cy="58" r="4" fill="#5d8a4a" /><rect x="72" y="40" width="30" height="36" fill="#2b2b28" /><path d="M76 46h22M76 52h22" stroke="#6b6b62" strokeWidth="2" /></svg>
  ),
};

export default function Gear({ view, setView }: TabProps) {
  const { t } = useT("career");
  const ask = useConfirm();
  const { act, busy } = useMoreAct(view, setView);
  const [picking, setPicking] = useState<string | null>(null);
  const m = view.more;
  const c = view.career;
  if (!m) return <section className="mp mp-box mp-off" data-more="Gear">{t(P("notHere"))}</section>;
  const g = m.gear;
  const name = (id: string) => playerName(c, id);
  const itemName = (id: string) => t(P(`gear.items.${id}.name`));
  const buy = async (what: string, who: string, cost: number) => {
    setPicking(null);
    const item = t(P(`gear.items.${what}.a`));
    const text = who ? t(P("gear.confirmFor"), { item, name: name(who), cost }) : t(P("gear.confirm"), { item, cost });
    if (!(await ask(text, { ok: t(P("gear.buyOk"), { cost }) }))) return;
    act({ do: "buy", what, who }, `more:buy:${what}`, t(P("buying")));
  };
  const broken = openQuestion(c, "pcBroke");
  return (
    <div className="mp mp-gear" data-more="Gear">
      <Hdr title={t(P("gear.title"))} sub={t(P("gear.sub"))}>
        <span className="mp-dim">{t(P("fund"))}</span>
        <b className="mp-sig" style={{ fontSize: 22 }} data-fund>${c.fund}</b>
      </Hdr>
      <div className="mp-shop">
        {g.items.map((it) => {
          const owners = g.players.filter((p) => p.gear.includes(it.id));
          const can = g.players.filter((p) => !p.gear.includes(it.id));
          const short = c.fund < it.cost;
          const key = `more:buy:${it.id}`;
          return (
            <article key={it.id} className={`mp-item${owners.length || (it.clan && g.spares > 0) ? " own" : ""}`} data-item={it.id}>
              {ART[it.id] ?? null}
              <b>{itemName(it.id)}</b>
              <p>{t(P(`gear.items.${it.id}.text`))}</p>
              <div className="pr">
                {it.clan ? (
                  g.spares > 0 ? <span className="mp-tag ok">{t(P("gear.onShelf"), { count: g.spares })}</span> : <strong>${it.cost}</strong>
                ) : owners.length ? (
                  <span className="mp-tag ok">{t(P("gear.have"), { names: fmtList(owners.map((p) => name(p.id))), count: owners.length })}</span>
                ) : (
                  <strong>${it.cost}</strong>
                )}
                {it.clan ? (
                  <BusyButton className="btn" busy={busy(key)} label={g.spares > 0 ? t(P("gear.buyAnother"), { cost: it.cost }) : t(P("gear.buy"))} busyLabel={t(P("buying"))} disabled={short} title={short ? t(P("fundShort")) : undefined} onClick={() => buy(it.id, "", it.cost)} />
                ) : (
                  <BusyButton className="btn" busy={busy(key)} label={owners.length ? t(P("gear.buyForPrice"), { cost: it.cost }) : t(P("gear.buyFor"))} busyLabel={t(P("buying"))} disabled={short || !can.length} title={short ? t(P("fundShort")) : !can.length ? t(P("gear.everyone")) : undefined} onClick={() => setPicking(picking === it.id ? null : it.id)} />
                )}
              </div>
              {picking === it.id && (
                <div className="mp-pick" role="group" aria-label={t(P("gear.forWho"))}>
                  <p>{t(P("gear.forWho"))}</p>
                  {can.map((p) => (
                    <button key={p.id} type="button" className="btn" onClick={() => buy(it.id, p.id, it.cost)}>{name(p.id)}</button>
                  ))}
                </div>
              )}
            </article>
          );
        })}
      </div>
      <div className="mp-g2 mp-mt">
        <section className="mp-box">
          <h2>{t(P("gear.who"))}</h2>
          <div className="mp-who5">
            {g.players.map((p) => {
              const has = (i: string) => p.gear.includes(i);
              return (
                <div key={p.id} data-gear-player={p.id}>
                  <b>{name(p.id)}</b>
                  <span className="mp-dim">{t(P(p.oldPc ? "gear.oldPc" : "gear.newPc"))}</span>
                  <div className="gi">
                    {has("crt") && <span className="ok">{t(P("gear.chips.crt"))}</span>}
                    <span className={has("headset") ? "ok" : ""}>{t(P(has("headset") ? "gear.chips.headset" : "gear.chips.speakers"))}</span>
                    <span className={has("mouse") ? "ok" : ""}>{t(P(has("mouse") ? "gear.chips.optical" : "gear.chips.ball"))}</span>
                    {p.oldPc && <span className="bad">{t(P("gear.chips.oldPsu"))}</span>}
                  </div>
                </div>
              );
            })}
          </div>
          <p className="mp-note mp-mt8">{t(P("gear.whoNote"))}</p>
        </section>
        {broken ? (
          <Question view={view} setView={setView} id="pcBroke" place={t(P("gear.beforeNight"))} hints={[t(P("gear.hints.0"), { cost: g.repair, name: name(broken.e.who) }), t(P("gear.hints.1"), { name: name(broken.e.who) }), t(P("gear.hints.2"), { name: name(broken.e.who) })]} />
        ) : (
          <section className="mp-box mp-fixbox" data-broken="none">
            <h2>{t(P("gear.broken"))}</h2>
            <p>{t(P("gear.nothingBroken"))}</p>
            <ul className="mp-lst mp-mt8">
              <li>{g.spares > 0 ? t(P("gear.sparesLine"), { count: g.spares }) : t(P("gear.noSpares"))}</li>
              <li>{t(P("gear.repairLine"), { cost: g.repair })}</li>
              <li>{t(P("gear.oldLine"), { count: g.players.filter((p) => p.oldPc).length })}</li>
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
