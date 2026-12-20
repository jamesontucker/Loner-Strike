// Career's menu, breadcrumbs and Get ready's flow (careerux), shared by Career.tsx (the page) and
// the sidebar (careerMenu.ts). One place says which page sits under which item and what it's called.
import type { T } from "../../i18n";
import type { MenuItem } from "./careerMenu";
import type { Tab } from "./parts";
import type { View } from "./types";
import { featureOn } from "./more/Links";
import { parentTab } from "./more/pages";
import { nextReal } from "./more/leagueKit";

/** the pages that live inside the Browser's window (BrowserTab.tsx) */
export const WEB_PAGES = ["m-site", "m-forum", "m-news", "m-thread", "m-rivalsite", "m-hltv", "m-claim"];
/** Get ready's steps: the five, the scouting, the plans and practice, the night */
export const READY: Tab[] = ["lineup", "scouting", "practice", "night"];

/** the menu item a page sits under */
export function menuParent(t: string): Tab {
  if (t === "lineup" || t === "practice" || t === "scouting" || t === "night" || t === "result" || t === "why") return "week";
  // (Friends & co-op is one page under Team; the old Career settings › Co-op opens it: CAREER-IA P-07)
  if (t === "tryouts" || t === "coop" || t === "coop-rules") return "team";
  if (t === "fund") return "clan";
  // (past seasons: League's, its front door for everything before this season; UX-d P6)
  if (t === "past") return "league";
  // (Help has its own row now, under Career settings: P-08)
  if (t === "help") return "help";
  if (WEB_PAGES.includes(t)) return "browser";
  if (t === "m-pickup") return "locker";
  return parentTab(t) as Tab;
}

/** a cup or a claim has happened in this career (their pages show up only then) */
const hadCup = (v: View) => !!v.more?.cups?.cup || (v.more?.cups?.history?.length ?? 0) > 0;

/** The career's menu (CAREER-IA M3): Home, Locker room, Team, League, Web, Clan, Career settings and
 *  Help, each with its pages (only the ones that have something: Cups after the first cup). Your
 *  role is a line on Roster and Lineup, Locker room memory a part of This career, co-op one page
 *  with Friends; their old ids still open (Career.tsx). */
export function buildMenu(view: View, t: T): MenuItem[] {
  const on = (f: string) => featureOn(view, f);
  const sub = (id: string, label: string, count?: number) => ({ id, label, count });
  return [
    { id: "week", label: t("tabs.home"), icon: "welcome", subs: [] },
    { id: "locker", label: t("tabs.locker"), icon: "chat", count: view.waiting, subs: [] },
    {
      id: "team",
      label: t("tabs.team"),
      icon: "players",
      subs: [
        sub("team", t("menu.roster")),
        sub(view.tryouts ? "tryouts" : "m-make", t("menu.recruit")),
        ...(on("transfers") ? [sub("m-transfers", t("menu.transfers"))] : []),
        ...(on("life") ? [sub("m-life", t("menu.life"))] : []),
        sub("coop", t("menu.friendsCoop")),
      ],
    },
    { id: "league", label: t("tabs.league"), icon: "stats", subs: [sub("league", t("menu.overview")), sub("m-rivals", t("menu.rivals")), ...(on("cups") && hadCup(view) ? [sub("m-cup", t("menu.cups"))] : []), sub("past", t("menu.pastSeasons"))] },
    {
      id: "browser",
      label: t("tabs.browser"),
      icon: "browser",
      subs: [
        sub("m-site", t("menu.ourSite")),
        sub("m-forum", t("menu.forums")),
        ...(on("news") ? [sub("m-news", "fragwire.net")] : []),
        ...(on("hltv") ? [sub("m-hltv", t("menu.hltv"))] : []),
        ...((view.more?.site.rivalSites?.length ?? 0) > 0 ? [sub("m-rivalsite", t("browser.rivalSites"))] : []),
      ],
    },
    // (money first: the fund is the weekly one; Clan opens on it when the career has money)
    { id: "clan", go: view.money ? "fund" : undefined, label: t("tabs.clan"), icon: "skins", subs: [...(view.money ? [sub("fund", t("menu.fund"))] : []), ...(on("gear") ? [sub("m-gear", t("menu.gear"))] : []), sub("clan", t("menu.crest")), sub("m-cabinet", t("menu.trophies")), sub("m-scrapbook", t("menu.scrapbook"))] },
    {
      id: "settings",
      label: t("menu.settings"),
      icon: "settings",
      divider: true,
      subs: [
        sub("settings", t("menu.thisCareer")),
        ...(view.more ? [sub("m-world", t("menu.livingWorld"))] : []),
        sub("settings#notify", t("menu.notify")),
        ...(view.recordings ? [sub("settings#storage", t("menu.storage"))] : []),
        ...(view.career.league ? [sub("settings#advanced", t("menu.advanced"))] : []),
      ],
    },
    { id: "help", label: t("menu.help"), icon: "help", subs: [] },
  ];
}

