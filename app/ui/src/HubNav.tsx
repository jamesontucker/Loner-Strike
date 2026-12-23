// 2.0's sidebar (hubs.ts): Jump to, the six hubs (the one you're in unfolded), and the global
// Jump to palette (⌘K / Ctrl+K). The same list is the phone's More sheet.

import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { create } from "zustand";
import { ON_THIS_COMPUTER } from "./api";
import { setJumpServers, useSettingHits } from "./jumpSettings";
import { ALL_PAGES, hubOf, HUBS, hubTarget, jumpKey, openPage, openSettingsPart, pageOf, pageWords, SETTINGS_PAGE, settingsPartWords, settingsParts, useCurrentPage, type HubDef, type HubId, type PageDef } from "./hubs";
import { tr, useT } from "./i18n";
import { Icon } from "./icons";
import { useServers } from "./queries";
import { sectionLabel, sectionOf, TABS } from "./serverSections";
import { useNav } from "./store";
import { afterSheetBack, Sheet, useConfirm } from "./ui";
import { CountBadge, useCommunityUpdateNotice, useCommunityUpdates } from "./views/tools/community/chip";
import { careersFromInside, useCareerMenu } from "./views/career/careerMenu";
import { CAREER_GUIDE_URL } from "./views/DocsLink";

export type HubStatus = Partial<Record<HubId, { hint?: string; pill?: ReactNode; dot?: "on" | "warn" }>>;

const caret = (open: boolean, size = 14) => (
  <svg className="fold-caret" aria-hidden="true" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
    <path d={open ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6"} />
  </svg>
);

/** The hubs. `servers`: the Host hub's list of servers (App's ServersNav), in place of its All
 *  servers page; `pagePill`/`greyed`: a page's count and whether it waits for a game. */
export function HubNav({ status, servers, pagePill, greyed, onGo, sheet }: { status: HubStatus; servers: ReactNode; pagePill: (key: string) => ReactNode; greyed: (p: PageDef) => boolean; onGo: (key: string) => void; sheet?: boolean }) {
  const { t } = useT("nav");
  const here = useCurrentPage();
  const hereHub = hubOf(here);
  // the hub you're in can be folded by clicking it (it unfolds again when you move)
  const [folded, setFolded] = useState(false);
  useEffect(() => setFolded(false), [here]);
  return (
    <div className={sheet ? "hubs hubs-sheet" : "hubs"}>
      <JumpButton />
      {HUBS.map((h, i) => (
        <Hub key={h.id} hub={h} n={i + 1} here={hereHub === h.id} open={hereHub === h.id && !folded} current={here} status={status[h.id]} servers={servers} pagePill={pagePill} greyed={greyed} sheet={sheet}
          onHead={() => {
            if (hereHub === h.id && h.pages.length > 1) setFolded(!folded);
            // (Career while you're in a career: the careers list; the phone's sheet closes)
            else if (h.id === "career" && hereHub === "career" && careersFromInside()) {
              if (sheet) onGo("career");
            } else onGo(hubTarget(h.id, { go: true }));
          }}
          onGo={onGo}
        />
      ))}
      {/* (the sidebar keeps Settings pinned below; the sheet lists it last) */}
      {sheet && (
        <>
          <div className="nav-group">{t("group.app")}</div>
          <button className="nav-item" aria-current={here === "settings" ? "page" : undefined} onClick={() => onGo("settings")}>
            <Icon name="settings" />
            {t("section.settings")}
            {pagePill("settings")}
          </button>
        </>
      )}
    </div>
  );
}

function Hub({ hub, n, here, open, current, status, servers, pagePill, greyed, onHead, onGo, sheet }: { hub: HubDef; n: number; here: boolean; open: boolean; current: string; status?: HubStatus[HubId]; servers: ReactNode; pagePill: (key: string) => ReactNode; greyed: (p: PageDef) => boolean; onHead: () => void; onGo: (key: string) => void; sheet?: boolean }) {
  const { t } = useT("nav");
  const single = hub.pages.length === 1;
  const label = hub.label();
  const id = `hub-${hub.id}${sheet ? "-sheet" : ""}`;
  // the community's update count lives with its hub (told once a session)
  const pill = hub.id === "community" ? <CommunityPill /> : status?.pill;
  return (
    <div className={`hub${here ? " here" : ""}${open ? " open" : ""}`} data-hub={hub.id}>
      <button
        className="hub-head"
        aria-expanded={single ? undefined : open}
        aria-controls={single || !open ? undefined : id}
        aria-current={single && here ? "page" : undefined}
        aria-describedby={!open && !single ? `${id}-opens` : undefined}
        title={`${label} (${jumpKey().replace("K", String(n))})`}
        onClick={onHead}
      >
        <Icon name={hub.icon} />
        <span className="hub-text">
          <span className="hub-name">{label}</span>
          {status?.hint && (!open || single) && <small className="hub-hint">{status.hint}</small>}
        </span>
        {status?.dot && <span className={`side-dot ${status.dot}`} aria-hidden="true" />}
        {pill}
        {!single && caret(open)}
      </button>
      {hub.id === "career" && here && <CareerMenu picked={sheet ? () => onGo("career") : undefined} />}
      {open && !single && (
        <ScrollingPages id={id} label={label} current={current}>
          <HubPages hub={hub} current={current} servers={servers} pagePill={pagePill} greyed={greyed} onGo={onGo} sheet={sheet} />
        </ScrollingPages>
      )}
      {/* (for screen readers: what the folded row opens) */}
      {!open && !single && <span className="sr-only" id={`${id}-opens`}>{t("hub.opens", { page: pageOf(hubTarget(hub.id).split("@")[0])?.label() ?? "" })}</span>}
    </div>
  );
}

/** The open hub's pages. The sidebar scrolls as one column (r5 V-004: they had a scroll box of
 *  their own, about five rows on a short window), and the page you're on scrolls into view in it. */
function ScrollingPages({ id, label, current, children }: { id: string; label: string; current: string; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const on = ref.current?.querySelector<HTMLElement>('[aria-current="page"]');
    const nav = ref.current?.closest<HTMLElement>(".sidebar .nav");
    if (!on || !nav || nav.scrollHeight <= nav.clientHeight) return;
    const a = on.getBoundingClientRect(), b = nav.getBoundingClientRect();
    // (with room, the hub's own head and first pages stay in view above it)
    if (a.top < b.top || a.bottom > b.bottom) nav.scrollTop += a.top - b.top - nav.clientHeight / 3;
  }, [current]);
  return (
    <div ref={ref} className="hub-pages" id={id} role="group" aria-label={label}>
      {children}
    </div>
  );
}

