// The Bots page's tabs, Bots and AI & voice, with every request faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { ai, AI_ON, botsTab, botsTabOpen, ON, open, PLAYING, shot as picture, voice, type Fake } from "./app-fakes";
import ZH_BOTS from "../src/locales/zh-CN/bots.json" with { type: "json" };

const tab = (page: Page, name: string) => botsTab(page, name);
const block = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
const shot = (page: Page, name: string) => picture(page, `bots-${name}`);
/** Where each section and its rows start, to see that nothing moves. */
const places = (page: Page) => page.locator(".bots-nav .settings-nav, .talk-block, .talk-block .setting-line, .ai-conv > details, .settings-group, .talk-fold").evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().top)));

const STATES: [string, Fake, string, string][] = [
  ["not-set-up", {}, "Off", "Off"],
  ["off", { voice: voice(true), ai: ai(true) }, "Off", "Off"],
  ["ready", { voice: voice(true, ON), ai: ai(true, AI_ON("waiting")) }, "On. It listens when you host a game from Play.", "On. It starts when you play."],
  ["in-game", { live: true, voice: voice(true, { ...PLAYING, level: 0.4, heard: ["rush b", "flash for me"] }), ai: ai(true, AI_ON("ready")) }, "Ready: hold C to talk", "Ready. Bots write their own replies."],
];
for (const [name, fake, voiceSays, aiSays] of STATES) {
  test(`AI & voice: ${name}`, async ({ page }) => {
    const { errors } = await open(page, fake);
    await shot(page, `tab-bots-${name}`);
    await tab(page, "AI & voice").click();
    await expect(block(page, "Talk to the bots").locator(".sc-status").first()).toHaveText(voiceSays);
    await expect(block(page, "AI Conversation").locator(".sc-status").first()).toHaveText(aiSays);
    // in this order: what bots say, then what you say to them (ux-a-120: the list's order)
    expect(await page.locator(".talk-block h3, .settings-group h3, .talk-fold > summary").allInnerTexts()).toEqual([expect.stringContaining("AI Conversation"), expect.stringContaining("Bot voices"), expect.stringContaining("Talk to the bots"), "What you can tell the bots", "How bots respond"]);
    const rows = block(page, "How bots respond").locator(".setting .name");
    for (const [i, t] of ["Bots follow orders", "Typed chat", "Bots answer your chat", "Show what voice heard", "Bots remember you"].entries()) await expect(rows.nth(i)).toContainText(t);
    // the language and speech model are folded once set up, and say nothing about 1 GB
    const speech = page.locator(".play-voice details.advanced").first();
    expect(await speech.evaluate((d: HTMLDetailsElement) => d.open)).toBe(name === "not-set-up");
    await expect(page.locator(".play-voice")).not.toContainText("1 GB");
    await expect(page.locator(".talk-fold dl")).toBeHidden();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await shot(page, name);
    expect(errors).toEqual([]);
  });
}

test("the Bots tab points to AI & voice, with how it's set", async ({ page }) => {
  await open(page, { voice: voice(true, ON), ai: ai(true, AI_ON("waiting")) });
  const talking = block(page, "Talking");
  await expect(talking.locator(".bot-talk button")).toHaveText(["AI & voice", "Voice: on, hold C", "AI Conversation: Full"]);
  await expect(talking).not.toContainText("Typed chat");
  await expect(page.locator(".bots-view").getByText("What you can tell the bots")).toHaveCount(0);
  await talking.getByRole("button", { name: "Voice: on, hold C" }).click();
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "ai");
  // remembered; the Bots tab opens at its top with the heading and the list where they were
  // (measured once the page is back: before, the AI & voice part was scrolled to, and the list,
  // sticky, sat higher, as soon as that scroll beat the measuring, as in WebKit on a busy PC)
  const side = page.locator("aside");
  await side.getByRole("button", { name: "Quick play", exact: true }).click();
  await side.getByRole("button", { name: "Bots", exact: true }).click();
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "ai");
  const head = page.locator("main h2").first();
  const at = [await head.boundingBox(), await tab(page, "Bots").boundingBox()];
  await tab(page, "Bots").click();
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "bots");
  expect([await head.boundingBox(), await tab(page, "Bots").boundingBox()]).toEqual(at);
});

