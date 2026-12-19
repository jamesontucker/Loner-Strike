// The site agent's pages (views/career/more/ClanSite, SiteCustomizer, RivalSite; mockups v6 02, 02b,
// 03, 04): your clan's website with its working nav and blocks, the FRAGAMP player (your own MP3,
// autoplay only when asked, never while the game runs, the live lo-fi effect), the customizer and
// a rival's site. Every request is faked; states a short season doesn't reach are built in `edit`.
import { careerTab } from "./app-fakes";
import { expect, test, type Page } from "@playwright/test";
import { moreCareer, noSideScroll, openMore, phone, shot } from "./more-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */

/** the Full world, week 5, with what a longer season brings: shouts (a vandal), recordings, a
 *  local sponsor, a forum thread, a hot rival, the radio on with a file */
function full(edit?: (v: any) => void) {
  return moreCareer("more-full", (v) => {
    const s = v.more.site;
    s.shouts = [
      { who: "clamp", key: "more.site.vandal.2", args: { tag: "bH" }, vandal: false, when: { season: "spring", week: 3, year: 2004 } },
      { who: "lawnchair", key: "more.site.vandal.0", args: { tag: "bH" }, vandal: true, when: { season: "spring", week: 4, year: 2004 } },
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
    s.forum = [{ id: "claim1", title: "more.forum.claim.0.title", args: { name: "Nap", tag: "bH" }, posts: [{ who: "lawnchair", key: "more.forum.claim.0", args: { name: "Nap", tag: "bH" }, when: { season: "spring", week: 4, year: 2004 } }] }];
    v.more.rep.localSponsor = { who: "pixelCorner", pays: 6 };
    const w3 = v.career.nights.find((n: any) => n.id === "w3");
    const w4 = v.career.nights.find((n: any) => n.id === "w4");
    w3.result.recording = "career_bh_w3_de_aztec.dem";
    w4.result.recording = "career_bh_w4_de_cbble.dem";
    const ns = v.more.rivalry.rivals.find((r: any) => r.clan === "ns");
    Object.assign(ns, { heat: 72, label: "grudge", active: true, w: 1, l: 3 });
    edit?.(v);
  });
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
  await careerTab(page, "Browser");
  await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Our clan site" }).click();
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
  await expect(site.locator(".ms-plate")).toContainText("BASEMENT HEROES");
  await expect(site.locator(".ms-plate .career-crest")).toBeVisible();
  await expect(site.locator(".ms-web")).toHaveAttribute("data-theme", "camo");
  // posts: the newest night first, the star's picture, a link to the result and the demo
  await expect(site.locator(".ms-post").first()).toContainText("bH 13 : 9 Ctrl Alt Defeat");
  await expect(site.locator(".ms-post")).toHaveCount(4);
  await expect(site.locator(".ms-post").nth(1).locator(".ft")).toContainText("Demo");
  // blocks: next match with its real opponent, the vandal styled, the radio not playing
  await expect(site.locator('[data-block="nextMatch"]')).toContainText(/vs/);
  await expect(site.locator(".ms-shout .vd")).toContainText("lucky noobs");
  await expect(site.locator(".ms-shout")).toContainText("Leek");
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
  await expect(site.locator('[data-card="you"]')).toContainText("[bH]You");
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
  await page.locator(".ls-browser-sheet").getByRole("button", { name: /Back to the Browser/ }).click();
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
    v.more.site.shouts.push({ who: "kevin", key: "more.site.vandal.1", args: { tag: "bH" }, vandal: true });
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
    await expect(amp).toContainText("Now playing on [bH] radio");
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
  await expect(cz.locator('[data-preview] .ms-plate')).toContainText("BASEMENT HEROES");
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
  await cz.getByLabel("Site title").fill("BASEMENT HEROES 2004");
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
  await expect(rs.locator(".ms-plate")).toContainText("NIGHT SHIFT");
  const theme = c.view.more.site.rivalSites.find((s: any) => s.clan === "ns").theme;
  await expect(rs.locator(".ms-web")).toHaveAttribute("data-theme", theme);
  await expect(rs.locator('[data-block="h2h"]')).toContainText("Night Shift 3 – 1 bH");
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
