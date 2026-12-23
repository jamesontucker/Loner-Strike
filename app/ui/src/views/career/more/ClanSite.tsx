// Your clan's website (mockups v6 02-clan-site, 02b-site-pages): an over-the-top 2004 clan site in
// an old browser, always with the clan logo, in the theme the customizer picked. Its own nav works
// with the career's real data: Home (the posts the site writes after nights, your welcome post),
// Forums (the league forum), Roster (player cards), Matches (played nights, to Replay or the
// result), Demos (Career recordings, to Replay), Sponsors (the real sponsor and the fund) and
// Join us (Tryouts, or Scouting). The sidebar blocks follow the customizer's order. SiteWeb draws
// it for both this page and the customizer's live preview (the draft there), so the two match.
import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { getJson, ON_THIS_COMPUTER, postJson, useActions } from "../../../api";
import { fmtDate, useT } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import { Crest, hash } from "../art";
import { Portrait } from "../models";
import { gk } from "../parts";
import type { TabProps } from "../tabProps";
import { failed, type Career as CareerData, type Fail, type Message, type Night, type Player, type View } from "../types";
import { seasonName } from "../earlier";
import { clanName, goTo, useReplay } from "../weekKit";
import { featureOn } from "./Links";
import { siteFileUrl } from "./api";
import { moreArg, openMore } from "./pages";
import FragAmp from "./FragAmp";
import { Banner, Blk, Bolts, Counter, Figure, LEFT_BLOCKS, longDate, nightDate, normCustom, slugOf, shortDate, themeStyle, timeText, weekDate, whenDate, type Pose } from "./siteKit";
import type { SiteCustom, SiteLine } from "./types-site";
import type { Rival } from "./types-league";
import "./site.css";
import { TitlesBlock } from "../pastKit";
import { divName } from "../league/names";
import { localName, sponsorName } from "../Fund";

export const SUBPAGES = ["home", "forums", "roster", "matches", "demos", "sponsors", "join"] as const;
export type SubPage = (typeof SUBPAGES)[number];
const FILES: Record<SubPage, string> = { home: "index.php", forums: "forums.php", roster: "roster.php", matches: "matches.php", demos: "demos.php", sponsors: "sponsors.php", join: "join.php" };

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type T = (k: string, a?: any) => string;

/** your clan's members (you are not in the list) */
export const membersOf = (c: CareerData) => c.players.filter((p) => p.clan === c.clan.id && !p.left);

/** who poses in the banner: the customizer's pick, else the first four who play */
export function posesOf(c: CareerData, cu: SiteCustom): Pose[] {
  const mem = membersOf(c);
  const ids = cu.poses.length ? cu.poses : [...mem.filter((p) => !p.bench), ...mem.filter((p) => p.bench)].slice(0, 4).map((p) => p.id);
  return ids.map((id) => ({ id, gun: id === "you" ? "ak47" : (mem.find((p) => p.id === id)?.gun ?? "ak47") })).filter((p) => p.id === "you" || mem.some((m) => m.id === p.id));
}

export function siteTitle(c: CareerData, cu: SiteCustom) {
  return (cu.title || c.clan.name).toUpperCase();
}
export function siteSlogan(view: View, cu: SiteCustom, t: T) {
  const c = view.career;
  const since = view.ladder?.history?.[0]?.year ?? c.year;
  const div = divName(t, c, c.league?.division);
  return cu.slogan || t("moreSite.slogan", { tag: c.clan.tag, year: since, division: div });
}
export function bannerImage(view: View, cu: SiteCustom) {
  if (!cu.image) return undefined;
  const url = siteFileUrl(view.career.id, cu.image);
  return `${url}${url.includes("?") ? "&" : "?"}v=${view.more?.site.visits ?? 0}`;
}

/** the next match night (or LAN night) */
export const nextMatch = (c: CareerData) => c.nights.find((n) => n.state !== "done" && (n.kind === "match" || n.kind === "lan"));
const nightWhen = (view: View, n: Night) => {
  const d = nightDate(view.career, n, view.clock);
  if (!n.at && view.clock) d.setHours(Math.floor(view.clock.minute / 60), view.clock.minute % 60);
  return d;
};
const rivalOf = (view: View, clan: string): Rival | undefined => view.more?.rivalry.rivals.find((r) => r.clan === clan);