test("the Bots tab's filter finds what's on AI & voice", async ({ page }) => {
  await open(page);
  const find = page.locator(".content input[type=search]");
  await find.fill("voice heard");
  await expect(block(page, "AI & voice").getByText("Show what voice heard")).toBeVisible();
  await find.fill("microphone");
  await page.locator(".bot-talk").getByRole("button", { name: "AI & voice" }).click();
  await expect(block(page, "Talk to the bots")).toBeVisible();
});

test("nothing moves when a status changes", async ({ page }) => {
  const { fake } = await open(page, { live: true, voice: voice(true, ON), ai: ai(true, AI_ON("waiting")) });
  await tab(page, "AI & voice").click();
  const says = block(page, "Talk to the bots").locator(".sc-status").first();
  await expect(says).toContainText("On. It listens");
  await expect(block(page, "How bots respond")).toBeVisible();
  const was = await places(page);
  for (const [v, a, text] of [
    [{ ...PLAYING, ready: false }, "starting", "Starting to listen"],
    [PLAYING, "ready", "Ready: hold C to talk"],
    [{ ...PLAYING, talking: true, heard: ["rush b", "everyone come with me to long and flash for me please", "somebody drop me an AWP"], log: ["x"] }, "ready", "Hearing you"],
    [{ ...PLAYING, silent: true }, "ready", "No sound from the microphone"],
    [{ ...ON, installing: true, progress: 0.43 }, "waiting", "43%"],
    [{ mode: "off" }, "off", "Off"],
  ] as [object, string, string][]) {
    fake.voice = voice(true, v);
    fake.ai = ai(true, { ...AI_ON(a), enabled: a !== "off" });
    await expect(says).toContainText(text, { timeout: 8000 });
    expect(await places(page), text).toEqual(was);
  }
});

// (no voice commands here: a processor without AVX2, or a build without ls-voice's microphone)
test("a game not set up, and a computer without voice commands, still make sense", async ({ page }) => {
  await open(page, { noCore: true, voice: voice(false, { supported: false }) });
  await expect(page.locator(".bot-talk")).toHaveCount(0);
  await tab(page, "AI & voice").click();
  await expect(page.getByText("Voice commands from your microphone work in the Windows and Mac apps.")).toBeVisible();
  await expect(page.getByRole("switch", { name: "Use AI Conversation" })).toBeVisible();
  await expect(page.locator(".bots-view").getByText("How bots respond")).toHaveCount(0);
  await shot(page, "no-voice-no-game");
});

test("a phone says voice is at the computer", async ({ page, baseURL }) => {
  // (any name but this computer's is a phone to the page)
  await page.route("http://phone.test/**", async (r) => {
    const u = new URL(r.request().url());
    await r.fulfill({ response: await r.fetch({ url: `${baseURL}${u.pathname}${u.search}` }) });
  });
  const go = page.goto.bind(page);
  page.goto = (() => go("http://phone.test/")) as typeof page.goto;
  await open(page, { voice: voice(true, ON), ai: ai(true) });
  await expect(page.locator(".bot-talk button")).toHaveText(["AI & voice", "AI Conversation: off"]);
  await tab(page, "AI & voice").click();
  await expect(block(page, "Talk to the bots")).toContainText("Do that on the computer running");
  await expect(block(page, "How bots respond")).toBeVisible();
});

