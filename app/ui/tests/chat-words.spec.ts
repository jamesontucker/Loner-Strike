// Rotation & extras > Chat commands: the host's own words for chat commands. Every API call is
// mocked, so it runs against plain vite too.
//   npx playwright test chat-words --project=large --project=small
import { expect, test, type Page } from "@playwright/test";

const IDS = ["weapons", "use", "class", "abilities", "help", "welcome", "rtv", "nominate", "rtm", "votekick", "voteban", "report", "vip", "donate", "gm", "q", "guns", "shop", "squad", "heal", "gear", "vote", "ready", "notready", "score", "pause", "unpause", "jb", "w", "lr", "race", "zpmenu", "pbgun", "cp", "gc"];
const settings = {
  rotation_random: true, rtv_cycle: true,
  ads: { on: false, minutes: 5, random: false, prefix: "", messages: [], credit: true },
  afk: { on: false, spec: 120, kick: 180 }, ping: { on: false, max: 250, checks: 5 }, fastdl: "",
  joins: { on: false, country: true, skip_bots: true },
  votes: { kick: false, ban: false, percent: 60, min_players: 3, ban_minutes: 30, cooldown: 3, kick_bots: false },
  empty: { on: false, minutes: 10, map: "", mode: "" },
};

async function open(page: Page, start: Record<string, string[]>) {
  let words = start;
  const posts: { words?: Record<string, string[]>; reset?: boolean }[] = [];
  const reply = () => ({
    commands: [...IDS, ...Object.keys(words).filter((w) => !IDS.includes(w))].map((id) => ({ id, words: words[id] ?? [], ...(IDS.includes(id) ? {} : { other: true }) })),
    taken: ["weapons", "use", "class", "rtv", "gm", "help"], modes: [{ id: "csdm", name: "Deathmatch", words: ["guns"] }, { id: "laststand", name: "Last Stand", words: ["shop"] }],
    max: 16, max_bytes: 31, max_words: 5, plugin: true,
  });
  await page.route(/^https?:\/\/[^/]+\/(api|thumb)\//, (r) => r.fulfill({ json: {} }));
  await page.route(/\/api\/state(\?|$)/, (r) => r.fulfill({ json: {
    online: true,
    state: { mode: "classic", map: "de_dust2", nav: 1, career: 0, navbatch: 0, navleft: 0, bots: 5, quota: 5, humans: 1, maxplayers: 16, timeleft: 600, presets: 0, addons_pending: 0, version: "1.0.0", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 20, rounds_t: 0, rounds_ct: 0 },
    modes: [{ id: "classic", name: "Classic" }], settings: [], addons: [], addonsets: [], players: [], presets: [], events: [], me: {},
  } }));
  await page.route(/\/api\/servers(\?|$)/, (r) => r.fulfill({ json: { servers: [] } }));
  await page.route(/\/api\/setup\/scan(\?|$)/, (r) =>
    r.fulfill({ json: { installs: [{ hl: "/fake/Half-Life", kind: "crossover", bottle: "Steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core", "foundation"], foreign: false }] }], catalog: [], native_mac: false } }),
  );
  await page.route(/\/api\/app(\?|$)/, (r) =>
    r.fulfill({ json: { version: "1.0.0", game: { id: "cstrike", dir: "/fake/Half-Life/cstrike", hl: "/fake/Half-Life", dedicated: false, installed: ["core", "foundation"], outdated: [], unmanaged: [], unbuilt: [], others: [] } } }),
  );
  await page.route(/\/api\/extras(\?|$)/, (r) => r.fulfill({ json: { settings, modes: [], current_mode: "classic", plugin: true, dedicated: true, geoip: false, schedule: null, rotation: { file: "mapcycle.txt", main: [], main_error: null, modes: {} } } }));
  await page.route(/\/api\/maps(\?|$)/, (r) => r.fulfill({ json: [] }));
  await page.route(/\/api\/chatwords(\?|$)/, (r) => {
    if (r.request().method() === "POST") {
      const b = r.request().postDataJSON();
      posts.push(b);
      words = b.reset ? {} : b.words;
    }
    return r.fulfill({ json: reply() });
  });
  await page.addInitScript(() => {
    localStorage.setItem("ls.section", "extras");
    localStorage.setItem("ls.extrasTab", "commands");
  });
  await page.goto("/");
  await field(page, "weapons").waitFor({ timeout: 30_000 });
  return posts;
}
const field = (page: Page, id: string) => page.getByRole("textbox", { name: `Your words for /${id}`, exact: true });

test("words are tidied and saved, a mod's own line is kept, and reset clears them", async ({ page }) => {
  const posts = await open(page, { somemod: ["sm"] });
  const save = page.getByRole("button", { name: "Save commands" });
  await expect(save).toBeDisabled();
  await expect(field(page, "somemod")).toHaveValue("sm");
  // (every command has its text)
  await expect(page.locator(".cw-what", { hasText: "chatWords" })).toHaveCount(0);
  await field(page, "weapons").fill("/Guns, arms");
  await expect(page.getByText("Deathmatch: /guns is that mode's own command")).toBeVisible();
  await field(page, "shop").fill("оружие");
  await field(page, "weapons").scrollIntoViewIfNeeded();
  await page.screenshot({ path: `test-results/chat-words-${page.viewportSize()!.width}.png` });
  await save.click();
  await expect(page.getByText("Chat commands saved")).toBeVisible();
  expect(posts[0].words).toEqual({ weapons: ["guns", "arms"], shop: ["оружие"], somemod: ["sm"] });
  await expect(field(page, "weapons")).toHaveValue("guns, arms");
  await page.getByRole("button", { name: "Reset to default" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Reset to default" }).click();
  await expect(field(page, "weapons")).toHaveValue("");
  expect(posts[1]).toEqual({ reset: true });
});

test("taken, repeated, bad and long words can't be saved", async ({ page }) => {
  await open(page, {});
  const save = page.getByRole("button", { name: "Save commands" });
  const alert = page.locator(".cw-yours [role=alert]");
  for (const [text, why] of [["rtv", "/rtv is already a command."], ["a$b", '"a$b" can only have letters'], ["عرب", "can only have letters"], ["abcdefghijklmnopq", "is too long."], ["a, b, c, d, e, f", "up to 5 words"]]) {
    await field(page, "weapons").fill(text);
    await expect(alert.first()).toContainText(why);
    await expect(save).toBeDisabled();
  }
  await field(page, "weapons").fill("arms");
  await field(page, "shop").fill("Arms");
  await expect(alert).toHaveCount(2);
  await page.screenshot({ path: `test-results/chat-words-bad-${page.viewportSize()!.width}.png` });
  await field(page, "shop").fill("");
  await expect(save).toBeEnabled();
  // nothing's wider than the window, on a phone too
  await page.setViewportSize({ width: 390, height: 800 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  await field(page, "shop").scrollIntoViewIfNeeded();
  await page.screenshot({ path: "test-results/chat-words-phone.png" });
});
