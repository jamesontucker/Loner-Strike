// 2.0's sidebar (docs: the sidebar study, option D): six intent hubs, Career, Play, Host, Create,
// Library and Community, with Settings pinned below. The hub you're in unfolds; the others are one
// row each and a click on one reopens the page you had open there. ⌘1-⌘6 open the hubs, ⌘K
// (Ctrl+K) jumps to any page (in the map editor its own command palette, with a "Go to" part).
//
// A page is a section (store.ts) or a tool (views/tools/registry.tsx), addressed by a key:
// "bots", "tools:weapons", "tools:overview" (Create's cards). The pages' ids are unchanged from
// 1.1 (except Moderation's, "community" until the Community hub took the name), so links,
// history entries and the macOS menu keep working.

import { create } from "zustand";
import { ON_THIS_COMPUTER } from "./api";
import { hasText, tr } from "./i18n";
import { confirmLeave, isSection, leaveOpts, useNav, type Section } from "./store";
import { useToolPage } from "./stores/toolPage";
import { CREATE_GROUPS, toolGroupLabel, TOOLS } from "./views/tools/registry";

export type HubId = "career" | "play" | "host" | "create" | "library" | "community";
export const HUB_IDS: HubId[] = ["career", "play", "host", "create", "library", "community"];

export type PageDef = {
  key: string;
  section: Section;
  /** a tool's id (section "tools") */
  tool?: string;
  icon: string;
  label: () => string;
  /** one line: what the page is for (the sidebar's tooltip, Jump to's second line) */
  desc: () => string;
  /** the group inside the hub ("" or left out: the hub's first, untitled one) */
  group?: string;
  /** works on a game that's going (greyed until one is) */
  live?: boolean;
  /** not a row of its own in the sidebar: a tab of your game's page (Jump to, the Go menu and
   *  links still open it); the sidebar's Host list has the "Your game" row (ServersNav) */
  inYourGame?: boolean;
  /** not a row of its own in the sidebar: a tab of another page (Bots › Memory), for Jump to */
  tab?: boolean;
};
export type HubDef = { id: HubId; icon: string; label: () => string; pages: PageDef[]; groups: { id: string; label: () => string }[]; /** only the current group stays open (Create) */ foldGroups?: boolean };

const sec = (id: Section, icon: string, o: Partial<PageDef> = {}): PageDef => ({
  key: id,
  section: id,
  icon,
  label: () => tr(`nav:section.${id}`),
  desc: () => tr(`nav:desc.${id}`),
  ...o,
});
const tool = (id: string, group?: string): PageDef | null => {
  const t = TOOLS.find((x) => x.id === id);
  if (!t || !ON_THIS_COMPUTER) return null;
  return { key: `tools:${id}`, section: "tools", tool: id, icon: t.icon ?? "tools", label: () => t.label, desc: () => (DESC_TOOLS.has(id) ? tr(`nav:desc.tools.${id}`) : t.blurb), group };
};
/** tools whose one line says how they differ from a page that sounds alike (the "overlaps") */
const DESC_TOOLS = new Set(["skins", "people", "botchat", "community"]);

const real = (xs: (PageDef | null)[]) => xs.filter((x): x is PageDef => !!x);
const createGroup = (g: string) => ({ "Studios": "studios", "Test & fix": "testFix", "Map extras": "mapExtras" })[g] ?? g;

/** The hubs, in the sidebar's order (⌘1-⌘6). A hub with no pages here (Create and Community on a
 *  phone: the tools work on the computer only) isn't shown. */