test("the plan trail is off by default outside Career and Practice, under Bots use tactics, and turns on", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, { posts });
  const orders = block(page, "Orders & teamwork");
  // (polled: the block's rows arrive with the game's settings, and allInnerTexts doesn't wait; one
  // row there and the other not yet was a red in WebKit under load)
  await expect
    .poll(async () => {
      const names = await orders.locator(".setting .name").allInnerTexts();
      const plans = names.findIndex((n) => n.includes("Bots use tactics"));
      return plans >= 0 && !!names[plans + 1]?.includes("Plan trail");
    })
    .toBe(true);
  const trail = orders.getByRole("group", { name: "Plan trail" });
  await expect(trail.getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
  await shot(page, "plan-trail");
  await trail.getByRole("button", { name: "On" }).click();
  await expect.poll(() => posts.some(([, body]) => JSON.stringify(body).includes("gm_trail"))).toBe(true);
});

// AI Conversation outside a game (aiKeepAlive.ts): the Try it sheet keeps the model up while it's
// open (a start, then a keep-alive every 20 s), stops it as soon as it's closed, and stops it after
// two minutes in a minimized or hidden window, starting it again when the window shows.

const tryCalls = (posts: [string, Record<string, unknown>][], from = 0) => posts.slice(from).filter(([p]) => p.startsWith("/api/smartchat/try/"));
const hideWindow = (page: Page, hidden: boolean) =>
  page.evaluate((h) => {
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => (h ? "hidden" : "visible") });
    document.dispatchEvent(new Event("visibilitychange"));
  }, hidden);

test("Try it: kept up while open, stopped when closed and after two minutes hidden", async ({ page, browserName }) => {
  // (WebKit's fake clock is slower: the 41 s of keep-alives alone take about 8 s there)
  test.slow(browserName === "webkit");
  await page.clock.install();
  // (runFor where each tick counts, the two keep-alives; fastForward over the long waits: runFor fires
  // every 4 s status poll on the way, and WebKit's page takes 12-15 s of real time per two minutes,
  // past the test's timeout. The hidden window's stop is one 2-minute timer: a jump fires it the same)
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, { ai: ai(true, AI_ON("waiting")), posts });
  await tab(page, "AI & voice").click();
  await page.getByRole("button", { name: "Try it" }).first().click();
  // opened: a start (not a keep-alive), then a keep-alive every 20 s (React's development mode mounts it
  // twice: start, stop, start)
  await expect.poll(() => tryCalls(posts).at(-1)).toEqual(["/api/smartchat/try/start", { model: "full" }]);
  let at = posts.length;
  await page.clock.runFor(41_000);
  await expect.poll(() => tryCalls(posts, at).length).toBe(2);
  expect(tryCalls(posts, at)).toEqual([
    ["/api/smartchat/try/start", { model: "full", keep: true }],
    ["/api/smartchat/try/start", { model: "full", keep: true }],
  ]);
  // minimized: still kept for a while (a quick look elsewhere doesn't reload the model)...
  at = posts.length;
  await hideWindow(page, true);
  await page.clock.fastForward(100_000);
  expect(tryCalls(posts, at).every(([p]) => p === "/api/smartchat/try/start")).toBe(true);
  // ...then stopped after two minutes, and no more keep-alives while it stays hidden
  await page.clock.fastForward(25_000);
  await expect.poll(() => tryCalls(posts, at).filter(([p]) => p === "/api/smartchat/try/stop").length).toBe(1);
  at = posts.length;
  await page.clock.fastForward(120_000);
  expect(tryCalls(posts, at)).toEqual([]);
  // shown again: started again at once
  await hideWindow(page, false);
  await expect.poll(() => tryCalls(posts, at)).toEqual([["/api/smartchat/try/start", { model: "full" }]]);
  // hidden for a moment only: nothing stops
  at = posts.length;
  await hideWindow(page, true);
  await page.clock.fastForward(30_000);
  await hideWindow(page, false);
  await page.clock.fastForward(120_000);
  expect(tryCalls(posts, at).some(([p]) => p === "/api/smartchat/try/stop")).toBe(false);
  // closed: stopped at once, and nothing after (a keep-alive sent before the close can be recorded after `at`
  // on a busy machine: only keep-alives may come before the stop)
  at = posts.length;
  await page.keyboard.press("Escape");
  await expect.poll(() => tryCalls(posts, at).filter(([p]) => p === "/api/smartchat/try/stop").length).toBe(1);
  const closed = tryCalls(posts, at);
  const stop = closed.findIndex(([p]) => p === "/api/smartchat/try/stop");
  expect(closed.slice(0, stop).every(([p, b]) => p === "/api/smartchat/try/start" && b.keep === true)).toBe(true);
  expect(closed.slice(stop + 1)).toEqual([]);
  at = posts.length;
  await page.clock.fastForward(60_000);
  expect(tryCalls(posts, at)).toEqual([]);
});

