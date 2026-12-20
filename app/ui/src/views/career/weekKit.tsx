// The Week tab's shared pieces (mockup v5 06/10/11/12/13): which night a page shows, the night's
// actions (play, watch, skip, turn down, stop, start over), opening a recording in Replay, and
// the week's seven days worked out from the real nights.
import { useTools } from "../../stores/tools";
import { getJson, getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtDate, gameLanguage, serverText, tr, useT } from "../../i18n";
import { useQuery } from "@tanstack/react-query";
import { useSetupJob } from "../../queries";
import { useActivityStore, useNav } from "../../store";
import { useState } from "react";
import { useAppInfo } from "../../queries";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { failed, type Career as CareerData, type Clock, type Fixture, type Night, type Outcome, type View } from "./types";
import type { GbJob } from "../../types";
import type { Tab } from "./parts";

// ---- is the game here to play a night ----------------------------------------------------

/** Whether a night can start here: the game found and Loner-Strike set up on it (the core).
 *  While the app info loads it counts as ready (no flash of the warning). */
export function useGameReady() {
  const { data: app } = useAppInfo();
  const setSetupOpen = useNav((s) => s.setSetupOpen);
  const ready = !app || (!!app.game && (app.game.installed ?? []).includes("core"));
  return { ready, setUp: () => setSetupOpen(true) };
}

/** The reason up front when a night can't start: no game set up, and the button to set it up */
export function NoGameLine() {
  const { t } = useT("career");
  const { setUp } = useGameReady();
  return (
    <div className="wk-nogame" role="note">
      <p className="career-warn wk-sm">{t("week2.noGame")}</p>
      <button type="button" className="wk-btn wk-small" onClick={setUp}>{t("week2.setUp")}</button>
    </div>
  );
}

// ---- which night a page shows ------------------------------------------------------------

/** A night picked on the week for a page (the result, match night, why you lost). A page reads it
 *  when it opens; a pick older than a few seconds is stale (the page was opened another way). */
const PICK = "ls.career.pick";
export function pick(tab: Tab, night: string) {
  try {
    sessionStorage.setItem(PICK, JSON.stringify({ tab, night, at: Date.now() }));
  } catch {
    /* private window: the page shows its default night */
  }
}
export function picked(tab: Tab): string | null {
  try {
    const p = JSON.parse(sessionStorage.getItem(PICK) ?? "null") as { tab: string; night: string; at: number } | null;
    return p && p.tab === tab && Date.now() - p.at < 5000 ? p.night : null;
  } catch {
    return null;
  }
}
/** Opens a page for a night */
export const goTo = (openTab: (t: Tab) => void, tab: Tab, night: string) => (pick(tab, night), openTab(tab));

// ---- Valve's server, before the first bots match ----------------------------------------

/** servers.rs base_view: whether "Let bots play" needs Valve's server downloaded first */
type BaseState = { ready: boolean; own_server?: boolean; mb: number; minutes: [number, number]; getting: boolean };

/** Under the night's buttons until Valve's server is here: the first "Let bots play" downloads it
 *  (about 1 GB) and sets the hidden server up, so it's offered now, with its progress while it
 *  comes (r62 Windows bench, finding 4: the first scrim's result came 15 minutes after the click). */
