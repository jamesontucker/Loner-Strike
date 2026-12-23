// Home (careerux): the first-week guide, "Needs you" and Get ready's steps. Home itself is the old
// Week page (Week.tsx) with the next night up top; these are its new parts.
import { useEffect, useState } from "react";
import { fmtDate, useT } from "../../i18n";
import { useConfirm } from "../../ui";
import type { Tab } from "./parts";
import type { TabProps } from "./tabProps";
import { holding, oldWaiting, type Night, type Risk, type View } from "./types";
import { featureOn } from "./more/Links";
import { nextReal } from "./more/leagueKit";
import { isMore, openMore } from "./more/pages";
import { READY, readySeen, startReady } from "./nav";
import { clanName, goTo, weekDays } from "./weekKit";
import { fundWeek } from "./homeStatus";
import { DocsLink, HowToPlayLink } from "../DocsLink";

const SEEN = "ls.career.guide.seen";
const OFF = "ls.career.guide.off";

function read(key: string): string[] {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "[]") as string[];
  } catch {
    return [];
  }
}
/** A page you've opened, for the guide's ticks (Career.tsx calls it on every move) */
export function markSeen(career: string, tab: string) {
  try {
    const all = read(SEEN);
    const k = `${career}:${tab}`;
    if (!all.includes(k)) localStorage.setItem(SEEN, JSON.stringify([...all, k].slice(-200)));
  } catch {
    /* private window: the guide just doesn't tick */
  }
}

/** Get ready's first step: tonight's lineup (careerux: a real step, then Scout them, Plan & practice, Play) */
// eslint-disable-next-line @typescript-eslint/no-unused-vars
export const readyStart = (_n: Night): Tab => "lineup";

const DONE = "ls.career.guide.done";
const AGAIN = "ls.career.guide.again";
const write = (key: string, v: string[]) => {
  try {
    localStorage.setItem(key, JSON.stringify(v.slice(-300)));
  } catch {
    /* private window */
  }
};

export type GuideStep = { id: string; page: Tab; done: boolean; /** the first step while Tryouts still need players */ signing?: boolean; /** the Locker room step with nobody waiting for an answer */ quiet?: boolean };
/** The first-week guide (careerux): six steps you do anyway. A step is done when you've done it
 *  (answered, played) or pressed Next on its page; the ones after the current step are locked.
 *  It runs once a career, until its first match night is played (not again in a later season),
 *  or until Skip (Career settings › Help brings it back, then it runs on its Next buttons). */