// The languages the chosen model writes, under its name: Full lists them; Light says English, and that other
// languages get the written replies; on Linux with the app in Chinese, Japanese or Korean, that the Linux game can't show that chat
test("AI Conversation: Full lists the languages it writes", async ({ page }) => {
  const { errors } = await open(page, { ai: ai(true, AI_ON("ready")) });
  await tab(page, "AI & voice").click();
  const langs = block(page, "AI Conversation").locator(".sc-langs");
  await expect(langs).toHaveCount(1);
  // (the names are the browser's own: Chromium on Windows says "Chinese (Simplified)" and "Portuguese (Brazil)")
  await expect(langs).toHaveText(/^Writes English, (Simplified Chinese|Chinese \(Simplified\)), German, Spanish, (Brazilian Portuguese|Portuguese \(Brazil\)), Ukrainian, Polish,? and Russian\.$/);
  await shot(page, "ai-langs-full");
  expect(errors).toEqual([]);
});

test("AI Conversation: Light writes English, the rest get written replies", async ({ page }) => {
  const tiers = ["light", "full"].map((tier) => ({ tier, model: tier, name: tier, size: 1e9, downloaded: true, recommended: false, slow: false }));
  const { errors } = await open(page, { ai: ai(true, { ...AI_ON("ready"), model: "light", choice: { current: "light", tiers } }) });
  await tab(page, "AI & voice").click();
  await expect(block(page, "AI Conversation").locator(".sc-langs")).toHaveText("Writes English. Players chatting in other languages get the usual written replies.");
  await shot(page, "ai-langs-light");
  expect(errors).toEqual([]);
});

test.describe("on Linux", () => {
  test.use({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120 Safari/537.36" });
  test("AI Conversation: with the app in Chinese, the Linux game can't show that chat", async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("ls.lang", "zh-CN"));
    // (section given: the page's heading is in Chinese, so open() doesn't look for "Bots")
    const { errors } = await open(page, { section: "bots", ai: ai(true, AI_ON("ready")) });
    await page.locator('.bots-nav .settings-nav [data-part="ai:chat"]').click();
    await expect(page.locator(".sc-langs")).toHaveCount(2);
    // (in the app's language: Chinese since the 2.0 translations)
    await expect(page.locator(".sc-langs").last()).toHaveText(ZH_BOTS.smartChat.linuxNoCjk);
    await shot(page, "ai-langs-linux-zh");
    expect(errors).toEqual([]);
  });
  test("AI Conversation: in English on Linux, no note", async ({ page }) => {
    const { errors } = await open(page, { ai: ai(true, AI_ON("ready")) });
    await tab(page, "AI & voice").click();
    await expect(page.locator(".sc-langs")).toHaveCount(1);
    expect(errors).toEqual([]);
  });
});

