// A rival clan's website (mockup v6 04-rival-site), read only: generated from their colors and
// history (site.rs rival_site: theme, counter, rivalry; looks.rs rival: their sponsor), their
// players in the banner, the head-to-head with you (rivalry.rs), their posts and shoutbox talking
// about you, written from the real results. The page's argument is the clan id (default: the
// hottest rival).
import { useMemo, useState } from "react";
import { fmtDate, useT } from "../../../i18n";
import { Crest, hash } from "../art";
import type { TabProps } from "../tabProps";
import type { Career as CareerData, Clan, View } from "../types";
import { clanName } from "../weekKit";
import { gunName, type SubPage, type T } from "./ClanSite";
import { moreArg, openMore } from "./pages";
import { Banner, Blk, Bolts, Counter, Figure, longDate, nightDate, shortDate, slugOf, weekDate } from "./siteKit";
import { Portrait } from "../models";
import type { RivalSite as RivalSiteData } from "./types-site";
import "./site.css";
import { TitlesBlock } from "../pastKit";
import { divName } from "../league/names";

const MOTTOS = 6;

/** the rival whose site opens without an argument: the hottest, else the season's rival */
export function defaultRival(view: View): string {
  const sites = view.more?.site.rivalSites ?? [];
  const has = (id?: string | null) => !!id && sites.some((s) => s.clan === id);
  const arg = moreArg();
  if (has(arg)) return arg;
  const hot = [...(view.more?.rivalry.rivals ?? [])].filter((r) => has(r.clan)).sort((a, b) => b.heat - a.heat)[0];
  if (hot && hot.heat > 0) return hot.clan;
  if (has(view.career.league?.rival)) return view.career.league!.rival;
  return hot?.clan ?? sites[0]?.clan ?? "";
}

/** their league record and place (view.table is in standings order) */
function recordOf(view: View, id: string) {
  const i = view.table?.findIndex((r) => r.clan === id) ?? -1;
  const r = i >= 0 ? view.table![i] : null;
  return { w: r?.won ?? 0, l: r?.lost ?? 0, played: r?.played ?? 0, place: i >= 0 ? i + 1 : 0 };
}

/** your nights against them, played (newest last) */
const vsNights = (c: CareerData, id: string) => c.nights.filter((n) => n.vs === id && n.state === "done" && n.result && (n.kind === "match" || n.kind === "lan"));

type Post = { key: string; title: string; body: string; by: string; when: Date; star?: string };

