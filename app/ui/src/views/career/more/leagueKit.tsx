// The league pages' shared bits (mockups v6 05-09, 11, 12): words for "when", names on the
// forum, clan names that open their sites, and the Career additions' night kinds.
import { Fragment, type ReactNode } from "react";
import { fmtNumber, hasText, tr, type T } from "../../../i18n";
import { nickOf } from "../parts";
import type { TabProps } from "../tabProps";
import type { Career as CareerData, Night } from "../types";
import { openMore } from "./pages";
import type { When } from "./types";
import type { ForumPost, ForumThread, NewsItem, NightMore } from "./types-league";

/** a small stable number from a text (flavor counts on the forum: views, comments) */
export function hash(s: string) {
  let h = 7;
  for (let i = 0; i < s.length; i++) h = (Math.imul(h, 31) ^ s.charCodeAt(i)) >>> 0;
  return h;
}
export const num = (n: number) => fmtNumber(Math.round(n));

/** "This week", "Last week", "Week 3", "Fall 2003, week 9" */
export function whenText(t: T, c: CareerData, w: When | undefined) {
  if (!w) return "";
  const season = t(`seasons.${w.season || "spring"}`);
  if (w.year === c.year && w.season === c.season) {
    if (w.week === c.week) return t("moreLeague.when.thisWeek");
    if (w.week === c.week - 1) return t("moreLeague.when.lastWeek");
    return t("moreLeague.when.week", { week: w.week });
  }
  return t("moreLeague.when.long", { season, year: w.year, week: w.week });
}

/** accuse.rs and cups.rs keep an absolute week (events.rs abs_week: ((year - 2000) * 2 + fall) * 40 + week) */
export function absWhen(c: CareerData, abs: number): When {
  const half = Math.floor(abs / 40);
  const year = 2000 + Math.floor(half / 2);
  const fall = half % 2 === 1;
  const curFall = c.season.toLowerCase() === "fall";
  const season = year === c.year && fall === curFall ? c.season : fall ? "fall" : "spring";
  return { year, season, week: abs % 40 };
}

/** who posted: a player's name, the league admin, you, or someone nobody knows */
export function posterName(c: CareerData, who: string) {
  if (who === "admin") return tr("career:moreLeague.forum.admin");
  if (who === "*" || !who) return tr("career:moreLeague.forum.anon");
  return nickOf(c, who);
}
/** the clan a poster plays for (yours for "you") */
export function posterClan(c: CareerData, who: string) {
  if (who === "you") return c.clan;
  const p = c.players.find((x) => x.id === who);
  if (!p) return undefined;
  return p.clan === c.clan.id ? c.clan : c.others.find((o) => o.id === p.clan);
}

/** a thread's title: the logic keeps the starting post's key ("more.forum.claim.0"); the forum's
 *  own titles are ours (claim, rumor, your claim). The everyday threads (scene.rs: scrims, LF
 *  posts, results...) carry their own title key ("more.forum.scene.scrim.2.title"). */
export function threadTitle(t: T, th: ForumThread) {
  if (th.title?.startsWith("more.forum.scene.") && hasText(th.title, "career")) return t(th.title, th.args as Record<string, string>);
  const kind = threadKind(th);
  return t(`moreLeague.forum.titles.${kind}`, th.args as Record<string, string>);
}
/** claim, rumor, yours, a scene.rs kind (scrim, lfClan, result...), or other */
export function threadKind(th: ForumThread) {
  const k = th.posts[0]?.key ?? "";
  if (k.startsWith("more.forum.claim")) return "claim";
  if (k.startsWith("more.forum.rumor")) return "rumor";
  if (k.startsWith("more.forum.yourClaim")) return "yours";
  if (k.startsWith("more.forum.scene.")) return k.split(".")[3] || "other";
  return "other";
}
/** a post's words: its own arguments over the thread's (scene.rs replies keep only their own) */
export const threadPostText = (th: ForumThread, p: ForumPost) => postText(p.key, { ...th.args, ...p.args });
/** a When as one number, for the forum's last-post order */
export const whenOrder = (w: When | undefined) => (w ? w.year * 1000 + Math.max(0, ["spring", "summer", "fall", "winter"].indexOf((w.season || "spring").toLowerCase())) * 100 + w.week : 0);

export const newsText = (n: NewsItem) => tr(`career:${n.key}`, n.args as Record<string, string>);
export const postText = (key: string, args: Record<string, unknown>) => tr(`career:${key}`, args as Record<string, string>);

/** A clan's name that opens its site (yours: your own site) */
export function ClanLink({ c, id, openTab, children }: { c: CareerData; id: string; openTab: TabProps["openTab"]; children?: ReactNode }) {
  const name = id === c.clan.id ? c.clan.name : c.others.find((o) => o.id === id)?.name ?? id;
  return (
    <button type="button" className="lg-clan" data-clan-link={id} onClick={() => openMore(openTab as never, id === c.clan.id ? "m-site" : "m-rivalsite", id === c.clan.id ? "" : id)}>
      {children ?? name}
    </button>
  );
}

/** A text with every clan name in it turned into a link to that clan's site */
export function Linked({ c, text, openTab }: { c: CareerData; text: string; openTab: TabProps["openTab"] }) {
  const clans = [c.clan, ...c.others].filter((x) => x.name).sort((a, b) => b.name.length - a.name.length);
  if (!clans.length) return <>{text}</>;
  const esc = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`(${clans.map((x) => esc(x.name)).join("|")})`, "g");
  const parts = text.split(re);
  return (
    <>
      {parts.map((p, i) => {
        const cl = i % 2 === 1 ? clans.find((x) => x.name === p) : undefined;
        return cl ? <ClanLink key={i} c={c} id={cl.id} openTab={openTab} /> : <Fragment key={i}>{p}</Fragment>;
      })}
    </>
  );
}

// ---- the Career additions' nights (rest.rs "rest", cups.rs "cup") --------------------------

/** a night's kind as a plain string (the base Night type lists the v5 kinds) */
export const kindOf = (n: Night) => n.kind as string;
export const more = (n: Night) => n as Night & NightMore;
/** "Rest night", "Cup quarterfinal"... or the base kind's word */
export function nightKind(t: T, n: Night) {
  const k = kindOf(n);
  if (k === "rest") return t("moreLeague.week.restNight");
  // (by its stage when it has one: a regional cup's third-place game, a small cup's semifinal; K-24, K-26)
  if (k === "cup") {
    const st = more(n).stage;
    if (st === "third") return t("moreLeague.cup.third");
    const byStage = st === "final" ? 3 : st === "semi" ? 2 : st === "quarter" ? 1 : 0;
    return t(`moreLeague.cup.roundShort.${byStage || Math.min(3, Math.max(1, more(n).round ?? 1))}`);
  }
  return t(`night.${k}`);
}
/** the first night still to come that isn't a rest night */
export const nextReal = (c: CareerData) => c.nights.find((n) => n.state !== "done" && kindOf(n) !== "rest");