/** the Browser's pages in the breadcrumb: a text key, or (`=`) a site's own name, shown as it is
 *  (K-32: "fragwire.net" has a dot, so it was taken for a key: "career:fragwire.net") */
const WEB_NAMES: Record<string, string> = { "m-site": "menu.ourSite", "m-forum": "menu.forums", "m-thread": "menu.forums", "m-news": "=fragwire.net", "m-hltv": "menu.hltv", "m-rivalsite": "browser.rivalSites", "m-claim": "menu.claim" };

/** "Basement Heroes › Team › Transfers": each step with where it goes (the last one is the page) */
export function crumbs(view: View, tab: string, items: MenuItem[], t: T, webPage: string, readyStep: number, anchor = "", whyOutcome?: "won" | "lost" | "tied"): { label: string; go?: string }[] {
  const c = view.career;
  const parent = menuParent(tab);
  const item = items.find((i) => i.id === (readyStep >= 0 ? "week" : parent));
  const out: { label: string; go?: string }[] = [{ label: c.clan.name, go: "week" }];
  if (item) out.push({ label: item.label, go: item.go ?? item.id });
  if (readyStep >= 0) {
    out.push({ label: t("menu.getReady") });
    // (named as the rail names it: a scrim's third step is Practice, not Plan & practice; F-16, UX-d P8)
    const step = READY[readyStep] === "practice" && nextReal(c)?.kind === "scrim" ? "practiceScrim" : READY[readyStep];
    out.push({ label: `${readyStep + 1}. ${t(`home.steps.${step}.name`)}` });
  } else if (parent === "week" && (tab === "result" || tab === "why")) {
    out.push({ label: t("menu.result"), go: tab === "why" ? "result" : undefined });
    if (tab === "why") out.push({ label: t(whyOutcome === "won" ? "menu.whyWon" : whyOutcome === "tied" ? "menu.whyTied" : "menu.why") });
  } else if (parent === "browser") {
    const k = WEB_NAMES[webPage] ?? "menu.ourSite";
    out.push({ label: k.startsWith("=") ? k.slice(1) : t(k) });
  } else if (tab === "tryouts") {
    out.push({ label: t("menu.recruit") });
  } else {
    const s = item?.subs?.find((x) => x.id === (anchor ? `${tab}#${anchor}` : tab)) ?? item?.subs?.find((x) => x.id === tab);
    if (s) out.push({ label: s.label });
  }
  // (the last crumb is where you are: no link)
  out[out.length - 1] = { label: out[out.length - 1].label };
  return out;
}

// ---- Get ready's flow ---------------------------------------------------------------------

const FLOW = "ls.career.ready";
const SEEN = "ls.career.ready.seen";
const ss = {
  get: (k: string) => {
    try {
      return sessionStorage.getItem(k);
    } catch {
      return null;
    }
  },
  set: (k: string, v: string | null) => {
    try {
      if (v === null) sessionStorage.removeItem(k);
      else sessionStorage.setItem(k, v);
    } catch {
      /* private window */
    }
  },
};
/** Get ready begins (Home's button, League's, the guide): Team shows the steps too while it runs */
export function startReady() {
  ss.set(FLOW, "1");
  ss.set(SEEN, "[]");
}
/** Get ready ends: you went somewhere else from the menu */
export function endReady() {
  ss.set(FLOW, null);
}
export const inReady = () => ss.get(FLOW) === "1";
/** the steps you've opened in this Get ready (ticked; the others aren't) */
export function readySeen(): Tab[] {
  try {
    return JSON.parse(ss.get(SEEN) ?? "[]") as Tab[];
  } catch {
    return [];
  }
}
export function markReady(tab: Tab) {
  const s = readySeen();
  if (!s.includes(tab)) ss.set(SEEN, JSON.stringify([...s, tab]));
}