export function useGuide(view: View) {
  const c = view.career;
  const [, bump] = useState(0);
  const off = read(OFF).includes(c.id);
  // (brought back from Career settings › Help: it runs again on its Next buttons alone)
  const again = read(AGAIN).includes(c.id);
  const flag = (step: string) => read(DONE).includes(`${c.id}:${step}`);
  // (the career's first week behind it: its first match played, or a season before this one;
  // career/calendar.rs first_week_done. A new season's calendar has nothing played yet, so the
  // nights alone would bring the guide back every season)
  const past = !!view.firstWeekDone || c.nights.some((n) => n.state === "done" && n.kind === "match");
  const played = !again && c.nights.some((n) => n.state === "done");
  // (your own clan with nobody signed yet: the first step is Tryouts, not meeting nobody)
  const signing = !!view.tryouts && !view.tryouts.ready;
  const steps: GuideStep[] = [
    { id: "team", page: signing ? "tryouts" : "team", done: !signing && flag("team"), signing },
    // (nobody waiting there yet: the step says so; done on its Next, not on arriving, so its words
    // are read; F-03)
    { id: "locker", page: "locker", done: flag("locker"), quiet: played || !oldWaiting(c) },
    { id: "ready", page: "practice", done: flag("ready") || played },
    { id: "play", page: "night", done: flag("play") || played },
    // (done on its Next: the result opens by itself when it comes in, and that isn't reading it; F-04)
    { id: "result", page: "result", done: flag("result") },
    // (after the night, answering the Locker room is a step of its own, in the order it happens: it
    // was step 2 again, so the bar went from "step 5 of 6" back to "step 2 of 6"; UX-d P8. Done
    // while nobody waits, never kept: new questions bring it back until the match night; F-01, F-05)
    { id: "answer", page: "locker", done: (again || played) && flag("result") && !oldWaiting(c) },
    { id: "match", page: "scouting", done: again ? flag("match") : past },
  ];
  // (a step done stays done: a later one done means every one before it is, and new questions
  // after the first night never lock the Locker room step again)
  for (let i = steps.length - 2; i >= 0; i--) if (steps[i + 1].done && !steps[i].signing) steps[i].done = true;
  const kept = steps.filter((x) => x.done && !flag(x.id) && x.id !== "match" && x.id !== "answer").map((x) => `${c.id}:${x.id}`);
  useEffect(() => {
    if (kept.length) write(DONE, [...read(DONE), ...kept.filter((k) => !read(DONE).includes(k))]);
  }, [kept.join(",")]); // eslint-disable-line react-hooks/exhaustive-deps
  const at = steps.findIndex((x) => !x.done);
  // (once a career: its first week, until its first match night is played)
  const active = !off && at >= 0 && (again || !past);
  return {
    steps,
    at,
    active,
    cur: active ? steps[at] : null,
    /** this step's done (its Next button) */
    next: () => {
      if (at >= 0) write(DONE, [...read(DONE), `${c.id}:${steps[at].id}`]);
      bump((n) => n + 1);
    },
    skip: () => {
      write(OFF, [...read(OFF), c.id]);
      write(AGAIN, read(AGAIN).filter((x) => x !== c.id));
      bump((n) => n + 1);
    },
  };
}
/** a step's words: the first step's are Tryouts' while nobody is signed yet; the Locker room's
 *  don't say someone's waiting when nobody is */
export const stepKey = (x: GuideStep) => (x.signing ? "tryouts" : x.id === "answer" ? "locker" : x.quiet ? "lockerQuiet" : x.id);

/** The play step's words say what Let bots play really takes at this Match simulation (F-07) */
function hereKey(view: View, cur: GuideStep): string {
  if (cur.id !== "play") return `guide.steps.${stepKey(cur)}.here`;
  return view.career.league?.level === "quick" ? "guide.steps.play.hereQuick" : "guide.steps.play.hereSim";
}

/** The ready and match steps' words: the scrim isn't "tonight" in Real time, and the match night is
 *  on its own day, not always "sunday" (F-12) */
function textKey(view: View, cur: GuideStep): string {
  if (cur.id === "ready" && view.clock?.pace === "realtime") return "guide.steps.ready.textOpen";
  if (cur.id === "match" && matchDay(view)) return "guide.steps.match.textDay";
  return `guide.steps.${stepKey(cur)}.text`;
}

/** about how long a bots night takes on the hidden server: rounds of about two minutes, at its speed */
function simTime(view: View) {
  const n = nextReal(view.career);
  const speed = view.speed ?? 3;
  return { speed, minutes: Math.max(5, Math.round(((n?.maxrounds ?? 24) * 2) / speed)) };
}

/** the day of the week the first match night is on, lowercase as the clan types */
function matchDay(view: View): string {
  const { days } = weekDays(view.career, view.clock);
  const d = days.find((x) => x.items.some((i) => i.kind === "night" && i.n.kind === "match"))?.date;
  return d ? fmtDate(d, { weekday: "long" }).toLowerCase() : "";
}

const HANDOFF = "ls.career.guide.handoff";
/** The guide's last word, once, on Home after the first match night (it just went before; F-10's
 *  hand-off line. The New notes for each system and a What's what in Help wait for the Career
 *  structure review, CAREER-IA.md) */