export const HUBS: HubDef[] = [
  { id: "career", icon: "career", label: () => tr("nav:hub.career"), groups: [], pages: [sec("career", "career")] },
  {
    id: "play",
    icon: "play",
    label: () => tr("nav:hub.play"),
    // (ux-a-120, the UX audit's P3: the rows by what they're for. First, untitled: start something;
    // then what sets up the games you start, with Bot people and Bot chat beside Bots (separate
    // pages still, moved from Library › Yours so Bots' links stay in this hub); what needs a game;
    // playing online)
    groups: [{ id: "setup", label: () => tr("nav:group.yourGameSettings") }, { id: "ingame", label: () => tr("nav:group.inAGame") }, { id: "online", label: () => tr("nav:group.online") }],
    pages: real([
      sec("play", "play", { label: () => tr("nav:page.quickPlay") }),
      sec("practice", "csdm"),
      sec("reviews", "stats"),
      sec("bots", "bots", { live: true, group: "setup" }),
      tool("people", "setup"),
      tool("botchat", "setup"),
      // (Bots › Memory: what bots remember about you; a tab of the Bots page, found by Jump to)
      { key: "bots:memory", section: "bots", icon: "memory", label: () => tr("nav:page.botMemory"), desc: () => tr("nav:desc.botMemory"), tab: true },
      // (Bots › Mic spammers: bots playing music or sounds on the mic, and the soundboard)
      { key: "bots:micspam", section: "bots", icon: "bots", label: () => tr("nav:page.botMicspam"), desc: () => tr("nav:desc.botMicspam"), tab: true },
      sec("match", "rules", { live: true, group: "setup" }),
      sec("fun", "effects", { live: true, group: "setup" }),
      sec("addons", "addons", { live: true, group: "setup" }),
      sec("extras", "extras", { group: "setup" }),
      sec("players", "players", { live: true, group: "ingame" }),
      sec("friends", "friends", { group: "online" }),
      // (Find servers joins from the computer the game is on: a phone had only a page saying so; r5 V-026)
      ...(ON_THIS_COMPUTER ? [sec("browser", "browser", { group: "online" })] : []),
    ]),
  },
  {
    id: "host",
    icon: "server",
    label: () => tr("nav:hub.host"),
    groups: [],
    pages: [
      // (the sidebar lists your game and your servers here: ServersNav)
      sec("servers", "server", { label: () => tr("nav:servers.all") }),
      // your game's page: the first row of that list, with the same sections as a server's page;
      // its people pages are tabs in its Players section (their ids unchanged from 2.0's nav)
      sec("yourgame", "play", { inYourGame: true }),
      sec("moderation", "moderation", { inYourGame: true }),
      sec("stats", "stats", { inYourGame: true }),
      sec("admins", "admins", { inYourGame: true }),
      sec("welcome", "welcome", { inYourGame: true }),
    ],
  },
  {
    id: "create",
    icon: "tools",
    label: () => tr("nav:hub.create"),
    foldGroups: true,
    groups: CREATE_GROUPS.map((g) => ({ id: createGroup(g), label: () => toolGroupLabel(g) })),
    pages: ON_THIS_COMPUTER
      ? [
          { key: "tools:overview", section: "tools", tool: "", icon: "tool-overview", label: () => tr("nav:tools.overview"), desc: () => tr("nav:desc.tools.overview") },
          ...real(TOOLS.filter((t) => CREATE_GROUPS.includes(t.group)).map((t) => tool(t.id, createGroup(t.group)))),
        ]
      : [],
  },
  {
    id: "library",
    icon: "library",
    label: () => tr("nav:hub.library"),
    groups: [{ id: "content", label: () => tr("nav:group.content") }, { id: "yours", label: () => tr("nav:group.yours") }],
    pages: real([
      sec("maps", "maps", { group: "content" }),
      sec("mods", "mods", { group: "content" }),
      sec("skins", "skins", { group: "content" }),
      sec("sounds", "sound", { group: "content" }),
      sec("more", "more", { group: "content" }),
      tool("playercfg", "yours"),
      tool("spray", "yours"),
      tool("demos", "yours"),
    ]),
  },
  { id: "community", icon: "tool-community", label: () => tr("nav:hub.community"), groups: [], pages: real([tool("community")]) },
].filter((h) => h.pages.length > 0) as HubDef[];

export const ALL_PAGES: PageDef[] = HUBS.flatMap((h) => h.pages);
/** Bots › Memory (links, Jump to, the Go menu) */
export const MEMORY_PAGE = ALL_PAGES.find((p) => p.key === "bots:memory")!;
export const SETTINGS_PAGE: PageDef = sec("settings", "settings");