function postsOf(view: View, rs: RivalSiteData, clan: Clan, t: T): Post[] {
  const c = view.career;
  const id = rs.clan;
  const theirs = c.players.filter((p) => p.clan === id && !p.left);
  const loud = [...theirs].sort((a, b) => b.stats.aggression - a.stats.aggression)[0];
  const best = [...theirs].sort((a, b) => b.stats.aim - a.stats.aim)[0];
  const ourStar = c.players.filter((p) => p.clan === c.clan.id && !p.left).sort((a, b) => b.stats.aim - a.stats.aim)[0];
  const r = view.more?.rivalry.rivals.find((x) => x.clan === id);
  const games = vsNights(c, id);
  const last = games[games.length - 1];
  const ourW = r?.w ?? games.filter((n) => n.result!.score[0] > n.result!.score[1]).length;
  const ourL = r?.l ?? games.filter((n) => n.result!.score[0] < n.result!.score[1]).length;
  const next = c.nights.find((n) => n.state !== "done" && n.vs === id && (n.kind === "match" || n.kind === "lan"));
  const rec = recordOf(view, id);
  const out: Post[] = [];
  const today = weekDate(c.season, c.year, c.week, view.clock, 6);
  if (next) {
    const d = nightDate(c, next, view.clock);
    const day = fmtDate(d, { weekday: "long" });
    const lead = ourL > ourW;
    out.push({
      key: "next",
      title: t(lead ? "moreSite.rival.post.nextLead.title" : "moreSite.rival.post.next.title", { day, tag: c.clan.tag }),
      body: t(lead ? "moreSite.rival.post.nextLead.body" : "moreSite.rival.post.next.body", { tag: c.clan.tag, a: ourL, b: ourW, map: next.map, star: ourStar?.name ?? c.clan.tag }),
      by: loud?.name ?? clan.tag,
      when: today,
      star: loud?.id,
    });
  }
  if (last) {
    const [us, them] = last.result!.score;
    const theyWon = them > us;
    out.push({
      key: theyWon ? "beat" : "lostTo",
      title: t(theyWon ? "moreSite.rival.post.beat.title" : "moreSite.rival.post.lostTo.title", { tag: c.clan.tag }),
      body: t(theyWon ? "moreSite.rival.post.beat.body" : "moreSite.rival.post.lostTo.body", { tag: c.clan.tag, us: them, them: us, map: last.result!.map || last.map, who: best?.name ?? clan.tag }),
      by: (theyWon ? best : loud)?.name ?? clan.tag,
      when: nightDate(c, last, view.clock),
    });
  }
  if (rec.played > 0) {
    out.push({
      key: "record",
      title: t("moreSite.rival.post.record.title", { w: rec.w, l: rec.l }),
      body: t(rs.looks?.sponsor ? "moreSite.rival.post.record.bodySponsor" : "moreSite.rival.post.record.body", { star: best?.name ?? clan.tag, sponsor: rs.looks?.sponsor ? t(`moreSite.b88.${rs.looks.sponsor}`) : "" }),
      by: theirs[theirs.length - 1]?.name ?? clan.tag,
      when: weekDate(c.season, c.year, Math.max(1, c.week - 1), view.clock),
    });
  }
  if (!out.length) out.push({ key: "hello", title: t("moreSite.rival.post.hello.title"), body: t("moreSite.rival.post.hello.body", { name: clan.name }), by: loud?.name ?? clan.tag, when: today });
  return out;
}

function shoutsOf(view: View, id: string, t: T) {
  const c = view.career;
  const ours = c.players.filter((p) => p.clan === c.clan.id && !p.left);
  const theirs = c.players.filter((p) => p.clan === id && !p.left);
  const other = c.others.find((o) => o.id !== id);
  const otherP = other ? c.players.find((p) => p.clan === other.id && !p.left) : undefined;
  const next = c.nights.find((n) => n.state !== "done" && n.vs === id);
  const me = ours[hash(`${id}me`) % Math.max(1, ours.length)];
  const them = theirs[hash(`${id}them`) % Math.max(1, theirs.length)];
  const tagOf = (clan: string) => c.others.find((o) => o.id === clan)?.tag ?? "";
  const lines: { who: string; text: string }[] = [];
  if (me) lines.push({ who: me.name, text: next ? t(`moreSite.rival.shout.ours.${hash(id) % 3}`, { day: fmtDate(nightDate(c, next, view.clock), { weekday: "long" }).toLowerCase() }) : t("moreSite.rival.shout.oursQuiet") });
  if (them && me) lines.push({ who: `${tagOf(id)}|${them.name}`, text: t("moreSite.rival.shout.theirs", { name: me.name.toLowerCase() }) });
  if (otherP && other) lines.push({ who: `${other.tag}|${otherP.name}`, text: t("moreSite.rival.shout.neutral") });
  return lines;
}

const RIVAL_PAGES: SubPage[] = ["home", "forums", "roster", "matches", "demos", "sponsors", "join"];

