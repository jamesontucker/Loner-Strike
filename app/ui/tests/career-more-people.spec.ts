// The people group's Career additions (mockups v6): Living world and events (01), Gear (10),
// Transfers (13), #pickup (14), Real life (15), Trophy cabinet (16), Make a player (17) and the
// Custom world on New career (18). Views are real (fixtures/career/more-*.json); states a short
// season doesn't reach (a broken PC, an offer, someone away, unlocks) are built in `edit` in the
// shape the Rust views send. Every request is faked. LS_SHOTS=<folder>: pictures at the project's
// width and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, careerMenuItem, newCareerStep } from "./app-fakes";
import { moreCareer as fakeCareer, noSideScroll, openMore, phone, shot } from "./more-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const here = dirname(fileURLToPath(import.meta.url));
const ABS = 325; // spring 2004, week 5 (events.rs abs_week)

/** (the more-* fixtures were made while events.rs kept its settings in extra "events", which
 *  overwrote the career's question list in the view; fixed in events.rs ("living"). Until the
 *  fixtures are made again, the list starts empty here.) */
const moreCareer: typeof fakeCareer = (name, edit, answer) =>
  fakeCareer(name, (v) => {
    if (!Array.isArray(v.career.events)) v.career.events = [];
    edit?.(v);
  }, answer);

/** the same page on a phone, then back */
async function onPhone(page: Page, name: string) {
  const w = page.viewportSize()!;
  await phone(page);
  await page.waitForTimeout(150);
  await shot(page, `${name}-phone`);
  expect(await noSideScroll(page)).toBe(true);
  await page.setViewportSize(w);
}

/** one of our Locker room questions, open (story::ask's shape, and view.more.open) */
function ask(v: any, id: string, who: string, args: Record<string, unknown>, choices: number, def = 0) {
  v.career.events.push({ id, who, chan: who, night: "w5", args, answer: null });
  v.more.open.push({ id, who, default: def, choices });
}

test("Living world: presets, switches, how often, site music and drama save; a real week", async ({ page }) => {
  const c = moreCareer("more-full");
  const { errors } = await openMore(page, c, "m-world");
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-world");
  await expect(page.getByRole("heading", { name: "Living world and events" })).toBeVisible();
  await expect(page.locator('[data-preset="full"]')).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("[data-feature]")).toHaveCount(10);
  await expect(page.locator('[data-feature="claims"] small')).toHaveText("Full");
  await expect(page.locator("[data-normal-week] li").first()).toBeVisible();
  await expect(page.locator("[data-normal-week]")).toContainText("week 4");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "world");
  await onPhone(page, "world");
  // a switch off: the preset stays, that one switch differs
  await page.locator('[data-feature="gear"] input').click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "world", preset: "full", features: { gear: false } });
  await expect(page.locator('[data-feature="gear"] input')).not.toBeChecked();
  // Standard: switches cleared
  await page.locator('[data-preset="standard"]').click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "world", preset: "standard", features: {} });
  await expect(page.locator('[data-feature="pickup"] input')).not.toBeChecked();
  // how often keeps the kinds turned off
  await page.locator('[data-freq="few"]').click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "events", freq: "few", off: [] });
  await page.locator('[data-toggle="drama"] input').click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "events", freq: "few", off: ["drama"] });
  await page.locator('[data-toggle="siteMute"] input').click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "siteMute", on: true });
  await expect(page.locator('[data-toggle="siteMute"] input')).toBeChecked();
  expect(errors).toEqual([]);
});

test("Living world: each save shows its busy state", async ({ page }) => {
  const c = moreCareer("more-fresh");
  const id = c.view.career.id;
  await page.addInitScript(([id]) => {
    localStorage.setItem("ls.career.inside", "1");
    localStorage.setItem("ls.career", id);
    localStorage.setItem("ls.career.tab", "m-world");
  }, [id]);
  await open(page, { section: "career", handle: c.handle, slow: { [`/api/career/${id}/more`]: 1500 } });
  await page.locator('[data-freq="lots"]').click();
  await expect(page.locator(".mp-busy").first()).toBeVisible();
  await expect(page.locator('[data-freq="few"]')).toBeDisabled();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "events", freq: "lots", off: [] });
});

