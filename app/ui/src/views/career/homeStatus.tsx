// Home's status parts (CAREER-IA M1/M2, CAREER-AUDIT-flow F-10/F-27): how the clan is doing at a
// glance, the one-time New season card, and the New notes the first time each system shows up.
import { useState, type ReactNode } from "react";
import { useT } from "../../i18n";
import type { TabProps } from "./tabProps";
import type { HistoryLine, View } from "./types";
import { featureOn } from "./more/Links";
import { openMore, type MoreTab } from "./more/pages";
import { divName } from "./league/names";
import { clanName } from "./weekKit";
import type { Tab } from "./parts";

/** the table's playoff line: the top four go on (LeagueTab's Table draws its dashes there) */
export const PLAYOFF_CUT = 4;

function read(key: string): string[] {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "[]") as string[];
  } catch {
    return [];
  }
}
function add(key: string, v: string) {
  try {
    localStorage.setItem(key, JSON.stringify([...read(key).filter((x) => x !== v), v].slice(-300)));
  } catch {
    /* private window: it shows again next time */
  }
}

/** A match week's money: what comes in (the last match week's ledger entry, else the members' chip-in)
 *  and what the server and Vent cost; short: the fund can't pay them (K-15: the fund never goes below $0,
 *  what matters is that it can't pay). Only a match week's entry (its `night`) is a week's money: gear,
 *  cup fees and prizes, Locker room spends and the season's turn are entries of their own, already in
 *  the fund, and taken as the week they made a false "can't pay" (or hid a real one; IA-1) */
export function fundWeek(view: View) {
  const c = view.career;
  const m = view.money;
  const members = c.players.filter((p) => p.clan === c.clan.id && p.id !== "you").length;
  const last = m?.ledger?.filter((x) => x.night).pop();
  const moneyIn = last ? last.lines.filter((l) => l.amount > 0).reduce((x, l) => x + l.amount, 0) : (m?.costs.chipIn ?? 0) * members;
  const cost = m ? (m.keep.server ? m.costs.server : 0) + (m.keep.vent ? m.costs.vent : 0) : 0;
  const moneyOut = last ? -last.lines.filter((l) => l.amount < 0).reduce((x, l) => x + l.amount, 0) : cost;
  return { moneyIn, moneyOut, cost, short: !!m && (c.fund < 0 || (cost > 0 && c.fund + moneyIn < cost)) };
}