function HubPages({ hub, current, servers, pagePill, greyed, onGo, sheet }: { hub: HubDef; current: string; servers: ReactNode; pagePill: (key: string) => ReactNode; greyed: (p: PageDef) => boolean; onGo: (key: string) => void; sheet?: boolean }) {
  const { t } = useT("nav");
  const hereGroup = hub.pages.find((p) => p.key === current)?.group ?? "";
  // Create: only the current group stays open, plus one you open to look in
  const [peek, setPeek] = useState<string | null>(null);
  useEffect(() => setPeek(null), [current]);
  const item = (p: PageDef) => {
    if (p.key === "servers") return <div key="servers">{servers}</div>;
    // (your game's page and its tabs: the "Your game" row in that list)
    if (p.inYourGame || p.tab) return null;
    const grey = greyed(p);
    return (
      <button key={p.key} className={`nav-item hub-page${grey ? " needs-game" : ""}`} aria-current={current === p.key ? "page" : undefined} title={grey ? `${p.desc()} · ${t("needsHostedGame")}` : p.desc()} onClick={() => onGo(p.key)}>
        <Icon name={p.icon} size={16} />
        <span className="hub-page-name">{p.label()}</span>
        {sheet && grey && <small className="nav-sub">{t("needsGame")}</small>}
        {pagePill(p.key)}
      </button>
    );
  };
  return (
    <>
      {hub.pages.filter((p) => !p.group).map(item)}
      {hub.groups.map((g) => {
        const pages = hub.pages.filter((p) => p.group === g.id);
        if (!pages.length) return null;
        const open = !hub.foldGroups || g.id === hereGroup || g.id === peek;
        return (
          <div key={g.id} role="group" aria-label={g.label()}>
            {hub.foldGroups ? (
              <button type="button" className="nav-subgroup hub-group-fold" aria-expanded={open} onClick={() => setPeek(open && g.id !== hereGroup ? null : g.id)}>
                <span>{open ? g.label() : t("hub.groupCount", { group: g.label(), n: pages.length })}</span>
                {caret(open, 11)}
              </button>
            ) : (
              <div className="nav-subgroup">{g.label()}</div>
            )}
            {open && pages.map(item)}
          </div>
        );
      })}
    </>
  );
}