export function HiddenServerOffer({ game, quick }: { game: string; quick?: boolean }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [asked, setAsked] = useState(0);
  const q = useQuery({
    queryKey: ["serversBase", game, asked],
    queryFn: ({ signal }) => getJsonAt<BaseState>(`/api/servers/base?game=${encodeURIComponent(game)}`, null, signal),
    enabled: ON_THIS_COMPUTER && !quick,
    refetchInterval: (r) => (r.state.data?.getting ? 2000 : false),
  });
  const job = useSetupJob().data;
  const b = q.data;
  if (!b || b.ready !== false || quick) return null;
  const step = job?.state === "running" ? job.steps.find((s) => s.state === "running") : undefined;
  const get = () =>
    run(`career:base:${game}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/servers/base/get", { game }).catch(() => ({ error: t("errors.unreachable") }));
      if (r.error) return toast(serverText(r), true);
      setAsked((n) => n + 1);
    }, t("night.baseStarting"));
  return (
    <div className="wk-sm career-base-offer" role="note" data-base-offer>
      {b.getting ? (
        <p aria-live="polite">
          {t("night.baseProgress", { pct: Math.round((job?.progress ?? 0) * 100) })}
          {step?.detail ? <span className="wk-dim"> · {step.detail}</span> : null}
        </p>
      ) : (
        <>
          <p>{t("night.baseOffer", { mb: b.mb, min: b.minutes[0], max: b.minutes[1] })}</p>
          <BusyButton className="wk-btn wk-small" busy={busy(`career:base:${game}`)} label={t("night.baseGet")} busyLabel={t("night.baseStarting")} onClick={get} />
        </>
      )}
    </div>
  );
}

// ---- the night's actions -----------------------------------------------------------------

/** A night's map that isn't on this computer (career/mod.rs missing_map) */
type MissingMap = { map: string; night: string; fetch: boolean; size?: number | null; instead: string };

export function useNightActions(c: CareerData, n: Night | undefined, setView: (v: View) => void) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const key = `career:start:${c.id}`;
  const declineKey = `career:decline:${c.id}`;
  const stopKey = `career:stop:${c.id}`;
  // the night's map downloading before it starts (maps.rs): the button says how far it is
  const [mapLabel, setMapLabel] = useState<string | null>(null);
  // (the button is narrow: a short label there; the activity line up top names the map)
  const say = (label: string | null, short: string | null = label) => {
    setMapLabel(short);
    if (label) useActivityStore.setState((s) => (key in s.running ? { running: { ...s.running, [key]: label } } : s));
  };
  /** The night's map isn't on this computer: download it (true when it's in), or, when it can't be
   *  had, play the night on the stock map closest to it (true when switched); false: not now */
  const bringMap = async (m: MissingMap): Promise<boolean> => {
    const base = `/api/career/${encodeURIComponent(c.id)}`;
    // (a map nothing can fetch, a custom league's: no download was tried, so it says so; K-19)
    const instead = async () => {
      if (!(await ask(t(m.fetch ? "night.mapInsteadAsk" : "night.mapNoSourceAsk", { map: m.map, instead: m.instead }), { ok: t("night.mapInsteadOk", { map: m.instead }) }))) return false;
      const v = await postJson<View | { ok: false; error: string }>(`${base}/map-instead`, { night: m.night }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true), false;
      setView(v);
      return true;
    };
    if (!m.fetch) return instead();
    say(t("night.mapGetting", { map: m.map }), t("night.mapGettingShort"));
    try {
      const g = await postJson<{ ok: true; job: string } | { ok: false; error: string }>(`${base}/get-map`, { night: m.night }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(g)) return toast(g.error, true), instead();
      if (!g.job) return true;
      // (the map store's job, every half second; given up on after ten minutes)
      const until = Date.now() + 10 * 60_000;
      while (Date.now() < until) {
        await new Promise((ok) => setTimeout(ok, 500));
        // (the route answers a bare list of jobs, as GetMore and Community read it: R-002)
        const list = await getJson<GbJob[]>("/api/gb/jobs").catch(() => null);
        const j = Array.isArray(list) ? list.find((x) => x.id === g.job) : undefined;
        if (!j) continue;
        if (j.state === "done") return toast(t("night.mapGot", { map: m.map })), true;
        if (j.state === "error") return toast(t("night.mapGetFailed", { map: m.map, reason: j.message ?? "" }), true), instead();
        if (j.size && j.size > 0) {
          const pct = Math.min(99, Math.round((100 * (j.got ?? 0)) / j.size));
          say(t("night.mapGettingPct", { map: m.map, pct }), t("night.mapGettingShortPct", { pct }));
        }
      }
      toast(t("night.mapGetSlow", { map: m.map }), true);
      return instead();
    } finally {
      say(null);
    }
  };
  /** play or watch in the game, or skip (bots on a hidden server); a stopped night goes on or starts over */
  const start = async (how: "play" | "watch" | "skip", resume = false) => {
    if (!n) return;
    // (the first bots match downloads Valve's server: said first, with its size and how long; r62 finding 4)
    if (how === "skip" && c.league?.level !== "quick" && !(await firstBotsMatch(c.game))) return;
    return run(key, async () => {
      const path = how === "skip" ? "skip" : "play";
      const body = how === "skip" ? { night: n.id, resume } : { night: n.id, how, resume, lang: gameLanguage() };
      const go = () => postJson<View | { ok: false; error: string; missingMap?: MissingMap }>(`/api/career/${encodeURIComponent(c.id)}/${path}`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      let r = await go();
      // (never on a map that isn't there: it comes in first, or the night moves to another)
      if (failed(r) && "missingMap" in r && r.missingMap) {
        if (!(await bringMap(r.missingMap))) return;
        r = await go();
      }
      if (failed(r)) return toast(r.error, true);
      setView(r);
      // (Match simulation Quick: a skip is done at once, from the league report)
      const quick = how === "skip" && r.career.nights.find((x) => x.id === n.id)?.state === "done";
      toast(quick ? t("night.quickDone") : how === "skip" ? t("night.skipStarted") : how === "watch" ? t("night.watchStarted") : t("night.started"));
    }, how === "skip" ? t("night.skipStarting") : t("night.starting"));
  };
  /** Whether a bots match can start now: Valve's server is here (or a server of the player's to
   *  copy), or the player said yes to downloading it first; false while it's downloading */
  const firstBotsMatch = async (game: string): Promise<boolean> => {
    const b = await getJson<BaseState>(`/api/servers/base?game=${encodeURIComponent(game)}`).catch(() => null);
    // (only a clear "not here": an older app, or none to ask, plays on as before)
    if (!b || b.ready !== false) return true;
    if (b.getting) return toast(t("night.baseGetting"), true), false;
    return ask(t("night.firstSkipAsk", { mb: b.mb, min: b.minutes[0], max: b.minutes[1] }), { ok: t("night.firstSkipOk") });
  };
  const decline = () =>
    n &&
    run(declineKey, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/decline`, { night: n.id }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("night.declined"));
    }, t("night.saving"));
  const stop = () =>
    run(stopKey, async () => {
      const r = await postJson<{ ok: boolean; error?: string }>(`/api/career/${encodeURIComponent(c.id)}/stop`).catch(() => ({ ok: false, error: t("errors.unreachable") }));
      if (failed(r)) toast(r.error, true);
      else toast(t("night.stopAsked"));
    }, t("night.stopping"));
  // (again the way it was started: a Coach's night is watched, a bots night skipped; K-06)
  const startOver = async () => {
    if (!(await ask(t("night.startOverAsk"), { ok: t("night.startOver") }))) return;
    await start(n?.how === "watch" || n?.how === "skip" ? n.how : "play");
  };
  return { start, decline, stop, startOver, starting: busy(key), startingLabel: mapLabel, declining: busy(declineKey), stopping: busy(stopKey) };
}

