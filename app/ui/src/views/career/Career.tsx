// Career (2.0.0): run a CS clan; its nights are real matches you play in the game
// (app/src-tauri/src/career). The page follows the v5 mockup (season-mockup/v5): it opens on
// Careers, and inside a career the clan's rooms are tabs: Week, Team, League, Practice,
// Scouting, Locker room, Clan; Overlay and Settings sit next to the clan fund.
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { getJson, isAbort, postJson, useActions } from "../../api";
import { setWorldNames, useLang, useT } from "../../i18n";
import { useNav } from "../../store";
import { Info, LoadError, SectionHead, Sheet, Skeleton, useToast } from "../../ui";
import { failed, type Fail, type Summary, type View } from "./types";
import type { TabProps } from "./tabProps";
import { MemorialPage, Tryouts, type StartOpts, type StartWith, type Tab } from "./parts";
import NewCareer from "./NewCareer";
import Fund from "./Fund";
import { syncCrests } from "./crestFiles";
import { noteLooks } from "./models";
import Careers, { MovedPanel } from "./Careers";
import Week from "./Week";
import MatchNightPage from "./MatchNight";
import ResultPage from "./ResultPage";
import WhyLost from "./WhyLost";
import Team from "./Team";
import LineupStep from "./LineupStep";
import PastSeasons from "./PastSeasons";
import LeagueTab from "./LeagueTab";
import PracticeTab from "./PracticeTab";
import Scouting from "./Scouting";
import LockerTab from "./LockerTab";
import ClanTab from "./ClanTab";
import SettingsTab from "./SettingsTab";
import MorePage from "./more/MorePage";
import { isMore, moreArg, MORE_PAGES } from "./more/pages";
import { useCareerMenu } from "./careerMenu";
import { rivalWords } from "./rivalWords";
import BrowserTab, { pushBrowser, useBrowserPage } from "./BrowserTab";
import CoopHost from "./coop/CoopHost";
import { GetReadyRail, GuideBar, Help, markSeen } from "./home";
import { buildMenu, crumbs, endReady, inReady, markReady, menuParent, READY, startReady, WEB_PAGES } from "./nav";
import { useNav as useAppNav } from "../../store";
import { pick, picked } from "./weekKit";
import "./career.css";
import { divName } from "./league/names";
import { DocsLink } from "../DocsLink";

/** the career's menu (careerux): one list in the app's sidebar, Home first (the old Week) */
export const TABS: Tab[] = ["week", "locker", "team", "league", "browser", "clan", "settings"];
/** pages reached from the menu's items or from a page (Practice and Scouting: Get ready's steps) */
const PAGES: Tab[] = ["result", "lineup", "practice", "scouting", "tryouts", "night", "why", "coop", "coop-rules", "help", "fund", "past", "m-news", ...(Object.keys(MORE_PAGES) as Tab[])];

/** A career file to the app (Import a career): its bytes as they are, a career file with its
 *  recordings and pictures (K-27) or one from before. The reply's status is read first: a file past
 *  the app's size limit comes back as a 413 with no JSON, which is "too big", not "unreachable" (R-003). */
async function sendCareerFile(file: File, tooBig: string): Promise<View | Fail> {
  const r = await fetch("/api/career/import-file", { method: "POST", credentials: "same-origin", headers: { "Content-Type": "application/octet-stream", "X-Panel": "1" }, body: file });
  if (r.status === 413) return { ok: false, error: tooBig };
  return (await r.json()) as View | Fail;
}