/** Inside a career: the clan's pages (careerux), one menu instead of tabs, pills and top-bar
 *  buttons. The item you're in unfolds its pages, like a hub. */
function CareerMenu({ picked }: { /** (the phone's More sheet: closes after a pick) */ picked?: () => void }) {
  const { t } = useT("career");
  const m = useCareerMenu();
  if (!m.inside) return null;
  return (
    <nav
      className="career-menu"
      aria-label={t("menu.label")}
      onKeyDown={(e) => {
        // (Up and Down move through the menu's items and pages, like a list)
        if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
        const all = [...e.currentTarget.querySelectorAll<HTMLElement>("button, a[href]")];
        const i = all.indexOf(document.activeElement as HTMLElement);
        if (i < 0) return;
        e.preventDefault();
        all[(i + (e.key === "ArrowDown" ? 1 : -1) + all.length) % all.length]?.focus();
      }}
    >
      {/* the way back to the careers list (Continue, New career, Import): a row of its own */}
      <button type="button" className="nav-item hub-page career-menu-all" onClick={() => (m.switchCareer(), picked?.())}>
        <Icon name="back" size={16} />
        <span className="hub-page-name">{t("menu.allCareers")}</span>
      </button>
      {/* (the clan's name and tag: its Home, like the trail's) */}
      <button type="button" className="career-menu-who" onClick={() => (m.go("week"), picked?.())}>
        <span className="career-menu-tag" style={{ background: m.clan?.colors?.[0], color: m.clan?.colors?.[2], borderColor: m.clan?.colors?.[1] }}>{m.clan?.tag}</span>
        <span className="career-menu-name">
          <b>{m.clan?.name}</b>
        </span>
      </button>
      {(m.line || m.fund) && (
        <div className="career-menu-line">
          {m.line}
          {m.fund && (
            <button type="button" className="career-menu-fund" onClick={m.openFund} title={t("header.fundInfo")}>
              {t("header.fund")} <b>{m.fund}</b>
            </button>
          )}
        </div>
      )}
      {m.items.map((it) => {
        const on = m.parent === it.id;
        return (
          <div key={it.id} className={it.divider ? "career-menu-sep" : undefined}>
            <button type="button" className="nav-item hub-page career-menu-item" aria-current={m.current === it.id ? "page" : undefined} data-open={on || undefined} onClick={() => (m.go(it.go ?? it.id), picked?.())}>
              <Icon name={it.icon} size={16} />
              <span className="hub-page-name">{it.label}</span>
              {!!it.count && <span className="count">{it.count}</span>}
            </button>
            {on && !!it.subs?.length && (
              <div className="career-menu-subs" role="group" aria-label={it.label}>
                {it.subs.map((s) => (
                  <button key={s.id} type="button" className="career-menu-sub" aria-current={m.current === s.id ? "page" : undefined} onClick={() => (m.go(s.id), picked?.())}>
                    {s.label}
                    {!!s.count && <span className="count">{s.count}</span>}
                  </button>
                ))}
              </div>
            )}
          </div>
        );
      })}
      {/* the full Career guide on the docs site, under Help: opens in the browser */}
      <a className="nav-item hub-page career-menu-item career-menu-guide" href={CAREER_GUIDE_URL} target="_blank" rel="noreferrer" title={tr("misc:docs.howToPlayTitle")} onClick={() => picked?.()}>
        <Icon name="library" size={16} />
        <span className="hub-page-name">{tr("misc:docs.howToPlay")}</span>
        <svg className="career-menu-out" aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
          <path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" />
        </svg>
      </a>
    </nav>
  );
}

function CommunityPill() {
  const { t } = useT("nav");
  const updates = useCommunityUpdates();
  useCommunityUpdateNotice(updates);
  return <CountBadge n={updates} title={t("tools.communityUpdatesReady", { count: updates })} />;
}

// ---- Jump to ------------------------------------------------------------------------------

export const useJump = create<{ open: boolean; set: (v: boolean) => void }>((set) => ({ open: false, set: (open) => set({ open }) }));