/** Opens a night's recording in Replay (at a moment, when given) */
export function useReplay() {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const go = useNav((s) => s.go);
  /** `title`: the line under Replay's title (your night: "Your night against …"); a Career match otherwise */
  const open = (key: string, file: string, at?: number, title?: string) =>
    run(`career:replay:${key}`, async () => {
      const r = await getJson<{ recordings?: { id: string; file: string }[] }>("/api/tools/recordings").catch(() => null);
      const rid = r?.recordings?.find((x) => x.file === file || x.file.endsWith(`/${file}`) || x.file.endsWith(`\\${file}`))?.id;
      if (!rid) return toast(t("result.noRecordingNow"), true);
      useTools.getState().setCareerReplay({ id: rid, title: title ?? t("result.replayCareer") });
      go("tools", at === undefined ? `replay:${rid}` : `replay:${rid}@${at.toFixed(1)}`);
    }, t("result.opening"));
  /** a list of moments (Career highlights) as Replay's playlist, opened at the first one */
  const openList = (key: string, file: string, title: string, clips: { t: number; end: number; label: string }[]) =>
    run(`career:replay:${key}`, async () => {
      const r = await getJson<{ recordings?: { id: string; file: string }[] }>("/api/tools/recordings").catch(() => null);
      const rid = r?.recordings?.find((x) => x.file === file || x.file.endsWith(`/${file}`) || x.file.endsWith(`\\${file}`))?.id;
      if (!rid || !clips.length) return toast(t("result.noRecordingNow"), true);
      useTools.getState().setPlaylist({ id: rid, title, clips });
      useTools.getState().setCareerReplay({ id: rid, title: t("result.replayYours", { title }) });
      go("tools", `replay:${rid}@${clips[0].t.toFixed(1)}`);
    }, t("result.opening"));
  return { open, openList, opening: (key: string) => busy(`career:replay:${key}`) };
}