const GUNS: Record<string, string> = { ak47: "AK", m4a1: "M4", awp: "AWP", mp5: "MP5", mp5navy: "MP5", deagle: "Deagle", famas: "FAMAS", galil: "Galil", sg552: "SG", aug: "AUG", scout: "Scout", p90: "P90", ump45: "UMP" };
export const gunName = (g: string) => GUNS[g] ?? g.toUpperCase();
const rating = (p: Player) => (p.form?.length ? (p.form.reduce((a, b) => a + b, 0) / p.form.length).toFixed(2) : "");

// ---- the blocks ----------------------------------------------------------------------------------

function NextMatchBlock({ view, openTab, t }: Pick<TabProps, "view" | "openTab"> & { t: T }) {
  const c = view.career;
  const n = nextMatch(c);
  if (!n) return <Blk id="nextMatch" title={t("moreSite.block.nextMatch")}><p>{t("moreSite.next.none")}</p></Blk>;
  const vs = c.others.find((o) => o.id === n.vs);
  const d = nightWhen(view, n);
  const label = rivalOf(view, n.vs)?.label;
  return (
    <Blk id="nextMatch" title={t("moreSite.block.nextMatch")}>
      <p style={{ display: "flex", gap: 6, alignItems: "center" }}>
        <Crest clan={c.clan} size={22} />
        <b>{t("moreSite.next.vs")}</b>
        {vs && <Crest clan={vs} size={22} />}
      </p>
      <p>
        <b className="lk">{clanName(c, n.vs)}</b>
        <br />
        {t("moreSite.next.when", { date: longDate(d).replace(/,\s*\d{4}$/, ""), time: timeText(d) })}
        <br />
        {n.map}
        {label && (
          <>
            {" · "}
            <span style={{ color: "#ff8a6a", fontWeight: "bold" }}>{t(`moreSite.next.label.${label}`)}</span>
          </>
        )}
      </p>
      {featureOn(view, "hltv") && (
        <button type="button" className="ms-gloss" onClick={() => openMore(openTab as never, "m-hltv")}>
          {t("moreSite.next.hltv")}
        </button>
      )}
    </Blk>
  );
}

function ServerBlock({ view, t }: { view: View; t: T }) {
  const c = view.career;
  const paid = view.money?.keep.server ?? true;
  const map = nextMatch(c)?.map ?? [...c.nights].reverse().find((n) => n.result)?.map ?? "de_dust2";
  const n = 3 + (hash(`srv${c.week}${c.id}`) % 10);
  return (
    <Blk id="server" title={t("moreSite.block.server")}>
      <div className="ms-srv">
        <p>{paid ? <b>● {t("moreSite.server.online")}</b> : <b className="off">● {t("moreSite.server.offline")}</b>} {t("moreSite.server.name", { tag: c.clan.tag })}</p>
        {paid ? (
          <>
            <p><i>{t("moreSite.server.line", { map, n })}</i></p>
            <p><i>83.141.x.x:27015</i></p>
          </>
        ) : (
          <p><i>{t("moreSite.server.unpaid")}</i></p>
        )}
      </div>
    </Blk>
  );
}

function PollBlock({ view, t }: { view: View; t: T }) {
  const c = view.career;
  const next = nextMatch(c);
  const maps = [...new Set([next?.map, ...[...c.nights].reverse().map((n) => n.map)].filter((m): m is string => !!m))].slice(0, 2);
  const caller = membersOf(c).find((p) => p.pos === "entry") ?? membersOf(c)[0];
  const options = [...maps, caller ? t("moreSite.poll.whatever", { name: caller.name }) : ""].filter(Boolean);
  const seed = hash(`poll${c.id}${c.week}`);
  const raw = options.map((_, i) => (i === 0 ? 50 + (seed % 20) : 8 + ((seed >>> (i * 5)) % 22)));
  const [pick, setPick] = useState(0);
  const [voted, setVoted] = useState(false);
  const votes = raw.map((v, i) => v + (voted && i === pick ? 1 : 0));
  const total = votes.reduce((a, b) => a + b, 0) || 1;
  const day = next ? fmtDate(nightWhen(view, next), { weekday: "long" }) : t("moreSite.poll.nextTime");
  return (
    <Blk id="poll" title={t("moreSite.block.poll")}>
      <div className="ms-poll">
        <p><b>{t("moreSite.poll.q", { day })}</b></p>
        {options.map((o, i) => (
          <div key={o}>
            <label>
              <input type="radio" name={`poll-${c.id}`} checked={pick === i} disabled={voted} onChange={() => setPick(i)} /> {o}
            </label>
            <div className="pb" style={{ width: `${Math.round((votes[i] / total) * 100)}%` }} />
          </div>
        ))}
        {voted ? <p>{t("moreSite.poll.voted")}</p> : <button type="button" className="ms-wbtn" onClick={() => setVoted(true)}>{t("moreSite.poll.vote")}</button>}
      </div>
    </Blk>
  );
}