test("Gear: the shop, who has what, buying asks with the price; a broken PC asks", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.gear.players.find((p: any) => p.id === "leek").gear = ["headset", "mouse"];
    v.more.gear.players.find((p: any) => p.id === "celery").gear = ["headset"];
    ask(v, "pcBroke", "leek", { name: "Vex", repair: 15 }, 3);
  });
  const { errors } = await openMore(page, c, "m-gear");
  await expect(page.locator("[data-item]")).toHaveCount(4);
  await expect(page.locator('[data-item="headset"]')).toHaveClass(/own/);
  await expect(page.locator('[data-item="headset"]')).toContainText("Vex and Mara have one");
  await expect(page.locator('[data-gear-player="nap"]')).toContainText("old PSU");
  await expect(page.locator('[data-question="pcBroke"]')).toContainText("Clan fund pays, get a new PSU ($15)");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "gear");
  await onPhone(page, "gear");
  await page.locator('[data-item="mouse"]').getByRole("button", { name: "Buy for…" }).click();
  await page.locator('[data-item="mouse"] .mp-pick').getByRole("button", { name: "Jace" }).click();
  const dlg = page.getByRole("alertdialog");
  await expect(dlg).toContainText("Buy an optical mouse for Jace? $9");
  await dlg.getByRole("button", { name: "Buy, $9" }).click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "buy", what: "mouse", who: "squishy" });
  // the broken PC: answered like in the Locker room
  await page.locator('[data-question="pcBroke"] .ec button').first().click();
  await expect.poll(() => c.posts.some(([p, b]) => p.endsWith("/answer") && b.choice === 0)).toBe(true);
  expect(errors).toEqual([]);
});

test("Gear: nothing broken shows the spares and the repair cost", async ({ page }) => {
  const c = moreCareer("more-full");
  await openMore(page, c, "m-gear");
  await expect(page.locator('[data-broken="none"]')).toContainText("$15");
  await page.locator('[data-item="spares"]').getByRole("button", { name: "Buy" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Buy, $18" }).click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "buy", what: "spares", who: "" });
});

const offerState = (v: any) => {
  const t = v.more.transfers;
  t.offer = { who: "nap", name: "Sable", from: "duh", them: "Velocity Gaming", fee: 25, pay: 20, week: ABS };
  t.warned = ABS - 1;
  t.loyalty = 6;
  t.pull = 4;
  t.log = [
    { approach: "modem", name: "Zane", clan: "duh", quiet: true, answer: "no" },
    { who: "leek", name: "Vex", from: "sr", stayed: true, choice: 1 },
  ];
  ask(v, "poachOffer", "nap", { who: "nap", name: "Sable", from: "duh", them: "Velocity Gaming", fee: 25, pay: 20 }, 3, 1);
};

test("Transfers: the offer for your star, the timeline, going after their player", async ({ page }) => {
  const c = moreCareer("more-full", offerState, { poach: (v) => ({ ...structuredClone(v), did: { answer: "no" } }) });
  const { errors } = await openMore(page, c, "m-transfers");
  await expect(page.getByRole("heading", { name: "They want Sable" })).toBeVisible();
  await expect(page.locator("[data-roster]")).toHaveText("Roster 6 / 8: five play, the rest on the bench");
  await expect(page.locator("[data-timeline] li")).toHaveCount(2);
  await expect(page.locator('[data-question="poachOffer"]')).toContainText("The fund pays you to stay ($20)");
  await expect(page.locator("[data-moves] tbody tr")).toHaveCount(2);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "transfers");
  await onPhone(page, "transfers");
  await page.getByRole("button", { name: "Ask quietly first (free)" }).click();
  await expect.poll(() => c.morePosts().at(-1)?.do).toBe("poach");
  expect(c.morePosts().at(-1).quiet).toBe(true);
  await expect(page.locator('[data-answer="no"]')).toContainText("said no");
  await page.getByRole("button", { name: "Approach them, $10" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Offer, $10" }).click();
  await expect.poll(() => c.morePosts().at(-1)?.quiet).toBe(false);
  expect(errors).toEqual([]);
});

test("Transfers: a full roster says so and blocks approaches", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    const extra = v.career.players.filter((p: any) => p.clan === "56k").slice(0, 2);
    for (const p of extra) p.clan = v.career.clan.id;
  });
  await openMore(page, c, "m-transfers");
  await expect(page.locator("[data-blocked]")).toContainText("Your roster is full: 8 members");
  await expect(page.getByRole("button", { name: "Ask quietly first (free)" })).toBeDisabled();
});