export function GuideHandoff({ view }: { view: View }) {
  const { t } = useT("career");
  const [, bump] = useState(0);
  const c = view.career;
  const firstSeason = !(view.ladder?.history ?? []).length;
  const played = c.nights.some((n) => n.state === "done" && n.kind === "match");
  if (!firstSeason || !played || read(OFF).includes(c.id) || read(HANDOFF).includes(c.id)) return null;
  return (
    <section className="hm-guide hm-guide-handoff" data-guide-handoff>
      <p className="hm-guide-say"><b>&lt;{mate(view)}&gt;</b> {t("guide.handoff")}</p>
      <div className="hm-guide-row">
        <button type="button" className="btn primary small" onClick={() => (write(HANDOFF, [...read(HANDOFF), c.id]), bump((n) => n + 1))}>{t("guide.handoffOk")}</button>
      </div>
    </section>
  );
}

/** The guide again, from the start (Career settings › Help) */
export function restartGuide(career: string) {
  write(OFF, read(OFF).filter((x) => x !== career));
  write(AGAIN, [...read(AGAIN).filter((x) => x !== career), career]);
  write(DONE, read(DONE).filter((x) => !x.startsWith(`${career}:`)));
  write(SEEN, read(SEEN).filter((x) => !x.startsWith(`${career}:`)));
}

/** The guide's bar, under the breadcrumb on every Career page while it runs: where you are in it,
 *  what to do on this page (or where to go), and the steps, the later ones locked. */
export function GuideBar({ view, tab, openTab }: Pick<TabProps, "view" | "openTab"> & { tab: Tab }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const g = useGuide(view);
  if (!g.active || !g.cur) return null;
  const cur = g.cur;
  // (Get ready's steps are all "here" for the ready and match steps: its words, no button that
  // skips a step; F-06)
  const here = tab === cur.page || ((cur.id === "ready" || cur.id === "match") && READY.includes(tab));
  const home = tab === "week";
  const skip = async () => {
    if (await ask(t("guide.skipAsk"), { ok: t("guide.skip") })) g.skip();
  };
  return (
    <section className="hm-guide" aria-label={t("guide.title")} data-guide-step={cur.id}>
      <div className="hm-guide-now">
        <span className="hm-lbl">{t("guide.title")} · {t("guide.of", { n: g.at + 1, count: g.steps.length })} · {t(`guide.steps.${stepKey(cur)}.title`)}</span>
        {/* (careerux: a clanmate walks you through it, in the clan's own voice) */}
        <p className="hm-guide-say"><b>&lt;{mate(view)}&gt;</b> {here ? t(hereKey(view, cur), { name: waiter(view) || mate(view), need: view.tryouts?.need ?? 4, ...simTime(view) }) : t(textKey(view, cur), { need: view.tryouts?.need ?? 4, day: matchDay(view) })}</p>
        <div className="hm-guide-row">
          {/* (Home: the Next up card carries the step's button, so the page has one) */}
          {here ? (
            cur.id !== "play" && cur.id !== "match" && cur.id !== "answer" && !cur.signing && <button type="button" className="btn primary small" onClick={g.next}>{t("guide.next")}</button>
          ) : (
            !home && <button type="button" className="btn primary small" onClick={() => openTab(cur.page)}>{t(`guide.steps.${stepKey(cur)}.go`)}</button>
          )}
          <button type="button" className="link hm-guide-skip" onClick={skip}>{t("guide.skip")}</button>
        </div>
      </div>
      <ol className="hm-guide-steps">
        {g.steps.map((x, i) => (
          <li key={x.id} className={x.done ? "done" : i === g.at ? "cur" : "locked"}>
            {/* (a step done is never shown locked, also past a first step still open: signing) */}
            {/* (the Get ready steps start Get ready on its first step, as Home's button does: the chip
                opened 3. Practice, past the lineup and the scouting; UX-d P8) */}
            <button type="button" disabled={!x.done && i > g.at} title={!x.done && i > g.at ? t("guide.after", { n: i }) : undefined} onClick={() => (x.id === "ready" || x.id === "match" ? (startReady(), openTab("lineup")) : openTab(x.page))}>
              {!x.done && i > g.at && <span aria-hidden="true">🔒 </span>}
              {t(`guide.steps.${stepKey(x)}.title`)}
            </button>
          </li>
        ))}
      </ol>
    </section>
  );
}

