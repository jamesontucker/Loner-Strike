// A server's page in five sections (the UX audit's H3, mockup a, layout A): a bar of sections
// across the top (Overview, Game, Players, Library, Advanced) and the open section's tabs below.
// Every tab keeps its id from 1.1-2.0 (links, openServerTab, "servers@<id>:<tab>", Jump to), and
// an older name for a tab, or a section's name, still opens the right one (resolveTab).
//
// Your own game's page (YourGame.tsx) uses the same bar with what applies to it.

import { tr } from "./i18n";

export type ServerTab =
  | "overview" | "join" | "health" | "extras" | "hltv" | "webstatus"
  | "modes" | "bots" | "micspam" | "ai" | "match" | "fun" | "addons"
  | "players" | "moderation" | "stats" | "admins" | "welcome" | "share"
  | "mods" | "maps" | "skins" | "sounds" | "more" | "creations";
export type ServerSectionId = "overview" | "game" | "players" | "library" | "advanced";

/** live: waits for the server's answer. remote: only for servers on a Linux machine. */
export type TabDef = { id: ServerTab; label: string; live?: boolean; remote?: boolean };

/** Every tab, in its section's order. */
export const TABS = (): TabDef[] => [
  // Overview: is it up, can people get in
  { id: "overview", label: tr("servers:tabs.overview") },
  { id: "health", label: tr("servers:tabs.health") },
  { id: "join", label: tr("servers:tabs.whoCanJoin") },
  // Game: what's played and how
  { id: "modes", label: tr("servers:tabs.modes"), live: true },
  { id: "extras", label: tr("servers:tabs.rotationExtras") },
  { id: "match", label: tr("servers:tabs.rules"), live: true },
  { id: "bots", label: tr("servers:tabs.bots"), live: true },
  // (its mic spammers: how many, how often, the soundboard)
  { id: "micspam", label: tr("bots:micspam.title"), live: true },
  // AI Conversation and bot voice commands, both set up here (each has its own block)
  { id: "ai", label: tr("servers:tabs.aiVoice") },
  { id: "fun", label: tr("servers:tabs.fun"), live: true },
  { id: "addons", label: tr("servers:tabs.addOns"), live: true },
  // Players: who's on, who runs it, what they did
  { id: "players", label: tr("servers:tabs.players"), live: true },
  { id: "moderation", label: tr("servers:tabs.moderation") },
  { id: "admins", label: tr("servers:tabs.admins") },
  { id: "stats", label: tr("servers:tabs.stats") },
  { id: "welcome", label: tr("servers:tabs.welcomePage") },
  // Library: what's on the server (the same pages as the Library hub)
  { id: "maps", label: tr("servers:tabs.maps") },
  { id: "mods", label: tr("servers:tabs.mods") },
  { id: "skins", label: tr("servers:tabs.skinsModels") },
  { id: "sounds", label: tr("servers:tabs.sounds") },
  { id: "more", label: tr("servers:tabs.getMore") },
  // (Community: maps and Studio modes from Community)
  { id: "creations", label: tr("servers:tabs.communityContent") },
  // Advanced: set once, rarely changed
  { id: "hltv", label: tr("servers:tabs.spectatorsDemos") },
  { id: "share", label: tr("servers:tabs.sharedControl") },
  { id: "webstatus", label: tr("servers:tabs.websiteDownloadsDiscord"), remote: true },
];

export const SECTION_TABS: Record<ServerSectionId, ServerTab[]> = {
  overview: ["overview", "health", "join"],
  game: ["modes", "extras", "match", "bots", "micspam", "ai", "fun", "addons"],
  players: ["players", "moderation", "admins", "stats", "welcome"],
  library: ["maps", "mods", "skins", "sounds", "more", "creations"],
  advanced: ["hltv", "share", "webstatus"],
};
export const SECTION_IDS = Object.keys(SECTION_TABS) as ServerSectionId[];
export const sectionLabel = (id: ServerSectionId) => tr(`servers:sections.${id}`);
/** One line on what a section holds (shown under the bar for the open one; each button's tooltip). */
export const sectionWhy = (id: ServerSectionId) => tr(`servers:sections.why.${id}`);
export const tabLabel = (id: ServerTab) => TABS().find((t) => t.id === id)?.label ?? id;
export const isServerTab = (v: string): v is ServerTab => Object.values(SECTION_TABS).some((ts) => ts.includes(v as ServerTab));
export function sectionOf(tab: ServerTab): ServerSectionId {
  return SECTION_IDS.find((s) => SECTION_TABS[s].includes(tab)) ?? "overview";
}

/** Older names for a tab, as other pages, links and saved places may still ask for it. */
export const OLD_TAB: Record<string, ServerTab> = { community: "moderation", friends: "join", voice: "ai", chatty: "ai", aiConversation: "ai", getMore: "more", gamebanana: "more", spectators: "hltv", demos: "hltv", website: "webstatus", discord: "webstatus", fastdl: "webstatus", rotation: "extras", rules: "match", effects: "fun" };

// the tab last open in each section (this run of the app), so a section reopens where you were
const lastInSection: Partial<Record<ServerSectionId, ServerTab>> = {};
export const noteTab = (tab: ServerTab) => {
  lastInSection[sectionOf(tab)] = tab;
};
/** The tab a section opens on: the one you had open there (if it's shown), else its first shown
 *  one you can use, else its first shown one. */
export function sectionStart(sec: ServerSectionId, shown: ServerTab[], allowed: ServerTab[] = shown): ServerTab | null {
  const last = lastInSection[sec];
  if (last && shown.includes(last) && allowed.includes(last)) return last;
  const tabs = SECTION_TABS[sec].filter((t) => shown.includes(t));
  return tabs.find((t) => allowed.includes(t)) ?? tabs[0] ?? null;
}
/** What a name asks for: a tab (or an older name for one), or a section (its start tab). */
export function resolveTab(name: string, shown: ServerTab[], allowed: ServerTab[] = shown): ServerTab | null {
  const t = OLD_TAB[name] ?? name;
  if (isServerTab(t)) return shown.includes(t) ? t : null;
  if ((SECTION_IDS as string[]).includes(t)) return sectionStart(t as ServerSectionId, shown, allowed);
  return null;
}