export default function RivalSite({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const [id] = useState(() => defaultRival(view));
  const [page, setPage] = useState<SubPage>("home");
  const c = view.career;
  const rs = view.more?.site.rivalSites.find((s) => s.clan === id);
  const clan = c.others.find((o) => o.id === id);
  const posts = useMemo(() => (rs && clan ? postsOf(view, rs, clan, t) : []), [view, rs, clan, t]);
  if (!view.more || !rs || !clan) {
    return (
      <section className="ms more-page" data-more="RivalSite">
        <p className="ms-dim">{t("moreSite.rival.none")}</p>
      </section>
    );
  }
  const theirs = c.players.filter((p) => p.clan === id && !p.left);
  const rec = recordOf(view, id);
  const r = view.more.rivalry.rivals.find((x) => x.clan === id);
  const games = vsNights(c, id);
  const last = games[games.length - 1];
  const ourW = r?.w ?? games.filter((n) => n.result!.score[0] > n.result!.score[1]).length;
  const ourL = r?.l ?? games.filter((n) => n.result!.score[0] < n.result!.score[1]).length;
  const rv = view.more.rivalry;
  const heat = r?.friendly ? "friendly" : (r?.heat ?? 0) >= rv.grudgeAt ? "hot" : (r?.heat ?? 0) >= rv.activeAt ? "warm" : "cold";
  const motto = t(`moreSite.rival.motto.${hash(id) % MOTTOS}`);
  const div = divName(t, c, c.league?.division);
  const designer = [...theirs].sort((a, b) => b.stats.aggression - a.stats.aggression)[0]?.name ?? clan.tag;
  const visits = 300 + (hash(`v${id}`) % 9000) + rec.w * 137 + (rs.rivalry ?? 0) * 40;
  const today = weekDate(c.season, c.year, c.week, view.clock, 6);
  const go = (p: SubPage) => {
    if (p === "forums") return openMore(openTab as never, "m-forum");
    if (p === "home" || p === "roster" || p === "matches") setPage(p);
  };
  const fixtures = (c.league?.fixtures ?? []).filter((f) => f.score && (f.a === id || f.b === id)).reverse();
  return (
    <section className="ms more-page" data-more="RivalSite" data-clan={id}>
      <header className="ms-hdr">
        <div>
          <h1>{t("moreSite.rival.title", { name: clan.name })}</h1>
          <p>{t("moreSite.rival.lead")}</p>
        </div>
      </header>
      <div className="ms-ie">
        <span className="tab"><Crest clan={clan} size={14} />{t("moreSite.rival.ieTab", { name: clan.name.toUpperCase(), motto })}</span>
        <span className="addr">http://{slugOf(clan.name)}.clan.lonernet.org/</span>
      </div>
      <div className="ms-web" data-theme={rs.theme}>
        <div className="ms-wrap">
          <Bolts />
          <Banner clan={clan} game={c.game} title={clan.name.toUpperCase()} slogan={rec.place ? t("moreSite.rival.slogan", { motto, division: div, place: rec.place }) : motto} poses={theirs.slice(0, 3).map((p) => ({ id: p.id, gun: p.gun }))} short={page !== "home"} cable={false} />
          <nav className="ms-nav" aria-label={t("moreSite.navLabel")}>
            {RIVAL_PAGES.map((p) => {
              const open = p === "home" || p === "roster" || p === "matches" || p === "forums";
              return (
                <button key={p} type="button" aria-current={p === page ? "page" : undefined} data-nav={p} disabled={!open} title={open ? undefined : t("moreSite.rival.membersOnly")} onClick={() => go(p)}>
                  {t(`moreSite.nav.${p}`)}
                </button>
              );
            })}
          </nav>
          {page === "home" && (
            <>
              <div className="ms-sub">
                <span>{t("moreSite.rival.record", { w: rec.w, l: rec.l })}</span>
                <span>{longDate(today)}</span>
              </div>
              <div className="ms-cols">
                <div className="lcol">
                  <Blk id="h2h" title={t("moreSite.rival.h2h")}>
                    <p><b>{t("moreSite.rival.vs", { name: c.clan.name })}</b></p>
                    <p>{t("moreSite.rival.score", { them: clan.name, a: ourL, b: ourW, tag: c.clan.tag })}</p>
                    {last && <p>{t("moreSite.rival.last", { a: last.result!.score[1], b: last.result!.score[0], map: last.result!.map || last.map })}</p>}
                    {r?.label && <p>{t(`moreSite.next.label.${r.label}`)}</p>}
                    <p style={{ color: heat === "cold" || heat === "friendly" ? undefined : "#ff8a6a", fontWeight: "bold" }}>{t("moreSite.rival.heat", { word: t(`moreSite.rival.heatWord.${heat}`) })}</p>
                  </Blk>
                  <TitlesBlock view={view} clan={id} />
                  <Blk id="sponsors" title={t("moreSite.block.sponsors")}>
                    {rs.looks?.sponsor ? (
                      <div className="ms-88">
                        <span className="ms-b88" style={{ background: "linear-gradient(#5a1a14,#1a0605)", color: "#ffb070" }}>{t(`moreSite.b88.${rs.looks.sponsor}`)}</span>
                      </div>
                    ) : (
                      <p>{t("moreSite.rival.noSponsor")}</p>
                    )}
                  </Blk>
                </div>
                <div className="ccol">
                  {posts.map((p) => (
                    <article key={p.key} className="ms-post" data-post={p.key}>
                      <h4>{p.title}</h4>
                      <div className="meta">{t("moreSite.post.postedBy")} <a>{p.by}</a> {t("moreSite.post.onPlain", { date: longDate(p.when) })}</div>
                      <div className="bd">
                        {p.star && (
                          <span className="ms-shot">
                            <Portrait id={p.star} name={p.by} game={c.game} size={120} />
                          </span>
                        )}
                        <div><p>{p.body}</p></div>
                      </div>
                    </article>
                  ))}
                </div>
                <div className="rcol">
                  <Blk id="shoutbox" title={t("moreSite.block.shoutbox")}>
                    <div className="ms-shout">
                      {shoutsOf(view, id, t).map((s, i) => (
                        <div key={i}><b>{s.who}:</b> {s.text}</div>
                      ))}
                    </div>
                  </Blk>
                </div>
              </div>
            </>
          )}
          {page === "roster" && (
            <div className="ms-page">
              <div className="ms-cards">
                {theirs.map((p) => (
                  <div key={p.id} className="ms-card" data-card={p.id}>
                    <div className="pic"><Figure id={p.id} game={c.game} gun={p.gun} w={150} h={210} /></div>
                    <b>[{clan.tag}]{p.name}</b>
                    <span>{[t(`lineup.pos.${p.pos}`), gunName(p.gun)].join(" · ")}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
          {page === "matches" && (
            <div className="ms-page">
              <Blk id="matches" title={t("moreSite.nav.matches")}>
                {fixtures.length === 0 ? (
                  <p>{t("moreSite.matches.none")}</p>
                ) : (
                  <table className="ms-wt">
                    <thead>
                      <tr><th>{t("moreSite.matches.date")}</th><th>{t("moreSite.matches.vs")}</th><th className="hm">{t("moreSite.matches.map")}</th><th>{t("moreSite.matches.score")}</th></tr>
                    </thead>
                    <tbody>
                      {fixtures.map((f, i) => {
                        const home = f.a === id;
                        const [a, b] = home ? f.score! : [f.score![1], f.score![0]];
                        return (
                          <tr key={i}>
                            <td>{shortDate(weekDate(c.season, c.year, f.week, view.clock))}</td>
                            <td>{clanName(c, home ? f.b : f.a)}</td>
                            <td className="hm">{f.map}</td>
                            <td className={a > b ? "w2" : a < b ? "l2" : ""}>{a} : {b}</td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                )}
              </Blk>
            </div>
          )}
          <div className="ms-foot">
            {rs.counter !== "hidden" && <>{t("moreSite.foot.visitors")} <Counter style={rs.counter} n={visits} /> · </>}
            {t("moreSite.foot.powered")} <b>e-Frag</b> 0.6 · {t("moreSite.rival.design", { who: designer })}
          </div>
        </div>
      </div>
    </section>
  );
}

