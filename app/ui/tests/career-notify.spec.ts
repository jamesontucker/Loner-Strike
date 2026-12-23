// Career's desktop notifications (views/notify, careernotify.rs): Settings › Notifications' switches,
// Career › Settings' line and tray switch, the Real time setup's tray switch, a clicked notification
// opening its page, and the phone page's reminders. Every request faked (tests/bots.config.ts).
// LS_SHOTS=<folder>: pictures of the settings at the project's width and at 440.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot, settingsPart } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

const KINDS = ["night", "sim", "message", "scrim", "transfer", "results", "taunt", "cup", "worlds", "milestone"];
const PRESET: Record<string, string[]> = { focused: ["night", "message"], standard: ["night", "sim", "message", "transfer", "worlds"], full: KINDS };

/** Settings' other parts (the page needs their answers) */
const OTHER: Record<string, unknown> = {
  "/api/backup/auto": { on: false, dir: "/fake/backups", servers: [] },
  "/api/app/prefs": { auto_update: true, keep_servers: false, game_folders: [], notify_joins: true, notify_helpers: true, auto_backups: false },
  "/api/app/storage": { downloads: 0, pictures: 0, folder: "/fake" },
  "/api/app/phone": { enabled: false },
};

/** careernotify.rs's GET /api/app/notifications, kept in step with what's posted */
function notifyFake(o: { preset?: string; platform?: string; permission?: string; realtime?: boolean } = {}) {
  const preset = o.preset ?? "standard";
  const settings: Record<string, unknown> & { kinds: Record<string, boolean> } = { on: true, kinds: {}, quietOn: false, quietFrom: 1380, quietTo: 480, backgroundOnly: true, batch: true, idleNudge: false, tray: false };
  const posts: Record<string, unknown>[] = [];
  const info = () => ({
    settings,
    preset,
    kinds: KINDS.map((id) => ({ id, on: settings.kinds[id] ?? PRESET[preset].includes(id), preset: PRESET[preset].includes(id), set: id in settings.kinds })),
    permission: o.permission ?? "granted",
    recent: [
      { id: "ev:1", kind: "message", career: "c-20430-1", title: "Ascension: Career", body: "Mara in #ascension wants an answer.", open: "career:c-20430-1:locker:#clan", at: 1796873000, state: "shown" },
      { id: "fx:1", kind: "results", career: "c-20430-1", title: "Ascension: Career", body: "3 league results came in.", open: "career:c-20430-1:league", at: 1796872000, state: "shown" },
    ],
    next: [{ career: "c-20430-1", clan: "Ascension", night: "w2", kind: "match", vs: "Rampage Gaming", map: "de_dust2", at: o.realtime ? 1796900000 : null, realtime: !!o.realtime, open: "career:c-20430-1:night:w2" }],
    realtime: !!o.realtime,
    trayAvailable: true,
    platform: o.platform ?? "windows",
  });
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path === "/api/app/notifications") {
      if (post) {
        const b = body as Record<string, unknown>;
        posts.push(b);
        if (b.resetKinds) settings.kinds = {};
        for (const [k, v] of Object.entries((b.kinds as Record<string, boolean | null>) ?? {})) {
          if (v === null) delete settings.kinds[k];
          else settings.kinds[k] = v;
        }
        for (const k of ["on", "quietOn", "quietFrom", "quietTo", "backgroundOnly", "batch", "idleNudge", "tray"]) if (k in b) settings[k] = b[k];
        return { ok: true, ...info() };
      }
      return info();
    }
    if (path === "/api/app/notifications/test") return (posts.push({ test: true }), { ok: true, permission: "granted" });
    if (path === "/api/app/notifications/permission") return (posts.push({ permission: true }), { ok: true, permission: "granted" });
    // (Settings' other parts)
    if (path in OTHER) return OTHER[path];
    return undefined;
  };
  return { handle, posts, settings };
}

