// Jump to's settings (ux-a-120, the UX audit's P2): one setting by its name ("sensitivity",
// "push to talk", "bhop", "fps"), with where it lives, and a click that opens that page and part
// with the row in view and lit for a moment.
//
// Two kinds of rows:
// - The game's own settings (Bots, Rules, Effects, Mic spammers): from the game's settings list
//   (/api/app/saved-settings), so every setting the game has is found by the name and words its
//   page shows (Settings.tsx settingRow). With a server's page open, that server's too.
// - Every other setting row the app draws (Settings' parts, Bots' AI & voice, Crosshair & config,
//   a server's page...): jumpIndex.json, written by tests/jump-index.spec.ts from the pages
//   themselves (LS_WRITE_JUMP_INDEX=1). That spec also fails when a page has a row the index
//   doesn't, or the index has one no page draws, so the two can't drift apart.

import { useQuery } from "@tanstack/react-query";
import { getJsonAt, ON_THIS_COMPUTER } from "./api";
import { hasText, tr } from "./i18n";
import { openPage, openSettingsPart, pageOf, hubOf, HUBS } from "./hubs";
import { useNav } from "./store";
import { isSharedId } from "./api";
import { tabLabel, type ServerTab } from "./serverSections";
import type { Mode, Setting } from "./types";
import { settingRow } from "./views/Settings";
import { botPartOf } from "./views/Bots";
import INDEX from "./jumpIndex.json";

/** A text in the index: "k:<ns>:<key>" (the label's own i18n key) or "t:<English>" (a row whose
 *  text isn't one key: shown as it is). */
type Txt = string;
/** One step from a page to a row: a side list item (data-part), a sub-item under it (data-sub),
 *  or a tab by its element id (Crosshair & config's). */
export type Step = { p?: string; s?: string; t?: string };
export type IndexRow = { label: Txt; note?: Txt; info?: Txt; page: string; path: Step[]; where: Txt[] };
/** "servers:<tab>" rows are on every server's page (the open one's, else your first one's). */
const ROWS = (INDEX as { rows: IndexRow[] }).rows;

