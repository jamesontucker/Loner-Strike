// The site agent's pages (views/career/more/ClanSite, SiteCustomizer, RivalSite; mockups v6 02, 02b,
// 03, 04): your clan's website with its working nav and blocks, the FRAGAMP player (your own MP3,
// autoplay only when asked, never while the game runs, the live lo-fi effect), the customizer and
// a rival's site. Every request is faked; states a short season doesn't reach are built in `edit`.
import { careerTab } from "./app-fakes";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { moreCareer, noSideScroll, openMore, phone, shot } from "./more-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */

/** the Full world, week 5, with what a longer season brings: shouts (a vandal), recordings, a
 *  local sponsor, a forum thread, a hot rival, the radio on with a file */
function full(edit?: (v: any) => void, answer: Parameters<typeof moreCareer>[2] = {}) {
  return moreCareer("more-full", (v) => {
    const s = v.more.site;
    s.shouts = [
      { who: "clamp", key: "more.site.vandal.2", args: { tag: "aSc" }, vandal: false, when: { season: "spring", week: 3, year: 2004 } },
      { who: "lawnchair", key: "more.site.vandal.0", args: { tag: "aSc" }, vandal: true, when: { season: "spring", week: 4, year: 2004 } },
    ];
    s.custom.blocks = [
      { id: "nextMatch", on: true },
      { id: "music", on: true },
      { id: "shoutbox", on: true },
      { id: "server", on: true },
      { id: "poll", on: true },
      { id: "sponsors", on: true },
      { id: "online", on: true },
    ];
    s.forum = [{ id: "claim1", title: "more.forum.claim.0.title", args: { name: "Sable", tag: "aSc" }, posts: [{ who: "lawnchair", key: "more.forum.claim.0", args: { name: "Sable", tag: "aSc" }, when: { season: "spring", week: 4, year: 2004 } }] }];
    v.more.rep.localSponsor = { who: "pixelCorner", pays: 6 };
    const w3 = v.career.nights.find((n: any) => n.id === "w3");
    const w4 = v.career.nights.find((n: any) => n.id === "w4");
    w3.result.recording = "career_bh_w3_de_aztec.dem";
    w4.result.recording = "career_bh_w4_de_cbble.dem";
    const ns = v.more.rivalry.rivals.find((r: any) => r.clan === "ns");
    Object.assign(ns, { heat: 72, label: "grudge", active: true, w: 1, l: 3 });
    edit?.(v);
  }, answer);
}

/** a second of a quiet tone as a WAV (the fake "MP3": the browser plays it all the same) */
function tone() {
  const rate = 8000;
  const n = rate;
  const b = Buffer.alloc(44 + n * 2);
  b.write("RIFF", 0);
  b.writeUInt32LE(36 + n * 2, 4);
  b.write("WAVEfmt ", 8);
  b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20);
  b.writeUInt16LE(1, 22);
  b.writeUInt32LE(rate, 24);
  b.writeUInt32LE(rate * 2, 28);
  b.writeUInt16LE(2, 32);
  b.writeUInt16LE(16, 34);
  b.write("data", 36);
  b.writeUInt32LE(n * 2, 40);
  for (let i = 0; i < n; i++) b.writeInt16LE(Math.round(Math.sin((i / rate) * 2 * Math.PI * 440) * 3000), 44 + i * 2);
  return b;
}

/** opens the Clan tab, serves the MP3, then goes to the site (so the file route is in place) */
async function siteWithMusic(page: Page, c: ReturnType<typeof full>) {
  const r = await openMore(page, c, "clan");
  await page.route("**/site-file/**", (route) => route.fulfill({ status: 200, contentType: "audio/wav", body: tone() }));
  await careerTab(page, "Web");
  await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Our site" }).click();
  await expect(page.locator('[data-more="ClanSite"]')).toBeVisible();
  return r;
}

/** whether this engine has Web Audio. Playwright's WebKit on Windows has none, and no media
 *  decoders either (canPlayType says "probably", then play() fails with NotSupportedError); the
 *  Mac's WKWebView and Linux's WebKitGTK have both. Without it the player says it can't play the
 *  file, and that's what gets checked there. */
const webAudio = (page: Page) => page.evaluate(() => !!(window.AudioContext ?? (window as any).webkitAudioContext));