const part = (page: Page) => page.locator("#settings-career-notify");
/** LS_SHOTS: a picture of Settings › Notifications itself (the page is long) */
async function partShot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  // (tall enough for the whole part: the page scrolls inside the window)
  await page.setViewportSize({ width: w.width, height: 4000 });
  const el = page.locator("#settings-notifications");
  await el.evaluate((e) => e.scrollIntoView({ block: "start" }));
  await page.waitForTimeout(400);
  await el.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${w.width}.png` });
  await page.setViewportSize(w);
}
const sw = (page: Page, name: string) => part(page).getByRole("switch", { name, exact: true });

test("Settings › Notifications: Career's switches follow the preset, each can be switched, and they save", async ({ page }) => {
  const f = notifyFake();
  const { errors } = await open(page, { section: "settings", handle: f.handle, slow: { "/api/app/notifications/test": 600 } });
  await settingsPart(page, "notifications");
  await expect(part(page).getByRole("heading", { name: "Career", level: 3 })).toBeVisible();
  // Standard is quiet: match nights, what needs an answer, a simulated night finished, the World Cyber Gathering
  await expect(sw(page, "Match nights")).toHaveAttribute("aria-checked", "true");
  await expect(sw(page, "Simulated nights finished")).toHaveAttribute("aria-checked", "true");
  await expect(sw(page, "World Cyber Gathering qualification")).toHaveAttribute("aria-checked", "true");
  await expect(sw(page, "Poaching and transfer offers")).toHaveAttribute("aria-checked", "true");
  await expect(sw(page, "Cup invites")).toHaveAttribute("aria-checked", "false");
  await expect(sw(page, "League results")).toHaveAttribute("aria-checked", "false");
  await expect(sw(page, "Rival trash talk")).toHaveAttribute("aria-checked", "false");
  await expect(part(page)).toContainText("The defaults follow your career's Living world (Lively)");
  await partShot(page, "notify-settings");
  // a kind switched by hand: saved, marked changed, and back to the defaults
  await sw(page, "Rival trash talk").click();
  await expect(sw(page, "Rival trash talk")).toHaveAttribute("aria-checked", "true");
  expect(f.posts.at(-1)).toEqual({ kinds: { taunt: true } });
  await expect(part(page).getByText("changed", { exact: true })).toBeVisible();
  // switching it back to the preset's value follows the preset again (null)
  await sw(page, "Rival trash talk").click();
  expect(f.posts.at(-1)).toEqual({ kinds: { taunt: null } });
  await expect(part(page).getByText("changed", { exact: true })).toHaveCount(0);
  await sw(page, "League results").click();
  await expect(sw(page, "League results")).toHaveAttribute("aria-checked", "true");
  await part(page).getByRole("button", { name: "Back to the defaults" }).click();
  expect(f.posts.at(-1)).toEqual({ resetKinds: true });
  await expect(sw(page, "League results")).toHaveAttribute("aria-checked", "false");
  // quiet hours: the times show once on, and save as minutes after midnight
  await sw(page, "Quiet hours").click();
  expect(f.posts.at(-1)).toEqual({ quietOn: true });
  const from = part(page).getByLabel("From");
  await expect(from).toHaveValue("23:00");
  await from.fill("22:30");
  expect(f.posts.at(-1)).toEqual({ quietFrom: 1350 });
  // only in the background and grouping, on by default
  await expect(sw(page, "Only when Loner-Strike is in the background")).toHaveAttribute("aria-checked", "true");
  await sw(page, "Group them").click();
  expect(f.posts.at(-1)).toEqual({ batch: false });
  await expect(part(page)).toContainText("Never while you're in the game");
  // keep running in the tray: off until chosen, says it never starts with the computer
  const keep = sw(page, "Keep Loner-Strike running in the tray while a Real time career is active");
  await expect(keep).toHaveAttribute("aria-checked", "false");
  await expect(part(page)).toContainText("never starts with your computer");
  await keep.click();
  expect(f.posts.at(-1)).toEqual({ tray: true });
  // a test notification: busy while it goes
  await part(page).getByRole("button", { name: "Send a test notification" }).click();
  await expect(part(page).getByRole("button", { name: "Sending…" })).toBeVisible();
  await expect(part(page).getByRole("button", { name: "Send a test notification" })).toBeVisible();
  expect(f.posts.at(-1)).toEqual({ test: true });
  await partShot(page, "notify-settings-changed");
  // the master switch: everything else greys out
  await sw(page, "Career notifications").click();
  expect(f.posts.at(-1)).toEqual({ on: false });
  await expect(sw(page, "Cup invites")).toBeDisabled();
  await expect(sw(page, "Group them")).toBeDisabled();
  // fits the window
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(errors).toEqual([]);
});

test("Settings › Notifications at phone width, and Focused's defaults", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 900 });
  const f = notifyFake({ preset: "focused" });
  await open(page, { section: "settings", handle: f.handle });
  await settingsPart(page, "notifications");
  await expect(sw(page, "Match nights")).toHaveAttribute("aria-checked", "true");
  await expect(sw(page, "Cup invites")).toHaveAttribute("aria-checked", "false");
  await expect(sw(page, "Scrim requests")).toHaveAttribute("aria-checked", "false");
  await expect(sw(page, "Simulated nights finished")).toHaveAttribute("aria-checked", "false");
  await expect(sw(page, "Locker room messages")).toHaveAttribute("aria-checked", "true");
  await sw(page, "Quiet hours").click();
  await part(page).scrollIntoViewIfNeeded();
  expect(await page.evaluate(() => [...document.querySelectorAll("#settings-career-notify *")].every((e) => e.getBoundingClientRect().right <= window.innerWidth + 1))).toBe(true);
  await partShot(page, "notify-settings-phone");
});

test("macOS: asks for permission when it hasn't, and points to System Settings when denied", async ({ page }) => {
  const f = notifyFake({ platform: "macos", permission: "notAsked" });
  await open(page, { section: "settings", handle: f.handle });
  await settingsPart(page, "notifications");
  await expect(part(page)).toContainText(/macOS asks once whether Loner-\u2060?Strike may show notifications/);
  await expect(sw(page, "Keep Loner-Strike running in the menu bar while a Real time career is active")).toBeVisible();
  await part(page).getByRole("button", { name: "Allow notifications" }).click();
  await expect.poll(() => f.posts.some((p) => p.permission)).toBe(true);
  const g = notifyFake({ platform: "macos", permission: "denied" });
  await open(page, { section: "settings", handle: g.handle });
  await settingsPart(page, "notifications");
  await expect(part(page)).toContainText(/Turn them on in System Settings › Notifications › Loner-\u2060?Strike/);
  await expect(part(page).getByRole("button", { name: "Open System Settings" })).toBeVisible();
  await partShot(page, "notify-settings-mac-denied");
});

/** Career's answers (the list names the view's career) plus the notifications' */
function careerFake(viewName: string, n = notifyFake({ realtime: true })) {
  const view = fixture(viewName);
  const list = fixture("list");
  list.careers[0].id = view.career.id;
  return {
    n,
    handle: (path: string, post: boolean, body: unknown) => {
      const own = n.handle(path, post, body);
      if (own !== undefined) return own;
      if (path === "/api/career") return list;
      if (path.startsWith("/api/career/")) return view;
      return undefined;
    },
  };
}

test("Career › Settings: the notifications line links to Settings, and Real time has the tray switch", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("ls.career.inside", "1");
    localStorage.setItem("ls.career.tab", "settings");
  });
  const f = careerFake("realtime");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await expect(page.getByText("Notifications: 5 of 10 kinds on.")).toBeVisible();
  const keep = page.getByRole("switch", { name: "Keep Loner-Strike running in the tray while a Real time career is active" });
  await expect(keep).toHaveAttribute("aria-checked", "false");
  await keep.click();
  expect(f.n.posts.at(-1)).toEqual({ tray: true });
  await shot(page, "notify-career-settings");
  await page.getByRole("button", { name: "Notification settings" }).click();
  await expect(page.locator("#settings-career-notify")).toBeVisible();
  expect(errors).toEqual([]);
});

test("a clicked notification opens its page: the Locker room on its channel", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("ls.career.inside", "1");
    localStorage.setItem("ls.career.tab", "week");
  });
  const f = careerFake("calling");
  let link: string | null = "career:c-20430-1:locker:#find-a-scrim";
  const handle = (path: string, post: boolean, body: unknown) => {
    // (the app hands the clicked notification's page once: deeplink.rs)
    if (path === "/api/app/deep-link") {
      const l = link;
      link = null;
      return { open: l };
    }
    return f.handle(path, post, body);
  };
  const { errors } = await open(page, { section: "play", handle });
  await expect(page.locator(".career-irc-chan[aria-current=true]")).toHaveText(/find-a-scrim/);
  // and a night's page from the app's nudge while it runs
  link = "career:c-20430-1:night:w1";
  await page.evaluate(() => window.dispatchEvent(new CustomEvent("ls-open")));
  await expect(page.locator(".wk-nightpage, .wk-matchpage")).toBeVisible();
  // (anything else is ignored)
  link = "career:c-20430-1:settings:../x";
  await page.evaluate(() => window.dispatchEvent(new CustomEvent("ls-open")));
  await page.waitForTimeout(300);
  expect(errors).toEqual([]);
});

test("the phone page shows the same reminders and the next night, a tap from their pages", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 900 });
  const f = careerFake("calling");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  // (on the computer: the notifications themselves, no card)
  await expect(page.locator(".career-reminders")).toHaveCount(0);
  // the phone: the same page from another address (once the computer's page has all its files: a
  // page file still on its way when the goto cuts it off fails in WebKit, and the page's one
  // reload for a missing file, lazyPage, would interrupt the goto)
  await page.waitForLoadState("networkidle");
  const url = new URL(page.url());
  await page.goto(`${url.protocol}//phone.localhost:${url.port}/`);
  const card = page.locator(".career-reminders").first();
  await expect(card).toBeVisible();
  await expect(card).toContainText("Up next");
  await expect(card).toContainText("Match night vs Rampage Gaming on de_dust2");
  await expect(card).toContainText("Mara in #ascension wants an answer.");
  await shot(page, "notify-phone");
  await card.getByRole("button", { name: /wants an answer/ }).click();
  await expect(page.locator(".career-irc-chan[aria-current=true]")).toHaveText(/ascension|clan/i);
  expect(errors).toEqual([]);
});
