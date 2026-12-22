// Your own game's page (the UX audit's M6, mockup b): the first row of Host's server list, with
// the same section bar as a server's page and what applies to your game. Its Players section
// holds Moderation, Admins, Stats and Welcome page, which were four rows of their own under Host
// before; their page ids ("moderation", "stats", "admins", "welcome") are unchanged, so links,
// the macOS Go menu, Jump to and a saved place all open them here. Its Game and Library sections
// link to the Play and Library pages your game already uses instead of copying them.

import { useEffect, useState, type ReactNode } from "react";
import { crossGo } from "../hubs";
import { tr, useT } from "../i18n";
import { modeName } from "../gameText";
import { useNav, type Section } from "../store";
import { SectionBar, type BarSection } from "../SectionBar";
import type { Online } from "../types";
import { PageBoundary, useConfirm } from "../ui";
import { LeftOutNotice } from "./LeftOut";
import { DocsLink } from "./DocsLink";

/** The pages that open as your game's page: its own, and the four people pages in its Players section. */
export const YOUR_GAME_PAGES = ["yourgame", "moderation", "admins", "stats", "welcome"] as const;
export const isYourGamePage = (s: string) => (YOUR_GAME_PAGES as readonly string[]).includes(s);

type View = "overview" | "game" | "players" | "library";
type Sec = "overview" | "game" | "players" | "library";
type YgTab = View | "moderation" | "admins" | "stats" | "welcome";
const PEOPLE: YgTab[] = ["players", "moderation", "admins", "stats", "welcome"];

// what the page shows when it's opened as "yourgame" (kept for this run of the app, so Back to
// Your game from a page its Game section opened comes back to that section)
let lastView: View = "overview";
let lastPeople: YgTab = "players";

/** Links to the Play pages (the Game section) and Library pages (the Library section). */
const GAME_LINKS: Section[] = ["play", "bots", "match", "fun", "addons", "extras", "friends"];
const LIBRARY_LINKS: Section[] = ["maps", "mods", "skins", "sounds", "more"];

/** "3 people + 6 bots": people and bots counted apart, so no line mixes them into one number */
export function whoOn(humans: number, bots: number): string {
  const people = tr("nav:who.people", { count: humans });
  return bots > 0 ? tr("nav:who.both", { people, bots: tr("nav:who.bots", { count: bots }) }) : people;
}