test("your site: the logo, the theme, posts from the nights, blocks in order, the shoutbox", async ({ page }) => {
  const c = full();
  const { errors } = await openMore(page, c, "m-site");
  const site = page.locator('[data-more="ClanSite"]');
  await expect(site.locator(".ms-plate")).toContainText("ASCENSION");
  await expect(site.locator(".ms-plate .career-crest")).toBeVisible();
  await expect(site.locator(".ms-web")).toHaveAttribute("data-theme", "camo");
  // posts: the newest night first, the star's picture, a link to the result and the demo
  await expect(site.locator(".ms-post").first()).toContainText("aSc 13 : 9 Kinetic");
  await expect(site.locator(".ms-post")).toHaveCount(4);
  await expect(site.locator(".ms-post").nth(1).locator(".ft")).toContainText("Demo");
  // blocks: next match with its real opponent, the vandal styled, the radio not playing
  await expect(site.locator('[data-block="nextMatch"]')).toContainText(/vs/);
  await expect(site.locator(".ms-shout .vd")).toContainText("lucky noobs");
  await expect(site.locator(".ms-shout")).toContainText("Vex");
  await expect(site.locator(".ms-amp")).toHaveAttribute("data-state", "stopped");
  await expect(site.locator('[data-block="sponsors"]')).toContainText("PIXEL CORNER");
  await expect(site.locator(".ms-hits")).toHaveText(/^\d{6}$/);
  expect(await noSideScroll(page)).toBe(true);
  await page.waitForTimeout(800);
  await shot(page, "site");
  await phone(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "site-phone");
  expect(errors).toEqual([]);
});

test("the site's nav: roster cards, matches to the result, demos to Replay, forums, join us", async ({ page }) => {
  const c = full();
  const { errors } = await openMore(page, c, "m-site", "roster");
  const site = page.locator('[data-more="ClanSite"]');
  await expect(site).toHaveAttribute("data-page", "roster");
  await expect(site.locator(".ms-card")).toHaveCount(6);
  await expect(site.locator('[data-card="you"]')).toContainText("[aSc]You");
  await expect(site.locator('[data-demo="w4"]')).toContainText("career_bh_w4_de_cbble.dem");
  expect(await noSideScroll(page)).toBe(true);
  await page.waitForTimeout(800);
  await shot(page, "site-roster");
  await site.locator('[data-nav="matches"]').click();
  await expect(site.locator("tr[data-night]")).toHaveCount(9);
  // (careerux: an app page opens as a sheet over the Browser, which stays where it was)
  await site.locator('tr[data-night="w2"] button').click();
  await expect(page.locator(".ls-browser-sheet .career-hero")).toBeVisible();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-site");
  await page.locator(".ls-browser-sheet").getByRole("button", { name: /Back to the page/ }).click();
  // join us: Scouting (no tryouts open)
  await site.locator('[data-nav="join"]').click();
  await expect(page.locator(".ls-browser-sheet .sc-hdr")).toBeVisible();
  expect(errors).toEqual([]);
});

test("forums opens the league forum, the sponsors page shows the real sponsor and the fund", async ({ page }) => {
  const c = full();
  await openMore(page, c, "m-site", "sponsors");
  const site = page.locator('[data-more="ClanSite"]');
  await expect(site.locator('[data-sponsor="pixelCorner"]')).toContainText("Pixel Corner LAN Cafe");
  await expect(site.locator('[data-block="fund"]')).toContainText(`$${c.view.career.fund}`);
  await site.locator('[data-nav="forums"]').click();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-forum");
});

test("clear spam deletes the vandal lines (highest first), with a busy label", async ({ page }) => {
  const c = full((v) => {
    v.more.site.shouts.push({ who: "kevin", key: "more.site.vandal.1", args: { tag: "aSc" }, vandal: true });
  });
  await openMore(page, c, "m-site");
  await page.getByRole("button", { name: "Clear spam" }).click();
  await expect.poll(() => c.morePosts().filter((b) => b.do === "siteDelete").map((b) => b.index)).toEqual([2, 1]);
  expect(c.morePosts().every((b) => b.do !== "siteDelete" || b.what === "shout")).toBe(true);
});