export const txt = (x: Txt | undefined) => (!x ? "" : x.startsWith("k:") ? (hasText(x.slice(2)) ? tr(x.slice(2)) : "") : x.slice(2));
/** Lowercase, hyphens and slashes as spaces ("push-to-talk" is found by "push to talk") */
const norm = (s: string) => s.replace(/\u2060/g, "").toLowerCase().replace(/[-_/›·()"“”.,:]+/g, " ").replace(/\s+/g, " ").trim();

export type SettingHit = { id: string; label: string; note: string; side: string; rank: number; go: (ask: Parameters<typeof openPage>[1]) => void };

type Saved = { mode?: string; modes?: Mode[]; settings?: Setting[]; foundation?: boolean };
/** The game's settings (your own game's, and the open server's), while Jump to is open. */
function useGameSettings(server: string | null) {
  const mine = useQuery({ queryKey: ["jumpSettings", "local"], queryFn: ({ signal }) => getJsonAt<Saved>("/api/app/saved-settings", null, signal), staleTime: 60_000, enabled: ON_THIS_COMPUTER });
  const theirs = useQuery({ queryKey: ["jumpSettings", server], queryFn: ({ signal }) => getJsonAt<Saved>("/api/app/saved-settings", server, signal), staleTime: 60_000, enabled: !!server });
  // (only what the pages show: a style's own settings with that style, a mode's with that mode)
  return { mine: mine.data ? settingRow.shownSaved(mine.data) : [], theirs: server && theirs.data ? settingRow.shownSaved(theirs.data) : [] };
}

const hubName = (page: string) => {
  const h = hubOf(page.split("@")[0]);
  return h ? HUBS.find((x) => x.id === h)!.label() : tr("nav:group.app");
};

/** Where a game setting's row is: the page, the side list item to open, its crumbs */
function gameSettingPlace(s: Setting, server: string | null): { page: string; path: Step[]; where: string[] } {
  if (server) {
    const tab: ServerTab = s.cat === 2 ? "match" : s.cat === 3 ? "fun" : botPartOf(s.cvar) === "micspam" ? "micspam" : "bots";
    return { page: `servers@${server}:${tab}`, path: s.cat === 2 ? [{ s: settingRow.ruleTab(s.cvar) }] : [], where: [tabLabel(tab)] };
  }
  if (s.cat === 2) {
    const part = settingRow.ruleTab(s.cvar);
    return { page: "match", path: [{ p: part }], where: [pageOf("match")!.label(), settingRow.ruleTabLabel(part)].filter(Boolean) };
  }
  if (s.cat === 3) return { page: "fun", path: [], where: [pageOf("fun")!.label()] };
  const part = botPartOf(s.cvar);
  return { page: "bots", path: [{ p: part }], where: [pageOf("bots")!.label()] };
}

/** The settings matching what's typed, best first (a name that starts with it, has it, then the
 *  rest that match by their notes and other words). `server`: the server page that's open. */
export function useSettingHits(q: string): SettingHit[] {
  const nav = useNav();
  const open = nav.section === "servers" && nav.server && !isSharedId(nav.server) ? nav.server : null;
  const game = useGameSettings(open);
  const words = norm(q).split(" ").filter(Boolean);
  if (!words.length || norm(q).length < 2) return [];
  const ql = norm(q);
  const rank = (label: string) => { const l = norm(label); return l.startsWith(ql) ? 0 : l.includes(ql) ? 1 : 2; };
  const hits: SettingHit[] = [];
  const seen = new Set<string>();
  const add = (h: SettingHit, hay: string) => {
    if (seen.has(h.id) || !words.every((w) => hay.includes(w))) return;
    seen.add(h.id);
    hits.push(h);
  };
  // the game's settings: your game's, then the open server's
  for (const [list, server] of [[game.mine, null], [game.theirs, open]] as const) {
    for (const s of list) {
      if (!settingRow.listed(s) || s.cat < 1 || s.cat > 3) continue;
      const label = settingRow.name(s);
      const at = gameSettingPlace(s, server);
      const note = server ? tr("nav:jump.onServer", { server: serverName(server), where: at.where.join(" › ") }) : at.where.join(" › ");
      add({ id: `cvar:${server ?? "local"}:${s.cvar}`, label, note, side: server ? tr("nav:hub.host") : hubName(at.page), rank: rank(label), go: (ask) => void landOn(at.page, at.path, { cvar: s.cvar, label }, ask) }, norm(`${settingRow.words(s)} ${at.where.join(" ")}`));
    }
  }
  // every other setting row
  const own = open ?? firstServer();
  for (const r of ROWS) {
    const label = txt(r.label);
    if (!label) continue;
    const onServer = r.page.startsWith("servers:");
    if (onServer && !own) continue;
    const where = r.where.map(txt).filter(Boolean);
    const page = onServer ? `servers@${own}:${r.page.slice(8)}` : r.page;
    const crumbs = onServer ? [tabLabel(r.page.slice(8) as ServerTab), ...where] : [r.page === "settings" ? tr("nav:section.settings") : pageOf(r.page)?.label() ?? "", ...where].filter(Boolean);
    const note = onServer ? tr("nav:jump.onServer", { server: serverName(own!), where: crumbs.join(" › ") }) : crumbs.join(" › ");
    add({ id: `row:${page}:${r.path.map((s) => s.p ?? s.s ?? s.t).join("/")}:${label}`, label, note, side: onServer ? tr("nav:hub.host") : r.page === "settings" ? tr("nav:group.app") : hubName(r.page), rank: rank(label), go: (ask) => void landOn(page, r.path, { label }, ask) }, norm(`${label} ${txt(r.note)} ${txt(r.info)} ${crumbs.join(" ")}`));
  }
  return hits.sort((a, b) => a.rank - b.rank).slice(0, 12);
}

// ---- servers ------------------------------------------------------------------------------
type Srv = { id: string; name: string; shared?: unknown };
let servers: Srv[] = [];
/** (HubNav hands in the servers list it already has) */
export const setJumpServers = (list: Srv[]) => void (servers = list);
const serverName = (id: string) => servers.find((s) => s.id === id)?.name ?? id;
const firstServer = () => servers.find((s) => !s.shared)?.id ?? null;

// ---- landing on the row ---------------------------------------------------------------------
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
async function waitFor<T>(find: () => T | null, ms: number): Promise<T | null> {
  const end = Date.now() + ms;
  for (;;) {
    const v = find();
    if (v || Date.now() > end) return v;
    await sleep(80);
  }
}
/** A text as it shows, without what's inside it that isn't its name (its note, "?" and tags) */
function plain(el: Element | null): string {
  if (!el) return "";
  const c = el.cloneNode(true) as HTMLElement;
  c.querySelectorAll(".note, button, .tag, .info, p, small, select, input").forEach((x) => x.remove());
  return (c.textContent ?? "").replace(/\s+/g, " ").trim();
}
/** The setting rows a page draws (Settings.tsx's rows but the game's own, Settings' lines, the
 *  tools' rows), each with its name element, its note and its "?" text. jump-index.spec.ts reads
 *  the pages with this same function (window.__lsJumpRows in development). */
export function settingRows(root: ParentNode): { row: HTMLElement; label: string; note: string; info: string }[] {
  const out: { row: HTMLElement; label: string; note: string; info: string }[] = [];
  const info = (row: Element) => row.querySelector("[data-info]")?.getAttribute("data-info") ?? "";
  for (const row of root.querySelectorAll<HTMLElement>(".setting:not([data-cvar]):not([data-no-jump]), .setting-line:not([data-no-jump]), .tl-row:not([data-no-jump])")) {
    if (!row.offsetParent) continue;
    const name = row.matches(".setting") ? row.querySelector(":scope > .name") : row.matches(".tl-row") ? row.querySelector(".tl-row-name") : row.querySelector("b, strong");
    const label = plain(name);
    if (!label) continue;
    const note = row.matches(".setting") ? (row.querySelector(":scope > .name .note")?.textContent ?? "") : row.matches(".tl-row") ? (row.querySelector(".tl-row-note")?.textContent ?? "") : (row.querySelector("p.muted")?.textContent ?? "");
    out.push({ row, label, note: note.replace(/\s+/g, " ").trim(), info: info(row) });
  }
  return out;
}
if (import.meta.env.DEV) (window as unknown as { __lsJumpRows: () => unknown }).__lsJumpRows = () => settingRows(document.getElementById("page") ?? document).map(({ label, note, info }) => ({ label, note, info }));

function findRow(want: { cvar?: string; label: string }): HTMLElement | null {
  const page = document.getElementById("page");
  if (!page) return null;
  if (want.cvar) return page.querySelector<HTMLElement>(`[data-cvar="${CSS.escape(want.cvar)}"]`);
  const n = norm(want.label);
  return settingRows(page).find((r) => norm(r.label) === n)?.row ?? null;
}

/** Scrolls the page (not the window around it) so the row sits in the middle */
function center(row: HTMLElement) {
  const box = row.closest<HTMLElement>(".content");
  if (!box) return;
  const top = row.getBoundingClientRect().top - box.getBoundingClientRect().top + box.scrollTop;
  box.scrollTo({ top: Math.max(0, top - box.clientHeight / 2 + row.offsetHeight / 2) });
}

/** Opens the page and its part, then scrolls the row into the middle of the page and lights it. */
export async function landOn(page: string, path: Step[], want: { cvar?: string; label: string }, ask: Parameters<typeof openPage>[1]) {
  const first = path[0];
  if (page === "settings" && first?.p) {
    await openSettingsPart(first.p, ask);
  } else if (!(await openPage(page, ask))) return;
  for (const [i, st] of path.entries()) {
    if (page === "settings" && i === 0) continue;
    const sel = st.p ? `[data-part="${CSS.escape(st.p)}"]` : st.s ? `[data-sub="${CSS.escape(st.s)}"]` : `#${CSS.escape(st.t ?? "")}`;
    const el = await waitFor(() => document.querySelector<HTMLElement>(`#page ${sel}`), 1500);
    if (el && el.getAttribute("aria-current") !== "page" && el.getAttribute("aria-selected") !== "true") el.click();
    await sleep(120);
  }
  const row = await waitFor(() => findRow(want), 4000);
  if (!row) return;
  // (again a moment later: the parts above it may still be loading and push it down)
  center(row);
  setTimeout(() => center(row), 500);
  row.classList.add("jump-found");
  setTimeout(() => row.classList.remove("jump-found"), 2600);
}
