// The clan fund dialog (mockup v5 05-fund), opened from the top bar's fund chip: what's in it,
// the last match week's ledger, what it pays for (the server and Vent, kept or dropped here),
// and where more comes from.
import { postJson, useActions } from "../../api";
import { hasText, tr, Trans, useT } from "../../i18n";
import { useToast } from "../../ui";
import { Term } from "./glossary";
import { gk } from "./parts";
import { failed, type Ledger, type View } from "./types";
import "./rooms.css";

const money = (n: number) => (n < 0 ? `-$${-n}` : `$${n}`);

/** A sponsor's name: a division's (money.sponsors) or a local one your crowds drew (rep.rs LOCAL_SPONSORS,
 *  moreSite.sponsor; K-13: those showed as a raw key in the ledger) */
export function sponsorName(who: string): string {
  return hasText(`career:money.sponsors.${who}`) ? tr(`career:money.sponsors.${who}`) : hasText(`career:moreSite.sponsor.${who}`) ? tr(`career:moreSite.sponsor.${who}`) : who;
}

/** A local sponsor's name in one of the page's styles (`group`: moreSite.b88, moreLeague.hltv.sponsors,
 *  morePeople.cab.sponsors ...): an older key (rep.rs LOCAL_SPONSORS) by its text there, else the
 *  regional name as written (rep.rs local_names, a proper name; `caps` for the banner style) */
export function localName(group: string, who: string, caps = false): string {
  return hasText(`career:${group}.${who}`) ? tr(`career:${group}.${who}`) : caps ? who.toLocaleUpperCase() : who;
}