test("FRAGAMP: plays your file on press through the lo-fi graph, autoplay off by default, no notes on the site", async ({ page }) => {
  const c = full();
  const { errors } = await siteWithMusic(page, c);
  const amp = page.locator(".ms-amp");
  await expect(amp).toHaveAttribute("data-state", "stopped");
  await page.waitForTimeout(600);
  await expect(amp).toHaveAttribute("data-state", "stopped");
  await amp.getByRole("button", { name: "Play" }).click();
  if (await webAudio(page)) {
    await expect(amp).toHaveAttribute("data-state", "playing");
    await expect(amp).toHaveAttribute("data-graph", /^lofi/);
    await expect(amp).toContainText("Now playing on [aSc] radio");
  } else {
    // (not "Press play.": pressing it again wouldn't help)
    await expect(amp).toHaveAttribute("data-state", "error");
    await expect(amp).toHaveAttribute("data-graph", "clean");
    await expect(amp).toContainText("Can't play this file.");
  }
  // (the site itself shows no settings and no notes: the status line is the site's own)
  await expect(amp.getByLabel("Lo-fi")).toHaveCount(0);
  await expect(amp).not.toContainText("Your own MP3");
  await amp.getByRole("button", { name: "Stop" }).click();
  await expect(amp).toHaveAttribute("data-state", "stopped");
  expect(errors).toEqual([]);
});

test("FRAGAMP autoplay: only when the career says so, never while a night is on; muted silences it", async ({ page }) => {
  const c = full((v) => {
    v.more.site.custom.music.autoplay = true;
    v.more.site.music.autoplay = true;
  });
  await siteWithMusic(page, c);
  await expect(page.locator(".ms-amp")).toHaveAttribute("data-state", (await webAudio(page)) ? /playing|blocked/ : "error");
  // leaving the site: the player goes with it
  await careerTab(page, "Home");
  await expect(page.locator(".ms-amp")).toHaveCount(0);
});

test("FRAGAMP: no autoplay during a night; the app-wide mute disables it", async ({ page }) => {
  const live = full((v) => {
    v.more.site.music.autoplay = true;
    v.live = { id: "w5", phase: "live", round: 3, maxrounds: 24, half: 1, score: [2, 1] };
  });
  await siteWithMusic(page, live);
  const amp = page.locator(".ms-amp");
  await page.waitForTimeout(700);
  await expect(amp).toHaveAttribute("data-state", "stopped");
  await expect(amp).toContainText("Off air while we play.");
  await expect(amp.getByRole("button", { name: "Play" })).toBeDisabled();
  const muted = full((v) => (v.more.site.music.muted = true));
  await openMore(page, muted, "m-site");
  await expect(page.locator(".ms-amp")).toContainText("muted");
  await expect(page.locator(".ms-amp").getByRole("button", { name: "Play" })).toBeDisabled();
});

test("a fresh career's site: nothing saved yet, the defaults (radio off), no errors", async ({ page }) => {
  const c = moreCareer("more-fresh");
  const { errors } = await openMore(page, c, "m-site");
  const site = page.locator('[data-more="ClanSite"]');
  await expect(site.locator(".ms-plate")).toBeVisible();
  await expect(site.locator(".ms-amp")).toHaveCount(0);
  await expect(site.locator(".ms-empty")).toBeVisible();
  expect(errors).toEqual([]);
});