function saved(key: string, fallback: string) {
  try {
    return localStorage.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
}
function keep(key: string, v: string) {
  try {
    localStorage.setItem(key, v);
  } catch {
    /* private window */
  }
}

/** The Career page: your careers, and the open one. */
export default function Career() {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [list, setList] = useState<Summary[] | null>(null);
  const [error, setError] = useState("");
  const [id, setId] = useState(() => saved("ls.career", ""));
  // the start page (Careers) until a career is picked: Continue, Open or New career
  const [inside, setInside] = useState(() => saved("ls.career.inside", "") === "1");
  const [rawView, setView] = useState<View | null>(null);
  // (the rivals' words: a version per exchange, and {{clan}} filled in old saves; r5 V-007)
  const lang = useLang((s) => s.lang);
  const view = useMemo(() => (rawView ? rivalWords(rawView) : null), [rawView, lang]);
  // (each person's own photo and model, for every picture of them: models.tsx)
  noteLooks(view?.career);
  // (the LAN's name in the text, {{worldLan}}: a career saved before 2.0's names keeps its own, oldworld.rs)
  setWorldNames(view && inside && (view.career.worldNames ?? 2) < 2 ? "old" : "new");
  // (the side menu's "Week N · clan" and the Locker room count come from the careers list: fetched
  // again when the week or what's waiting changes here, so the two never read different weeks)
  const qc = useQueryClient();
  const sideKey = view ? `${view.career.id}:${view.career.week}:${view.waiting}` : "";
  useEffect(() => {
    if (sideKey) void qc.invalidateQueries({ queryKey: ["careers-side"] });
  }, [sideKey, qc]);
  const [tab, setTabState] = useState<Tab>(() => {
    const s = saved("ls.career.tab", "week") as Tab;
    return [...TABS, ...PAGES].includes(s) ? s : "week";
  });
  // a part of a page ("settings#storage": Career settings, scrolled to its Storage)
  const [anchor, setAnchor] = useState("");
  // the night the match night page was opened for (weekKit pick): another clan's match on the
  // hidden server ("match:<fixture>:<match id>", Watch live) is watched, not Get ready's last step
  const [nightPick, setNightPick] = useState<string | null>(null);
  /** Moves to a page (or a part of one): the Browser's window, the guide's ticks, Get ready's
   *  steps, a history entry (so the app's Back goes back a page in Career), and the top. */
  const go = (raw: string, o: { back?: boolean } = {}) => {
    const [v0, a = ""] = raw.split("#");
    const v = v0 as Tab;
    const night = v === "night" ? picked("night") : null;
    if (v === "night") setNightPick(night);
    // (a page of the 2004 web: it opens in the Browser's window, on top of its history)
    if (WEB_PAGES.includes(v)) pushBrowser(v, moreArg());
    if (id) markSeen(id, v);
    // (a night's steps: Get ready runs until you go elsewhere from the menu)
    // (watching another clan's match isn't one of your night's steps)
    if (READY.includes(v) && !inReady() && !night?.startsWith("match:")) startReady();
    keep("ls.career.tab", v);
    setTabState(v);
    setAnchor(a);
    if (!o.back) {
      try {
        const now = history.state as { career?: string } | null;
        if (now?.career !== raw) history.pushState({ ls: 1, section: "career", server: null, career: raw }, "");
      } catch {
        /* history unavailable */
      }
    }
    requestAnimationFrame(() => {
      const el = a ? document.getElementById(`cs-${a}`) : null;
      if (el) return el.scrollIntoView({ block: "start" });
      // (the page opens at its top: every scrolling box above it back to 0)
      for (let n: HTMLElement | null = document.querySelector(".career"); n; n = n.parentElement) if (n.scrollTop) n.scrollTop = 0;
      window.scrollTo(0, 0);
    });
  };
  const setTab = (v: Tab) => go(v);
  const enter = (to: boolean) => {
    keep("ls.career.inside", to ? "1" : "");
    setInside(to);
  };
  /** Your careers, from inside one: its own history entry, so Back returns to the career and a
   *  dialog or sheet closing on the list (history.back) stays on the list */
  const leave = () => {
    try {
      history.pushState({ ls: 1, section: "career", server: null }, "");
    } catch {
      /* history unavailable */
    }
    enter(false);
  };
  // a tab asked for from elsewhere ("tab:overlay": Settings › Overlay's What it looks like), with a career open
  const focus = useNav((st) => st.focus);
  useEffect(() => {
    if (!focus?.startsWith("tab:")) return;
    useNav.getState().clearFocus();
    const want = (focus.slice(4) === "overlay" ? "settings" : focus.slice(4)) as Tab;
    if (![...TABS, ...PAGES].includes(want)) return;
    setTab(want);
    if (id) enter(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);
  const [fundOpen, setFundOpen] = useState(false);
  // (the page you open the app on is a Career entry too, so Back from the next page returns to it)
  useEffect(() => {
    try {
      if (inside && !(history.state as { career?: string } | null)?.career) history.replaceState({ ...(history.state ?? {}), career: tab }, "");
    } catch {
      /* history unavailable */
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // the app's Back (the mouse's, a swipe, ⌘[): a page back inside Career, then Your careers
  useEffect(() => {
    const onPop = (e: PopStateEvent) => {
      const st = e.state as { ls?: number; section?: string; sheet?: number; career?: string } | null;
      if (!st || st.ls !== 1 || st.section !== "career" || st.sheet) return;
      if (st.career) {
        enter(true);
        go(st.career, { back: true });
      } else enter(false);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);
  // (the career opened on a page of the web: it's what the Browser's window shows)
  useEffect(() => {
    if (WEB_PAGES.includes(tab)) pushBrowser(tab, moreArg());
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // (the career a load is on its way for, and the one open now: a reply for a career that's no
  // longer open is dropped, and opening another never waits on the last one's load: R-043)
  const loading = useRef<string | null>(null);
  const want = useRef(id);

  const loadList = useCallback(async () => {
    try {
      const r = await getJson<{ careers: Summary[] } | Fail>("/api/career");
      if (failed(r)) return setError(r.error);
      setError("");
      const careers = Array.isArray(r.careers) ? r.careers : [];
      setList(careers);
      // the one you had open, else the last played
      setId((cur) => (careers.some((c) => c.id === cur) ? cur : careers[0]?.id ?? ""));
    } catch (e) {
      if (!isAbort(e)) setError(t("errors.unreachable"));
    }
  }, []);

  const loadOne = useCallback(async () => {
    if (!id || loading.current === id) return;
    const mine = id;
    loading.current = mine;
    try {
      const r = await getJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(mine)}`);
      if (want.current !== mine) return;
      if (failed(r)) setError(r.error);
      else {
        setError("");
        setView(r);
      }
    } catch (e) {
      if (!isAbort(e) && want.current === mine) setError(t("errors.unreachable"));
    } finally {
      if (loading.current === mine) loading.current = null;
    }
  }, [id]);

  useEffect(() => {
    void loadList();
  }, [loadList]);
  // a Career notification clicked (App.tsx's deep link, careernotify.rs): "career:<id>:<page>[:<arg>]"
  // opens that career on that page; the arg is the night (Match night, Result) or the Locker room's
  // channel. "career:" alone is just this page. (focus: the one above)
  useEffect(() => {
    // a co-op clan's notification ("coop:<joined id>"): the start page, whose co-op list opens it
    // (CoopJoined takes the focus)
    if (focus?.startsWith("coop:")) return enter(false);
    if (!focus?.startsWith("career:")) return;
    useNav.getState().clearFocus();
    const [, to, page, ...rest] = focus.split(":");
    if (!to) return;
    const arg = rest.join(":");
    const tab = ([...TABS, ...PAGES] as string[]).includes(page) ? (page as Tab) : "week";
    if (arg) pick(tab, arg);
    setId(to);
    enter(true);
    setTab(tab);
    void loadList();
  }, [focus]); // eslint-disable-line react-hooks/exhaustive-deps
  // (a new career started from another page part: open it)
  useEffect(() => {
    const open = (e: Event) => {
      const id = (e as CustomEvent<string>).detail;
      if (id) (setId(id), enter(true), void loadList());
    };
    window.addEventListener("career-open", open);
    return () => window.removeEventListener("career-open", open);
  }, [loadList]);
  /** The view setter the open career's pages get, bound to that career: a reply that comes back
   *  after another career was opened (a save still on its way as its page closed, ClanTab's
   *  unmount save) never replaces the new one's view (S-033). start and importCareer open a new
   *  career, so they set the view themselves. */
  const setOpenView = useMemo(() => {
    const mine = id;
    return (v: View) => {
      if (want.current === mine) setView(v);
    };
  }, [id]);
  useEffect(() => {
    want.current = id;
    if (!id) return;
    keep("ls.career", id);
    setView(null);
    void loadOne();
  }, [id, loadOne]);
  // every clan's crest picture saved for the night's models and sprays (crestFiles.ts; the app
  // lists the ones there, so this writes only what's missing)
  useEffect(() => {
    if (view?.crests) void syncCrests(view);
  }, [view?.career.id, view?.crests?.length]); // eslint-disable-line react-hooks/exhaustive-deps
  // a night being played: its score and its result come in by themselves
  const playing = !!view?.career.nights.some((n) => n.state === "playing" || n.state === "simulating");
  useEffect(() => {
    const timer = setInterval(() => !document.hidden && void loadOne(), playing ? 3000 : 20000);
    return () => clearInterval(timer);
  }, [loadOne, playing]);
  // a result just came in: show it (counted per career: opening another career with more
  // nights played isn't a result coming in, R-042)
  const lastDone = useRef<{ id: string; n: number } | null>(null);
  useEffect(() => {
    if (!view) return;
    // (a rest night passing isn't a result: more/WeekMore.tsx)
    const done = view.career.nights.filter((n) => n.state === "done" && (n.kind as string) !== "rest").length;
    const was = lastDone.current;
    if (was && was.id === view.career.id && done > was.n) setTab("result");
    lastDone.current = { id: view.career.id, n: done };
  }, [view]);

  /** a new career: the pre-made clan, or your own (the creation form's answers) */
  const start = (own?: StartWith, opts: StartOpts = { consequences: "standard", pace: "own" }) =>
    run("career:new", async () => {
      const body = { ...(!own ? {} : "roster" in own ? { kind: "roster", roster: own.roster } : "takeover" in own ? { kind: "takeover", clan: own.takeover, ...(own.region ? { takeover_region: own.region } : {}) } : { kind: "own", ...own }), ...opts };
      const r = await postJson<View | { ok: false; error: string }>("/api/career/new", body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("first.started"));
      setCreating(false);
      setView(r);
      setTab(r.tryouts ? "tryouts" : "week");
      enter(true);
      setId(r.career.id);
      void loadList();
    }, t("first.starting"));
  const [creating, setCreating] = useState(false);
  /** a career file (Export this career) back into the app */
  const importCareer = (file: File) =>
    run("career:new", async () => {
      const r = await sendCareerFile(file, t("errors.fileTooBig")).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("first.imported"));
      setCreating(false);
      setView(r);
      setTab("week");
      enter(true);
      setId(r.career.id);
      void loadList();
    }, t("first.starting"));

  if (!list) {
    return (
      <div className="stack career">
        <SectionHead title={t("title")} note={t("subtitle")} />
        {error ? <LoadError text={error} onRetry={() => (setError(""), void loadList())} /> : <Skeleton rows={6} />}
      </div>
    );
  }
  if (creating) return <NewCareer start={start} importCareer={importCareer} busy={busy("career:new")} cancel={() => setCreating(false)} />;
  /** the start page: your careers, Continue, New career, the Hall of Fame and the graveyard (the
   *  first-time page when there's none yet) */
  if (!inside || !id || !list.some((s) => s.id === id)) {
    return (
      <Careers
        list={list}
        current={id}
        view={view}
        open={(to, at) => {
          if (to !== id) setId(to);
          setTab(at ?? "week");
          enter(true);
        }}
        create={() => setCreating(true)}
        quick={() => start(undefined, { consequences: "standard", pace: "own", women: 10, rivals: "normal", role: "player", pos: "anchor", caller: "bot" })}
        starting={busy("career:new")}
        importCareer={importCareer}
        importing={busy("career:new")}
        reload={() => void loadList()}
        onDeleted={(gone) => {
          if (gone === id) (setView(null), setId(""));
          void loadList();
        }}
        setView={(v) => (setOpenView(v), void loadList())}
      />
    );
  }
  if (!view) {
    return (
      <div className="stack career">
        <SectionHead title={t("title")} note={t("subtitle")} />
        {error ? <LoadError text={error} onRetry={() => (setError(""), void loadOne())} /> : <Skeleton rows={6} />}
      </div>
    );
  }
  const c = view.career;
  const waiting = view.waiting;
  const fate = view.consequences;
  // (U-018: another clan's match, opened from Watch live, sits under League, not under your own
  // night's Get ready: no steps rail, no Play now that would be for a different match)
  const watching = tab === "night" && !!nightPick?.startsWith("match:");
  const readyStep = READY.includes(tab) && !watching ? READY.indexOf(tab) : -1;
  if (readyStep >= 0) markReady(tab);
  // the page shown: Tryouts once they've closed is Home (Back to an old Tryouts entry; r5 V-014: the
  // trail said Team › Recruit over Home), the overlay's settings are the career's settings
  // (old ids still open: Career settings › Co-op is Team › Friends & co-op now; CAREER-IA M3)
  const shown: Tab = tab === "tryouts" && !view.tryouts ? "week" : tab === ("overlay" as Tab) ? "settings" : tab === "coop-rules" ? "coop" : tab;
  const top = <CareerHead view={view} tab={shown} anchor={anchor} readyStep={readyStep} watching={watching} go={go} leave={leave} />;
  // a dead Hardcore clan: its memorial; a career moved to another computer: locked
  const bare = <CareerHead view={view} tab={tab} leave={leave} bare />;
  if (fate?.dead) return <div className="career">{bare}<MemorialPage c={c} m={fate.dead} setView={(v) => (setOpenView(v), setTab("week"), void loadList())} /></div>;
  if (fate?.moved) return <div className="career">{bare}<MovedPanel s={{ id: c.id, tag: c.clan.tag }} onlyHere={!!fate.transferOnlyHere} downloaded={fate.moved.downloaded} /></div>;
  // (a page of the 2004 web, opened from anywhere: it opens in the Browser, which keeps its own history)
  const browserPage = WEB_PAGES.includes(shown);
  return (
    <div className="career" data-tab={shown}>
      {/* (watching another clan's match: the menu lights League, where the trail puts it) */}
      <CareerMenuSync view={view} tab={watching ? "league" : shown} anchor={anchor} go={go} switchCareer={leave} openFund={() => setTab("fund")} />
      {top}
      <GuideBar view={view} tab={shown} openTab={setTab} />
      {readyStep >= 0 && <GetReadyRail view={view} tab={shown} openTab={setTab} />}
      {shown === "tryouts" && <Tryouts view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "week" && <Week view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "team" && <Team view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "league" && <LeagueTab view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "lineup" && <LineupStep view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "practice" && <PracticeTab view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "scouting" && <Scouting view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "locker" && <LockerTab view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "clan" && <ClanTab view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "settings" && <SettingsTab view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "result" && <ResultPage view={view} setView={setOpenView} openTab={setTab} />}
      {/* (keyed by the night it was opened for: it reads that once, so another Watch live or
          Get ready from here opens the new one) */}
      {shown === "night" && <MatchNightPage key={nightPick ?? ""} view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "why" && <WhyLost view={view} setView={setOpenView} openTab={setTab} />}
      {/* (friends, invites and how co-op nights run: one page; CAREER-IA P-07) */}
      {shown === "coop" && (
        <div className="wk-page coop-page">
          <section className="wk-hdr"><div><h2>{t("menu.friendsCoop")}</h2><p className="wk-dim">{t("menu.friendsCoopSub")}</p></div><DocsLink to="career-coop" what={t("menu.friendsCoop")} small={false} /></section>
          <CoopHost view={view} setView={setOpenView} openTab={setTab} />
        </div>
      )}
      {shown === "help" && <Help view={view} openTab={setTab} />}
      {shown === "past" && <PastSeasons view={view} setView={setOpenView} openTab={setTab} />}
      {shown === "fund" && view.money && (
        <div className="wk-page career-fund-page">
          <Fund view={view} setView={setOpenView} intro={t("menu.fundSub")} />
        </div>
      )}
      {(shown === "browser" || browserPage) && <BrowserTab view={view} setView={setOpenView} openTab={setTab} renderPage={(p, open) => pageFor(p, { view, setView: setOpenView, openTab: open })} />}
      {isMore(shown) && !browserPage && <MorePage page={shown} view={view} setView={setOpenView} openTab={setTab} />}
      {fundOpen && view.money && (
        <Sheet label={t("header.fund")} onClose={() => setFundOpen(false)} className="sheet career-fund-sheet">
          <Fund view={view} setView={setOpenView} onClose={() => setFundOpen(false)} />
        </Sheet>
      )}
      {waiting > 0 && shown !== "locker" && <span hidden data-waiting={waiting} />}
    </div>
  );
}

/** A career page by its id, for the Browser's sheet (a link on a web page to something the app does
 *  elsewhere: a match result, tryouts, the Locker room, the site customizer, a cup) */
function pageFor(p: Tab, props: TabProps) {
  switch (p) {
    case "result":
      return <ResultPage {...props} />;
    case "why":
      return <WhyLost {...props} />;
    case "locker":
      return <LockerTab {...props} />;
    case "tryouts":
      return <Tryouts view={props.view} setView={props.setView} openTab={props.openTab} />;
    case "scouting":
      return <Scouting {...props} />;
    case "team":
      return <Team {...props} />;
    case "lineup":
      return <LineupStep {...props} />;
    case "league":
      return <LeagueTab {...props} />;
    case "night":
      return <MatchNightPage {...props} />;
    case "week":
      return <Week {...props} />;
  }
  return isMore(p) ? <MorePage page={p} {...props} /> : null;
}

/** Publishes the career's menu to the sidebar (careerMenu.ts), and clears it on the way out. */
function CareerMenuSync({ view, tab, anchor, go, switchCareer, openFund }: { view: View; tab: Tab; anchor: string; go: (to: string) => void; switchCareer: () => void; openFund: () => void }) {
  const { t } = useT("career");
  const c = view.career;
  const table = view.table ?? [];
  const place = table.findIndex((r) => r.clan === c.clan.id);
  const started = table.some((r) => r.played > 0);
  const division = divName(t, c, c.league?.division);
  const fund = c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`;
  const line = `${t(`seasons.${c.season || "spring"}`)} ${c.year} · ${t("menu.week", { week: c.week })}${place >= 0 && started ? ` · ${t("header.ord", { count: place + 1, ordinal: true, n: place + 1 })}` : ` · ${division}`}`;
  const items = buildMenu(view, t);
  const parent = menuParent(tab);
  // (in the Browser, the menu follows the window: a link to the forum lights League forums)
  const inWindow = useBrowserPage();
  useEffect(() => {
    useCareerMenu.getState().set({
      inside: true,
      clan: { name: c.clan.name, tag: c.clan.tag, colors: c.clan.colors },
      line,
      fund: view.money ? fund : undefined,
      items,
      current: parent === "browser" ? (inWindow === "m-thread" ? "m-forum" : inWindow) : anchor ? `${tab}#${anchor}` : tab === "tryouts" ? "tryouts" : tab,
      parent,
      // (from the menu: Get ready's steps end there)
      go: (id) => (endReady(), go(id)),
      switchCareer,
      openFund,
    });
  });
  useEffect(() => () => useCareerMenu.getState().set({ inside: false }), []);
  return null;
}

/** The career's page header (careerux): where you are, with each step a link, the career's badges,
 *  and on a phone the career's menu (the same as the sidebar's). */
function CareerHead({ view, tab, anchor = "", readyStep = -1, watching, go, leave, bare }: { view: View; tab: Tab; anchor?: string; readyStep?: number; /** another clan's match (Watch live) */ watching?: boolean; go?: (to: string) => void; /** to the careers list */ leave: () => void; bare?: boolean }) {
  const { t } = useT("career");
  const fate = view.consequences;
  const inWindow = useBrowserPage();
  const whyOutcome = useCareerMenu((s) => s.whyOutcome);
  const menu = buildMenu(view, t);
  // (watching another clan's match: Clan › League › Watching)
  const trail = watching
    ? [{ label: view.career.clan.name, go: "week" }, { label: menu.find((i) => i.id === "league")?.label ?? t("tabs.league"), go: "league" }, { label: t("menu.watching") }]
    : crumbs(view, tab, menu, t, inWindow, readyStep, anchor, whyOutcome);
  // (every trail starts at the careers list: Careers › Ascension › Locker room)
  const careers = <button type="button" className="link inline" data-crumb="careers" onClick={leave}>{t("menu.careers")}</button>;
  return (
    <header className="career-head">
      <button type="button" className="btn career-menu-btn" aria-label={t("menu.open")} onClick={() => useAppNav.getState().setMoreOpen(true)}>☰ {view.career.clan.name}</button>
      <nav className="career-crumb" aria-label={t("menu.where")}>
        <span>{careers}</span>
        {trail.map((x, i) => (
          <span key={i}>
            {" › "}
            {x.go && go ? <button type="button" className="link inline" onClick={() => go(x.go!)}>{x.label}</button> : i === trail.length - 1 ? <b aria-current="page">{x.label}</b> : x.label}
          </span>
        ))}
      </nav>
      {!bare && (
        <span className="career-season-line">
          {fate && fate.level !== "standard" && <span className={`career-badge fate-${fate.level}`}>{t(`fate.levels.${fate.level}.name`)}<Info text={t(`fate.levels.${fate.level}.text`)} /></span>}
          {view.more?.budget.custom && <span className="career-badge custom" data-custom-badge>{t("morePeople.nc.badge")}</span>}
          {view.clock?.pace === "realtime" && <span className="career-badge fate-clock">{t("clock.paces.realtime.name")}<Info text={t("clock.paces.realtime.text")} /></span>}
          {view.clock?.lost && <span className="career-badge lost">{t("clock.badgeLost")}</span>}
          {fate?.badgeLost && <span className="career-badge lost" title={t("fate.badgeLostInfo", { season: t(`seasons.${fate.badgeLost.season || "spring"}`), year: fate.badgeLost.year })}>{t(fate.badgeLost.fell ? "fate.badgeFell" : "fate.badgeLost")}</span>}
        </span>
      )}
    </header>
  );
}