function OnlineBlock({ view, t }: { view: View; t: T }) {
  const c = view.career;
  const on = onlineMembers(c);
  return (
    <Blk id="online" title={t("moreSite.block.online")}>
      <p>
        {t("moreSite.who.members")}{" "}
        {on.map((p, i) => (
          <span key={p.id}>
            {i > 0 && ", "}
            <a>{p.name}</a>
          </span>
        ))}
        {on.length > 0 && ", "}
        <a>{t("lineup.you")}</a>
      </p>
      <p>{t("moreSite.who.guests", { n: 1 + (hash(`g${c.week}${c.id}`) % 7) })}</p>
      <p>{t("moreSite.who.most", { n: 20 + Math.round((view.more?.site.visits ?? 0) / 40) })}</p>
    </Blk>
  );
}
const onlineMembers = (c: CareerData) => membersOf(c).filter((p) => hash(`on${c.week}${p.id}`) % 3 !== 0).slice(0, 3);

type ShoutItem = { kind: "shout"; index: number; who: string; text: string; vandal: boolean } | { kind: "banter"; who: string; text: string } | { kind: "season"; name: string };

export function shoutsOf(view: View, t: T, limit = 7): ShoutItem[] {
  const c = view.career;
  const mem = new Set(membersOf(c).map((p) => p.id));
  const nick = (id?: string) => {
    const p = c.players.find((x) => x.id === id);
    if (!p) return id ?? "?";
    const tag = c.others.find((o) => o.id === p.clan)?.tag;
    return tag && p.clan !== c.clan.id ? `${tag}|${p.name}` : p.name;
  };
  const shouts: ShoutItem[] = (view.more?.site.shouts ?? []).map((s, index) => ({ kind: "shout" as const, index, who: nick(s.who), text: t(s.key, s.args), vandal: !!s.vandal })).reverse();
  // (newest first; a new season's first days: the last lines before it too, under their season's
  // name, archive.rs recent)
  const keep = (m: Message) => m.chan === "#clan" && mem.has(m.who);
  const count = Math.max(2, limit - shouts.length);
  const now = c.messages.filter(keep).slice(-count);
  const before = now.length < count ? (view.recent ?? []).filter(keep).slice(-(count - now.length)) : [];
  const line = (m: Message): ShoutItem => ({ kind: "banter", who: nick(m.who), text: t(gk(m.key, m.args?.g), m.args as Record<string, unknown>) });
  const banter: ShoutItem[] = [...now].reverse().map(line);
  let was = "";
  for (const m of [...before].reverse()) {
    const name = seasonName(t, m);
    if (name !== was) banter.push({ kind: "season", name: (was = name) });
    banter.push(line(m));
  }
  const out: ShoutItem[] = [];
  let lines = 0;
  for (const x of [...shouts, ...banter]) {
    if (lines >= limit) break;
    out.push(x);
    if (x.kind !== "season") lines++;
  }
  // (never a season's name with nothing under it)
  while (out.length && out[out.length - 1].kind === "season") out.pop();
  return out;
}