test("the customizer: theme, colors, blocks, radio options; save sends the whole custom object", async ({ page }) => {
  const c = full();
  const { errors } = await openMore(page, c, "m-custom");
  const cz = page.locator('[data-more="SiteCustomizer"]');
  await expect(cz.locator('[data-preview] .ms-plate')).toContainText("ASCENSION");
  await expect(cz.getByRole("button", { name: "Save" })).toBeDisabled();
  expect(await noSideScroll(page)).toBe(true);
  await page.waitForTimeout(800);
  await shot(page, "custom");
  await phone(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "custom-phone");
  await page.setViewportSize({ width: 1440, height: 900 });
  await cz.locator('[data-theme-pick="inferno"]').click();
  await expect(cz.locator("[data-preview]")).toHaveAttribute("data-theme", "inferno");
  await cz.locator('[data-counter-pick="flames"]').click();
  await expect(cz.locator('[data-preview] [data-counter="flames"]')).toBeVisible();
  await cz.locator('[data-opt="lofi"] input').uncheck();
  await cz.locator('[data-opt="autoplay"] input').check();
  await cz.locator('[data-block-row="poll"] input').uncheck();
  await cz.getByRole("button", { name: "Move Shoutbox up" }).click();
  await cz.getByLabel("Site title").fill("ASCENSION 2004");
  await cz.getByRole("button", { name: "Undo changes" }).click();
  await expect(cz.locator("[data-preview]")).toHaveAttribute("data-theme", "camo");
  await cz.locator('[data-theme-pick="plasma"]').click();
  await cz.locator('[data-opt="lofi"] input').uncheck();
  await cz.getByRole("button", { name: "Save" }).click();
  await expect.poll(() => c.morePosts().find((b) => b.do === "site")?.custom?.theme).toBe("plasma");
  const sent = c.morePosts().find((b) => b.do === "site").custom;
  expect(sent.music).toMatchObject({ lofi: false, mono: true, autoplay: false, on: true, volume: 30, file: "music.mp3" });
  expect(Object.keys(sent).sort()).toEqual(["blocks", "colors", "counter", "fromLogo", "image", "logoAvatars", "music", "poses", "slogan", "theme", "title", "welcome"]);
  expect(sent.blocks).toHaveLength(7);
  expect(errors).toEqual([]);
});

/** the sidebar blocks a site (or the preview) shows, column by column, top to bottom */
const SIDE = ["nextMatch", "shoutbox", "server", "poll", "sponsors", "online", "music"];
const blocksOf = async (web: Locator) => ({
  left: (await web.locator(".lcol [data-block]").evaluateAll((els) => els.map((e) => e.getAttribute("data-block")))).filter((id) => SIDE.includes(id!)),
  right: (await web.locator(".rcol [data-block]").evaluateAll((els) => els.map((e) => e.getAttribute("data-block")))).filter((id) => SIDE.includes(id!)),
});