export default function Fund({ view, setView, onClose, intro }: { view: View; setView: (v: View) => void; onClose?: () => void; /** as a page: a line under the title */ intro?: string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const m = view.money!;
  const last = m.ledger[m.ledger.length - 1];
  // (everything the fund did that week: the week's money, and the cup, gear and Locker room spends
  // around it, each its own ledger entry; C-024)
  const lines = last ? m.ledger.filter((x) => x.week === last.week && x.season === last.season && x.year === last.year).flatMap((x) => x.lines) : [];
  const weekly = m.ledger.filter((x) => x.night).pop();
  const net = weekly ? weekly.lines.reduce((n, l) => n + l.amount, 0) : 0;
  const danger = view.consequences?.level === "hardcore" ? view.consequences.warnings.filter((w) => w.key === "broke" || w.key === "billsDue") : [];
  const set = (what: "server" | "vent", on: boolean) =>
    run(`career:money:${c.id}:${what}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/money`, { what, on }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t(`money.${on ? "kept" : "dropped"}.${what}`));
    }, t("night.saving"));
  const line = (l: Ledger["lines"][number]) =>
    l.label
      ? t(l.key, { what: t(gk(l.label, l.args?.g), l.args as Record<string, string>) })
      : t(l.key, {
          count: l.count ?? 0,
          // (the week's sponsor by its key; a player by name: gear, a repair, a transfer)
          who: l.who ? (l.key.startsWith("money.") ? sponsorName(l.who) : c.players.find((p) => p.id === l.who)?.name ?? l.who) : "",
          name: l.name ?? "",
          // (gear for a player, or the clan's looks: jerseys, the server's skin pack; K-38)
          item: l.item ? (hasText(`career:morePeople.gear.items.${l.item}.name`) ? t(`morePeople.gear.items.${l.item}.name`) : hasText(`career:gameFeel.looks.${l.item}`) ? t(`gameFeel.looks.${l.item}`) : l.item) : "",
        });
  return (
    <section className="rooms-fund career-fund-panel" aria-labelledby="rooms-fund-title">
      <h2 id="rooms-fund-title">{t("rooms.fund.title", { fund: money(c.fund) })}</h2>
      {intro && <p className="rooms-dim career-fund-intro">{intro}</p>}
      {onClose && <button type="button" className="rooms-x" autoFocus aria-label={t("rooms.fund.close")} onClick={onClose}>✕</button>}
      <p>{t("rooms.fund.intro")} {t("money.note", { chip: m.costs.chipIn })}</p>
      {/* (Hardcore: the unpaid weeks counted toward the clan's end, said where the money is; S-06) */}
      {danger.length > 0 && (
        <div className="career-warnings career-warn career-fund-broke" role="status">
          {danger.map((w) => (
            <p key={w.key}><b>{t(`warnings.${w.key}.title`)}</b> {t(`warnings.${w.key}.text`, w.args as Record<string, string | number>)}</p>
          ))}
          {danger.some((w) => w.key === "broke") && <p>{t("rooms.fund.brokeFix")}</p>}
        </div>
      )}

      <h3>{t("rooms.fund.thisWeek")}</h3>
      {last ? (
        <>
          <table className="rooms-led" aria-label={t("money.lastWeek")}>
            <tbody>
              {lines.map((l, i) => {
                const kind = l.amount > 0 ? "in" : l.amount < 0 ? "out" : "owes";
                return (
                  <tr key={i} className={l.amount < 0 ? "out" : l.amount > 0 ? "in" : "none"}>
                    <td><span className={`rooms-lt ${kind}`}>{t(`rooms.fund.${kind}`)}</span></td>
                    <td>{line(l)}{l.broke ? ` ${t("money.broke")}` : ""}</td>
                    <td className="n">{l.amount > 0 ? `+$${l.amount}` : l.amount < 0 ? `−$${-l.amount}` : ""}</td>
                  </tr>
                );
              })}
              <tr className="tot">
                <td />
                <td>{t("rooms.fund.left")}</td>
                <td className="n">{money(last.fund)}</td>
              </tr>
            </tbody>
          </table>
          <p className="rooms-small rooms-dim">{net < 0 ? t("rooms.fund.lasts", { count: Math.max(0, Math.floor(c.fund / -net)) }) : t("rooms.fund.grows")}</p>
        </>
      ) : (
        <p className="rooms-small rooms-dim">{t("rooms.fund.noWeek")}</p>
      )}

      <h3>{t("rooms.fund.paysFor")}</h3>
      <ul className="rooms-dots rooms-small">
        {(["server", "vent"] as const).map((what) => (
          <li key={what} className="rooms-fund-keep">
            <span>
              <Trans t={t} k={`rooms.fund.${what}`} vars={{ cost: m.costs[what] }} components={what === "server" ? { 0: <b />, 1: <Term k="scrim" /> } : { 0: <Term k="vent" /> }} />
            </span>
            <label className="rooms-keep">
              <input type="checkbox" checked={m.keep[what]} disabled={busy(`career:money:${c.id}:${what}`)} onChange={(e) => set(what, e.target.checked)} aria-label={t(`money.items.${what}.name`, { cost: m.costs[what] })} />
              {busy(`career:money:${c.id}:${what}`) ? (
                <span role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</span>
              ) : (
                <span>{t("rooms.fund.keep")}</span>
              )}
            </label>
          </li>
        ))}
        <li><Trans t={t} k="rooms.fund.entry" components={{ 0: <b /> }} /></li>
        <li><Trans t={t} k="rooms.fund.lan" vars={{ cost: view.worlds?.cost ?? 160 }} components={{ 0: <b /> }} /></li>
      </ul>

      <h3>{t("rooms.fund.moreFrom")}</h3>
      <p className="rooms-small">{t("rooms.fund.moreText")}</p>
      {/* (the sponsor wants results: what it pays now and why, and how close a losing run is to losing it; money.rs) */}
      {m.sponsor && (
        <p className="rooms-small" data-sponsor-pct={m.sponsor.pct}>
          <b>{sponsorName(m.sponsor.who)}</b>{" — "}{t("money.sponsorText", { pays: m.sponsor.pays, pct: m.sponsor.pct ?? 100, base: m.sponsor.base ?? m.sponsor.pays, wins: m.sponsor.wins ?? 0, losses: m.sponsor.losses ?? 0 })}
        </p>
      )}
      {m.sponsor?.atRisk && <p className="rooms-small rooms-warn" data-sponsor-risk>{t("money.sponsorRisk", { run: m.sponsor.run ?? 0 })}</p>}
      {/* (pulled out; three league wins in a row bring a local one for the rest of the season: money.rs comeback) */}
      {m.sponsorGone && !m.sponsorGone.comeback && <p className="rooms-small rooms-warn" data-sponsor-gone>{t("money.sponsorGoneText", { need: m.sponsorGone.winsNeeded ?? 3, run: m.sponsorGone.winRun ?? 0 })}</p>}
      {m.sponsorGone?.comeback && (
        <p className="rooms-small" data-sponsor-comeback>
          <b>{sponsorName(m.sponsorGone.comeback.who)}</b> {t("money.comebackText", { pays: m.sponsorGone.comeback.pays })}
        </p>
      )}
      <p className="rooms-small rooms-warn">{t("rooms.fund.zero")}</p>
      {/* (staying in Premier or Invite costs an entry fee at the season's turn: short of it, a division lower; ladder.rs entering) */}
      {(view.ladder?.stayEntry ?? 0) > c.fund && !c.league?.ended && <p className="rooms-small rooms-warn" data-entry-ahead>{t("rooms.fund.entryAhead", { entry: view.ladder!.stayEntry!, fund: c.fund })}</p>}
    </section>
  );
}