/** The clan at a glance: the table, form, the fund and the roster, each a way to its page. */
export function Glance({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league;
  const me = c.clan.id;
  const table = view.table ?? [];
  const at = table.findIndex((r) => r.clan === me);
  const row = at >= 0 ? table[at] : undefined;
  // (your league results, oldest first: the last five)
  const form = (s?.fixtures ?? [])
    .filter((f) => f.score && (f.a === me || f.b === me))
    .map((f) => {
      const us = f.a === me ? f.score![0] : f.score![1];
      const them = f.a === me ? f.score![1] : f.score![0];
      return { r: us > them ? "won" : us < them ? "lost" : "drawn", us, them, vs: f.a === me ? f.b : f.a };
    })
    .slice(-5);
  const scrims = c.nights.filter((n) => n.state === "done" && n.kind === "scrim").length;
  const mine = c.players.filter((p) => p.clan === me && p.id !== "you");
  const roster = mine.length + (view.role?.kind === "coach" ? 0 : 1);
  const rest = view.more?.rest?.players ?? [];
  const tired = featureOn(view, "burnout") ? rest.filter((p) => p.word === "tired" || p.word === "worn").length : 0;
  const away = featureOn(view, "life") ? (view.more?.life?.away ?? []).filter((a) => a.now).length : 0;
  const m = view.money;
  const { moneyIn, moneyOut, short } = fundWeek(view);
  const ended = !!s?.ended;
  const tiles: { k: string; label: string; big: string; small: ReactNode; to: Tab }[] = [];
  if (s) {
    tiles.push({
      k: "table",
      label: s.name,
      big: row?.played ? t("home.glance.tableBig", { place: t("header.ord", { count: at + 1, ordinal: true, n: at + 1 }), count: table.length }) : t("home.glance.tableNone"),
      small: row?.played ? t(ended ? "home.glance.tableSubEnded" : "home.glance.tableSub", { won: row.won, lost: row.lost, cut: Math.min(PLAYOFF_CUT, table.length) }) : "",
      to: "league",
    });
    tiles.push({
      k: "form",
      label: t("home.glance.form"),
      big: form.length ? t("home.glance.formBig", { won: form.filter((x) => x.r === "won").length, count: form.length }) : t("home.glance.formNone"),
      small: (
        <span className="hm-form">
          {form.map((x, i) => (
            <i key={i} className={x.r} title={t(`home.glance.${x.r}Title`, { us: x.us, them: x.them, clan: clanName(c, x.vs) })}>{t(`home.glance.${x.r}`)}</i>
          ))}
          <span>{t("home.glance.formSub", { count: scrims })}</span>
        </span>
      ),
      to: "league",
    });
  }
  if (m) tiles.push({ k: "fund", label: t("home.glance.fund"), big: c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`, small: t("home.glance.fundSub", { in: moneyIn, out: moneyOut }), to: "fund" });
  tiles.push({
    k: "roster",
    label: t("home.glance.roster"),
    big: t("home.glance.rosterBig", { count: roster }),
    small: `${tired ? t("home.glance.tired", { count: tired }) : t("home.glance.fresh")} · ${away ? t("home.glance.away", { count: away }) : t("home.glance.nobodyAway")}`,
    to: "team",
  });
  return (
    <section className="hm-glance" aria-label={t("home.glance.label")}>
      {tiles.map((x) => (
        <button key={x.k} type="button" className={`hm-tile wk-box${x.k === "fund" && short ? " bad" : ""}`} data-tile={x.k} onClick={() => openTab(x.to)}>
          <span className="hm-lbl">{x.label}</span>
          <b>{x.big}</b>
          {x.small && <small>{x.small}</small>}
        </button>
      ))}
    </section>
  );
}

const SEASON_SEEN = "ls.career.newseason.seen";
/** The first Home of a new season, once (F-27): the division and why, last season, the money, who's
 *  in the league, and the off-season's news. */
export function NewSeason({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const [, bump] = useState(0);
  const c = view.career;
  const s = c.league;
  const hist = view.ladder?.history ?? [];
  const last = hist[hist.length - 1] as (HistoryLine & { clans?: number }) | undefined;
  const key = `${c.id}:${c.season}:${c.year}`;
  // (nothing played yet this season, a season behind it)
  if (!s || !last || c.nights.some((n) => n.state === "done") || read(SEASON_SEEN).includes(key)) return null;
  const order = view.ladder?.divisions ?? [];
  const from = divName(t, c, last.division);
  const to = divName(t, c, s.division);
  const move = order.indexOf(s.division ?? "open") - order.indexOf(last.division || "open");
  const others = s.clans.filter((x) => x !== c.clan.id).map((x) => clanName(c, x));
  const off = s.news.filter((n) => n.week === 0);
  return (
    <section className="hm-season wk-box" aria-label={t("home.newSeason.title", { season: t(`seasons.${c.season || "spring"}`), year: c.year })} data-new-season>
      <span className="hm-lbl"><em className="hm-tag">{t("home.new")}</em> {s.name}</span>
      <h2>{t("home.newSeason.title", { season: t(`seasons.${c.season || "spring"}`), year: c.year })}</h2>
      <ul className="hm-season-list">
        <li>{t(move > 0 ? "home.newSeason.up" : move < 0 ? "home.newSeason.down" : "home.newSeason.same", { from, to })}</li>
        <li>{t("home.newSeason.last", { place: t("header.ord", { count: last.place, ordinal: true, n: last.place }), clans: last.clans ?? s.clans.length, won: last.won, lost: last.lost })}</li>
        {view.money && <li>{last.prize > 0 ? t("home.newSeason.prize", { prize: last.prize, fund: c.fund }) : t("home.newSeason.fund", { fund: c.fund })}</li>}
        {others.length > 0 && <li>{others.length > 4 ? t("home.newSeason.clansMore", { names: others.slice(0, 3).join(", "), count: others.length - 3 }) : t("home.newSeason.clans", { names: others.join(", ") })}</li>}
      </ul>
      {off.length > 0 && (
        <>
          <h3>{t("home.newSeason.offseason")}</h3>
          <ul className="hm-season-list">
            {off.map((n, i) => <li key={i}>{t(n.key, n.args as Record<string, string>)}</li>)}
          </ul>
        </>
      )}
      <div className="wk-row">
        <button type="button" className="wk-btn" onClick={() => (add(SEASON_SEEN, key), bump((n) => n + 1))}>{t("home.newSeason.ok")}</button>
        <button type="button" className="link" onClick={() => openTab("league")}>{t("home.newSeason.table")}</button>
      </div>
    </section>
  );
}

const NOTE_SEEN = "ls.career.new.seen";
type Note = { id: string; text: string; to?: Tab; more?: MoreTab };
/** The systems as they first show up, after the first-week guide (F-10): one New note at a time on
 *  Home, each with its page's How it works and a Got it that puts it away for this career. */
export function NewNote({ view, openTab, guide }: Pick<TabProps, "view" | "openTab"> & { /** the first-week guide still runs: it teaches, so no notes yet */ guide: boolean }) {
  const { t } = useT("career");
  const [, bump] = useState(0);
  const c = view.career;
  if (guide) return null;
  const notes: Note[] = [];
  if (view.money && (view.money.ledger?.length ?? 0) > 0) notes.push({ id: "fund", text: t("home.newNote.fund"), to: "fund" });
  if (c.league?.fixtures.some((f) => f.score && f.how === "quick")) notes.push({ id: "report", text: t("home.newNote.report"), to: "league" });
  const rival = (view.more?.rivalry?.rivals ?? []).find((r) => r.active);
  if (rival) notes.push({ id: "rival", text: t("home.newNote.rival", { clan: rival.name }), more: "m-rivals" });
  const crowd = view.more?.rep?.expected?.viewers ?? 0;
  if (crowd > 0 && featureOn(view, "hltv")) notes.push({ id: "hltv", text: t("home.newNote.hltv", { count: crowd }), more: "m-hltv" });
  const rep = (view as View & { reputation?: { lines: { good: boolean }[] } }).reputation;
  if (rep?.lines.some((l) => !l.good)) notes.push({ id: "reputation", text: t("home.newNote.reputation"), to: "league" });
  if ((view.more?.life?.away ?? []).length > 0 && featureOn(view, "life")) notes.push({ id: "away", text: t("home.newNote.away"), more: "m-life" });
  if (c.players.some((p) => p.clan === c.clan.id && (p.form?.length ?? 0) >= 3)) notes.push({ id: "form", text: t("home.newNote.form"), to: "team" });
  const seen = read(NOTE_SEEN);
  const note = notes.find((n) => !seen.includes(`${c.id}:${n.id}`));
  if (!note) return null;
  const done = () => (add(NOTE_SEEN, `${c.id}:${note.id}`), bump((n) => n + 1));
  return (
    <section className="hm-new" aria-label={t("home.newNote.tag")} data-new-note={note.id}>
      <em className="hm-tag">{t("home.newNote.tag")}</em>
      <p>{note.text}</p>
      <button type="button" className="link" onClick={() => (note.more ? openMore(openTab as never, note.more) : openTab(note.to!))}>{t("home.newNote.more")}</button>
      <button type="button" className="wk-btn wk-small" onClick={done}>{t("home.newNote.ok")}</button>
    </section>
  );
}