test("the customizer's live preview follows every setting before saving; the saved site matches it", async ({ page }) => {
  // (Who's online off, to add it)
  const c = full((v) => (v.more.site.custom.blocks.find((b: any) => b.id === "online").on = false));
  const { errors } = await openMore(page, c, "m-custom");
  const cz = page.locator('[data-more="SiteCustomizer"]');
  const pv = cz.locator("[data-preview]");
  const saves = () => c.morePosts().filter((b) => b.do === "site").length;
  await expect(pv.locator(".ms-plate")).toContainText("ASCENSION");
  expect(await blocksOf(pv)).toEqual({ left: ["nextMatch", "server", "poll"], right: ["music", "shoutbox", "sponsors"] });

  // sidebar blocks: add, remove, toggle back, reorder (each column keeps the list's order)
  await cz.locator('[data-block-row="online"] input').check();
  await expect(pv.locator('[data-block="online"]')).toBeVisible();
  await cz.locator('[data-block-row="server"] input').uncheck();
  await expect(pv.locator('[data-block="server"]')).toHaveCount(0);
  await cz.locator('[data-block-row="poll"] input').uncheck();
  await expect(pv.locator('[data-block="poll"]')).toHaveCount(0);
  await cz.locator('[data-block-row="poll"] input').check();
  await expect(pv.locator('[data-block="poll"]')).toBeVisible();
  await cz.locator('[data-block-row="server"] input').check();
  await cz.getByRole("button", { name: "Move Poll up" }).click();
  await expect.poll(() => blocksOf(pv).then((b) => b.left)).toEqual(["nextMatch", "poll", "server", "online"]);
  for (let i = 0; i < 3; i++) await cz.getByRole("button", { name: "Move Sponsors up" }).click();
  await expect.poll(() => blocksOf(pv).then((b) => b.right)).toEqual(["music", "sponsors", "shoutbox"]);
  await cz.locator('[data-block-row="sponsors"] input').uncheck();
  await expect(pv.locator('[data-block="sponsors"]')).toHaveCount(0);
  // (no Shoutbox: the forum's latest posts still show on the right)
  await cz.locator('[data-block-row="shoutbox"] input').uncheck();
  await expect(pv.locator('[data-block="shoutbox"]')).toHaveCount(0);
  await expect(pv.locator('.rcol [data-block="forum"]')).toBeVisible();
  await cz.locator('[data-block-row="shoutbox"] input').check();
  await cz.locator('[data-block-row="sponsors"] input').check();

  // the radio: its block, the lo-fi tag, the volume, autoplay; the preview's player never plays
  await cz.locator('[data-opt="radio"] input').uncheck();
  await expect(pv.locator('[data-block="music"]')).toHaveCount(0);
  await cz.locator('[data-opt="radio"] input').check();
  const amp = pv.locator(".ms-amp");
  await expect(amp).toContainText("Dust2 Anthem");
  await expect(amp).toContainText("LO-FI WEB RADIO");
  await cz.locator('[data-opt="lofi"] input').uncheck();
  await expect(amp).toContainText("HI-FI");
  // (a range input: set as a person's drag would, through React's input event)
  await cz.locator(".ms-volrow input[type=range]").evaluate((el) => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, "70");
    el.dispatchEvent(new Event("input", { bubbles: true }));
  });
  await expect(amp.locator("input.vol")).toHaveValue("70");
  await expect(amp).not.toHaveAttribute("data-autoplay", "1");
  await cz.locator('[data-opt="autoplay"] input').check();
  await expect(amp).toHaveAttribute("data-autoplay", "1");
  await expect(amp).toHaveAttribute("data-state", "stopped");
  await expect(amp.locator('button[aria-label="Play"]')).toBeDisabled();

  // theme, colors, title, slogan, welcome post, hit counter, header art
  await cz.locator('[data-theme-pick="inferno"]').click();
  await expect(pv).toHaveAttribute("data-theme", "inferno");
  await cz.getByRole("button", { name: "Custom", exact: true }).click();
  const swatch = cz.locator(".ms-sw button").last();
  const col = (await swatch.getAttribute("aria-label"))!;
  await swatch.click();
  await expect.poll(() => pv.evaluate((el) => (el as HTMLElement).style.getPropertyValue("--c2"))).toBe(col);
  await cz.getByRole("button", { name: "From the clan logo" }).click();
  await expect.poll(() => pv.evaluate((el) => (el as HTMLElement).style.getPropertyValue("--c2"))).toBe("");
  await cz.getByLabel("Site title").fill("Ascension 2004");
  await expect(pv.locator(".ms-plate b")).toHaveText("ASCENSION 2004");
  await cz.getByLabel("Slogan").fill("we don't camp. much.");
  await expect(pv.locator(".ms-plate small")).toHaveText("we don't camp. much.");
  await expect(pv.locator('[data-post="welcome"]')).toHaveCount(0);
  await cz.locator("textarea.ms-ta").fill("Scrims most nights, all welcome.");
  await expect(pv.locator('[data-post="welcome"]')).toContainText("Scrims most nights, all welcome.");
  await cz.locator('[data-counter-pick="odometer"]').click();
  await expect(pv.locator('[data-counter="odometer"]')).toBeVisible();
  await cz.locator('[data-counter-pick="hidden"]').click();
  await expect(pv.locator(".ms-hits")).toHaveCount(0);
  await cz.locator('[data-counter-pick="flames"]').click();
  await expect(pv.locator('[data-counter="flames"]')).toBeVisible();
  // (who poses: the first four who play; the pictures are drawn in 3D, where this engine can)
  await page.waitForTimeout(800);
  const drawn = await pv.locator('.ms-ban [data-figure="leek"]').count();
  await cz.locator('[data-pose="leek"]').click();
  if (drawn) await expect(pv.locator('.ms-ban [data-figure="leek"]')).toHaveCount(0);
  await expect(cz.locator('[data-pose="leek"]')).toHaveAttribute("aria-pressed", "false");

  // nothing was saved for any of it
  expect(saves()).toBe(0);
  const shown = await blocksOf(pv);
  expect(shown).toEqual({ left: ["nextMatch", "poll", "server", "online"], right: ["music", "sponsors", "shoutbox"] });

  // save: the career gets the draft, the site shows what the preview showed
  await cz.getByRole("button", { name: "Save" }).click();
  await expect.poll(saves).toBe(1);
  await expect(cz.getByRole("button", { name: "Save" })).toBeDisabled();
  const sent = c.morePosts().find((b) => b.do === "site").custom;
  expect(sent).toMatchObject({ theme: "inferno", fromLogo: true, title: "Ascension 2004", slogan: "we don't camp. much.", welcome: "Scrims most nights, all welcome.", counter: "flames" });
  expect(sent.music).toMatchObject({ on: true, lofi: false, volume: 70, autoplay: true });
  expect(sent.poses).not.toContain("leek");
  await cz.getByRole("button", { name: "Back to the site" }).click();
  const site = page.locator('[data-more="ClanSite"]');
  const web = site.locator(".ms-web");
  await expect(web).toHaveAttribute("data-theme", "inferno");
  await expect(web.locator(".ms-plate b")).toHaveText("ASCENSION 2004");
  await expect(web.locator(".ms-plate small")).toHaveText("we don't camp. much.");
  await expect(web.locator('[data-post="welcome"]')).toContainText("Scrims most nights, all welcome.");
  await expect(web.locator('[data-counter="flames"]')).toBeVisible();
  await expect(web.locator(".ms-amp")).toContainText("HI-FI");
  expect(await blocksOf(web)).toEqual(shown);

  // reopening: the saved settings; a change and Undo goes back to them
  await page.getByRole("button", { name: "Customize the site" }).click();
  const cz2 = page.locator('[data-more="SiteCustomizer"]');
  const pv2 = cz2.locator("[data-preview]");
  await expect(pv2).toHaveAttribute("data-theme", "inferno");
  expect(await blocksOf(pv2)).toEqual(shown);
  await cz2.locator('[data-theme-pick="desert"]').click();
  await cz2.locator('[data-block-row="poll"] input').uncheck();
  await expect(pv2).toHaveAttribute("data-theme", "desert");
  await cz2.getByRole("button", { name: "Undo changes" }).click();
  await expect(pv2).toHaveAttribute("data-theme", "inferno");
  expect(await blocksOf(pv2)).toEqual(shown);
  await expect(cz2.getByRole("button", { name: "Save" })).toBeDisabled();
  expect(saves()).toBe(1);
  expect(errors).toEqual([]);
});

