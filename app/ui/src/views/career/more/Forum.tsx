// The league forum and fragwire.net (mockup v6 05-league-forum-news): a vBulletin-style forum with
// the threads the season wrote (claims, rumors, your own claim) and the scene's news feed. Lore to
// read; a thread opens m-thread, a clan's name opens its site.
import { hasText, useT } from "../../../i18n";
import type { TabProps } from "../tabProps";
import "../week.css";
import "./league-more.css";
import { ClanLink, hash, Linked, newsText, num, posterClan, posterName, threadKind, threadTitle, whenOrder, whenText } from "./leagueKit";
import { openMore } from "./pages";
import type { ForumThread, NewsItem } from "./types-league";
import { divName } from "../league/names";

/** the forum's division line: "Open Division" */
export function useDivision(view: TabProps["view"]) {
  const { t } = useT("career");
  const div = view.career.league?.division || "open";
  return t("moreLeague.forum.division", { division: divName(t, view.career, div) });
}

export default function Forum({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const site = view.more?.site;
  // (newest last post first, as a vBulletin board: a reply brings a thread back up; the newest
  // thread first among the same week's)
  const lastOrder = (th: ForumThread) => whenOrder(th.posts[th.posts.length - 1]?.when);
  const threads = [...((site?.forum ?? []) as unknown as ForumThread[])].reverse().sort((a, b) => lastOrder(b) - lastOrder(a));
  const news = [...((site?.news ?? []) as unknown as NewsItem[])].reverse();
  const division = useDivision(view);
  const rep = view.more?.rep.rep ?? 30;
  const online = 8 + Math.round(rep / 3) + (hash(`${c.id}${c.week}`) % 9);
  const members = Math.max(3, Math.round(online / 3));
  const thisWeek = (th: ForumThread) => {
    const w = th.posts[th.posts.length - 1]?.when;
    return !!w && w.year === c.year && w.season === c.season && c.week - w.week <= 1;
  };
  return (
    <div className="wk-page lgm" data-more="Forum">
      <section className="wk-hdr">
        <div>
          <h2>{t("moreLeague.forum.title")}</h2>
          <p className="wk-dim">{t("moreLeague.forum.sub")}</p>
        </div>
      </section>
      <div className="lg-g21">
        <div className="lg-web">
          <div className="lg-vb">
            <div className="crumb">
              <span className="lk">{t("moreLeague.forum.forums")}</span> › <span className="lk">{division}</span> › {t("moreLeague.forum.general")}
            </div>
            <table>
              <thead>
                <tr>
                  <th className="ic" aria-label={t("moreLeague.forum.state")} />
                  <th>{t("moreLeague.forum.thread")}</th>
                  <th className="n hidem">{t("moreLeague.forum.replies")}</th>
                  <th className="n hidem">{t("moreLeague.forum.views")}</th>
                  <th className="hidem">{t("moreLeague.forum.lastPost")}</th>
                </tr>
              </thead>
              <tbody>
                <tr className="cat">
                  <td colSpan={5}>{`${division} · ${t(`seasons.${c.season || "spring"}`)} ${c.year}`}</td>
                </tr>
                {threads.map((th, i) => {
                  const first = th.posts[0];
                  const last = th.posts[th.posts.length - 1];
                  const replies = Math.max(0, th.posts.length - 1);
                  const views = 40 + replies * 37 + (hash(th.id) % 120) + rep * 3;
                  const hot = thisWeek(th) && (threadKind(th) === "claim" || threadKind(th) === "yours" || replies >= 5);
                  const old = !thisWeek(th);
                  const starter = first ? posterClan(c, first.who) : undefined;
                  return (
                    <tr key={th.id} data-thread={th.id}>
                      <td className="ic">
                        <i className={hot ? "hot" : old ? "old" : ""} />
                      </td>
                      <td className={`ti${i % 2 ? " alt" : ""}`}>
                        <button type="button" className="lg-th" onClick={() => openMore(openTab as never, "m-thread", th.id)}>
                          {threadTitle(t, th)}
                        </button>
                        <small>
                          {first ? posterName(c, first.who) : ""}
                          {starter && starter.id !== c.clan.id && (
                            <>
                              {" · "}
                              <ClanLink c={c} id={starter.id} openTab={openTab} />
                            </>
                          )}
                        </small>
                      </td>
                      <td className="n hidem">{num(replies)}</td>
                      <td className="n hidem">{num(views)}</td>
                      <td className="hidem alt">
                        {whenText(t, c, last?.when)}
                        <br />
                        {t("moreLeague.forum.by")} <b>{last ? posterName(c, last.who) : ""}</b>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
            {!threads.length && <p className="lg-none">{t("moreLeague.forum.none")}</p>}
            <p className="lg-foot">{t("moreLeague.forum.foot", { online, members, guests: online - members })}</p>
          </div>
        </div>
        <div className="wk-box">
          <h2 className="lg-fw">fragwire.net</h2>
          {news.length ? (
            <ul className="lg-feed">
              {news.map((n, i) => {
                const hot = n.key === "more.news.derby" || n.key === "more.news.claim" || n.key.startsWith("more.news.verdict");
                const subKey = `moreLeague.news.sub.${n.key.replace(/^more\.news\./, "").replace(/\./g, "_")}`;
                const sub = hasText(subKey, "career") ? t(subKey, n.args as Record<string, string>) : "";
                return (
                  <li key={i} className={hot ? "hot" : ""}>
                    <time>{whenText(t, c, n.when)}</time>
                    <span>
                      <b>
                        <Linked c={c} text={newsText(n)} openTab={openTab} />
                      </b>
                      {sub && <small>{sub}</small>}
                    </span>
                    <span className="cm" title={t("moreLeague.news.comments")}>{num(2 + (hash(`${n.key}${i}${n.when.week}`) % (hot ? 60 : 20)))}</span>
                  </li>
                );
              })}
            </ul>
          ) : (
            <p className="wk-sm wk-dim">{t("moreLeague.news.none")}</p>
          )}
        </div>
      </div>
    </div>
  );
}