// Light or Full in the Model row, not folded (U-046): what each is good at, its size, the one for this
// PC; a pick that has to download asks first. The fold keeps the download, Remove and the order model.
test("AI Conversation: Light or Full in the Model row, with what each is, a download asked first", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const tiers = [
    { tier: "light", model: "light", name: "AI Conversation Light", size: 547e6, downloaded: true, recommended: false, slow: false },
    { tier: "full", model: "full", name: "AI Conversation Full", size: 1.323e9, downloaded: false, recommended: true, slow: false },
  ];
  const info = ai(true, { model: "light", choice: { current: "light", tiers } });
  const { errors } = await open(page, { posts, ai: info, answers: { "/api/smartchat/set": info } });
  await tab(page, "AI & voice").click();
  const conv = block(page, "AI Conversation");
  const pick = conv.getByRole("radiogroup", { name: "Model" });
  await expect(pick).toBeVisible();
  await expect(conv.locator("details.advanced").getByRole("radiogroup")).toHaveCount(0);
  await expect(conv.locator("details.advanced > summary")).toHaveText("Model files");
  await expect(pick.getByRole("radio", { name: /^Light/ })).toBeChecked();
  const full = pick.getByRole("radio", { name: /^Full/ });
  await expect(full).toHaveAccessibleName(/1\.3\sGB/);
  await expect(full).toHaveAccessibleName(/in other languages too/);
  await expect(full).toHaveAccessibleName(/slower on the processor/);
  await expect(full).toHaveAccessibleName(/Recommended for this computer/);
  await expect(pick.getByRole("radio", { name: /^Light/ })).toHaveAccessibleName(/Writes English only/);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await shot(page, "ai-model-row");
  // Full isn't here yet: asked first; Cancel sends nothing
  await full.click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText(/Full is a 1\.3\sGB download\./);
  await shot(page, "ai-model-pick-ask");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toHaveCount(0);
  expect(posts.filter(([p]) => p === "/api/smartchat/set")).toEqual([]);
  await expect(pick.getByRole("radio", { name: /^Light/ })).toBeChecked();
  await full.click();
  await page.getByRole("alertdialog").getByRole("button", { name: /^Download \(1\.3\sGB\)$/ }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/smartchat/set")).toEqual([["/api/smartchat/set", { model: "full" }]]);
  expect(errors).toEqual([]);
});

