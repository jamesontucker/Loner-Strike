// Jump to's index of setting rows (src/jumpIndex.json, read by src/jumpSettings.ts): every setting
// row of Settings, the Play pages, Crosshair & config and a server's page, read from the pages
// themselves on the whole fake app, each with its label's i18n key and the way to it.
//
//   npx playwright test -c tests/bots.config.ts jump-index --project=large
//     fails when a page has a setting row the index doesn't, or the index one no page draws
//   LS_WRITE_JUMP_INDEX=1 npx playwright test -c tests/bots.config.ts jump-index --project=large
//     writes the index again from the pages (then check the diff and commit it)
//
// The game's own settings (the rows Settings.tsx draws for Bots, Rules and Effects: data-cvar)
// aren't in it: Jump to reads those from the game's settings list. A row that isn't a setting
// (the version line) says so with data-no-jump.
import { expect, test, type Page } from "@playwright/test";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { app, openPage } from "./ux-a-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const SRC = join(here, "..", "src");
const INDEX = join(SRC, "jumpIndex.json");

type Step = { p?: string; s?: string; t?: string };
type Seen = { label: string; note: string; info: string; page: string; path: Step[]; where: string[] };
type Row = { label: string; note?: string; info?: string; page: string; path: Step[]; where: string[] };

// ---- English text back to its key ---------------------------------------------------------
const flat = (o: Record<string, unknown>, ns: string, p = "", out: [string, string][] = []) => {
  for (const [k, v] of Object.entries(o)) {
    if (typeof v === "string") out.push([`${ns}:${p}${k}`, v]);
    else if (v && typeof v === "object") flat(v as Record<string, unknown>, ns, `${p}${k}.`, out);
  }
  return out;
};
const EN: [string, string][] = readdirSync(join(SRC, "locales", "en"))
  .filter((f) => f.endsWith(".json") && !f.startsWith("_"))
  .flatMap((f) => flat(JSON.parse(readFileSync(join(SRC, "locales", "en", f), "utf8")), f.slice(0, -5)));
// (the app keeps "Loner-Strike" on one line with a word joiner: not in the catalogs' text)
const squash = (s: string) => s.replace(/\u2060/g, "").replace(/\s+/g, " ").trim();
/** a text as a row shows it: tags' contents that are notes dropped, tags themselves dropped */
const shown = (v: string) => [squash(v), squash(v.replace(/<(\w+)>[\s\S]*?<\/\1>/g, "")), squash(v.replace(/<\/?\w+\s*\/?>/g, ""))];
const BY_TEXT = new Map<string, string[]>();
for (const [k, v] of EN) {
  // (a plural form, or text with a placeholder, can't be shown back without its values)
  if (/_(one|other|few|many|zero|two)$/.test(k) || v.includes("{{")) continue;
  for (const s of shown(v)) if (s) BY_TEXT.set(s, [...(BY_TEXT.get(s) ?? []), k]);
}
/** the namespaces a page's text is likeliest in, for a text more than one key has */
const NS: Record<string, string[]> = { settings: ["settings", "downloads", "agents", "botmemory", "backup", "notify", "career"], servers: ["servers", "serverExtras", "server", "admins", "moderation", "hltv", "webStatus", "sounds", "roles", "sharing"], extras: ["serverExtras", "servers"], tools: ["playercfg"], bots: ["bots", "misc"] };
function keyOf(text: string, page: string): string {
  const t = squash(text);
  if (!t) return "";
  const keys = BY_TEXT.get(t) ?? BY_TEXT.get(t.replace(/[.:]$/, "")) ?? [];
  if (!keys.length) return `t:${t}`;
  const pref = NS[page.split(/[:@]/)[0]] ?? [];
  const at = (k: string) => { const i = pref.indexOf(k.split(":")[0]); return i < 0 ? 99 : i; };
  const best = [...keys].sort((a, b) => at(a) - at(b))[0];
  return `k:${best}`;
}
/** a note or "?" text: by its key only (one with the row's own values in it, a size or a folder,
 *  isn't a word to find the row by) */
const keyOnly = (text: string, page: string) => { const k = keyOf(text, page); return k.startsWith("k:") ? k : ""; };