test("#pickup: this week's PUG, a find to invite, who got noticed; reachable from the Locker room", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.pickup.find = { id: "pk325", name: "wei", pos: "entry" };
    v.more.pickup.who = ["nap", "leek"];
    v.career.players.find((p: any) => p.id === "nap").noticed = 3;
    v.career.players.find((p: any) => p.id === "leek").noticed = 1;
    const n = Math.max(...v.career.messages.map((m: any) => m.n));
    v.career.messages.push({ n: n + 1, chan: "#pickup", who: "nap", key: "more.irc.pug.0", args: {}, night: "w4" }, { n: n + 2, chan: "#pickup", who: "leek", key: "more.irc.pug.1", args: {}, night: "w4" });
  });
  const { errors } = await openMore(page, c, "locker");
  // (one #pickup: a channel like the others, its page a link in its topic; U-061)
  const pickup = page.locator(".career-irc-chans").getByRole("button", { name: "#pickup" });
  await expect(pickup).toHaveCount(1);
  await expect(page.locator('[data-more-link="m-pickup"]')).toHaveCount(0);
  await pickup.click();
  await expect(page.locator(".career-irc-log")).toContainText("<Vex>");
  await page.locator('[data-more-link="m-pickup"]').click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-pickup");
  await expect(careerMenuItem(page, "Locker room")).toHaveAttribute("data-open", "true");
  const lines = page.locator(".mp-pug .career-irc-line");
  expect(await lines.count()).toBeGreaterThanOrEqual(2);
  await expect(lines.last()).toContainText("<Vex>");
  await expect(page.locator("[data-pug-who]")).toContainText("Sable");
  await expect(page.locator("[data-noticed]")).toContainText("Other clans saw Sable");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "pickup");
  await onPhone(page, "pickup");
  await page.getByRole("button", { name: "Invite to tryouts" }).click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "pickupInvite", player: "pk325" });
  // back to the Locker room from the channel list
  await page.locator(".mp-pug .career-irc-chans").getByRole("button", { name: "#find-a-scrim" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "locker");
  expect(errors).toEqual([]);
});

test("#pickup: no channel entry when PUGs are off", async ({ page }) => {
  const c = moreCareer("more-fresh");
  await openMore(page, c, "locker");
  await expect(page.locator(".career-irc-chans")).toBeVisible();
  await expect(page.locator('[data-more-link="m-pickup"]')).toHaveCount(0);
});

test("Real life: who's away and when; the question with its choices", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.life.away = [
      { id: "celery", why: "exams", inWeeks: 1, weeks: 2, now: false, all: true },
      { id: "leek", why: "job", inWeeks: 0, weeks: 1, now: true, all: false },
    ];
    ask(v, "lifeAway", "celery", { name: "Mara", why: "exams" }, 2);
  });
  const { errors } = await openMore(page, c, "m-life");
  await expect(page.locator('[data-away-player="celery"]')).toContainText("Weeks 6 to 7");
  await expect(page.locator('[data-away-player="leek"]')).toContainText("Scrims; plays the match nights");
  await expect(page.locator('[data-question="lifeAway"]')).toContainText("Can you still make the matches?");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "life");
  await onPhone(page, "life");
  await page.locator('[data-question="lifeAway"] .ec button').nth(1).click();
  await expect.poll(() => c.posts.some(([p, b]) => p.endsWith("/answer") && b.choice === 1)).toBe(true);
  expect(errors).toEqual([]);
});