// ---- words -------------------------------------------------------------------------------

export const scoreOf = (r: Outcome) => ({ us: r.score[0], them: r.score[1] });
export const outcomeOf = (r: Outcome) => (r.score[0] > r.score[1] ? "won" : r.score[0] < r.score[1] ? "lost" : "tied");
/** the clan's name (yours or another) */
export const clanName = (c: CareerData, id: string) => (id === c.clan.id ? c.clan.name : c.others.find((o) => o.id === id)?.name ?? id);
export const clanOf = (c: CareerData, id: string) => (id === c.clan.id ? c.clan : c.others.find((o) => o.id === id));
/** "League round 4", "Semifinal", "Final" for a match night; "" for the rest */
export function roundName(c: CareerData, n: Night) {
  if (n.kind !== "match") return "";
  if (n.id === "semi" || n.id === "final") return tr(`career:week2.stage.${n.id}`);
  const i = c.nights.filter((x) => x.kind === "match" && x.id !== "semi" && x.id !== "final").findIndex((x) => x.id === n.id);
  return i >= 0 ? tr("career:week2.leagueRound", { n: i + 1 }) : "";
}
/** how a done night went: "You played", "Bots played it", "Turned down"... */
export function howLine(n: Night) {
  if (n.how === "declined") return tr(n.note === "fellThrough" ? "career:clock.fellThrough" : "career:night.declinedNote");
  const h = n.result?.how || "play";
  return tr(`career:week2.how.${h}`);
}
/** A short rules line for a day card: "12 rounds", "First to 13 of 24" */
export function rulesShort(n: Night) {
  return n.playall ? tr("career:week2.rulesScrim", { rounds: n.maxrounds }) : tr("career:week2.rulesMatch", { rounds: n.maxrounds, win: n.maxrounds / 2 + 1 });
}
/** a time of day in the page's language */
export const timeOf = (at: number) => fmtDate(at * 1000, { hour: "numeric", minute: "2-digit" });
export const minuteTime = (minute: number) => fmtDate(new Date(2026, 0, 1, Math.floor(minute / 60), minute % 60), { hour: "numeric", minute: "2-digit" });

// ---- the week's seven days ---------------------------------------------------------------

/** What a day card shows. Kinds beyond a night and rest (a cup night, a LAN day...) render
 *  with their own title and text, so more can be added without a new card. */
export type DayItem = { kind: "night"; n: Night } | { kind: "rest"; text?: string } | { kind: "other"; type: string; title: string; text?: string; tone?: "t" | "ct" | "signal" };
/** the night of a day item, if it is one */
export const nightOf = (x: DayItem) => (x.kind === "night" ? x.n : null);
export type Day = { dow: number; date: Date | null; items: DayItem[] };

const DAY = 86400 * 1000;
/** Monday 00:00 (local) of the week a time is in */
function mondayOf(ms: number) {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  const back = (d.getDay() + 6) % 7;
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() - back);
}
/** 0 Monday .. 6 Sunday, from a JS weekday (0 Sunday) */
export const monFirst = (jsDay: number) => (jsDay + 6) % 7;