// ---- reading the pages ----------------------------------------------------------------------
const settle = async (page: Page, ms = 300) => {
  await page.waitForTimeout(ms);
  await page.waitForFunction(() => ![...document.querySelectorAll(".spinner, .skeleton")].some((e) => (e as HTMLElement).offsetParent !== null), null, { timeout: 2000 }).catch(() => undefined);
};
const log = (s: string) => process.env.LS_JUMP_LOG && console.log(`${new Date().toISOString().slice(11, 19)} ${s}`);
/** the rows on the page now, by the app's own reading (jumpSettings.ts settingRows); for Bots, each
 *  row's own block (its section or AI & voice part) */
const rowsHere = (page: Page) =>
  page.evaluate(() => {
    const w = window as unknown as { __lsJumpRows: () => { label: string; note: string; info: string }[] };
    const page = document.getElementById("page")!;
    const list = w.__lsJumpRows();
    // (the same rows, again, for the block each is in)
    const els = [...page.querySelectorAll<HTMLElement>(".setting:not([data-cvar]):not([data-no-jump]), .setting-line:not([data-no-jump]), .tl-row:not([data-no-jump])")].filter((e) => e.offsetParent);
    return list.map((r, i) => {
      const el = els.find((e) => (e.textContent ?? "").replace(/\s+/g, " ").includes(r.label)) ?? els[i];
      const g = el?.closest<HTMLElement>("[data-group]")?.dataset.group;
      const a = el?.closest<HTMLElement>("[data-ai]")?.dataset.ai;
      return { ...r, block: g ? `bots:${g}` : a ? `ai:${a}` : "" };
    });
  });
const navItems = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll<HTMLElement>("#page .settings-nav [data-part], #page .settings-nav [data-sub]")]
      .filter((e) => e.offsetParent)
      .map((e) => ({ part: e.dataset.part ?? "", sub: e.dataset.sub ?? "", text: (e.querySelector(".settings-nav-label")?.textContent ?? e.textContent ?? "").trim() })),
  );

/** Every part of the page that's open (its side list's items, and the items under them), each
 *  part's rows. `page`: the index's page key. */
async function crawl(page: Page, key: string, into: Seen[], o: { tabs?: string[]; skip?: (part: string) => boolean } = {}) {
  const take = async (path: Step[], where: string[]) => {
    await settle(page, 350);
    // (until the part has drawn: the same rows twice in a row, or 3 s)
    let got = await rowsHere(page);
    for (let i = 0; i < 10; i++) {
      await page.waitForTimeout(300);
      const again = await rowsHere(page);
      if (again.length === got.length && (got.length > 0 || i >= 3)) break;
      got = again;
    }
    log(`  ${key} ${JSON.stringify(path)}: ${got.length} rows`);
    for (const r of got) {
      // (Bots: the row's own block, not the part that was clicked)
      const p = key === "bots" && r.block ? [{ p: r.block }] : path;
      const w = key === "bots" && r.block ? [names.get(r.block) ?? ""] : where;
      into.push({ label: r.label, note: r.note, info: r.info, page: key, path: p, where: w });
    }
  };
  if (o.tabs) {
    for (const t of o.tabs) {
      const tab = page.locator(`#page #${t}`);
      await tab.click({ timeout: 5000 });
      await take([{ t }], [(await tab.innerText()).trim()]);
    }
    return;
  }
  const items = await navItems(page);
  const names = new Map(items.map((x) => [x.part, x.text] as const));
  log(`${key}: ${items.map((x) => x.part || `sub:${x.sub}`).join(" ")}`);
  if (!items.length) return take([], []);
  for (const it of items.filter((x) => x.part)) {
    if (it.part.startsWith("go:") || o.skip?.(it.part)) continue;
    // (a part some other part's answer took away: nothing to read)
    if (!(await page.locator(`#page .settings-nav [data-part="${it.part}"]`).click({ timeout: 3000 }).then(() => true, () => false))) continue;
    log(`${key} ${it.part}`);
    await settle(page, 400);
    // (a page shown inside the tab puts its own parts under the item once it's up)
    let subs = (await navItems(page)).filter((x) => x.sub);
    for (let i = 0; i < 6 && !subs.length; i++) {
      await page.waitForTimeout(300);
      subs = (await navItems(page)).filter((x) => x.sub);
    }
    if (!subs.length) {
      await take([{ p: it.part }], [it.text]);
      continue;
    }
    for (const s of subs) {
      if (!(await page.locator(`#page .settings-nav [data-sub="${s.sub}"]`).click({ timeout: 3000 }).then(() => true, () => false))) continue;
      await take([{ p: it.part }, { s: s.sub }], [it.text, s.text]);
    }
  }
}