/** Settings' parts: the side list's items (grouped under small headings) and Jump to's Settings
 *  items (U-095). Each part is its own view in Settings (AppSettings.tsx). `fresh`: new in 2.0,
 *  badged "new" until it's been opened (U-097); `computer`: only on the computer running
 *  Loner-Strike (not on a phone). Each part's section is settings-<id>. */
export type SettingsGroup = "general" | "game" | "online" | "data";
export const SETTINGS_GROUPS: SettingsGroup[] = ["general", "game", "online", "data"];
export type SettingsPart = { id: string; label: () => string; group: SettingsGroup; fresh?: boolean; computer?: boolean };
export const SETTINGS_PARTS: SettingsPart[] = [
  { id: "updates", group: "general", label: () => tr("settings:updates.title") },
  { id: "app", group: "general", label: () => tr("settings:app.title") },
  { id: "accessibility", group: "general", label: () => tr("settings:access.title"), fresh: true },
  { id: "notifications", group: "general", label: () => tr("settings:notifications.title") },
  { id: "game", group: "game", label: () => tr("settings:game.title") },
  { id: "overlay", group: "game", label: () => tr("settings:overlay.title"), fresh: true },
  { id: "setup", group: "game", label: () => tr("settings:setup.title") },
  { id: "downloads", group: "game", label: () => tr("downloads:page.title"), fresh: true, computer: true },
  { id: "phone", group: "online", label: () => tr("settings:phone.title") },
  { id: "agents", group: "online", label: () => tr("agents:aiAgents"), computer: true },
  { id: "privacy", group: "online", label: () => tr("botmemory:privacy.title"), fresh: true },
  { id: "backup", group: "data", label: () => tr("settings:backup.title") },
  { id: "storage", group: "data", label: () => tr("settings:storage.title") },
  { id: "help", group: "data", label: () => tr("settings:help.title") },
  { id: "about", group: "data", label: () => tr("settings:about.title") },
];
/** The Settings parts this device has (a phone has no AI agents or downloads). */
export const settingsParts = () => SETTINGS_PARTS.filter((p) => !p.computer || ON_THIS_COMPUTER);
/** Words people use for a Settings part, for Jump to: its name, "settings" and nav.json jump.settings_<id>. */
export const settingsPartWords = (p: SettingsPart) => {
  const k = `nav:jump.settings_${p.id}`;
  return `${p.label()} ${tr("nav:section.settings")} ${hasText(k) ? tr(k) : ""}`.toLowerCase();
};