const unlocks = (v: any) => {
  const w = { year: 2004, season: "spring", week: 3 };
  v.more.looks.unlocks = [
    { id: "cup_c1", kind: "trophy", who: "", args: { kind: "cup", name: "Go4Frags Cup", year: 2004 }, ...w },
    { id: "cup_c2", kind: "trophy", who: "", args: { kind: "cupFinal", name: "LLC Cup", year: 2003 }, year: 2003, season: "fall", week: 8 },
    { id: "rival_firstWin_ns", kind: "trophy", who: "", args: { kind: "firstWin", vs: "ns", vsName: "Rampage Gaming" }, ...w },
    { id: "engrave_leek_ak47", kind: "gun_engrave", who: "leek", args: { gun: "ak47", name: "Vex", kills: 500 }, ...w },
    { id: "clutch_nap", kind: "clutch_decal", who: "nap", args: { gun: "awp", vs: 3 }, ...w },
    { id: "sponsor_pixelCorner_open", kind: "sponsor_patch", who: "", args: { who: "pixelCorner", div: "open", size: "small" }, ...w },
    { id: "lan_gold_1", kind: "lan_gold", who: "", args: { name: "Spring Frag Fest LAN" }, ...w },
  ];
  v.more.looks.former = [{ id: "engrave_toxic_ak47", kind: "gun_engrave", who: "toxic", args: { gun: "ak47", name: "Toxic", kills: 500 }, year: 2003, season: "fall", week: 5, nowAt: "ns", nowAtName: "Rampage Gaming" }];
  v.more.looks.progress.find((p: any) => p.who === "nap").kills = 412;
  v.more.rivalry.rivals[2].heat = 50;
};

