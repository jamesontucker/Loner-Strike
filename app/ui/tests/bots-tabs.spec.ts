// The Bots page's tabs, Bots and AI & voice, with every request faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";

const set = (cvar: string, name: string, values: string, labels: string, value: string) => ({ cvar, name, cat: 1, scope: 1, value, values, labels, visible: 1 });
const SETTINGS = [
  set("bot_difficulty", "Difficulty", "0 1 2 3", "Easy|Normal|Hard|Expert", "2"),
  set("bot_chatter", "Voice callouts", "normal minimal radio off", "Normal|Minimal|Radio only|Off", "normal"),
  set("gm_botchat", "Typed chat", "0 1 2 3", "Off|Now and then|Normal|Chatty", "2"),
  set("gm_botchat_humans", "Bots answer your chat", "1 0", "On Off", "1"),
  set("gm_botchat_obey", "Bots follow orders", "0 1 2 3", "Rarely|Their own way|Mostly|Always", "2"),
  set("bot_defer_to_human", "Bots let you lead", "0 1", "Off On", "0"),
  set("gm_voice_heard", "Show what voice heard", "0 1", "Off On", "0"),
  set("gm_clans", "Clans", "0 1", "Off On", "0"),
];
const MODES = [{ id: "classic", name: "Classic", desc: "", flags: "", own: false }];
const STATE = { mode: "classic", map: "de_dust2", nav: 1, career: 0, navbatch: 0, navleft: 0, bots: 9, quota: 9, humans: 1, maxplayers: 16, timeleft: 600, presets: 0, addons_pending: 0, version: "1.2.0", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 20 };
const LIVE = { online: true, state: STATE, modes: MODES, settings: SETTINGS, addons: [], addonsets: [], players: [], presets: [], events: [], me: {} };
const ai = (have: boolean, o: object = {}) => ({
  enabled: false, model: "full", supported: true, download: null, status: { state: "off", reason: null, running: null, trial: false },
  models: ["light", "full"].map((id) => ({ id, name: id === "full" ? "Qwen 4B" : "Qwen 1.5B", size: id === "full" ? 2.6e9 : 1.1e9, speed: "", good_at: "", credit: "Alibaba", page: "", mode: "", downloaded: have, tier: id })),
  choice: { current: "full", tiers: ["light", "full"].map((tier) => ({ tier, model: tier, name: tier, size: tier === "full" ? 2.6e9 : 1.1e9, downloaded: have, recommended: tier === "full", slow: false })) },
  ...o,
});
const voice = (have: boolean, o: object = {}) => ({
  mode: "off", key: "c", picked_key: "c", voice_key: "c", mic: "", asked: have, supported: true, program: true, mac: true, installed: have, installing: false, progress: 0, install_error: null, model_bytes: 148e6, game: false, hosting: false,
  running: false, ready: false, talking: false, ptt: false, level: 0, metering: false, mic_name: "", heard: [], log: [], silent: false, error: null,
  choice: { lang: "auto", app_lang: "en", effective: "en", size: "base", cores: 10, sizes: [{ size: "base", bytes: 148e6, downloaded: have, recommended: true, slow: false }, { size: "small", bytes: 488e6, downloaded: false, recommended: false, slow: false }] },
  ...o,
});
const ON = { mode: "ptt" };
const PLAYING = { ...ON, game: true, hosting: true, running: true, ready: true };
const AI_ON = (state: string) => ({ enabled: true, model: "full", status: { state, reason: null, running: state === "ready" ? "full" : null, trial: false } });

type Fake = { live?: boolean; noCore?: boolean; voice?: object; ai?: object; phone?: boolean };
/** Opens the app on its Bots page; the returned object changes what's answered. */
async function open(page: Page, fake: Fake = {}) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const installed = fake.noCore ? [] : ["core", "foundation"];
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    const answer: Record<string, unknown> = {
      "/api/app": { version: "1.2.0", update: null, game: { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed }, bots: 9, lastmap: "de_dust2" },
      "/api/state": fake.live ? LIVE : { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: false },
      "/api/setup/scan": { installs: [{ hl: "/fake", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core"], foreign: false }] }], catalog: [], native_mac: false },
      "/api/app/start-options": { mode: "classic", modes: MODES.map((m) => ({ ...m, settings: {} })) },
      "/api/maps": [],
      "/api/app/saved-settings": post ? { ok: true } : { mode: "classic", map: "de_dust2", bots: 9, modes: MODES, settings: SETTINGS, addons: [], addonsets: [], foundation: true },
      "/api/smartchat": fake.ai ?? ai(false),
      "/api/playvoice": fake.voice ?? voice(false),
      "/api/playvoice/mics": { mics: [{ name: "USB Headset", default: true }] },
      "/api/servers": { servers: [] },
    };
    return r.fulfill({ json: answer[path] ?? {} });
  });
  await page.addInitScript(() => {
    localStorage.setItem("ls.section", "bots");
    localStorage.setItem("ls-seen-version", "1.2.0");
  });
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Bots", exact: true, level: 2 })).toBeVisible();
  return { errors, fake };
}
const tab = (page: Page, name: string) => page.locator(".bots-tabs").getByRole("tab", { name });
const block = (page: Page, name: string) => page.getByRole("region", { name, exact: true });
async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  // (the page scrolls inside the window: a tall one shows it all)
  await page.setViewportSize({ width: w.width, height: 1650 });
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/bots-${name}-${w.width}.png` });
  await page.setViewportSize(w);
}
/** Where each section and its rows start, to see that nothing moves. */
const places = (page: Page) => page.locator(".bots-tabs, .talk-block, .talk-block .setting-line, .ai-conv > details, .settings-group, .talk-fold").evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().top)));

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
    // in this order
    expect(await page.locator(".talk-block h3, .settings-group h3, .talk-fold > summary").allInnerTexts()).toEqual([expect.stringContaining("Talk to the bots"), expect.stringContaining("AI Conversation"), "How bots respond", "What you can tell the bots"]);
    const rows = block(page, "How bots respond").locator(".setting .name");
    for (const [i, t] of ["Bots follow orders", "Typed chat", "Bots answer your chat", "Show what voice heard"].entries()) await expect(rows.nth(i)).toContainText(t);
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
  await expect(page.getByText("What you can tell the bots")).toHaveCount(0);
  await talking.getByRole("button", { name: "Voice: on, hold C" }).click();
  await expect(tab(page, "AI & voice")).toHaveAttribute("aria-selected", "true");
  // remembered, and the heading and tabs stay where they were
  const at = await tab(page, "Bots").boundingBox();
  const side = page.locator("aside");
  await side.getByRole("button", { name: "Play", exact: true }).click();
  await side.getByRole("button", { name: "Bots", exact: true }).click();
  await expect(tab(page, "AI & voice")).toHaveAttribute("aria-selected", "true");
  await tab(page, "Bots").click();
  expect(await tab(page, "Bots").boundingBox()).toEqual(at);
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

test("a game not set up, and Linux, still make sense", async ({ page }) => {
  await open(page, { noCore: true, voice: voice(false, { supported: false }) });
  await expect(page.locator(".bot-talk")).toHaveCount(0);
  await tab(page, "AI & voice").click();
  await expect(page.getByText("Voice commands from your microphone work in the Windows and Mac apps.")).toBeVisible();
  await expect(page.getByRole("switch", { name: "Use AI Conversation" })).toBeVisible();
  await expect(page.getByText("How bots respond")).toHaveCount(0);
  await shot(page, "linux-no-game");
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
