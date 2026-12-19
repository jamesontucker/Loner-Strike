// Bot voices on a Linux server (ServerBotVoices.tsx, its AI & voice tab), with the whole fake app
// behind it (fake-app/fake-api.ts) and this server's bot voices answered here: the pack, live lines
// tested before they turn on ("Testing this server…", then on or off with the measured reason and Test
// again), paused while the server is busy (with the chip on the server's page), and an update's re-test.
//   npx playwright test -c tests/bots.config.ts server-bot-voices
// LS_SHOTS=<folder> also saves pictures of each state.
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

type Body = Record<string, unknown>;
const LIVE0 = { on: false, state: "off", bytes: 2333984928, device: "auto", usableMs: 3000, pausedMs: null, test: null, page: "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice" };
const st = (live: Body = {}, more: Body = {}) => ({ linux: true, pack: { on: true, voices: 245, bytes: 52994755 }, live: { ...LIVE0, ...live }, setup: null, setup_failed: null, ...more });
const test0 = { verdict: "ok", ms: 840, linesOk: 3, place: "gpu: NVIDIA GeForce RTX 4000 SFF Ada, 18500 MB free", framesAlone: 3.4, framesWhile: 3.5, at: 1765400000, afterUpdate: false, before: null };
const slowTest = { ...test0, verdict: "slow", ms: 9200, linesOk: 2, place: "cpu", framesAlone: 3.41, framesWhile: 3.9 };

/** The app with server s3 (the Linux one) answering `bv` for its bot voices; POSTs answered by `post` */
async function app(page: Page, bv: () => Body, o: { post?: (b: Body) => Promise<Body> | Body; paused?: number } = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: Body[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Body | null) : null;
    if (url.pathname === "/api/servers/s3/botvoice") {
      if (post) {
        posts.push(body ?? {});
        return r.fulfill({ json: o.post ? await o.post(body ?? {}) : bv() });
      }
      return r.fulfill({ json: bv() });
    }
    const target = (await req.headerValue("x-target")) || null;
    let a = answer(url.pathname, post, body, target === "local" ? null : target) ?? {};
    // (the list says when the game paused live lines)
    if (url.pathname === "/api/servers" && o.paused != null && Array.isArray((a as { servers?: Body[] }).servers)) {
      a = { ...a, servers: (a as { servers: Body[] }).servers.map((s) => (s.id === "s3" ? { ...s, bot_voice_paused: o.paused } : s)) };
    }
    return r.fulfill({ json: a });
  });
  await page.addInitScript(() => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", "play");
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
  });
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  const host = page.locator("aside").locator(".hub-head", { hasText: "Host" });
  if (!(await page.locator("aside .side-server").first().isVisible().catch(() => false))) await host.click();
  await page.locator("aside .side-server", { hasText: "Surf EU" }).click();
  await expect(page.locator(".server-title")).toContainText("Surf EU");
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab("ai" as never)));
  await expect(block(page)).toBeVisible();
  return { errors, posts };
}
const block = (page: Page) => page.getByRole("region", { name: "Bot voices", exact: true });
const live = (page: Page) => block(page).locator(".bv-live");
async function shot(page: Page, name: string, top = false) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  if (!top) await live(page).scrollIntoViewIfNeeded().catch(() => {});
  await page.screenshot({ path: `${process.env.LS_SHOTS}/server-bot-voices-${name}-${page.viewportSize()!.width}.png` });
}

const STATES: [string, Body, string, boolean, boolean][] = [
  // name, answer, live status, switch on, Test again shown
  ["never-tested", st(), "Off. Turn on to test this server for live lines (it downloads the voice model, 2.3 GB) and hear bots say anything. Until then they say pack lines and type the rest.", false, false],
  ["testing", st({ state: "testing" }, { setup: { pack: true, live: true, step: "model", percent: 37, update: false } }), "Testing this server…", true, false],
  ["too-slow", st({ state: "slow", test: slowTest }), "This server made a line in 9.2 s (needs 3 s or less). Live lines can't run well here; bots use pack lines.", false, true],
  ["frames", st({ state: "frames", test: { ...slowTest, verdict: "frames", ms: 2100, framesAlone: 3.4, framesWhile: 11.8 } }), "Making lines here slowed the server's frames (3.4 ms to 11.8 ms). Live lines can't run well here; bots use pack lines.", false, true],
  ["ready", st({ on: true, state: "ready", test: test0 }), "On. Ready on NVIDIA GeForce RTX 4000 SFF Ada. A line takes about 0.8 s.", true, false],
  ["paused", st({ on: true, state: "paused", pausedMs: 14.2, test: test0 }), "Paused: server busy (frame time 14.2 ms). Bots use pack lines until it calms down.", true, false],
  ["paused-update", st({ on: true, state: "paused-update", test: { ...slowTest, afterUpdate: true, before: test0 } }), "Paused: re-tested after the update. This server made a line in 9.2 s (needs 3 s or less). Live lines can't run well here; bots use pack lines.", true, true],
];