test("Trophy cabinet: shelves, former members, unlocks with progress, buying jerseys", async ({ page }) => {
  const c = moreCareer("more-full", unlocks);
  const { errors } = await openMore(page, c, "m-cabinet");
  await expect(page.locator('[data-shelf="lan"] figure:not(.lock)')).toHaveCount(1);
  await expect(page.locator('[data-shelf="cups"] figure')).toHaveCount(3);
  await expect(page.locator('[data-shelf="former"]')).toContainText("Took it to Rampage Gaming");
  await expect(page.locator('[data-progress="nap"]')).toContainText("412 / 500");
  await expect(page.locator('[data-skin-studio="later"]')).toHaveCount(0);
  const skins = page.locator('[data-skin-studio="on"]');
  await expect(skins.getByRole("button", { name: "Open Skin Studio" })).toBeVisible();
  // (Make the skins only while an earned look still needs its skin)
  const pending = (c.view.more.looks.skins ?? []).filter((s: any) => (!s.gone && !s.skin) || (s.gone && s.skin)).length;
  await expect(skins.getByRole("button", { name: "Make the skins" })).toHaveCount(pending ? 1 : 0);
  await expect(page.locator('[data-rival="ns"]')).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "cabinet");
  await onPhone(page, "cabinet");
  await page.locator('[data-unlock="jerseys"]').getByRole("button", { name: "Buy, $20" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Buy, $20" }).click();
  await expect.poll(() => c.morePosts().at(-1)).toEqual({ do: "buy", what: "jerseys" });
  expect(errors).toEqual([]);
});

test("Trophy cabinet: a fresh career shows the goals, jerseys free in a Custom world", async ({ page }) => {
  const c = moreCareer("more-custom");
  await openMore(page, c, "m-cabinet");
  await expect(page.locator('[data-shelf="lan"] figure.lock')).toHaveCount(1);
  await expect(page.locator('[data-unlock="jerseys"]')).toContainText("Worn");
  await expect(page.locator('[data-unlock="jerseys"] button')).toHaveCount(0);
});

test("Make a player: the cap, now vs ceiling, over the cap blocks, adds to tryouts with the file", async ({ page }) => {
  const c = moreCareer("more-full");
  const { errors } = await openMore(page, c, "m-make");
  await expect(page.locator("[data-budget]")).toContainText("260");
  await expect(page.locator("[data-budget]")).toContainText("Open division cap: 260");
  await expect(page.locator('[data-skill="aim"] .v')).toHaveText("42 →");
  await expect(page.locator('[data-skill="aim"] .v .nsl-input')).toHaveValue("52");
  await page.locator('[data-make="name"]').fill("Doorstop");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "make");
  await onPhone(page, "make");
  await page.locator('[data-skill="aim"] input[type="range"]').fill("80");
  await expect(page.locator("[data-over]")).toContainText("28 points over the cap of 260");
  await expect(page.getByRole("button", { name: "Add to tryouts" })).toBeDisabled();
  await page.locator('[data-skill="aim"] input[type="range"]').fill("52");
  await page.getByRole("button", { name: "Add to tryouts" }).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/import"))?.[1]?.as).toBe("candidates");
  const file = JSON.parse(c.posts.find(([p]) => p.endsWith("/import"))![1].text);
  expect(file).toMatchObject({ format: "lsplayer", name: "Doorstop", voice: "" });
  expect(file.stats.aim + file.stats.reflexes + file.stats.nerve + file.stats.teamwork + file.stats.utility).toBe(260);
  await expect(page.getByText("Voice", { exact: true })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("Make a player: with the voice pack, a voice that fits, its sample, and it goes in the file", async ({ page }) => {
  const c = moreCareer("more-full");
  const voices = { installed: true, voices: [
    { id: "m0208", sex: "m", age: 26, language: "English", preview: true },
    { id: "n28132", sex: "m", age: 52, language: "English", preview: true },
    { id: "w6364_lite", sex: "f", age: 22, language: "German", preview: true },
  ] };
  const careerHandle = c.handle;
  c.handle = (path, post, body) => (path === "/api/botvoice/voices" ? voices : careerHandle(path, post, body));
  await page.route("**/api/botvoice/preview/**", (r) => r.fulfill({ status: 200, contentType: "audio/ogg", body: Buffer.from("OggS") }));
  const { errors } = await openMore(page, c, "m-make");
  const box = page.locator("[data-voice]");
  await expect(box).toContainText("Voice");
  const pick = page.locator('[data-make="voice"]');
  // (automatic until picked; a man's voices for a man, nearest his age first)
  await expect(pick).toHaveValue("");
  const gender = page.locator('select:has(option:text-is("Woman"))');
  await gender.selectOption("m");
  await expect(pick.locator("option")).toHaveText(["Automatic", "Man, 26, English · m0208", "Man, 52, English · n28132"]);
  await gender.selectOption("f");
  await expect(pick.locator("option")).toHaveText(["Automatic", "Woman, 22, German · w6364_lite"]);
  await expect(page.locator('[data-make="voice-play"]')).toBeDisabled();
  await pick.selectOption("w6364_lite");
  await expect(page.locator('[data-make="voice-play"]')).toBeEnabled();
  await page.locator('[data-make="name"]').fill("Mira");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "make-voice");
  await page.getByRole("button", { name: /Add to tryouts/ }).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/import"))?.[1]?.as).toBe("candidates");
  expect(JSON.parse(c.posts.find(([p]) => p.endsWith("/import"))![1].text)).toMatchObject({ name: "Mira", gender: "f", voice: "w6364_lite" });
  expect(errors).toEqual([]);
});

test("Make a player: a Custom world has no cap", async ({ page }) => {
  const c = moreCareer("more-custom");
  await openMore(page, c, "m-make");
  await expect(page.locator("[data-budget]")).toContainText("Custom world: no cap");
  await page.locator('[data-skill="aim"] input[type="range"]').fill("95");
  await expect(page.locator("[data-over]")).toHaveCount(0);
  await expect(page.locator('[data-skill="aim"] .v .nsl-input')).toHaveValue("95");
  await shot(page, "make-custom");
});

test("New career: Living world preset and Custom world (never Hardcore) go with the request", async ({ page }) => {
  const list = JSON.parse(readFileSync(join(here, "fixtures", "career", "rooms-list.json"), "utf8"));
  const world = JSON.parse(readFileSync(join(here, "fixtures", "career", "world.json"), "utf8"));
  const fresh = JSON.parse(readFileSync(join(here, "fixtures", "career", "more-custom.json"), "utf8"));
  const posts: [string, any][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: any) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return list;
      if (path === "/api/career/world") return world;
      if (path === "/api/career/hall") return { careers: [] };
      return fresh;
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  // (careerux: Consequences and Living world in How it plays, Custom world in More options)
  await newCareerStep(page, "How it plays");
  const fate = page.getByRole("radiogroup", { name: "Consequences" });
  await fate.getByRole("radio", { name: /^Hardcore/ }).click();
  await newCareerStep(page, "More options");
  await page.locator("[data-custom-toggle]").click();
  await newCareerStep(page, "How it plays");
  await expect(fate.getByRole("radio", { name: /^Hardcore/ })).toBeDisabled();
  await expect(fate.getByRole("radio", { name: /^Hardcore/ })).toContainText("Not with a Custom world.");
  await expect(fate.getByRole("radio", { name: /^Standard/ })).toHaveAttribute("aria-checked", "true");
  await page.locator('[data-world="full"]').click();
  await expect(page.locator("[data-custom-badge]")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "custom-world");
  await onPhone(page, "custom-world");
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/career/new")?.[1]).toMatchObject({ consequences: "standard", world: "full", custom_world: true });
  expect(errors).toEqual([]);
});