test("the customizer: a new banner picture of the same type shows at once, in the preview and on the site", async ({ page }) => {
  const c = full(undefined, {
    siteFile: (v, body) => {
      if (body.kind === "image") v.more.site.custom.image = "banner.png";
      return { ...structuredClone(v), did: {} };
    },
  });
  await openMore(page, c, "m-custom");
  const cz = page.locator('[data-more="SiteCustomizer"]');
  const ban = cz.locator("[data-preview] .ms-ban");
  const picOf = (l: Locator) => l.evaluate((el) => (el as HTMLElement).style.backgroundImage);
  const png = (n: number) => ({ name: `b${n}.png`, mimeType: "image/png", buffer: Buffer.from([0x89, 0x50, 0x4e, 0x47, n]) });
  await cz.locator('[data-upload="image"]').setInputFiles(png(1));
  await expect(ban).toHaveClass(/\bpic\b/);
  const first = await picOf(ban);
  expect(first).toContain("site-file/banner.png");
  await cz.locator('[data-upload="image"]').setInputFiles(png(2));
  await expect.poll(() => c.morePosts().filter((b) => b.do === "siteFile").length).toBe(2);
  // (the same file name: the address changes, so the picture is fetched again)
  await expect.poll(() => picOf(ban)).not.toBe(first);
  const second = await picOf(ban);
  await cz.getByRole("button", { name: "Back to the site" }).click();
  await expect.poll(() => picOf(page.locator('[data-more="ClanSite"] .ms-ban'))).toBe(second);
});