for (const [name, bv, says, on, again] of STATES) {
  test(`server bot voices: ${name}`, async ({ page }) => {
    const { errors } = await app(page, () => bv);
    // (a paused line has its "why" after it)
    await expect(live(page).locator(".sc-status").first()).toHaveText(name === "paused" ? new RegExp(`^${says.replace(/[().]/g, "\\$&")}`) : says);
    await expect(live(page).getByRole("switch", { name: "Live lines" })).toHaveAttribute("aria-checked", String(on));
    await expect(live(page).getByRole("button", { name: "Test again" })).toHaveCount(again ? 1 : 0);
    if (name === "testing") await expect(live(page).locator("progress")).toHaveAttribute("value", "37");
    if (name === "paused") await expect(live(page).locator(".info, [aria-label]").first()).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await shot(page, name);
    expect(errors).toEqual([]);
  });
}

test("turning live lines on asks with the size, tests the server, and stays off when it's too slow", async ({ page }) => {
  let now: Body = st();
  let release: () => void = () => {};
  const gate = new Promise<void>((r) => (release = r));
  const { posts, errors } = await app(page, () => now, {
    post: async () => {
      // (the test is running on the server: the page says so while it waits)
      now = st({ state: "testing" }, { setup: { pack: true, live: true, step: "test", percent: null, update: false } });
      await gate;
      now = st({ state: "slow", test: slowTest });
      return now;
    },
  });
  await live(page).getByRole("switch", { name: "Live lines" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Live lines download the voice model (2.3 GB) onto the server and test how fast it makes lines there (it needs 3 s or less a line).");
  await dialog.getByRole("button", { name: "Download and test" }).click();
  await expect(live(page).locator(".sc-status").first()).toHaveText("Testing this server…");
  await expect(live(page).getByRole("switch", { name: "Live lines" })).toHaveAttribute("aria-checked", "true");
  await shot(page, "flow-testing");
  release();
  await expect(live(page).locator(".sc-status").first()).toHaveText(/^This server made a line in 9\.2 s \(needs 3 s or less\)/);
  await expect(live(page).getByRole("switch", { name: "Live lines" })).toHaveAttribute("aria-checked", "false");
  await expect(page.getByText("Live lines stay off: this server is too slow for them")).toBeVisible();
  expect(posts).toEqual([{ live: true }]);
  // Test again tests again (and asks again: it downloads again)
  await live(page).getByRole("button", { name: "Test again" }).click();
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  expect(errors).toEqual([]);
});

test("the voice pack switch posts, and the off switch takes live lines off without asking", async ({ page }) => {
  const { posts } = await app(page, () => st({ on: true, state: "ready", test: test0 }));
  await live(page).getByRole("switch", { name: "Live lines" }).click();
  await expect.poll(() => posts.length).toBe(1);
  expect(posts[0]).toEqual({ live: false });
  await block(page).getByRole("switch", { name: "Bots talk on the mic" }).click();
  await expect.poll(() => posts.length).toBe(2);
  expect(posts[1]).toEqual({ pack: false });
});

test("a busy server's page has the paused chip, with why", async ({ page }) => {
  await app(page, () => st({ on: true, state: "paused", pausedMs: 14.2, test: test0 }), { paused: 14.2 });
  const chip = page.locator(".server-title .bv-paused-chip");
  await expect(chip).toContainText("Live lines paused");
  // (its ⓘ, clicked for real: a swallowed click that came too early left the why unshown)
  await chip.locator(".info-btn").click();
  await expect(page.getByText(/The server is busy \(frame time 14\.2 ms\)/).first()).toBeVisible();
  await shot(page, "chip", true);
});

test("a server on this computer points to the Bots page", async ({ page }) => {
  // (the fake's s1 is on this computer: the AI & voice tab shows no server bot voices block for it)
  await app(page, () => ({ linux: false }));
  await expect(block(page)).toContainText("This server is on this computer: it uses the bot voices from the Bots page.");
});