/** Every setting row the pages draw, as index rows (labels as keys) */
async function readAll(page: Page): Promise<Row[]> {
  const seen: Seen[] = [];
  await app(page, "settings");
  await crawl(page, "settings", seen);
  for (const key of ["bots", "match", "fun", "addons", "extras", "practice", "friends"]) {
    await openPage(page, key);
    await settle(page, 1200);
    await crawl(page, key, seen);
  }
  await openPage(page, "tools:playercfg");
  await page.locator("#page #pc-tab-crosshair").waitFor({ timeout: 20_000 });
  await crawl(page, "tools:playercfg", seen, { tabs: ["pc-tab-crosshair", "pc-tab-keys", "pc-tab-mouse", "pc-tab-network", "pc-tab-video"] });
  // a server's page: one on this computer that's up, and one on a Linux machine
  for (const id of ["s1", "s3"]) {
    await openPage(page, `servers@${id}:overview`);
    await page.locator(".server-nav").waitFor({ timeout: 20_000 });
    const before = seen.length;
    await crawl(page, `servers@${id}`, seen);
    // ("servers:<tab>": on every server's page; the tab is the first step)
    for (const r of seen.slice(before)) {
      const [tab, ...rest] = r.path;
      r.page = `servers:${tab?.p ?? "overview"}`;
      r.path = rest;
      r.where = r.where.slice(1);
    }
  }
  // one row per page, part and label
  const rows = new Map<string, Row>();
  for (const s of seen) {
    const id = `${s.page}|${JSON.stringify(s.path)}|${s.label}`;
    if (rows.has(id)) continue;
    const note = s.note ? keyOnly(s.note, s.page) : "";
    const info = s.info ? keyOnly(s.info, s.page) : "";
    rows.set(id, { label: keyOf(s.label, s.page), ...(note ? { note } : {}), ...(info ? { info } : {}), page: s.page, path: s.path, where: s.where.map((w) => keyOf(w, s.page)) });
  }
  return [...rows.values()].sort((a, b) => `${a.page}${JSON.stringify(a.path)}${a.label}`.localeCompare(`${b.page}${JSON.stringify(b.path)}${b.label}`));
}

const idOf = (r: Row) => `${r.page} ${r.path.map((s) => s.p ?? s.s ?? s.t).join("/")} ${r.label}`;

test("Jump to's index has every setting row the pages draw, and none they don't", async ({ page }, info) => {
  test.skip(info.project.name !== "large", "read once, in the large window");
  test.setTimeout(600_000);
  const rows = await readAll(page);
  expect(rows.length, "the pages' setting rows were read").toBeGreaterThan(100);
  if (process.env.LS_WRITE_JUMP_INDEX) {
    writeFileSync(INDEX, JSON.stringify({ _note: "Written by tests/jump-index.spec.ts (LS_WRITE_JUMP_INDEX=1) from the pages themselves; read by src/jumpSettings.ts. Don't edit by hand.", rows }, null, 1) + "\n");
    return;
  }
  const have = (JSON.parse(readFileSync(INDEX, "utf8")) as { rows: Row[] }).rows;
  const now = new Set(rows.map((r) => JSON.stringify(r)));
  const was = new Set(have.map((r) => JSON.stringify(r)));
  const added = rows.filter((r) => !was.has(JSON.stringify(r))).map(idOf);
  const gone = have.filter((r) => !now.has(JSON.stringify(r))).map(idOf);
  expect({ added, gone }, "setting rows changed: write the index again (LS_WRITE_JUMP_INDEX=1) and commit it").toEqual({ added: [], gone: [] });
});
