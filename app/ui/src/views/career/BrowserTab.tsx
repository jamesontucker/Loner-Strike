// The Browser (careerux): the 2004 web around your clan in one Internet Explorer window, as the v6
// mockups drew it. Your clan site, the league forums, fragwire.net, HLTV, rival sites and the
// league admins' claim page all open inside it. Every link on those pages stays in the window
// (Back and Forward work, the address bar follows). Things the app does elsewhere (a match result,
// tryouts, the Locker room, the site customizer, a cup) open as a sheet over the window, so you
// never leave the Browser by clicking a link.
import { useState, type ReactNode } from "react";
import { create } from "zustand";
import { useT } from "../../i18n";
import { Sheet } from "../../ui";
import type { Tab } from "./parts";
import type { TabProps } from "./tabProps";
import ClanSite from "./more/ClanSite";
import Forum from "./more/Forum";
import Thread from "./more/Thread";
import RivalSite, { defaultRival } from "./more/RivalSite";
import { clanName } from "./weekKit";
import Hltv from "./more/Hltv";
import Claim from "./more/Claim";
import { slugOf } from "./more/siteKit";
import { moreArg } from "./more/pages";
import { divName } from "./league/names";
import "./browser.css";

/** the pages that live inside the Browser (m-news: fragwire.net, Forum's news half) */
export const BROWSER_PAGES = ["m-site", "m-forum", "m-news", "m-thread", "m-rivalsite", "m-hltv", "m-claim"] as const;
type Page = (typeof BROWSER_PAGES)[number];
type Entry = { page: Page; arg: string };

const ARG = "ls.career.more.arg";
const setArg = (a: string) => {
  try {
    localStorage.setItem(ARG, a);
  } catch {
    /* private window */
  }
};

/** the window's history, kept while you move around the career (one Browser per app session) */
const useHistory = create<{ list: Entry[]; at: number; push: (e: Entry) => void; move: (d: number) => void }>((set) => ({
  list: [{ page: "m-site", arg: "home" }],
  at: 0,
  push: (e) => set((s) => (same(s.list[s.at], e) ? s : { list: [...s.list.slice(0, s.at + 1), e], at: s.at + 1 })),
  move: (d) => set((s) => ({ at: Math.max(0, Math.min(s.list.length - 1, s.at + d)) })),
}));
const same = (a: Entry | undefined, b: Entry) => !!a && a.page === b.page && a.arg === b.arg;

/** A page of the web asked for from anywhere in the career (the menu, a link on another page):
 *  it goes on top of the window's history, and the Browser shows it. */
export function pushBrowser(page: string, arg: string) {
  const p = page as Page;
  useHistory.getState().push({ page: p, arg: arg || (p === "m-site" ? "home" : "") });
}

/** the page the Browser's window shows now (the career's menu lights it) */
export const useBrowserPage = () => useHistory((s) => s.list[s.at]?.page ?? "m-site");

/** each page of the window and its heading's words (browser.pages.*) */
const WEB_TITLE: Record<string, string> = { "m-site": "site", "m-forum": "forum", "m-thread": "forum", "m-news": "news", "m-hltv": "hltv", "m-rivalsite": "rivalsite", "m-claim": "claim" };