// ---- "new" badges on Settings' parts (U-097): gone once that part has been opened ----------
const SEEN_KEY = "ls.settings.seenNew";
const readSeen = (): string[] => {
  try {
    const v = JSON.parse(localStorage.getItem(SEEN_KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : [];
  } catch {
    return [];
  }
};
export const useSettingsSeen = create<{ seen: string[]; see: (id: string) => void }>((set, get) => ({
  seen: readSeen(),
  see: (id) => {
    if (get().seen.includes(id) || !SETTINGS_PARTS.some((p) => p.id === id && p.fresh)) return;
    const seen = [...get().seen, id];
    set({ seen });
    try {
      localStorage.setItem(SEEN_KEY, JSON.stringify(seen));
    } catch {
      /* (private window: the badge comes back next time) */
    }
  },
}));
// ---- Play's "New in 2.0: Career" card, once (new installs and people coming from 1.1.0) ----
// Gone for good once dismissed or once Career has been opened; kept like Settings' "new" badges
// and the phone's home-screen hint: a flag in localStorage (a private window shows it again).
const HINT_KEY = "ls.careerHint";
const readHint = () => {
  try {
    return localStorage.getItem(HINT_KEY) === "1";
  } catch {
    return false;
  }
};
export const useCareerHint = create<{ done: boolean; finish: () => void }>((set, get) => ({
  done: readHint(),
  finish: () => {
    if (get().done) return;
    set({ done: true });
    try {
      localStorage.setItem(HINT_KEY, "1");
    } catch {
      /* private window: it shows again next time */
    }
  },
}));
// opening Career any way (the sidebar, a link, Jump to, the app starting on it) counts as seen
if (useNav.getState().section === "career") useCareerHint.getState().finish();
useNav.subscribe((s) => {
  if (s.section === "career") useCareerHint.getState().finish();
});

/** Opens Settings on one of its parts (Jump to), asking first about unsaved edits. */
export const openSettingsPart = (id: string, ask: Ask | null) => openPage("settings", ask).then((ok) => ok && useNav.getState().go("settings", id));

/** The key of the page that's open (section, and the tool when it's Tools). */
export function pageKey(section: Section, tool: string): string {
  if (section === "tools") return tool ? `tools:${tool}` : "tools:overview";
  return section;
}
export const pageOf = (key: string) => ALL_PAGES.find((p) => p.key === key) ?? (key === "settings" ? SETTINGS_PAGE : undefined);
/** The hub a page is in (Settings: none). */
export function hubOf(key: string): HubId | null {
  for (const h of HUBS) if (h.pages.some((p) => p.key === key)) return h.id;
  return null;
}
export const useCurrentPage = () => {
  const section = useNav((s) => s.section);
  const t = useToolPage((s) => s.tool);
  // a tool asked for (the sidebar, a card, a link) is the page you're on at once, while Create's
  // page and the tool's code still load: the Tools page takes the address (focus) only once it's
  // up, and until then the sidebar said Overview, so on a slow load (WebKit, a busy machine) the
  // studio you clicked wasn't marked and its group folded at the next click
  const asked = useNav((s) => (s.section === "tools" && s.focus ? askedTool(s.focus) : null));
  // and before the Tools page is up at all (its code still loading after a reload, or Back into
  // it), the page it's about to open: until then the sidebar marked Overview and then jumped to
  // the real page's hub a moment later, under a click already on its way (a click on Library
  // there was lost: play-hub, nav-hubs)
  const started = useToolPage((s) => s.started);
  const coming = section === "tools" && !started && asked === null && !t && ON_THIS_COMPUTER ? comingTool() : null;
  return pageKey(section, asked ?? coming ?? t);
};
/** The tool the Tools page opens when it's up with nothing asked for: the step Back landed on,
 *  else the one open last time (shell.tsx useToolsShell, Tools.tsx; address.ts lastTool) */
function comingTool(): string | null {
  try {
    const h = history.state as { ls?: number; section?: string; tools?: unknown } | null;
    if (h?.ls === 1 && h.section === "tools" && typeof h.tools === "string" && h.tools) return askedTool(h.tools);
    const last = localStorage.getItem("ls.tools.tool");
    return last ? askedTool(last) : null;
  } catch {
    return null;
  }
}
/** The tool an address opens ("studio", "doctor:de_dust2", "overview": ""), or null when it's no page of Create's. */
function askedTool(address: string): string | null {
  const text = address.trim().replace(/^ls-tools:/, "");
  const tool = text.split(":")[0];
  if (!tool || tool === "overview") return "";
  return ALL_PAGES.some((p) => p.key === `tools:${tool}`) ? tool : null;
}

// ---- each hub's last page ---------------------------------------------------------------

const LAST = "ls.hubLast";
function readLast(): Partial<Record<HubId, string>> {
  try {
    const v = JSON.parse(localStorage.getItem(LAST) ?? "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}
const keepLast = (last: Partial<Record<HubId, string>>) => {
  try {
    localStorage.setItem(LAST, JSON.stringify(last));
  } catch {
    // storage off: just not remembered
  }
};
export const useHubLast = create<{ last: Partial<Record<HubId, string>>; note: (hub: HubId, key: string) => void; move: (from: HubId, key: string) => void }>((set, get) => ({
  last: readLast(),
  note: (hub, key) => {
    if (get().last[hub] === key) return;
    const last = { ...get().last, [hub]: key };
    set({ last });
    keepLast(last);
  },
  /** a page remembered in the hub it was in before it moved: remembered in its new hub instead */
  move: (from, key) => {
    const to = hubOf(key);
    const last = { ...get().last };
    delete last[from];
    if (to) last[to] = key;
    set({ last });
    keepLast(last);
  },
}));
/** Pages that moved hub, by the hub they were in (2.0's ux-a-120: Bot people and Bot chat from
 *  Library › Yours to Play, beside Bots). A hub that still remembers one opens it in its new place
 *  once, and the memory moves with it. */
const MOVED_FROM: Record<string, HubId> = { "tools:people": "library", "tools:botchat": "library" };
/** The page a click on a hub opens: the one you had open there (a server: "servers@<id>"), else
 *  its first. `go`: it's being opened now (not only named, as in the hub's label). */
export function hubTarget(hub: HubId, o: { go?: boolean } = {}): string {
  const h = HUBS.find((x) => x.id === hub);
  if (!h) return "play";
  const last = useHubLast.getState().last[hub];
  if (last && (pageOf(last.split("@")[0]) && hubOf(last.split("@")[0]) === hub)) return last;
  // (Library › Bot people from before the move: the same page, in Play now)
  if (last && MOVED_FROM[last] === hub && pageOf(last)) {
    // (once it's opened: the hub then opens its own pages again)
    if (o.go) useHubLast.getState().move(hub, last);
    return last;
  }
  return h.pages[0].key;
}

// ---- going to a page --------------------------------------------------------------------

type Ask = (q: string, o: ReturnType<typeof leaveOpts>) => Promise<boolean>;
/** Goes to a page by key ("servers@<id>" opens that server), asking first about unsaved edits
 *  (no `ask`: a page's own button that never left edits behind before either). */
export async function openPage(key: string, ask: Ask | null, o: { from?: Origin | null } = {}) {
  // a dialog is open (the app behind it is inert): shortcuts and the menu wait
  if (document.getElementById("root")?.hasAttribute("inert")) return false;
  if (ask && !(await confirmLeave(ask))) return false;
  const nav = useNav.getState();
  useOrigin.getState().set(o.from ?? null);
  const [base, at] = key.split("@");
  // "servers@<id>" opens that server, "servers@<id>:<tab>" a tab (or a section) of its page
  if (at) {
    const [server, tab] = at.split(":");
    if (nav.section !== "servers") nav.go("servers");
    nav.openServer(server);
    if (tab) useNav.getState().openServerTab(tab as Section);
    return true;
  }
  // "yourgame:<section>" opens your game's page on that section (Overview, Game, Players, Library)
  if (base.startsWith("yourgame:")) {
    nav.go("yourgame", `tab:${base.slice(9)}`);
    return true;
  }
  // "bots:memory": the Bots page on its Memory tab (Bots.tsx takes the focus)
  if (base === "bots:memory") {
    nav.go("bots", "memory");
    return true;
  }
  if (base === "bots:micspam") {
    nav.go("bots", "micspam");
    return true;
  }
  if (base.startsWith("tools:")) {
    nav.go("tools", base.slice(6) || "overview");
    return true;
  }
  if (isSection(base)) nav.go(base);
  return true;
}

// ---- cross-links: where a "Back to …" pill goes ------------------------------------------

/** A page that sent you here with a cross-link (Career's "Make a logo" → Skin Studio), for the
 *  "‹ Back to Career" pill; any other way of moving forgets it. */
export type Origin = { key: string; label: string };
export const useOrigin = create<{ from: Origin | null; set: (o: Origin | null) => void }>((set) => ({ from: null, set: (from) => set({ from }) }));
/** Follows a cross-link: opens `to`, remembering the page it came from (Back to …). */
export function crossGo(to: string, ask: Ask | null, from?: Partial<Origin>) {
  const here = pageKey(useNav.getState().section, useToolPage.getState().tool);
  const fromKey = from?.key ?? here;
  return openPage(to, ask, { from: { key: fromKey, label: from?.label ?? pageOf(fromKey.split("@")[0])?.label() ?? "" } });
}

// ---- Jump to ------------------------------------------------------------------------------

/** Lowercase words for matching a page: its name, its hub, its one line and a few other words
 *  people use for it (nav.json jump.<key>, English only is fine). */
export function pageWords(p: PageDef) {
  const hub = HUBS.find((h) => h.pages.includes(p));
  const k = `nav:jump.${p.key.replace(":", "_")}`;
  return `${p.label()} ${hub?.label() ?? ""} ${p.desc()} ${hasText(k) ? tr(k) : ""}`.toLowerCase();
}
export const isMac = () => /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
export const jumpKey = () => (isMac() ? "⌘K" : "Ctrl+K");
