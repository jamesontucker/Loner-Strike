// A league forum thread (mockup v6 06-forum-thread): the posts the season wrote, vBulletin style.
// Argument: the thread id (site.rs forum). Clan names open their sites.
import { fmtDate, hasText, useT } from "../../../i18n";
import { Crest } from "../art";
import { Portrait } from "../models";
import type { TabProps } from "../tabProps";
import "../week.css";
import "./league-more.css";
import { useDivision } from "./Forum";
import { ClanLink, hash, num, posterClan, posterName, threadKind, threadPostText, threadTitle, whenText } from "./leagueKit";
import { moreArg, openMore } from "./pages";
import type { ForumPost, ForumThread } from "./types-league";

export default function Thread({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const threads = (view.more?.site.forum ?? []) as unknown as ForumThread[];
  const id = moreArg();
  const th = threads.find((x) => x.id === id) ?? (id ? undefined : threads[threads.length - 1]);
  const division = useDivision(view);
  const back = () => openMore(openTab as never, "m-forum");
  if (!th) {
    return (
      <div className="wk-page lgm" data-more="Thread">
        <section className="wk-hdr">
          <div>
            <h2>{t("moreLeague.thread.goneTitle")}</h2>
            <p className="wk-dim">{t("moreLeague.thread.gone")}</p>
          </div>
        </section>
        <button type="button" className="wk-btn" onClick={back}>{t("moreLeague.thread.back")}</button>
      </div>
    );
  }
  const title = threadTitle(t, th);
  const sub = `moreLeague.thread.sub.${threadKind(th)}`;
  return (
    <div className="wk-page lgm" data-more="Thread">
      <section className="wk-hdr">
        <div>
          <h2>{t("moreLeague.thread.title", { title })}</h2>
          <p className="wk-dim">{t(hasText(sub, "career") ? sub : "moreLeague.thread.sub.other")}</p>
        </div>
      </section>
      <div className="lg-web lg-thread">
        <div className="lg-vb">
          <div className="crumb">
            <button type="button" onClick={back}>{t("moreLeague.forum.forums")}</button> › <button type="button" onClick={back}>{division}</button> › {title}
          </div>
          {th.posts.map((p, i) => (
            <Post key={i} th={th} p={p} n={i + 1} view={view} openTab={openTab} />
          ))}
        </div>
      </div>
    </div>
  );
}

function Post({ th, p, n, view, openTab }: { th: ForumThread; p: ForumPost; n: number; view: TabProps["view"]; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const c = view.career;
  const admin = p.who === "admin";
  const clan = admin ? undefined : posterClan(c, p.who);
  const mine = clan?.id === c.clan.id;
  const player = c.players.find((x) => x.id === p.who);
  const name = posterName(c, p.who);
  const logoAvatars = view.more?.site.custom?.logoAvatars ?? true;
  const h = hash(`${c.id}/${p.who}`);
  // forum flavor: when they joined (a year or two before the season) and how much they post
  const joined = fmtDate(new Date(c.year - 1 - (h % 2), h % 12, 1), { month: "short", year: "numeric" });
  const posts = admin ? 4000 + (h % 2000) : 40 + (h % 1500);
  const avatar = admin ? (
    <span className="av adm" aria-hidden="true" />
  ) : mine && (logoAvatars || p.who === "you") ? (
    <span className="av" aria-hidden="true"><Crest clan={c.clan} size={48} /></span>
  ) : player ? (
    <span className="av" aria-hidden="true"><Portrait id={player.id} name={player.name} game={c.game} size={64} /></span>
  ) : clan ? (
    <span className="av" aria-hidden="true"><Crest clan={clan} size={48} /></span>
  ) : (
    <span className="av" aria-hidden="true" />
  );
  return (
    <div className={`lg-vbp${admin ? " adm" : ""}`} data-post={n}>
      <div className="ph">
        <span>{whenText(t, c, p.when)}</span>
        <span>#{n}</span>
      </div>
      <div className="au">
        <b>{name}</b>
        {avatar}
        <span>
          {admin ? t("moreLeague.thread.admin") : clan ? <ClanLink c={c} id={clan.id} openTab={openTab} /> : t("moreLeague.thread.guest")}
          <br />
          {t("moreLeague.thread.joined", { when: joined })}
          <br />
          {t("moreLeague.thread.posts", { count: posts, n: num(posts) })}
          {clan?.tag && (
            <>
              <br />
              <span className="lg-ub">{clan.tag}</span>
            </>
          )}
        </span>
      </div>
      <div className="vtx">
        {threadPostText(th, p)}
        {clan && player && <div className="sig">{`[${clan.tag}] ${name} · ${player.pos}`}</div>}
      </div>
    </div>
  );
}