test("the customizer: Try it plays through the lo-fi graph, Lo-fi and Mono switch it live, Mono is saved", async ({ page }) => {
  const c = full();
  // (through the site, so the file is served before the customizer's player loads it)
  await siteWithMusic(page, c);
  await page.getByRole("button", { name: "Customize the site" }).click();
  const cz = page.locator('[data-more="SiteCustomizer"]');
  const tryIt = cz.locator("[data-try]");
  await tryIt.click();
  if (await webAudio(page)) {
    await expect(tryIt).toHaveAttribute("data-state", "playing");
    await expect(tryIt).toHaveAttribute("data-graph", /^lofi[^+]*$/);
    await cz.locator('[data-opt="mono"] input').uncheck();
    await expect(tryIt).toHaveAttribute("data-graph", /\+stereo$/);
    await cz.locator('[data-opt="lofi"] input').uncheck();
    await expect(tryIt).toHaveAttribute("data-graph", "clean");
    await expect(cz.locator('[data-opt="mono"] input')).toBeDisabled();
    await cz.locator('[data-opt="lofi"] input').check();
    await expect(tryIt).toHaveAttribute("data-graph", /\+stereo$/);
  } else {
    // (no Web Audio: the file plays as it is, or here, says it can't)
    await expect(tryIt).toHaveAttribute("data-state", "error");
    await expect(tryIt).toHaveAttribute("data-graph", "clean");
    await expect(cz.locator(".ms-cant")).toHaveText("This MP3 won't play here. Try another file.");
    await cz.locator('[data-opt="mono"] input').uncheck();
  }
  await cz.getByRole("button", { name: "Save" }).click();
  await expect.poll(() => c.morePosts().find((b) => b.do === "site")?.custom?.music?.mono).toBe(false);
});

test("the customizer: upload and remove your MP3 (busy while it goes), a banner picture", async ({ page }) => {
  const c = full();
  await openMore(page, c, "m-custom");
  const cz = page.locator('[data-more="SiteCustomizer"]');
  await cz.locator('[data-upload="music"]').setInputFiles({ name: "warmup.mp3", mimeType: "audio/mpeg", buffer: Buffer.from("ID3\u0003\u0000fake") });
  await expect.poll(() => c.morePosts().find((b) => b.do === "siteFile")).toMatchObject({ kind: "music", name: "warmup.mp3" });
  expect(Buffer.from(c.morePosts().find((b) => b.do === "siteFile").data, "base64").toString().startsWith("ID3")).toBe(true);
  await cz.getByRole("button", { name: "Remove", exact: true }).click();
  await expect.poll(() => c.morePosts().some((b) => b.do === "siteFileRemove" && b.kind === "music")).toBe(true);
  await cz.locator('[data-upload="image"]').setInputFiles({ name: "b.png", mimeType: "image/png", buffer: Buffer.from([0x89, 0x50, 0x4e, 0x47, 1, 2, 3]) });
  await expect.poll(() => c.morePosts().find((b) => b.do === "siteFile" && b.kind === "image")?.name).toBe("b.png");
});

test("a rival's site: the hottest rival by default, their theme, head to head, their posts about you", async ({ page }) => {
  const c = full((v) => (v.career.nights.find((n: any) => n.id === "w5").vs = "ns"));
  const { errors } = await openMore(page, c, "m-rivalsite");
  const rs = page.locator('[data-more="RivalSite"]');
  await expect(rs).toHaveAttribute("data-clan", "ns");
  await expect(rs.locator(".ms-plate")).toContainText("RAMPAGE GAMING");
  const theme = c.view.more.site.rivalSites.find((s: any) => s.clan === "ns").theme;
  await expect(rs.locator(".ms-web")).toHaveAttribute("data-theme", theme);
  await expect(rs.locator('[data-block="h2h"]')).toContainText("Rampage Gaming 3 – 1 aSc");
  await expect(rs.locator('[data-block="h2h"]')).toContainText("HOT");
  await expect(rs.locator(".ms-post").first()).toContainText("we finish what we started");
  expect(await noSideScroll(page)).toBe(true);
  await page.waitForTimeout(800);
  await shot(page, "rivalsite");
  await phone(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "rivalsite-phone");
  await page.setViewportSize({ width: 1440, height: 900 });
  await rs.locator('[data-nav="roster"]').click();
  await expect(rs.locator(".ms-card")).toHaveCount(5);
  await expect(rs.locator('[data-nav="demos"]')).toBeDisabled();
  // an argument opens that clan's site
  await openMore(page, c, "m-rivalsite", "lb");
  await expect(page.locator('[data-more="RivalSite"]')).toHaveAttribute("data-clan", "lb");
  expect(errors).toEqual([]);
});