function JumpButton() {
  const { t } = useT("nav");
  return (
    <button type="button" className="jump-btn" aria-haspopup="dialog" aria-keyshortcuts={jumpKey() === "⌘K" ? "Meta+K" : "Control+K"} onClick={() => useJump.getState().set(true)}>
      <Icon name="search" size={15} />
      <span>{t("jump.button")}</span>
      {/* (a phone has no keys for it) */}
      {ON_THIS_COMPUTER && <kbd>{jumpKey()}</kbd>}
    </button>
  );
}

type JumpItem = { id: string; label: string; note: string; side: string; run: () => void };

/** Lowercase words of what's typed. */
const words = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean);

/** The pages (and servers) matching what's typed, best first: names that start with it, then
 *  names that have it, then the rest that match (a hub, a one-line description, other words). */
export function matchPages(q: string, o: { all?: boolean } = {}): PageDef[] {
  const w = words(q);
  const pages = [...ALL_PAGES, SETTINGS_PAGE];
  if (!w.length) return o.all ? pages : [];
  const ql = q.trim().toLowerCase();
  const score = (p: PageDef) => {
    const l = p.label().toLowerCase();
    return l.startsWith(ql) ? 0 : l.includes(ql) ? 1 : 2;
  };
  return pages.filter((p) => w.every((x) => pageWords(p).includes(x))).sort((a, b) => score(a) - score(b));
}
/** Only pages whose name has what's typed (the map editor's palette: its commands come first,
 *  and pages show only when a page's name is being typed). */
export function pagesNamed(q: string): PageDef[] {
  const ql = q.trim().toLowerCase();
  if (ql.length < 2) return [];
  const starts = (p: PageDef) => Number(!p.label().toLowerCase().startsWith(ql));
  return [...ALL_PAGES, SETTINGS_PAGE].filter((p) => p.label().toLowerCase().includes(ql)).sort((a, b) => starts(a) - starts(b));
}
/** A page's name in a list: your game's people pages say whose they are ("Moderation (your game)"),
 *  as a server's page has the same names. */
export const jumpLabel = (p: PageDef) => (p.inYourGame && p.key !== "yourgame" ? tr("nav:jump.ofYourGame", { page: p.label() }) : p.label());
/** "Create · Map editor" style note for a page in a list */
export const pageNote = (p: PageDef) => {
  const h = HUBS.find((x) => x.pages.includes(p));
  return h ? h.label() : tr("nav:group.app");
};

/** ⌘K anywhere but the map editor (which opens its own palette, with the pages under Go to). */
export function JumpPalette() {
  const { t } = useT("nav");
  const open = useJump((s) => s.open);
  if (!open) return null;
  return <JumpSheet onClose={() => useJump.getState().set(false)} label={t("jump.title")} />;
}

