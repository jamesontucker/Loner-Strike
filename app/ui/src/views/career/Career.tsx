// Career (2.0.0): run a CS clan; its nights are real matches you play in the game
// (app/src-tauri/src/career). The page follows the v5 mockup (season-mockup/v5): it opens on
// Careers, and inside a career the clan's rooms are tabs: Week, Team, League, Practice,
// Scouting, Locker room, Clan; Overlay and Settings sit next to the clan fund.
import { useCallback, useEffect, useRef, useState } from "react";
import { getJson, isAbort, postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { useNav } from "../../store";
import { Info, LoadError, SectionHead, Sheet, Skeleton, useToast } from "../../ui";
import { failed, type Fail, type Summary, type View } from "./types";
import { MemorialPage, Tryouts, type StartOpts, type StartWith, type Tab } from "./parts";
import NewCareer from "./NewCareer";
import Fund from "./Fund";
import { Crest } from "./art";
import { syncCrests } from "./crestFiles";
import Careers from "./Careers";
import Week from "./Week";
import MatchNightPage from "./MatchNight";
import ResultPage from "./ResultPage";
import WhyLost from "./WhyLost";
import Team from "./Team";
import LeagueTab from "./LeagueTab";
import PracticeTab from "./PracticeTab";
import Scouting from "./Scouting";
import LockerTab from "./LockerTab";
import ClanTab from "./ClanTab";
import SettingsTab from "./SettingsTab";
import OverlayTab from "./OverlayTab";
import MorePage from "./more/MorePage";
import { isMore, parentTab, MORE_PAGES } from "./more/pages";
import { useNav } from "../../store";
import { pick } from "./weekKit";
import "./career.css";

/** the clan's rooms, in the evening's order (UX-REVIEW: Week first) */
export const TABS: Tab[] = ["week", "team", "league", "practice", "scouting", "locker", "clan"];
/** pages reached from a tab or the top bar, not in the strip */
const PAGES: Tab[] = ["result", "settings", "overlay", "tryouts", "night", "why", ...(Object.keys(MORE_PAGES) as Tab[])];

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
  const [view, setView] = useState<View | null>(null);
  const [tab, setTabState] = useState<Tab>(() => {
    const s = saved("ls.career.tab", "week") as Tab;
    return [...TABS, ...PAGES].includes(s) ? s : "week";
  });
  const setTab = (v: Tab) => {
    keep("ls.career.tab", v);
    setTabState(v);
    document.querySelector(".career")?.scrollIntoView?.({ block: "start" });
  };
  const enter = (to: boolean) => {
    keep("ls.career.inside", to ? "1" : "");
    setInside(to);
  };
  // a tab asked for from elsewhere ("tab:overlay": Settings › Overlay's What it looks like), with a career open
  const focus = useNav((st) => st.focus);
  useEffect(() => {
    if (!focus?.startsWith("tab:")) return;
    useNav.getState().clearFocus();
    const want = focus.slice(4) as Tab;
    if (![...TABS, ...PAGES].includes(want)) return;
    setTab(want);
    if (id) enter(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);
  const [fundOpen, setFundOpen] = useState(false);
  const loading = useRef(false);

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
    if (!id || loading.current) return;
    loading.current = true;
    try {
      const r = await getJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(id)}`);
      if (failed(r)) setError(r.error);
      else {
        setError("");
        setView(r);
      }
    } catch (e) {
      if (!isAbort(e)) setError(t("errors.unreachable"));
    } finally {
      loading.current = false;
    }
  }, [id]);

  useEffect(() => {
    void loadList();
  }, [loadList]);
  // a Career notification clicked (App.tsx's deep link, careernotify.rs): "career:<id>:<page>[:<arg>]"
  // opens that career on that page; the arg is the night (Match night, Result) or the Locker room's
  // channel. "career:" alone is just this page.
  const focus = useNav((s) => s.focus);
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
  useEffect(() => {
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
  // a result just came in: show it
  const lastDone = useRef<number | null>(null);
  useEffect(() => {
    if (!view) return;
    // (a rest night passing isn't a result: more/WeekMore.tsx)
    const done = view.career.nights.filter((n) => n.state === "done" && (n.kind as string) !== "rest").length;
    if (lastDone.current !== null && done > lastDone.current) setTab("result");
    lastDone.current = done;
  }, [view]);

  /** a new career: the pre-made clan, or your own (the creation form's answers) */
  const start = (own?: StartWith, opts: StartOpts = { consequences: "standard", pace: "own" }) =>
    run("career:new", async () => {
      const body = { ...(!own ? {} : "roster" in own ? { kind: "roster", roster: own.roster } : "takeover" in own ? { kind: "takeover", clan: own.takeover } : { kind: "own", ...own }), ...opts };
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
  const importCareer = (text: string) =>
    run("career:new", async () => {
      const r = await postJson<View | { ok: false; error: string }>("/api/career/import", { text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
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
        setView={(v) => (setView(v), void loadList())}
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
  const top = <CareerTop view={view} tab={tab} setTab={setTab} switchCareer={() => enter(false)} openFund={() => setFundOpen(true)} />;
  // a dead Hardcore clan: its memorial; a career moved to another computer: locked
  const bare = <CareerTop view={view} tab={tab} setTab={setTab} switchCareer={() => enter(false)} openFund={() => setFundOpen(true)} bare />;
  if (fate?.dead) return <div className="career">{bare}<MemorialPage c={c} m={fate.dead} setView={(v) => (setView(v), setTab("week"), void loadList())} /></div>;
  if (fate?.moved) return <div className="career">{bare}<section className="panel career-moved"><h2>{t("fate.movedTitle")}</h2><p>{t("fate.movedText")}</p></section></div>;
  const shown: Tab = tab === "tryouts" && !view.tryouts ? "week" : tab;
  return (
    <div className="career" data-tab={shown}>
      {top}
      {shown === "tryouts" && <Tryouts view={view} setView={setView} openTab={setTab} />}
      {shown === "week" && <Week view={view} setView={setView} openTab={setTab} />}
      {shown === "team" && <Team view={view} setView={setView} openTab={setTab} />}
      {shown === "league" && <LeagueTab view={view} setView={setView} openTab={setTab} />}
      {shown === "practice" && <PracticeTab view={view} setView={setView} openTab={setTab} />}
      {shown === "scouting" && <Scouting view={view} setView={setView} openTab={setTab} />}
      {shown === "locker" && <LockerTab view={view} setView={setView} openTab={setTab} />}
      {shown === "clan" && <ClanTab view={view} setView={setView} openTab={setTab} />}
      {shown === "settings" && <SettingsTab view={view} setView={setView} openTab={setTab} />}
      {shown === "overlay" && <OverlayTab view={view} setView={setView} openTab={setTab} />}
      {shown === "result" && <ResultPage view={view} setView={setView} openTab={setTab} />}
      {shown === "night" && <MatchNightPage view={view} setView={setView} openTab={setTab} />}
      {shown === "why" && <WhyLost view={view} setView={setView} openTab={setTab} />}
      {isMore(shown) && <MorePage page={shown} view={view} setView={setView} openTab={setTab} />}
      {fundOpen && view.money && (
        <Sheet label={t("header.fund")} onClose={() => setFundOpen(false)} className="sheet career-fund-sheet">
          <Fund view={view} setView={setView} onClose={() => setFundOpen(false)} />
        </Sheet>
      )}
      {waiting > 0 && shown !== "locker" && <span hidden data-waiting={waiting} />}
    </div>
  );
}

/** The career's top bar (mockup v5): the career switcher, the rooms, the season line, the clan
 *  fund, Overlay and Settings. */
function CareerTop({ view, tab, setTab, switchCareer, openFund, bare }: { view: View; tab: Tab; setTab: (t: Tab) => void; switchCareer: () => void; openFund: () => void; /** a dead or moved career: only the switcher */ bare?: boolean }) {
  const { t } = useT("career");
  const c = view.career;
  const fate = view.consequences;
  const tabs = view.tryouts ? (["tryouts", ...TABS] as Tab[]) : TABS;
  // "2nd of 8 in Open": your place in the league table, when there is one
  const table = view.table ?? [];
  const place = table.findIndex((r) => r.clan === c.clan.id);
  // (before anyone has played, a place would only be the table's order)
  const started = table.some((r) => r.played > 0);
  const division = c.league?.division || "open";
  const ord = (n: number) => t("header.ord", { count: n, ordinal: true, n });
  return (
    <header className="career-top">
      <button type="button" className="career-switch" onClick={switchCareer} title={t("header.switchCareer")}>
        <Crest clan={c.clan} size={30} />
        <span>
          <b>{c.clan.name}</b>
          <small>‹ {t("header.switchCareer")}</small>
        </span>
      </button>
      {!bare && <nav className="career-tabs" role="tablist" aria-label={t("tabs.label")} onKeyDown={(e) => {
        // the tabs pattern: arrows, Home and End move between the tabs
        const i = tabs.indexOf(parentTab(tab) as Tab);
        const to = e.key === "ArrowRight" ? (i + 1) % tabs.length : e.key === "ArrowLeft" ? (i - 1 + tabs.length) % tabs.length : e.key === "Home" ? 0 : e.key === "End" ? tabs.length - 1 : -1;
        if (to < 0 || i < 0) return;
        e.preventDefault();
        const nav = e.currentTarget;
        setTab(tabs[to]);
        requestAnimationFrame(() => nav.querySelectorAll<HTMLButtonElement>("[role=tab]")[to]?.focus());
      }}>
        {tabs.map((id) => (
          <button key={id} type="button" role="tab" aria-selected={parentTab(tab) === id} aria-current={tab === id ? "page" : undefined} onClick={() => setTab(id)}>
            {t(`tabs.${id}`)}
            {id === "locker" && view.waiting > 0 && <span className="count" title={t("night.waitingAnswers", { count: view.waiting })} aria-label={t("night.waitingAnswers", { count: view.waiting })}>{view.waiting}</span>}
          </button>
        ))}
      </nav>}
      {!bare && <div className="career-topstat">
        <span className="career-season-line">
          {t("header.when", { season: t(`seasons.${c.season || "spring"}`), year: c.year, week: c.week })}
          {place >= 0 && (
            <>
              {" · "}
              {started ? <><b>{ord(place + 1)}</b> {t("header.ofIn", { count: table.length, division: t(`ladder.divisions.${division}`) })}</> : t("header.clansIn", { count: table.length, division: t(`ladder.divisions.${division}`) })}
            </>
          )}
          {fate && fate.level !== "standard" && <span className={`career-badge fate-${fate.level}`}>{t(`fate.levels.${fate.level}.name`)}<Info text={t(`fate.levels.${fate.level}.text`)} /></span>}
          {view.more?.budget.custom && <span className="career-badge custom" data-custom-badge>{t("morePeople.nc.badge")}</span>}
          {view.clock?.pace === "realtime" && <span className="career-badge fate-clock">{t("clock.paces.realtime.name")}<Info text={t("clock.paces.realtime.text")} /></span>}
          {view.clock?.lost && <span className="career-badge lost">{t("clock.badgeLost")}</span>}
          {fate?.badgeLost && <span className="career-badge lost" title={t("fate.badgeLostInfo", { season: t(`seasons.${fate.badgeLost.season || "spring"}`), year: fate.badgeLost.year })}>{t(fate.badgeLost.fell ? "fate.badgeFell" : "fate.badgeLost")}</span>}
        </span>
        {view.money ? (
          <button type="button" className="career-fund-chip" onClick={openFund} title={t("header.fundInfo")}>
            {t("header.fund")} <b>{c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`}</b> <span className="q" aria-hidden="true">?</span>
          </button>
        ) : (
          <span className="career-fund-chip">
            {t("header.fund")} <b>{c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`}</b>
          </span>
        )}
        <span className="career-util">
          <button type="button" aria-pressed={tab === "overlay"} onClick={() => setTab("overlay")}>{t("tabs.overlay")}</button>
          <button type="button" aria-pressed={parentTab(tab) === "settings"} onClick={() => setTab("settings")}>{t("tabs.settings")}</button>
        </span>
      </div>}
    </header>
  );
}