test("AI Conversation: a model that's here switches at once, nothing asked", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const tiers = ["light", "full"].map((tier) => ({ tier, model: tier, name: `AI Conversation ${tier}`, size: tier === "full" ? 1.323e9 : 547e6, downloaded: true, recommended: tier === "full", slow: false }));
  const info = ai(true, { choice: { current: "full", tiers } });
  const { errors } = await open(page, { posts, ai: info, answers: { "/api/smartchat/set": info } });
  await tab(page, "AI & voice").click();
  await block(page, "AI Conversation").getByRole("radiogroup", { name: "Model" }).getByRole("radio", { name: /^Light/ }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/smartchat/set")).toEqual([["/api/smartchat/set", { model: "light" }]]);
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("Memory says what it's opening while it loads", async ({ page }) => {
  await page.route((u) => u.pathname.includes("/views/botmemory/BotMemory"), async (r) => {
    await new Promise((done) => setTimeout(done, 1500));
    await r.continue();
  });
  const { errors } = await open(page);
  await tab(page, "Memory").click();
  await expect(page.getByText("Opening Memory…")).toBeVisible();
  await expect(page.getByText("Opening Memory…")).toHaveCount(0, { timeout: 10_000 });
  expect(errors).toEqual([]);
});

// 2.0.1 upgrade (RC201): a 2.0.0 player on Full v6, with v8 not downloaded yet. The older model runs (the app's
// smartchat runnable()), so the block says so instead of "isn't downloaded", and offers the update by the status: the
// same download Settings › Downloads & features starts (/api/features/get), with its busy label; once it's going, the
// Light/Full choice shows its progress. The Bots tab's line says an update is there.
const FULL_LANGS = ["en", "zh-CN", "de", "es", "pt-BR", "uk", "pl", "ru"];
const olderInfo = (o: object = {}) => {
  const base = ai(false);
  const tiers = [
    { tier: "light", model: "light", name: "AI Conversation Light", size: 547e6, downloaded: false, older: false, recommended: false, slow: false },
    { tier: "full", model: "full", name: "AI Conversation Full", size: 1.323e9, downloaded: false, older: true, recommended: true, slow: false },
  ];
  const v6 = { ...base.models[1], id: "loner-chatty-full-v6", downloaded: true, langs: FULL_LANGS };
  return ai(false, { ...AI_ON("waiting"), status: { state: "waiting", reason: null, running: null, trial: false }, older: { id: v6.id, name: v6.name, size: v6.size, langs: FULL_LANGS }, models: [...base.models, v6], choice: { current: "full", tiers }, ...o });
};
test("AI Conversation: on the older model, the update is offered by the status", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const going = olderInfo({ download: { id: "full", percent: 12, got: 160e6, total: 1.323e9, done: false, error: null, turn_on: ["play"], choose: ["play"] } });
  const f: Fake = { posts, ai: olderInfo(), slow: { "/api/features/get": 900 } };
  f.handle = (path, post) => {
    if (path === "/api/features/get" && post) {
      f.ai = going;
      return { ok: true };
    }
  };
  const { errors } = await open(page, f);
  await expect(block(page, "Talking").locator(".bot-talk button").last()).toHaveText("AI Conversation: Full, update available");
  await tab(page, "AI & voice").click();
  const conv = block(page, "AI Conversation");
  // on, and running: not "isn't downloaded"
  await expect(conv.locator(".sc-status").first()).toHaveText("On. It starts when you play.");
  await expect(conv).not.toContainText("isn't downloaded");
  await expect(conv.locator(".sc-update")).toContainText("Bots use the older version of this model until you download the update.");
  const update = conv.locator(".sc-update").getByRole("button", { name: /^Download update \(1\.3\sGB\)$/ });
  await expect(update).toBeVisible();
  await expect(conv.getByRole("radiogroup", { name: "Model" }).getByRole("radio", { name: /^Full/ })).toHaveAccessibleName(/Older version downloaded/);
  await expect(conv.getByRole("button", { name: "Try it" })).toBeEnabled();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await shot(page, "ai-older");
  await update.click();
  await expect(conv.locator(".sc-update").getByRole("button", { name: "Downloading…" })).toBeDisabled();
  await expect.poll(() => posts.filter(([p]) => p === "/api/features/get")).toEqual([["/api/features/get", { ai: "full" }]]);
  // going: the button gives way to the choice's progress; still on, on the older model
  await expect(conv.locator(".sc-update")).toHaveCount(0);
  await expect(conv.locator(".sc-choice .sc-progress")).toHaveText(/Downloading Full… 12% of 1\.3\sGB\. It switches when that's done\./);
  await expect(conv.locator(".sc-status").first()).toHaveText("On. It starts when you play.");
  await shot(page, "ai-older-updating");
  expect(errors).toEqual([]);
});

test("AI Conversation: on with no model downloaded, its download is by the status", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const tiers = ["light", "full"].map((tier) => ({ tier, model: tier, name: `AI Conversation ${tier}`, size: tier === "full" ? 1.323e9 : 547e6, downloaded: false, recommended: tier === "full", slow: false }));
  const { errors } = await open(page, { posts, ai: ai(false, { ...AI_ON("missing"), choice: { current: "full", tiers } }), answers: { "/api/features/get": { ok: true } } });
  await tab(page, "AI & voice").click();
  const conv = block(page, "AI Conversation");
  await expect(conv.locator(".sc-status").first()).toHaveText("On, but its model isn't downloaded. Bots use their written lines until you download it.");
  await expect(conv.locator(".sc-update")).not.toContainText("older version");
  await conv.locator(".sc-update").getByRole("button", { name: /^Download \(1\.3\sGB\)$/ }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/features/get")).toEqual([["/api/features/get", { ai: "full" }]]);
  await shot(page, "ai-missing-download");
  expect(errors).toEqual([]);
});