function JumpSheet({ onClose, label }: { onClose: () => void; label: string }) {
  const { t } = useT("nav");
  const ask = useConfirm();
  const [q, setQ] = useState("");
  const [at, setAt] = useState(0);
  const list = useRef<HTMLUListElement>(null);
  const servers = useServers().data?.servers ?? [];
  setJumpServers(servers);
  const here = useCurrentPage();
  // single settings by name (jumpSettings.ts): the game's, every row of Settings, Play and the server pages
  const hits = useSettingHits(q);
  const items: JumpItem[] = useMemo(() => {
    const go = (key: string) => () => void openPage(key, ask);
    const pages = matchPages(q, { all: true }).filter((p) => p.key !== here).map((p): JumpItem => ({ id: p.key, label: jumpLabel(p), note: p.desc(), side: pageNote(p), run: go(p.key) }));
    const w = words(q);
    // the open server's tabs ("Moderation · Players · Dust2 only"), by name, section or server
    const open = servers.find((s) => s.id === useNav.getState().server);
    const tabs: JumpItem[] = open && w.length
      ? TABS().filter((x) => w.every((y) => `${x.label} ${sectionLabel(sectionOf(x.id))} ${open.name}`.toLowerCase().includes(y))).slice(0, 8).map((x) => ({ id: `tab:${x.id}`, label: x.label, note: `${sectionLabel(sectionOf(x.id))} · ${open.name}`, side: t("jump.server"), run: go(`servers@${open.id}:${x.id}`) }))
      : [];
    const srv = servers.filter((s) => w.length > 0 && w.every((x) => `${s.name} ${tr("nav:hub.host")} server`.toLowerCase().includes(x))).slice(0, 6).map((s): JumpItem => ({ id: `srv:${s.id}`, label: s.name, note: s.shared ? t("servers.sharedWithYou") : t("jump.server"), side: t("hub.host"), run: go(`servers@${s.id}`) }));
    const acts: JumpItem[] = [];
    if (ON_THIS_COMPUTER) acts.push({ id: "act:new-server", label: t("servers.new"), note: t("jump.newServerNote"), side: t("hub.host"), run: () => void openPage("servers", ask).then((ok) => ok && useNav.getState().go("servers", "new")) });
    acts.push({ id: "act:updates", label: t("jump.updates"), note: t("jump.updatesNote"), side: t("group.app"), run: () => window.dispatchEvent(new CustomEvent("ls-menu", { detail: "updates" })) });
    const actsShown = w.length ? acts.filter((a) => w.every((x) => `${a.label} ${a.note}`.toLowerCase().includes(x))) : [];
    // Settings' parts (U-095: "text size", "backup", "phone"): with the pages, ranked by how well the
    // name matches (the same name, starts with it, has it), a part ahead of a page that matches as
    // well; a part found only by its other words comes after the pages
    const ql = q.trim().toLowerCase();
    const rank = (label: string) => { const l = label.toLowerCase(); return l === ql ? 0 : l.startsWith(ql) ? 1 : l.includes(ql) ? 2 : 3; };
    const parts = w.length ? settingsParts().filter((p) => w.every((x) => settingsPartWords(p).includes(x))) : [];
    const ranked = [
      ...parts.map((p, i) => ({ r: rank(p.label()) < 3 ? rank(p.label()) : 4, part: 0, i, it: { id: `set:${p.id}`, label: p.label(), note: tr("nav:section.settings"), side: t("group.app"), run: () => void openSettingsPart(p.id, ask) } as JumpItem })),
      ...pages.map((it, i) => ({ r: w.length ? rank(it.label) : 0, part: 1, i, it })),
      // (a setting whose name matches comes with the pages that match as well, after them)
      ...hits.map((h, i) => ({ r: h.rank === 2 ? 4 : h.rank + 1, part: 2, i, it: { id: h.id, label: h.label, note: h.note, side: h.side, run: () => h.go(ask) } as JumpItem })),
    ].sort((a, b) => a.r - b.r || a.part - b.part || a.i - b.i);
    return [...ranked.map((x) => x.it), ...tabs, ...srv, ...actsShown];
  }, [q, servers, here, ask, t, hits]);
  useEffect(() => setAt(0), [q]);
  useEffect(() => {
    list.current?.querySelector<HTMLElement>(`[data-i="${at}"]`)?.scrollIntoView({ block: "nearest" });
  }, [at]);
  const run = (it: JumpItem | undefined) => {
    if (!it) return;
    onClose();
    // (once the sheet has taken its history entry off, so the new page's entry stays)
    void afterSheetBack().then(it.run);
  };
  return (
    <Sheet label={label} onClose={onClose} className="sheet ed-palette jump-palette">
      <input
        className="ed-palette-input"
        autoFocus
        type="search"
        placeholder={t("jump.placeholder")}
        value={q}
        aria-label={label}
        role="combobox"
        aria-expanded="true"
        aria-autocomplete="list"
        aria-controls="jump-list"
        aria-activedescendant={items[at] ? `jump-${at}` : undefined}
        onChange={(e) => setQ(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "ArrowDown") {
            e.preventDefault();
            setAt((i) => Math.min(items.length - 1, i + 1));
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            setAt((i) => Math.max(0, i - 1));
          } else if (e.key === "Enter") {
            e.preventDefault();
            run(items[at]);
          }
        }}
      />
      <ul className="ed-palette-list" id="jump-list" ref={list} role="listbox" aria-label={t("jump.results")}>
        {items.length === 0 && <li className="muted ed-palette-empty">{t("jump.nothing", { search: q })}</li>}
        {items.map((it, i) => (
          <li key={it.id} id={`jump-${i}`} data-i={i} role="option" aria-selected={i === at}>
            <button type="button" className={i === at ? "on" : undefined} tabIndex={-1} onPointerMove={() => setAt(i)} onClick={() => run(it)}>
              <span className="ed-palette-label">
                {it.label}
                <span className="muted small-note"> · {it.note}</span>
              </span>
              <span className="ed-palette-side">
                <span className="muted small-note">{it.side}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
      <p className="small-note muted">{t("jump.keys")}</p>
    </Sheet>
  );
}