export function YourGame({ section, online, gameName, reports, modsOutdated, players, children }: {
  section: Section;
  online: Online | null;
  /** "Counter-Strike 1.6" (null: no game set up) */
  gameName: string | null;
  reports: number;
  modsOutdated: number;
  /** the Players tab's page (who's on), when your game is hosting */
  players: ReactNode;
  /** the page of a people tab (Moderation, Admins, Stats, Welcome page) */
  children?: ReactNode;
}) {
  const { t } = useT("nav");
  const ask = useConfirm();
  const focus = useNav((s) => s.focus);
  const [view, setViewRaw] = useState<View>(lastView);
  const setView = (v: View) => {
    lastView = v;
    if (v === "players") lastPeople = "players";
    setViewRaw(v);
  };
  // "tab:<view>" (openPage("yourgame:game"), or a link)
  useEffect(() => {
    if (!focus?.startsWith("tab:") || section !== "yourgame") return;
    const v = focus.slice(4);
    useNav.getState().clearFocus();
    if (v === "overview" || v === "game" || v === "players" || v === "library") setView(v);
  }, [focus, section]);
  const tab: YgTab = section === "yourgame" ? view : (section as YgTab);
  if (section !== "yourgame") lastPeople = tab;
  const sec: Sec = PEOPLE.includes(tab) ? "players" : (tab as Sec);

  const go = (to: YgTab) => {
    // (a people tab is a page of its own, with its own entry in Back, as before)
    if (to === "moderation" || to === "admins" || to === "stats" || to === "welcome") {
      if (to !== section) useNav.getState().go(to);
      return;
    }
    if (section !== "yourgame") {
      lastView = to as View;
      useNav.getState().go("yourgame", `tab:${to}`);
      return;
    }
    setView(to as View);
  };
  const link = (to: Section) => () => void crossGo(to, ask, { key: "yourgame", label: t("where.yourGame") });

  const bar: BarSection[] = [
    { id: "overview", label: tr("servers:sections.overview"), why: tr("servers:sections.why.overview"), tabs: [{ id: "overview", label: tr("servers:tabs.overview") }] },
    { id: "game", label: tr("servers:sections.game"), why: t("yourGamePage.gameWhy"), links: true, tabs: [{ id: "game", label: tr("servers:sections.game") }] },
    {
      id: "players",
      label: tr("servers:sections.players"),
      why: tr("servers:sections.why.players"),
      tabs: [
        { id: "players", label: tr("servers:tabs.players") },
        { id: "moderation", label: tr("servers:tabs.moderation"), attn: reports > 0 ? { n: reports, why: tr("servers:sections.attn.reports", { count: reports }) } : undefined },
        { id: "admins", label: tr("servers:tabs.admins") },
        { id: "stats", label: tr("servers:tabs.stats") },
        { id: "welcome", label: tr("servers:tabs.welcomePage") },
      ],
    },
    { id: "library", label: tr("servers:sections.library"), why: t("yourGamePage.libraryWhy"), links: true, tabs: [{ id: "library", label: tr("servers:sections.library"), attn: modsOutdated > 0 ? { n: modsOutdated, why: t("attention.mods", { n: modsOutdated }) } : undefined }] },
  ];
  const onSection = (id: string) => (id === "players" ? go(lastPeople) : go(id as View));

  const st = online?.state;
  const mode = st ? online!.modes.find((m) => m.id === st.mode) : undefined;
  const stateLine = st
    ? t("yourGamePage.hosting", { map: st.map, mode: mode ? modeName(mode) : st.mode, who: whoOn(st.humans, st.bots), max: st.maxplayers })
    : t("yourGamePage.notHosting");

  const linkRows = (ids: Section[]) => (
    <ul className="yg-links">
      {ids.map((id) => (
        <li key={id}>
          <button type="button" className="yg-link" onClick={link(id)}>
            <b>{id === "play" ? t("page.quickPlay") : t(`section.${id}`)}</b>
            <span className="muted">{t(`desc.${id}`)}</span>
            {id === "mods" && modsOutdated > 0 && <span className="attn" title={t("attention.mods", { n: modsOutdated })}>{modsOutdated}</span>}
            <span className="yg-go" aria-hidden="true">→</span>
          </button>
        </li>
      ))}
    </ul>
  );

  return (
    <div className="stack your-game">
      <div className="server-top">
        <div className="row between">
          <div>
            <h2 className="server-title">{t("where.yourGame")}</h2>
            <p className="muted">
              {gameName && <span style={{ whiteSpace: "nowrap" }}>{gameName} · </span>}
              <span style={{ whiteSpace: "nowrap" }}>
                <span className={`side-dot ${st ? "on" : ""}`} aria-hidden="true" /> {stateLine}
              </span>
            </p>
          </div>
          <div className="row">
            {st ? (
              <button type="button" className="btn" onClick={link("play")}>{t("yourGamePage.openPlay")}</button>
            ) : (
              <button type="button" className="btn primary" onClick={link("play")}>{t("yourGamePage.startGame")}</button>
            )}
            <DocsLink to="your-game-page" what={t("where.yourGame")} small={false} />
          </div>
        </div>
        <SectionBar label={t("yourGamePage.sections")} sections={bar} section={sec} tab={tab} onSection={onSection} onTab={(id) => go(id as YgTab)} />
      </div>

      {/* E5: what the game left out on the last map, and what to do about it */}
      {tab === "overview" && <LeftOutNotice />}
      {tab === "overview" && (
        <div className="yg-cards">
          <div className="panel yg-card">
            <h3>{st ? t("yourGamePage.hostingTitle") : t("yourGamePage.notHostingTitle")}</h3>
            <p className="muted">{st ? stateLine : t("yourGamePage.notHostingNote")}</p>
            <div className="row">
              {st ? (
                <button type="button" className="btn small" onClick={() => go("players")}>{t("yourGamePage.whosOn", { count: st.humans })}</button>
              ) : (
                <button type="button" className="btn small primary" onClick={link("play")}>{t("yourGamePage.startGame")}</button>
              )}
            </div>
          </div>
          <div className="panel yg-card">
            <h3>{tr("servers:sections.needsLook")}</h3>
            {reports > 0 || modsOutdated > 0 ? (
              <>
                <p className="muted">{[reports > 0 && tr("servers:sections.attn.reports", { count: reports }), modsOutdated > 0 && t("attention.mods", { n: modsOutdated })].filter(Boolean).join(" · ")}</p>
                <div className="row">
                  {reports > 0 && <button type="button" className="link" onClick={() => go("moderation")}>{tr("servers:tabs.moderation")} →</button>}
                  {modsOutdated > 0 && <button type="button" className="link" onClick={link("mods")}>{tr("servers:tabs.mods")} →</button>}
                </div>
              </>
            ) : (
              <p className="muted">{t("yourGamePage.allGood")}</p>
            )}
          </div>
          <div className="panel yg-card">
            <h3>{tr("servers:tabs.whoCanJoin")}</h3>
            <p className="muted">{t("yourGamePage.whoCanJoin")}</p>
            <div className="row">
              <button type="button" className="link" onClick={link("friends")}>{t("section.friends")} →</button>
            </div>
          </div>
          <div className="panel yg-card">
            <h3>{t("yourGamePage.peopleTitle")}</h3>
            <p className="muted">{t("yourGamePage.peopleNote")}</p>
            <div className="row">
              <button type="button" className="link" onClick={() => go("moderation")}>{tr("servers:tabs.moderation")} →</button>
              <button type="button" className="link" onClick={() => go("admins")}>{tr("servers:tabs.admins")} →</button>
            </div>
          </div>
        </div>
      )}
      {tab === "game" && (
        <section aria-label={tr("servers:sections.game")}>
          <p className="muted yg-lead">{t("yourGamePage.gameLead")}</p>
          {linkRows(GAME_LINKS)}
        </section>
      )}
      {tab === "library" && (
        <section aria-label={tr("servers:sections.library")}>
          <p className="muted yg-lead">{t("yourGamePage.libraryLead")}</p>
          {linkRows(LIBRARY_LINKS)}
        </section>
      )}
      {tab === "players" &&
        (players ?? (
          <div className="waiting">
            <h2>{tr("servers:tabs.players")}</h2>
            <p className="muted">{t("yourGamePage.playersIdle")}</p>
            <button type="button" className="btn primary" onClick={link("play")}>{t("yourGamePage.startGame")}</button>
          </div>
        ))}
      {/* (a tab that fails leaves the bar, so the other tabs are still a click away) */}
      {section !== "yourgame" && <PageBoundary key={section}>{children}</PageBoundary>}
    </div>
  );
}