/** Career settings › Help: the guide again, and where things are */
/** Help's What's what: a word, and the page that explains it (a Living world feature's only when it's on) */
const WHATS_WHAT: { id: string; to: string; feature?: string }[] = [
  { id: "fund", to: "fund" },
  { id: "table", to: "league" },
  { id: "form", to: "team" },
  { id: "mood", to: "team" },
  { id: "report", to: "league" },
  { id: "rival", to: "m-rivals" },
  { id: "hltv", to: "m-hltv", feature: "hltv" },
  { id: "reputation", to: "league" },
  { id: "knows", to: "practice" },
  { id: "cups", to: "m-cup", feature: "cups" },
  { id: "worlds", to: "league" },
  { id: "away", to: "m-life", feature: "life" },
  { id: "transfers", to: "m-transfers", feature: "transfers" },
];

export function Help({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const [done, setDone] = useState(false);
  return (
    <div className="wk-page hm-help">
      <section className="wk-hdr"><div><h2>{t("menu.help")}</h2><p className="wk-dim">{t("help.sub")}</p></div><DocsLink to="career" what={t("title")} small={false} /></section>
      {/* the full guide: the whole season, step by step, on the docs site */}
      <section className="wk-box hm-howto">
        <h2>{t("help.howToPlayTitle")}</h2>
        <p className="wk-dim">{t("help.howToPlayText")}</p>
        <HowToPlayLink primary />
      </section>
      <section className="wk-box">
        <h2>{t("guide.title")}</h2>
        <p className="wk-dim">{t("help.guideText")}</p>
        <button type="button" className="wk-go" onClick={() => (restartGuide(view.career.id), setDone(true), openTab("week"))}>{t("help.guideAgain")}</button>
        {done && <p className="wk-sm">{t("help.guideBack")}</p>}
      </section>
      {/* (F-10: what the words on the pages mean, each with the page that explains it) */}
      <section className="wk-box" data-whats-what>
        <h2>{t("help.whatTitle")}</h2>
        <p className="wk-dim">{t("help.whatSub")}</p>
        <ul className="hm-what-list">
          {WHATS_WHAT.filter((w) => (!w.feature || featureOn(view, w.feature)) && (w.id !== "fund" || !!view.money)).map((w) => (
            <li key={w.id}>
              <span>{t(`help.what.${w.id}`)}</span>
              <button type="button" className="wk-btn wk-small" onClick={() => (isMore(w.to) ? openMore(openTab as never, w.to) : openTab(w.to as Tab))}>{t("help.whatGo")}</button>
            </li>
          ))}
        </ul>
        {/* (2.0's world: the World Cyber Gathering's clans and players are parodies; an old save keeps its own names) */}
        {(view.career.worldNames ?? 2) >= 2 && <p className="wk-dim" data-parody-note>{t("terms.parody")}</p>}
      </section>
      <section className="wk-box">
        <h2>{t("help.whereTitle")}</h2>
        <ul className="hm-help-list">
          {["week", "locker", "team", "league", "browser", "clan", "settings"].map((k) => (
            <li key={k}><b>{t(k === "week" ? "tabs.home" : k === "settings" ? "menu.settings" : `tabs.${k}`)}</b> {t(`help.where.${k}`)}</li>
          ))}
        </ul>
      </section>
    </div>
  );
}

/** What waits for you this week, at most a few lines, each with its one button. Nothing: no box. */
/** the clanmate who walks you through your first week: the bot caller, else the clan's most
 *  team-minded player. Your own clan with nobody signed yet (U-022): a #findclan candidate who
 *  wants in, else the clan's tag, never an empty "<>" */
export function mate(view: View) {
  const c = view.career;
  const mine = c.players.filter((p) => p.clan === c.clan.id && p.id !== "you");
  const caller = mine.find((p) => p.id === view.role?.caller);
  const best = [...mine].sort((a, b) => b.stats.teamwork - a.stats.teamwork)[0];
  const trial = c.players.find((p) => p.clan === "trial");
  return (caller ?? best ?? trial)?.name || c.clan.tag || c.clan.name;
}

/** who waits in the Locker room first ("Answer Ethan007"): whoever's question holds the next
 *  night, else the first one waiting */
export function waiter(view: Pick<View, "career" | "holds">) {
  const c = view.career;
  // (the server's list, view.holds, when it sends one; holding() falls back to the events for an older app)
  const e = holding(view)[0]?.e ?? (c.events ?? []).find((x) => x.answer == null);
  return c.players.find((p) => p.id === e?.who)?.name ?? e?.who ?? "";
}

/** Opens the Locker room on the channel of the question that holds the next night (or the first
 *  one waiting): the night's "Answer <name>" buttons (review item 1) */
export function toHolding(view: Pick<View, "career" | "holds">, openTab: (t: Tab) => void) {
  const e = holding(view)[0]?.e ?? (view.career.events ?? []).find((x) => x.answer == null);
  return e ? goTo(openTab, "locker", e.chan) : openTab("locker");
}

/** A Hardcore warning's page, where it can be acted on (consequences.rs warnings) */
export const HARD_GO: Record<string, Tab> = { broke: "fund", billsDue: "fund", relegation: "league", walkout: "team", leaving: "team", slipping: "team" };

export function NeedsYou({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const c = view.career;
  const name = (id: string) => c.players.find((p) => p.id === id)?.name ?? id;
  // (CAREER-IA P-02: every decision this week in one list, each with who and why, and its one
  // button; urgent ones, the ones a night waits on, marked)
  const rows: { key: string; text: string; why?: string; go: string; act: () => void; tag?: string; urgent?: boolean }[] = [];
  // (a question that holds the next night says so and whose, and opens on it; the rest take their
  // default when the night starts, so they're never urgent: review item 1)
  const holds = holding(view);
  if (holds.length > 0) {
    const first = holds[0].e;
    rows.push({ key: "hold", urgent: true, text: t("home.needsHold", { name: name(first.who) }), why: t("home.needsHoldWhy"), go: t("home.answerGo"), act: () => goTo(openTab, "locker", first.chan) });
  }
  const others = (c.events ?? []).filter((e, i) => e.answer == null && !holds.some((h) => h.i === i));
  if (others.length > 0) {
    const who = [...new Set(others.map((e) => name(e.who)))];
    rows.push({ key: "locker", text: t("home.needsLocker", { count: others.length }), why: t("home.needsLockerWhy", { names: who.join(", ") }), go: t("home.answerGo"), act: () => openTab("locker") });
  }
  if (view.tryouts && !view.tryouts.ready) {
    const left = Math.max(1, view.tryouts.need - view.tryouts.signed);
    rows.push({ key: "tryouts", urgent: true, text: t("home.needsTryouts", { count: left }), why: t("home.needsTryoutsWhy"), go: t("home.tryoutsGo"), act: () => openTab("tryouts") });
  }
  const cup = view.more?.cups?.cup;
  if (cup?.state === "offer" && featureOn(view, "cups")) rows.push({ key: "cup", tag: t("home.new"), text: t("home.cupOffer", { name: cup.name, entry: view.more?.cups.entry ?? 5, prize: view.more?.cups.prize ?? 30 }), go: t("home.look"), act: () => openMore(openTab as never, "m-cup") });
  // (the World Cyber Gathering: the trip to decide, then your semifinal's map veto, both on the League page; K-21)
  const lan = view.worlds?.lan;
  if (view.worlds?.qualified && !lan) rows.push({ key: "worlds", tag: t("home.new"), text: t("home.worldsGo", { cost: view.worlds.cost }), go: t("home.decide"), act: () => openTab("league") });
  if (lan?.veto) rows.push({ key: "veto", text: t("home.worldsVeto"), go: t("home.veto"), act: () => openTab("league") });
  // (Relaxed: the night you lost or tied can be played again, until the next one ends; K-18)
  const again = view.consequences?.replay ? c.nights.find((n) => n.id === view.consequences!.replay) : undefined;
  if (again) rows.push({ key: "replay", text: t("home.replayOffer", { vs: clanName(c, again.vs) }), go: t("night.seeResult"), act: () => goTo(openTab, "result", again.id) });
  // (transfers: a bigger clan's offer for your star, then the window closing in the last two weeks)
  const tf = view.more?.transfers;
  if (tf?.on && featureOn(view, "transfers")) {
    const offer = tf.offer as { from?: string; them?: string } | null;
    const star = tf.star ? name(tf.star) : "";
    if (offer && star) rows.push({ key: "offer", urgent: true, text: t("home.needsOffer", { clan: offer.them ?? clanName(c, offer.from ?? ""), star }), why: t("home.needsOfferWhy", { star }), go: t("home.transfersGo"), act: () => openMore(openTab as never, "m-transfers") });
    const left = tf.lockWeek - c.week + 1;
    if (!tf.locked && left >= 1 && left <= 2) rows.push({ key: "window", text: t("home.needsWindow", { count: left }), why: t("home.needsWindowWhy", { week: tf.lockWeek }), go: t("home.transfersGo"), act: () => openMore(openTab as never, "m-transfers") });
  }
  // (co-op on with a friend in the five: the ready check comes before the night, on tonight's page,
  // where the solo three would play it without them; UX-d P2. From the view: no co-op poll here, S-034)
  const mates = (c as { coop?: { on?: boolean } }).coop?.on ? c.players.filter((p) => p.clan === c.clan.id && !p.bench && (p as { coop?: string }).coop) : [];
  if (mates.length && c.nights.some((n) => n.state === "next")) rows.push({ key: "coop", urgent: true, text: t("home.needsCoop", { count: mates.length, names: mates.map((p) => p.name).join(", ") }), why: t("home.needsCoopWhy"), go: t("home.coopGo"), act: () => openTab("night") });
  // (who misses this week's nights: real life, told a week ahead)
  const away = (view.more?.life?.away ?? []).filter((a) => a.now);
  if (away.length && featureOn(view, "life")) rows.push({ key: "away", text: t("home.needsAway", { count: away.length, names: away.map((a) => name(a.id)).join(", ") }), why: t("home.needsAwayWhy"), go: t("home.awayGo"), act: () => openMore(openTab as never, "m-life") });
  // (Hardcore: what could end the clan, first, each with where to act on it; S-06)
  // (UX-d P3: the three ways to die as meters, one block first; the warnings' paragraphs only for a
  // view without them)
  const risk = view.consequences?.level === "hardcore" ? view.consequences.risk : null;
  if (view.consequences?.level === "hardcore" && !risk) {
    const hard = (view.consequences.warnings ?? []).filter((w) => HARD_GO[w.key]).map((w) => ({
      key: `hc-${w.key}`,
      tag: t("home.hardTag"),
      urgent: true,
      text: `${t(`warnings.${w.key}.title`)} ${t(`warnings.${w.key}.text`, w.args as Record<string, string | number>)}`,
      go: t(`home.hardGo.${HARD_GO[w.key]}`),
      act: () => openTab(HARD_GO[w.key]),
    }));
    rows.unshift(...hard);
  }
  const danger = risk ? riskDanger(risk) : false;
  if (risk && danger) rows.unshift({ key: "hc-fate", urgent: true, text: "", go: "", act: () => undefined });
  const tired = (view.more?.rest?.players ?? []).filter((p) => p.word === "tired" || p.word === "worn");
  if (tired.length && featureOn(view, "burnout")) {
    const names = tired.map((p) => name(p.id));
    rows.push({ key: "tired", text: t("home.tired", { count: names.length, names: names.join(", ") }), go: t("home.look"), act: () => openMore(openTab as never, "m-life") });
  }
  // (no scrim this match week, played or booked, while one still could be: own pace only, where
  // a scrim is posted for; Real time's calendar sets the scrim nights itself)
  if (view.clock?.pace !== "realtime" && !(view.tryouts && !view.tryouts.ready)) {
    const lastMatch = c.nights.reduce((at, n, i) => (n.kind === "match" && n.state === "done" ? i : at), -1);
    const nextMatch = c.nights.findIndex((n, i) => i > lastMatch && n.kind === "match" && n.state !== "done");
    const week = c.nights.slice(lastMatch + 1, nextMatch < 0 ? lastMatch + 1 : nextMatch);
    if (nextMatch >= 0 && !week.some((n) => n.kind === "scrim")) rows.push({ key: "scrim", text: t("home.needsScrim"), why: t("home.needsScrimWhy"), go: t("home.scrimGo"), act: () => openTab("practice") });
  }
  // (the fund can't pay the server and Vent: you lose them that week; K-15)
  const money = fundWeek(view);
  // (Hardcore's own fund warning says it already: one row, not two)
  if (money.short && !risk && !rows.some((r) => r.key === "hc-broke" || r.key === "hc-billsDue")) rows.push({ key: "fund", urgent: true, text: t("home.needsFund"), why: t("home.needsFundWhy", { fund: c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`, out: money.cost }), go: t("home.fundGo"), act: () => openTab("fund") });
  return (
    <section className="hm-needs wk-box" aria-label={t("home.needs")} data-needs={rows.length}>
      <h2>
        {t("home.needs")}
        {rows.length > 0 && <span className="hm-needs-n">{rows.length}</span>}
      </h2>
      {rows.length ? (
        <ul>
          {rows.map((r) => r.key === "hc-fate" && risk ? <HardcoreFate key="fate" risk={risk} openTab={openTab} /> : (
            <li key={r.key} className={r.urgent ? "urgent" : undefined} data-need={r.key}>
              <span className="hm-needs-txt">
                <b>{r.tag && <em className="hm-tag">{r.tag}</em>}{r.text}</b>
                {r.why && <small>{r.why}</small>}
              </span>
              <button type="button" className="wk-btn wk-small" onClick={r.act}>{r.go}</button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="wk-dim wk-sm">{t("home.needsNone")}</p>
      )}
      {risk && !danger && <ul className="hm-fate-quiet"><HardcoreFate risk={risk} openTab={openTab} /></ul>}
    </section>
  );
}

/** Hardcore: any of the three ways to die closer than nothing (a meter not empty, next week's bills) */
const riskDanger = (r: Risk) => r.money.unpaid > 0 || r.money.billsDue || r.roster.out > 0 || r.roster.slipping.length > 0 || r.table.before || lastInOpen(r);
const lastInOpen = (r: Risk) => r.table.open && r.table.place > 0 && r.table.played > 0 && r.table.place + r.table.zone > r.table.clans;

/** Hardcore's three ways to die (consequences.rs risk and death), each with a meter of how close it
 *  is, one plain line, and the warnings' button to act on it while it's in danger (UX-d P3) */
function HardcoreFate({ risk: r, openTab }: { risk: Risk; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const lastNow = lastInOpen(r);
  const rows = [
    {
      id: "money", now: Math.min(r.money.unpaid, r.money.limit), of: r.money.limit, bad: r.money.unpaid > 0 || r.money.billsDue,
      line: r.money.unpaid > 0 ? t("home.fate.moneyLine", { unpaid: r.money.unpaid, limit: r.money.limit }) : t("home.fate.moneySafe"),
      more: r.money.billsDue ? t("home.fate.moneyBills", { bills: r.money.bills, fund: r.money.fund < 0 ? `-$${-r.money.fund}` : `$${r.money.fund}` }) : r.money.unpaid > 0 ? t(r.money.now ? "home.fate.moneyNow" : "home.fate.moneyPaid", { limit: r.money.limit }) : "",
      tab: "fund" as const,
    },
    {
      id: "roster", now: Math.min(r.roster.out, r.roster.limit), of: r.roster.limit, bad: r.roster.out > 0 || r.roster.slipping.length > 0,
      line: r.roster.out > 0 ? t("home.fate.rosterLine", { count: r.roster.out, out: r.roster.out, limit: r.roster.limit, names: r.roster.names.join(", ") }) : t("home.fate.rosterSafe"),
      more: r.roster.slipping.length ? t("home.fate.rosterSlipping", { names: r.roster.slipping.join(", ") }) : r.roster.out > 0 ? t("home.fate.rosterRule", { limit: r.roster.limit }) : "",
      tab: "team" as const,
    },
    {
      id: "table", now: (r.table.before ? 1 : 0) + (lastNow ? 1 : 0), of: 2, bad: r.table.before || lastNow,
      line: !r.table.open ? t("home.fate.tableUp") : r.table.before ? (r.table.place > 0 && r.table.played > 0 ? t("home.fate.tableBefore", { place: r.table.place, clans: r.table.clans }) : t("home.fate.tableBeforeNoPlace")) : r.table.place > 0 && r.table.played > 0 ? t("home.fate.tableNow", { place: r.table.place, clans: r.table.clans }) : t("home.fate.tableRule"),
      more: !r.table.open ? "" : r.table.before ? t("home.fate.tableBeforeMore") : r.table.place > 0 && r.table.played > 0 ? t("home.fate.tableRule") : "",
      tab: "league" as const,
    },
  ];
  return (
    <li className={`hm-fate${riskDanger(r) ? " urgent" : ""}`} data-need="hardcore">
      <div className="hm-fate-head"><em className="hm-tag">{t("home.hardTag")}</em><b>{t("home.fate.title")}</b></div>
      <ul className="hm-fate-rows">
        {rows.map((x) => (
          <li key={x.id} className={x.bad ? "bad" : "ok"} data-fate={x.id}>
            <span className="hm-fate-top">
              <span className="hm-fate-name">{t(`home.fate.${x.id}`)}</span>
              {(x.id !== "table" || r.table.open) && (
                <span className="hm-fate-meter" role="meter" aria-label={t(`home.fate.${x.id}`)} aria-valuemin={0} aria-valuemax={x.of} aria-valuenow={x.now} aria-valuetext={x.line}>
                  {Array.from({ length: x.of }, (_, i) => <i key={i} className={i < x.now ? "on" : ""} />)}
                </span>
              )}
            </span>
            <span className="hm-fate-txt"><b>{x.line}</b>{x.more && <small>{x.more}</small>}</span>
            {x.bad && <button type="button" className="wk-btn wk-small" onClick={() => openTab(x.tab)}>{t(`home.hardGo.${x.tab}`)}</button>}
          </li>
        ))}
      </ul>
    </li>
  );
}

/** Get ready's steps, over the five (Team), Scouting, Practice and the match night page: one way
 *  through the evening, each step skippable, Play now in the same place on every step. A step is
 *  ticked only once you've opened it. */
export function GetReadyRail({ view, tab, openTab }: Pick<TabProps, "view" | "openTab"> & { tab: Tab }) {
  const { t } = useT("career");
  // (Get ready is for the next night that's played: a rest night before it is passed, not played)
  const next = nextReal(view.career);
  const i = READY.indexOf(tab);
  if (i < 0 || !next) return null;
  const seen = readySeen();
  const play = () => {
    if (tab !== "night") return openTab("night");
    // (on the night itself: to its Play it / Watch / Let bots play)
    (document.querySelector("[data-night-go]") ?? document.querySelector(".wk-three-night"))?.scrollIntoView({ block: "center" });
  };
  return (
    <nav className="hm-rail" aria-label={t("menu.getReady")}>
      {READY.map((s, k) => (
        <button key={s} type="button" aria-current={s === tab ? "step" : undefined} className={s !== tab && seen.includes(s) ? "done" : ""} onClick={() => openTab(s)}>
          {/* (a scrim plays your usual plans: its step is Practice, not Plan & practice; F-16) */}
          <b>{k + 1}. {t(s === "practice" && next.kind === "scrim" ? "home.steps.practiceScrim.name" : `home.steps.${s}.name`)}</b>
          <small>{t(s === "practice" && next.kind === "scrim" ? "home.steps.practiceScrim.sub" : `home.steps.${s}.sub`)}</small>
        </button>
      ))}
      {/* (not while it's being played: there's nothing to start; K-41) */}
      {next.state !== "playing" && next.state !== "simulating" && <button type="button" className="hm-rail-play" onClick={play}>{t("home.playNow")}</button>}
    </nav>
  );
}

export type { View };