function ShoutBlock({ view, setView, t }: Pick<TabProps, "view" | "setView"> & { t: T }) {
  const toast = useToast();
  const { run, busy } = useActions();
  const items = shoutsOf(view, t, 7);
  const vandals = (view.more?.site.shouts ?? []).map((s, i) => (s.vandal ? i : -1)).filter((i) => i >= 0);
  const clear = () =>
    run(
      "more:siteDelete",
      async () => {
        let last: View | null = null;
        // (the highest first: the ones before it keep their places)
        for (const index of [...vandals].sort((a, b) => b - a)) {
          const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(view.career.id)}/more`, { do: "siteDelete", what: "shout", index }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
          if (failed(r)) {
            toast(r.error);
            break;
          }
          last = r;
        }
        if (last) setView(last);
      },
      t("moreSite.shout.clearing"),
    );
  return (
    <Blk id="shoutbox" title={t("moreSite.block.shoutbox")}>
      <div className="ms-shout">
        {items.length === 0 && <div>{t("moreSite.shout.none")}</div>}
        {items.map((s, i) =>
          s.kind === "season" ? (
            <div key={`n${i}`} className="ms-season" data-season>— {s.name} —</div>
          ) : s.kind === "shout" && s.vandal ? (
            <div key={`s${s.index}`} className="vd" data-vandal="1">
              <b>{s.who}:</b> <span>{s.text}</span>
            </div>
          ) : (
            <div key={s.kind === "shout" ? `s${s.index}` : `b${i}`}>
              <b>{s.who}:</b> {s.text}
            </div>
          ),
        )}
        {vandals.length > 0 && (
          <div className="acts">
            <BusyButton className="ms-wbtn" busy={busy("more:siteDelete")} label={t("moreSite.shout.clear")} busyLabel={t("moreSite.shout.clearing")} onClick={clear} />
          </div>
        )}
      </div>
    </Blk>
  );
}

function ForumBlock({ view, openTab, t }: Pick<TabProps, "view" | "openTab"> & { t: T }) {
  const threads = [...(view.more?.site.forum ?? [])].reverse().slice(0, 3);
  return (
    <Blk id="forum" title={t("moreSite.block.forum")}>
      {threads.length === 0 ? (
        <p>{t("moreSite.forum.none")}</p>
      ) : (
        <ul>
          {threads.map((th) => {
            const first = th.posts[0];
            const text = first ? t(first.key, first.args) : th.id;
            return (
              <li key={th.id}>
                <button type="button" className="lk" onClick={() => openMore(openTab as never, "m-thread", th.id)}>
                  {text.length > 54 ? `${text.slice(0, 52)}…` : text}
                </button>
              </li>
            );
          })}
        </ul>
      )}
      <p style={{ marginTop: 4 }}>
        <button type="button" className="lk" onClick={() => openMore(openTab as never, "m-forum")}>{t("moreSite.forum.all")}</button>
      </p>
    </Blk>
  );
}

/** the real sponsors: the division's and the local one (rep.rs) */
export function sponsorsOf(view: View) {
  const out: { who: string; pays: number; local: boolean }[] = [];
  if (view.money?.sponsor) out.push({ ...view.money.sponsor, local: false });
  const l = view.more?.rep.localSponsor as { who?: string; pays?: number } | null;
  if (l?.who) out.push({ who: l.who, pays: l.pays ?? 0, local: true });
  return out;
}
const B88_COLORS = [["#1d2a33", "#0b1218", "#e9b872"], ["#5a1a14", "#1a0605", "#ffb070"], ["#2a3a1a", "#0b1206", "#d9e88a"], ["#33213f", "#120818", "#e0b0ff"]];

function SponsorsBlock({ view, openTab, t, go }: Pick<TabProps, "view" | "openTab"> & { t: T; go: (p: SubPage) => void }) {
  const c = view.career;
  const sp = sponsorsOf(view);
  return (
    <Blk id="sponsors" title={t("moreSite.block.sponsors")}>
      <div className="ms-88">
        {sp.map((s) => {
          const [a, b, ink] = B88_COLORS[hash(s.who) % B88_COLORS.length];
          return (
            <button key={s.who} type="button" className="ms-b88" style={{ background: `linear-gradient(${a},${b})`, color: ink }} onClick={() => go("sponsors")}>
              {s.local ? localName("moreSite.b88", s.who, true) : t(`moreSite.b88.${s.who}`)}
            </button>
          );
        })}
        <span className="ms-b88" style={{ background: "linear-gradient(#1d3466,#0b1426)", color: "#d9cf8d" }}>
          <Crest clan={c.clan} size={20} />
          <span>{c.clan.tag}<br />{t("moreSite.spons.link")}</span>
        </span>
        <button type="button" className="ms-b88" style={{ background: "linear-gradient(#333,#000)", color: "#3f3" }} onClick={() => openTab("locker")}>
          {t("moreSite.spons.irc")}
        </button>
      </div>
      {sp.length === 0 && <p style={{ marginTop: 4 }}>{t("moreSite.spons.none")}</p>}
    </Blk>
  );
}

// ---- posts -----------------------------------------------------------------------------------------

/** the night a post is about (same opponent and score) */
function nightOfPost(c: CareerData, p: SiteLine) {
  const a = p.args as { vs?: string; us?: number; them?: number };
  return [...c.nights].reverse().find((n) => n.result && clanName(c, n.vs) === a.vs && n.result.score[0] === a.us && n.result.score[1] === a.them);
}

export function Post({ view, openTab, post, t, welcome }: Pick<TabProps, "view" | "openTab"> & { post: SiteLine; t: T; welcome?: boolean }) {
  const c = view.career;
  const replay = useReplay();
  const kind = post.key.split(".").pop() ?? "";
  const a = post.args as Record<string, unknown>;
  const title = welcome ? t("moreSite.post.welcomeTitle", { tag: c.clan.tag }) : t(`moreSite.post.title.${kind}`, { ...a, tag: c.clan.tag });
  const by = post.by === "you" || !post.by ? t("lineup.you") : (c.players.find((p) => p.id === post.by)?.name ?? post.by);
  const star = !welcome ? c.players.find((p) => p.name === a.star && p.clan === c.clan.id) : undefined;
  const n = !welcome ? nightOfPost(c, post) : undefined;
  const rec = n?.result?.recording;
  return (
    <article className="ms-post" data-post={welcome ? "welcome" : kind}>
      <h4>{title}</h4>
      <div className="meta">
        {t("moreSite.post.postedBy")} <a>{by}</a> {t("moreSite.post.on", { date: longDate(n ? nightDate(c, n, view.clock) : whenDate(post.when, c, view.clock)), cat: t(welcome ? "moreSite.post.catNews" : "moreSite.post.catMatches") })}
      </div>
      <div className="bd">
        {star && (
          <span className="ms-shot">
            <Portrait id={star.id} name={star.name} game={c.game} size={120} />
          </span>
        )}
        <div>
          <p>{welcome ? post.key : t(post.key, a)}</p>
        </div>
      </div>
      {n && (
        <div className="ft">
          <button type="button" className="lk" onClick={() => goTo(openTab, "result", n.id)}>{t("moreSite.post.result")}</button>
          {rec && ON_THIS_COMPUTER && (
            <>
              {" | "}
              <button type="button" className="lk" disabled={replay.opening(`p${n.id}`)} onClick={() => replay.open(`p${n.id}`, rec)}>
                {replay.opening(`p${n.id}`) ? t("result.opening") : t("moreSite.post.demo")}
              </button>
            </>
          )}
        </div>
      )}
    </article>
  );
}

// ---- the sub pages -----------------------------------------------------------------------------------

function RosterCards({ view, t }: { view: View; t: T }) {
  const c = view.career;
  const you = view.role?.pos;
  return (
    <div className="ms-cards">
      <div className="ms-card" data-card="you">
        <div className="pic"><Figure id="you" game={c.game} gun="ak47" w={150} h={210} /></div>
        <b>[{c.clan.tag}]{t("lineup.you")}</b>
        <span>{[you ? t(`lineup.pos.${you}`) : "", t("moreSite.roster.leader")].filter(Boolean).join(" · ")}</span>
      </div>
      {membersOf(c).map((p) => (
        <div key={p.id} className={`ms-card${p.bench ? " bench" : ""}`} data-card={p.id}>
          <div className="pic"><Figure id={p.id} game={c.game} gun={p.gun} w={150} h={210} /></div>
          <b>[{c.clan.tag}]{p.name}</b>
          <span>{[t(`lineup.pos.${p.pos}`), gunName(p.gun), p.bench ? t("moreSite.roster.bench") : rating(p)].filter(Boolean).join(" · ")}</span>
        </div>
      ))}
    </div>
  );
}

const played = (c: CareerData) => c.nights.filter((n) => n.state === "done" && n.result && n.kind !== "dryrun").reverse();

function MatchesTable({ view, openTab, t, limit }: Pick<TabProps, "view" | "openTab"> & { t: T; limit?: number }) {
  const c = view.career;
  const replay = useReplay();
  const list = played(c).slice(0, limit ?? 99);
  return (
    <Blk id="matches" title={t("moreSite.nav.matches")}>
      {list.length === 0 ? (
        <p>{t("moreSite.matches.none")}</p>
      ) : (
        <table className="ms-wt">
          <thead>
            <tr><th>{t("moreSite.matches.date")}</th><th>{t("moreSite.matches.vs")}</th><th className="hm">{t("moreSite.matches.map")}</th><th>{t("moreSite.matches.score")}</th><th /></tr>
          </thead>
          <tbody>
            {list.map((n) => {
              const r = n.result!;
              const cls = r.score[0] > r.score[1] ? "w2" : r.score[0] < r.score[1] ? "l2" : "";
              const rec = r.recording;
              return (
                <tr key={n.id} data-night={n.id}>
                  <td>{shortDate(nightDate(c, n, view.clock))}</td>
                  <td>{clanName(c, n.vs)}{n.kind === "scrim" ? ` ${t("moreSite.matches.scrim")}` : ""}</td>
                  <td className="hm">{r.map || n.map}</td>
                  <td className={cls}>{r.score[0]} : {r.score[1]}</td>
                  <td>
                    {rec && ON_THIS_COMPUTER ? (
                      <BusyButton className="ms-gloss sm" busy={replay.opening(`m${n.id}`)} label={t("moreSite.matches.replay")} busyLabel={t("result.opening")} onClick={() => replay.open(`m${n.id}`, rec)} />
                    ) : (
                      <button type="button" className="ms-gloss sm" onClick={() => goTo(openTab, "result", n.id)}>{t("moreSite.matches.result")}</button>
                    )}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}
    </Blk>
  );
}

const baseName = (f: string) => f.split(/[\\/]/).pop() ?? f;

function DemosTable({ view, t, limit }: { view: View; t: T; limit?: number }) {
  const c = view.career;
  const replay = useReplay();
  const list = played(c).filter((n) => n.result?.recording).slice(0, limit ?? 99);
  const recs = useQuery({ queryKey: ["tools-recordings"], queryFn: () => getJson<{ recordings?: { file: string; size?: number }[] }>("/api/tools/recordings"), enabled: ON_THIS_COMPUTER && list.length > 0, staleTime: 30000 });
  const sizeOf = (f: string) => {
    const s = recs.data?.recordings?.find((x) => x.file === f || baseName(x.file) === baseName(f))?.size;
    return s ? `${(s / 1048576).toFixed(1)} MB` : "";
  };
  return (
    <Blk id="demos" title={t("moreSite.nav.demos")}>
      {list.length === 0 ? (
        <p>{t("moreSite.demos.none")}</p>
      ) : (
        <>
          <table className="ms-wt">
            <thead>
              <tr><th>{t("moreSite.demos.demo")}</th><th className="hm">{t("moreSite.demos.size")}</th><th /></tr>
            </thead>
            <tbody>
              {list.map((n) => {
                const rec = n.result!.recording!;
                return (
                  <tr key={n.id} data-demo={n.id}>
                    <td className="file">{baseName(rec)}</td>
                    <td className="hm">{sizeOf(rec)}</td>
                    <td>
                      {ON_THIS_COMPUTER ? (
                        <BusyButton className="ms-gloss sm" busy={replay.opening(`d${n.id}`)} label={t("moreSite.demos.watch")} busyLabel={t("result.opening")} onClick={() => replay.open(`d${n.id}`, rec)} />
                      ) : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
          <p className="ms-note">{t("moreSite.demos.note")}</p>
        </>
      )}
    </Blk>
  );
}

function SponsorsPage({ view, t }: { view: View; t: T }) {
  const c = view.career;
  const sp = sponsorsOf(view);
  const last = view.money?.ledger?.[view.money.ledger.length - 1];
  return (
    <div className="ms-g2">
      <Blk id="sponsorList" title={t("moreSite.nav.sponsors")}>
        <div className="ms-spons">
          {sp.length === 0 && <p>{t("moreSite.spons.none")}</p>}
          {sp.map((s) => {
            const [a, b, ink] = B88_COLORS[hash(s.who) % B88_COLORS.length];
            return (
              <div key={s.who} className="row" data-sponsor={s.who}>
                <span className="ms-b88" style={{ background: `linear-gradient(${a},${b})`, color: ink }}>{s.local ? localName("moreSite.b88", s.who, true) : t(`moreSite.b88.${s.who}`)}</span>
                <span>
                  <b>{s.local ? localName("moreSite.sponsor", s.who) : t(`money.sponsors.${s.who}`)}</b>
                  <br />
                  {t(s.local ? "moreSite.spons.localPays" : "moreSite.spons.pays", { pays: s.pays })}
                </span>
              </div>
            );
          })}
        </div>
      </Blk>
      <Blk id="fund" title={t("moreSite.spons.fund")}>
        <p className="ms-spons"><span className="big">${c.fund}</span></p>
        <p>{t("moreSite.spons.fundLine")}</p>
        {last && (
          <table className="ms-wt">
            <tbody>
              {last.lines.map((l, i) => (
                <tr key={i}>
                  <td>{t(l.key, { count: l.count ?? 0, who: l.who ? sponsorName(l.who) : "" })}</td>
                  <td className={l.amount >= 0 ? "w2" : "l2"}>{l.amount >= 0 ? "+" : "−"}${Math.abs(l.amount)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Blk>
    </div>
  );
}

// ---- the site ------------------------------------------------------------------------------------

export function SiteNav({ page, go, t, items = SUBPAGES }: { page: SubPage; go: (p: SubPage) => void; t: T; items?: readonly SubPage[] }) {
  return (
    <nav className="ms-nav" aria-label={t("moreSite.navLabel")}>
      {items.map((p) => (
        <button key={p} type="button" aria-current={p === page ? "page" : undefined} data-nav={p} onClick={() => go(p)}>
          {t(`moreSite.nav.${p}`)}
        </button>
      ))}
    </nav>
  );
}

export function SiteFoot({ view, cu, t, short }: { view: View; cu: SiteCustom; t: T; short?: boolean }) {
  const c = view.career;
  const since = view.ladder?.history?.[0]?.year ?? c.year;
  const n = view.more?.site.visits ?? 0;
  return (
    <div className="ms-foot">
      {short ? (
        <>
          {cu.counter !== "hidden" && <>{t("moreSite.foot.visitors")} <Counter style={cu.counter} n={n} /> · </>}
          {t("moreSite.foot.powered")} <b>FragNuke</b> 6.5
        </>
      ) : (
        <>
          {cu.counter !== "hidden" && <>{t("moreSite.foot.youAre")} <Counter style={cu.counter} n={n} /> {t("moreSite.foot.since", { year: since })} · </>}
          {t("moreSite.foot.best")} · {t("moreSite.foot.powered")} <b>FragNuke</b> 6.5 © {c.year}
        </>
      )}
    </div>
  );
}

/** The site in its window: banner, nav, the page, the foot. The site page and the customizer's
 *  live preview both draw it, with `cu` the saved settings or the draft. `preview`: the home page,
 *  nothing to click, the radio shown but never playing. */
export function SiteWeb({ view, setView, openTab, cu, page, go, t, preview }: TabProps & { cu: SiteCustom; page: SubPage; go: (p: SubPage) => void; t: T; preview?: boolean }) {
  const c = view.career;
  const site = view.more!.site;
  const today = weekDate(c.season, c.year, c.week, view.clock, 6);
  const posts: { p: SiteLine; welcome?: boolean }[] = [...(site.posts ?? [])].reverse().map((p) => ({ p }));
  if (cu.welcome) posts.unshift({ p: { key: cu.welcome, args: {}, by: "you", when: { season: c.season, week: c.week, year: c.year } }, welcome: true });
  const blockOf = (id: string) => {
    switch (id) {
      case "nextMatch":
        return <NextMatchBlock key={id} view={view} openTab={openTab} t={t} />;
      case "server":
        return <ServerBlock key={id} view={view} t={t} />;
      case "poll":
        return <PollBlock key={id} view={view} t={t} />;
      case "online":
        return <OnlineBlock key={id} view={view} t={t} />;
      case "music":
        return cu.music.on ? <Blk key={id} id="music" title={t("moreSite.block.music")}><FragAmp view={view} cu={cu} preview={preview} /></Blk> : null;
      case "shoutbox":
        return (
          <div key={id}>
            <ShoutBlock view={view} setView={setView} t={t} />
            <ForumBlock view={view} openTab={openTab} t={t} />
          </div>
        );
      case "sponsors":
        return <SponsorsBlock key={id} view={view} openTab={openTab} t={t} go={go} />;
    }
    return null;
  };
  // (the radio is on when its block is: the customizer keeps the two together)
  const on = cu.blocks.filter((b) => b.on || (b.id === "music" && cu.music.on));
  const left = on.filter((b) => LEFT_BLOCKS.includes(b.id)).map((b) => blockOf(b.id));
  const right = on.filter((b) => !LEFT_BLOCKS.includes(b.id)).map((b) => blockOf(b.id));
  if (!on.some((b) => b.id === "shoutbox")) right.push(<ForumBlock key="forum" view={view} openTab={openTab} t={t} />);
  return (
    <div className="ms-web" data-theme={cu.theme} style={themeStyle(cu, c.clan)} data-preview={preview || undefined} aria-label={preview ? t("moreSite.custom.preview") : undefined}>
      <div className={`ms-wrap${preview ? " ms-noact" : ""}`} aria-hidden={preview || undefined}>
        <Bolts />
        <Banner clan={c.clan} game={c.game} title={siteTitle(c, cu)} slogan={page === "home" ? siteSlogan(view, cu, t) : t(`moreSite.nav.${page}`)} poses={posesOf(c, cu)} image={bannerImage(view, cu)} short={page !== "home"} />
        <SiteNav page={page} go={go} t={t} />
        {page === "home" && (
          <>
            <div className="ms-sub">
              <span>{t("moreSite.guest")}</span>
              <span>{t("moreSite.online", { date: longDate(today), count: onlineMembers(c).length + 1 })}</span>
            </div>
            <div className="ms-cols">
              <div className="lcol">
                <TitlesBlock view={view} clan={c.clan.id} />
                {left}
              </div>
              <div className="ccol">
                {posts.length === 0 && <div className="ms-empty">{t("moreSite.post.none")}</div>}
                {posts.map(({ p, welcome }, i) => (
                  <Post key={i} view={view} openTab={openTab} post={p} t={t} welcome={welcome} />
                ))}
              </div>
              <div className="rcol">{right}</div>
            </div>
          </>
        )}
        {page === "roster" && (
          <div className="ms-page">
            <RosterCards view={view} t={t} />
            <div className="ms-g2">
              <MatchesTable view={view} openTab={openTab} t={t} limit={5} />
              <DemosTable view={view} t={t} limit={5} />
            </div>
          </div>
        )}
        {page === "matches" && (
          <div className="ms-page">
            <MatchesTable view={view} openTab={openTab} t={t} />
          </div>
        )}
        {page === "demos" && (
          <div className="ms-page">
            <DemosTable view={view} t={t} />
          </div>
        )}
        {page === "sponsors" && (
          <div className="ms-page">
            <SponsorsPage view={view} t={t} />
          </div>
        )}
        <SiteFoot view={view} cu={cu} t={t} short={page !== "home"} />
      </div>
    </div>
  );
}

export default function ClanSite({ view, setView, openTab, siteNav }: TabProps & { /** in the Browser: its sub-pages go through the window's history */ siteNav?: (p: string) => void }) {
  const { t } = useT("career");
  const more = view.more;
  const c = view.career;
  const cu = useMemo(() => normCustom(more?.site.custom), [more?.site.custom]);
  const [page, setPage] = useState<SubPage>(() => {
    const a = moreArg();
    return (SUBPAGES as readonly string[]).includes(a) ? (a as SubPage) : "home";
  });
  if (!more) return <section className="panel more-page" data-more="ClanSite" />;
  const go = (p: SubPage) => {
    if (siteNav && p !== "join") return siteNav(p);
    if (p === "forums") return openMore(openTab as never, "m-forum");
    if (p === "join") return openTab(view.tryouts ? "tryouts" : "scouting");
    setPage(p);
  };
  const div = divName(t, c, c.league?.division);
  return (
    <section className="ms more-page" data-more="ClanSite" data-page={page}>
      <header className="ms-hdr">
        <div>
          <h1>{t("moreSite.title")}</h1>
          <p>{t("moreSite.lead")}</p>
        </div>
        <div className="ms-row">
          <button type="button" className="btn" data-go="m-custom" onClick={() => openMore(openTab as never, "m-custom")}>{t("moreSite.customize")}</button>
        </div>
      </header>
      <div className="ms-ie">
        <span className="tab"><Crest clan={c.clan} size={14} />{t("moreSite.ieTab", { name: c.clan.name, tag: c.clan.tag, page: t(`moreSite.nav.${page}`) })}</span>
        <button type="button" className="tab" onClick={() => openMore(openTab as never, "m-forum")}>{t("moreSite.ieForum", { division: div })}</button>
        <span className="addr">http://www.{slugOf(c.clan.name)}.cjb.net/{FILES[page]}</span>
      </div>
      <SiteWeb view={view} setView={setView} openTab={openTab} cu={cu} page={page} go={go} t={t} />
    </section>
  );
}