/** The in-world Monday of a season's week (spring 2004 week 5 is Mar 15, 2004): each season
 *  starts on the Monday on or after the 15th of Feb, May, Aug or Nov. */
export function seasonMonday(season: string, year: number, week: number) {
  const month = { spring: 1, summer: 4, fall: 7, winter: 10 }[season] ?? 1;
  const d = new Date(year, month, 15);
  const first = new Date(year, month, 15 + ((8 - d.getDay()) % 7));
  return new Date(first.getFullYear(), first.getMonth(), first.getDate() + (week - 1) * 7);
}

/** The nights in weeks: each match night ends one (the scrims and practice before it are its week) */
export function weeksOf(nights: Night[]) {
  const out: Night[][] = [];
  let cur: Night[] = [];
  for (const n of nights) {
    cur.push(n);
    if (n.kind === "match") (out.push(cur), (cur = []));
  }
  if (cur.length) out.push(cur);
  return out;
}

/** The week on the strip: seven days, Monday first, with their nights; the rest are rest days.
 *  Real time: the real week of tonight's night (match nights on their days, the scrims before
 *  them). Your own pace: the in-world week of tonight's night, the match on the last of your
 *  nights, what comes before it on your other nights, then the free days. */
export function weekDays(c: CareerData, clock: Clock | undefined): { days: Day[]; tonight: Night | undefined } {
  const tonight = c.nights.find((n) => n.state !== "done");
  const days: Day[] = Array.from({ length: 7 }, (_, i) => ({ dow: i, date: null, items: [] }));
  const put = (i: number, n: Night) => days[Math.max(0, Math.min(6, i))].items.push({ kind: "night", n });
  const mine = (clock?.days?.length ? clock.days : [0, 3]).map(monFirst).sort((a, b) => a - b);
  const free = (i: number) => days[i].items.length === 0 && !mine.includes(i);
  if (clock?.pace === "realtime") {
    const anchor = (tonight?.at ?? c.nights.slice(c.nights.indexOf(tonight!)).find((n) => n.at)?.at ?? clock.now) * 1000;
    const mon = mondayOf(anchor).getTime();
    days.forEach((d, i) => (d.date = new Date(mon + i * DAY + 12 * 3600 * 1000)));
    const inWeek = (n: Night) => !!n.at && n.at * 1000 >= mon && n.at * 1000 < mon + 7 * DAY;
    // every night with a time on its own date (match nights, cup and LAN games); then the nights
    // with none (scrims, rest nights) on the free days before the first timed one of their week
    // (K-08: they were all laid out before the first timed night, a Sunday match on Friday)
    const dayOf = (n: Night) => monFirst(new Date(n.at! * 1000).getDay());
    for (const w of weeksOf(c.nights)) {
      const timed = w.filter(inWeek);
      if (!timed.length) continue;
      for (const n of timed) put(dayOf(n), n);
      const first = Math.min(...timed.map(dayOf));
      const loose = w.filter((n) => !n.at && w.indexOf(n) < w.indexOf(timed[timed.length - 1]));
      // (tonight's scrim can be played any time before the match: today, when today is before it; K-29)
      const today = Math.floor((clock.now * 1000 - mon) / DAY);
      let i = first - 1;
      for (const n of [...loose].reverse()) {
        if (n === tonight && today >= 0 && today < first && !days[today].items.length) {
          put(today, n);
          continue;
        }
        while (i > 0 && days[i].items.length) i--;
        put(i, n);
        i--;
      }
    }
  } else {
    const week = (tonight ? weeksOf(c.nights).find((w) => w.includes(tonight)) : weeksOf(c.nights).pop()) ?? [];
    const mon = seasonMonday(c.season || "spring", c.year, c.week || 1);
    days.forEach((d, i) => (d.date = new Date(mon.getFullYear(), mon.getMonth(), mon.getDate() + i, 12)));
    const match = week.find((n) => n.kind === "match");
    const before = week.filter((n) => n !== match);
    const matchDay = mine[mine.length - 1] ?? 6;
    if (match) put(matchDay, match);
    // the nights before it: your other nights first, then the free days, in order
    const order = mine.filter((d) => d < matchDay).slice(-before.length || 0);
    for (let d = matchDay - 1; d >= 0 && order.length < before.length; d--) if (!order.includes(d) && free(d)) order.push(d);
    order.sort((a, b) => a - b);
    before.forEach((n, i) => put(order[i] ?? Math.max(0, matchDay - before.length + i), n));
  }
  for (const d of days) if (!d.items.length) d.items.push({ kind: "rest" });
  return { days, tonight };
}