export default function BrowserTab({ view, setView, openTab, renderPage }: TabProps & { renderPage: (t: Tab, openTab: (t: Tab) => void) => ReactNode }) {
  const { t } = useT("career");
  const h = useHistory();
  const e = h.list[h.at] ?? { page: "m-site", arg: "home" };
  // (the pages read their argument the way they always have)
  setArg(e.arg);
  const [sheet, setSheet] = useState<Tab | null>(null);
  const c = view.career;
  const slug = slugOf(c.clan.name);
  const league = slugOf(c.league?.name || "dialtone league");
  const division = divName(t, c, c.league?.division);
  const rivalId = e.page === "m-rivalsite" ? defaultRival(view) : "";
  const go = (to: Entry) => h.push(to);
  const next = c.nights.find((n) => n.state === "next");
  // (a cheating claim's forum thread: its "Send a demo to the admins")
  const claimThread = e.page === "m-thread" && e.arg.startsWith("claim");
  // every link on a web page comes through here: web pages stay in the window, the rest is a sheet
  const inWindow = (to: Tab) => {
    const arg = moreArg();
    if (to === "m-site") return go({ page: "m-site", arg: arg || "home" });
    if ((BROWSER_PAGES as readonly string[]).includes(to)) return go({ page: to as Page, arg });
    setSheet(to);
  };
  const p: TabProps = { view, setView, openTab: inWindow };
  const site = (sub: string) => `http://www.${slug}.cjb.net/${({ home: "index", forums: "forums", roster: "roster", matches: "matches", demos: "demos", sponsors: "sponsors", join: "join" } as Record<string, string>)[sub] ?? "index"}.php`;
  const where: Record<Page, { title: string; url: string }> = {
    "m-site": { title: t("browser.titleSite", { name: c.clan.name, tag: c.clan.tag, page: t(`moreSite.nav.${e.arg || "home"}`) }), url: site(e.arg || "home") },
    "m-forum": { title: t("moreSite.ieForum", { division }), url: `http://forums.${league}.net/forumdisplay.php?f=3` },
    "m-news": { title: t("browser.titleNews"), url: "http://www.fragwire.net/" },
    "m-thread": { title: t("moreSite.ieForum", { division }), url: `http://forums.${league}.net/showthread.php?t=${(e.arg.replace(/\D/g, "") || "12").slice(0, 5)}` },
    "m-rivalsite": { title: t("browser.titleRival", { name: clanName(c, rivalId) }), url: `http://${slugOf(clanName(c, rivalId))}.clan.lonernet.org/` },
    "m-hltv": { title: t("browser.titleHltv"), url: "http://www.fragwire.net/hltv/" },
    "m-claim": { title: t("browser.titleClaim"), url: `http://admin.${league}.net/claims.php` },
  };
  const w = where[e.page];
  const links: { label: string; to: Entry }[] = [
    { label: t("browser.linkHome", { tag: c.clan.tag }), to: { page: "m-site", arg: "home" } },
    { label: t("moreSite.ieForum", { division }), to: { page: "m-forum", arg: "" } },
    ...(view.more?.world.features.find((f) => f.id === "news")?.on ? [{ label: "fragwire.net", to: { page: "m-news" as Page, arg: "" } }] : []),
    ...(view.more?.world.features.find((f) => f.id === "hltv")?.on ? [{ label: "HLTV", to: { page: "m-hltv" as Page, arg: "" } }] : []),
    ...((view.more?.site.rivalSites?.length ?? 0) > 0 ? [{ label: t("browser.rivalSites"), to: { page: "m-rivalsite" as Page, arg: "" } }] : []),
  ];
  return (
    <div className="ls-browser-page">
      <header className="ls-browser-head">
        <div>
          {/* (CAREER-IA M5: the heading names the site you're on, the window stays the 2004 one) */}
          <h2>{t(`browser.pages.${WEB_TITLE[e.page] ?? "site"}.title`)}</h2>
          <p className="wk-dim">{t(`browser.pages.${WEB_TITLE[e.page] ?? "site"}.lead`)}</p>
        </div>
        {/* (the app's own buttons for what's on this page sit here, outside the 2004 window) */}
        <div className="ls-browser-acts">
          {e.page === "m-site" && <button type="button" className="btn" onClick={() => setSheet("m-custom")}>{t("moreSite.customize")}</button>}
          {e.page === "m-hltv" && next && <button type="button" className="btn" onClick={() => openTab("night")}>{t("week2.getReady")}</button>}
          {(e.page === "m-claim" || claimThread) && <button type="button" className="btn" onClick={() => setSheet("m-claim")}>{t("browser.claimApp")}</button>}
        </div>
      </header>
      <div className="ls-browser" data-page={e.page}>
        <div className="ie-title">
          <span>{w.title} - Microsoft Internet Explorer</span>
          <i aria-hidden="true">_ ▢ ×</i>
        </div>
        <div className="ie-tools">
          <button type="button" disabled={h.at === 0} onClick={() => h.move(-1)}>◀ {t("browser.back")}</button>
          <button type="button" disabled={h.at >= h.list.length - 1} onClick={() => h.move(1)} aria-label={t("browser.forward")}>▶</button>
          <button type="button" onClick={() => setView({ ...view })} aria-label={t("browser.refresh")}>⟳</button>
          <button type="button" onClick={() => go({ page: "m-site", arg: "home" })}>⌂ {t("browser.home")}</button>
        </div>
        <div className="ie-addr">
          <span className="lbl">{t("browser.address")}</span>
          <span className="url" aria-label={t("browser.address")}>{w.url}</span>
          <span className="lbl">Go</span>
        </div>
        <div className="ie-links">
          <b>{t("browser.links")}</b>
          {links.map((l) => (
            <button key={l.label} type="button" aria-current={e.page === l.to.page || (l.to.page === "m-forum" && e.page === "m-thread") ? "page" : undefined} onClick={() => go(l.to)}>{l.label}</button>
          ))}
        </div>
        <div className="ie-view" key={`${h.at}:${e.page}:${e.arg}`}>
          {e.page === "m-site" && <ClanSite {...p} siteNav={(sub: string) => (sub === "forums" ? go({ page: "m-forum", arg: "" }) : go({ page: "m-site", arg: sub }))} />}
          {(e.page === "m-forum" || e.page === "m-news") && (
            <div data-only={e.page === "m-news" ? "news" : "forum"}>
              {e.page === "m-news" && (
                <>
                  <div className="web-mast"><b>frag<i>wire</i>.net</b><span>{t("browser.fwTag")}</span></div>
                  <div className="web-ad" aria-hidden="true">{t("browser.fwAd")}</div>
                </>
              )}
              <Forum {...p} />
            </div>
          )}
          {e.page === "m-thread" && (
            <>
              {claimThread && (
                <div className="ie-forumbar">
                  <span>{t("browser.claimThread")}</span>
                  <button type="button" className="ie-forumbtn" onClick={() => setSheet("m-claim")}>{t("browser.sendDemo")}</button>
                </div>
              )}
              <Thread {...p} />
            </>
          )}
          {e.page === "m-rivalsite" && <RivalSite {...p} />}
          {e.page === "m-hltv" && (
            <>
              <div className="web-mast hltv"><b>frag<i>wire</i>.net</b><span>HLTV · live viewers · match pages</span></div>
              <Hltv {...p} />
            </>
          )}
          {e.page === "m-claim" && (
            <>
              <div className="web-mast admin"><b>{t("browser.adminTitle")}</b><span>{t("browser.adminTag")}</span></div>
              <Claim {...p} />
            </>
          )}
        </div>
        <div className="ie-status">
          <span>{t("browser.done")}</span>
          <span>{t("browser.internet")}</span>
        </div>
      </div>
      {sheet && (
        <Sheet label={t("tabs.browser")} onClose={() => setSheet(null)} className="sheet ls-browser-sheet">
          <div className="ls-browser-sheet-head">
            <button type="button" className="btn small" onClick={() => setSheet(null)}>‹ {t("browser.backToBrowser")}</button>
          </div>
          {renderPage(sheet, (to) => (to === sheet ? undefined : (BROWSER_PAGES as readonly string[]).includes(to) || to === "m-site" ? (setSheet(null), inWindow(to)) : setSheet(to)))}
        </Sheet>
      )}
    </div>
  );
}

