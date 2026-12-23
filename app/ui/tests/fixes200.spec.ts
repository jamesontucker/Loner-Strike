// Player-reported fixes for 2.0 (fixes200.config.ts), every request faked:
//  - "Radio doesn't work": the radio says why a station didn't play, from the media error (a codec
//    missing on Linux; on Windows the WebView2 process that fetches the stream, which a firewall
//    rule for Loner-Strike alone doesn't let through).
//  - another bot brain or a bot pack's files in the player's game (a "25th anniversary bots" pack):
//    Play and Mods say what it means, and the buttons put Loner-Strike's back.
//  - no owner rights in your own game after a reinstall: Play says why; only what's missing has a
//    button (POST /api/setup/owner-rights); a line the player switched off is only explained.
//   npx playwright test -c tests/fixes200.config.ts        (LS_SHOTS=<folder>: pictures too)
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

// (the app keeps the name on one line: Loner-\u2060Strike)
const L = (text: string, whole = false) => {
  const re = text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/Loner-Strike/g, "Loner-\u2060?Strike");
  return new RegExp(whole ? `^${re}$` : re);
};

const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/fixes200-${name}-${page.viewportSize()!.width}.png` });
};

/** Every stream fails the way `code` says (MediaError: 2 the network, 4 no source it can play). */
const failingStreams = (page: Page, code: number) =>
  page.addInitScript((code) => {
    HTMLMediaElement.prototype.play = function (this: HTMLMediaElement) {
      Object.defineProperty(this, "error", { configurable: true, get: () => ({ code, message: "" }) });
      setTimeout(() => this.dispatchEvent(new Event("error")), 50);
      return new Promise<void>(() => {});
    };
  }, code);

const UA = {
  linux: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.0 Safari/605.1.15",
  windows: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
  mac: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)",
};
const SAYS: [keyof typeof UA, number, string][] = [
  ["linux", 4, "GStreamer's plugins"],
  ["linux", 2, "Check your internet connection and firewall"],
  ["windows", 2, "msedgewebview2.exe"],
  ["windows", 4, "msedgewebview2.exe"],
  ["mac", 4, "can't play this station's stream"],
  ["mac", 0, "This station isn't answering. Try another."],
];

for (const [os, code, text] of SAYS) {
  test.describe(`on ${os}`, () => {
    test.use({ userAgent: UA[os] });
    test(`a station that fails with code ${code} says why`, async ({ page }) => {
      await failingStreams(page, code);
      await page.route(/^https?:\/\/(?!localhost)/, (r) => r.abort());
      const { errors } = await open(page);
      await page.locator("#radio-button").click();
      const radio = page.locator("#radio");
      await radio.getByRole("button", { name: "Play", exact: true }).click();
      await expect(radio.locator(".radio-title")).toContainText(text);
      if (os === "linux" && code === 4) await expect(radio.locator(".radio-title")).toContainText("gstreamer1.0-plugins-good and gstreamer1.0-libav");
      await shot(page, `radio-${os}-${code}`);
      expect(errors).toEqual([]);
    });
  });
}

const FOREIGN = { brain: true, files: ["BotProfile.db", "BotChatter.db"] };
const appWith = (foreign: object | null, owner: object | null = null) => ({ version: "2.0.0", update: null, game: { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed: ["core", "foundation"], foreign_bots: foreign, owner_rights: owner }, bots: 9, lastmap: "de_dust2" });

test("Play says another bot brain and a bot pack's files are in, and puts Loner-Strike's back", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.careerHint", "1"));
  const posts: [string, Record<string, unknown>][] = [];
  let foreign: object | null = FOREIGN;
  const { errors } = await open(page, {
    section: "play", posts,
    handle: (path) => {
      if (path === "/api/app") return appWith(foreign);
      if (path === "/api/setup/use-our-brain") return { ok: true, message: "Counter-Strike 1.6 now has Loner-Strike's bot brain. The old ReGameDLL is backed up: Settings › Setup can put it back by removing Loner-Strike." };
      if (path === "/api/setup/use-our-bot-files") return { ok: true, message: "Counter-Strike 1.6 has Loner-Strike's bot files again. The other ones are backed up: removing Loner-Strike puts them back." };
      return undefined;
    },
  });
  const brain = page.locator('[data-foreign="brain"]');
  const files = page.locator('[data-foreign="files"]');
  await expect(brain).toContainText(L("the bots won't have Loner-Strike's brain."));
  await expect(brain).toContainText(L("isn't Loner-Strike's"));
  await expect(files).toContainText("BotProfile.db, BotChatter.db");
  await expect(files).toContainText("the pack's files are backed up first");
  await shot(page, "play-foreign");

  foreign = { brain: false, files: FOREIGN.files };
  await brain.getByRole("button", { name: L("Use Loner-Strike's", true) }).click();
  await expect(page.getByText(L("now has Loner-Strike's bot brain")).first()).toBeVisible();
  await expect(brain).toHaveCount(0);
  foreign = null;
  await files.getByRole("button", { name: L("Use Loner-Strike's bot files") }).click();
  await expect(page.getByText(L("has Loner-Strike's bot files again")).first()).toBeVisible();
  await expect(files).toHaveCount(0);
  expect(posts.filter(([p]) => p.startsWith("/api/setup/use-our-"))).toEqual([
    ["/api/setup/use-our-brain", { hl: "/fake", game: "cstrike" }],
    ["/api/setup/use-our-bot-files", { hl: "/fake", game: "cstrike" }],
  ]);
  expect(errors).toEqual([]);
});

test("Mods says it too, and nothing is said when all is Loner-Strike's", async ({ page }) => {
  let foreign: object | null = { brain: true, files: [] };
  await open(page, { section: "mods", handle: (path) => (path === "/api/app" ? appWith(foreign) : undefined) });
  await expect(page.locator('[data-foreign="brain"]')).toBeVisible();
  await expect(page.locator('[data-foreign="files"]')).toHaveCount(0);
  // (above the Repair panel)
  await expect(page.getByText(L("Repair Loner-Strike", true))).toBeVisible();
  await shot(page, "mods-foreign");
  foreign = null;
  await page.reload();
  await expect(page.getByText(L("Repair Loner-Strike", true))).toBeVisible();
  await expect(page.locator("[data-foreign]")).toHaveCount(0);
});

test("Play says the host lost their owner rights, and puts back only what's missing", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.careerHint", "1"));
  const posts: [string, Record<string, unknown>][] = [];
  let owner: object | null = { users: "missing", admin: "missing" };
  const { errors } = await open(page, {
    section: "play", posts,
    handle: (path) => {
      if (path === "/api/app") return appWith(null, owner);
      if (path === "/api/setup/owner-rights") return { ok: true, message: "You weren't the owner in your own game any more (users.ini had lost its owner line). Put it back. Restart the map." };
      return undefined;
    },
  });
  const box = page.locator('[data-foreign="owner"]');
  await expect(box).toContainText("You may not be the owner in your own game.");
  await expect(box).toContainText('no owner line for the host ("loopback")');
  await expect(box).toContainText("admin.amxx");
  await expect(box).toContainText("the file is backed up first");
  await shot(page, "play-owner");
  owner = null;
  await box.getByRole("button", { name: "Put back my owner rights" }).click();
  await expect(page.getByText("Put it back. Restart the map.").first()).toBeVisible();
  await expect(box).toHaveCount(0);
  expect(posts.filter(([p]) => p === "/api/setup/owner-rights")).toEqual([["/api/setup/owner-rights", { hl: "/fake", game: "cstrike" }]]);
  expect(errors).toEqual([]);
});

test("a line the player switched off is explained, with no button", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.careerHint", "1"));
  await open(page, { section: "play", handle: (path) => (path === "/api/app" ? appWith(null, { users: "changed", admin: "off" }) : undefined) });
  const box = page.locator('[data-foreign="owner"]');
  await expect(box).toContainText(L("changed by hand, so Loner-Strike leaves it alone"));
  await expect(box).toContainText("Remove the ; in addons/amxmodx/configs/plugins.ini");
  await expect(box.getByRole("button")).toHaveCount(0);
  await shot(page, "play-owner-theirs");
});