// ---- the league feed ---------------------------------------------------------------------

/** How a played game came about (league.how): yours played, watched, skipped or with friends, the
 *  league report, a no-show or a forfeit. Anything else (a newer outcome) reads as the league
 *  report, never a raw key (U-019). */
const HOWS = ["play", "watch", "skip", "quick", "coop", "noshow", "forfeit"];
export const howLabel = (how?: string | null) => tr(`career:league.how.${how && HOWS.includes(how) ? how : "quick"}`);

export type FeedItem = { key: string; when: string; title: string; text: string; tone: "" | "ok" | "bad" };
/** Results coming in: the league's results (newest first; a result's news line under it) and the
 *  rest of the league news */
export function feed(c: CareerData, limit = 6): FeedItem[] {
  const s = c.league;
  if (!s) return [];
  const name = (id: string) => clanName(c, id);
  const used = new Set<number>();
  const items: (FeedItem & { week: number; order: number })[] = [];
  const RESULT = ["news.win", "news.rout", "news.close", "news.upset", "news.draw", "news.forfeit", "news.forfeitFinal", "news.noShow", "news.noShowFinal", "news.rivalWin", "news.rivalLoss"];
  s.fixtures.forEach((f: Fixture, i) => {
    if (!f.score) return;
    const mine = f.a === c.clan.id || f.b === c.clan.id;
    const usFirst = f.a === c.clan.id;
    const won = mine ? (usFirst ? f.score[0] > f.score[1] : f.score[1] > f.score[0]) : false;
    const lost = mine ? (usFirst ? f.score[0] < f.score[1] : f.score[1] < f.score[0]) : false;
    // the news line written about this result, if any
    const ni = s.news.findIndex((x, j) => !used.has(j) && x.week === f.week && RESULT.includes(x.key) && ((x.args.w === name(f.a) && x.args.l === name(f.b)) || (x.args.w === name(f.b) && x.args.l === name(f.a)) || (x.args.clan && (x.args.clan === name(f.a) || x.args.clan === name(f.b)))));
    if (ni >= 0) used.add(ni);
    const stage = f.stage === "league" ? tr("career:week2.feedWeek", { week: f.week }) : tr(`career:week2.stage.${f.stage === "semi" ? "semi" : "final"}`);
    const how = mine && f.how === "play" ? tr("career:week2.feedYouPlayed") : howLabel(f.how);
    const text = ni >= 0 ? tr(`career:${s.news[ni].key}`, s.news[ni].args as Record<string, string>) : `${f.map}. ${how}.`;
    items.push({ key: `f${i}`, when: stage, title: `${name(f.a)} ${f.score[0]} : ${f.score[1]} ${name(f.b)}`, text, tone: won ? "ok" : lost ? "bad" : "", week: f.week, order: i + 1000 });
  });
  s.news.forEach((x, j) => {
    if (used.has(j) || RESULT.includes(x.key) || x.key === "news.week") return;
    items.push({ key: `n${j}`, when: tr("career:week2.feedNews"), title: tr(`career:${x.key}`, x.args as Record<string, string>), text: "", tone: "", week: x.week, order: j });
  });
  return items.sort((a, b) => b.week - a.week || b.order - a.order).slice(0, limit);
}
