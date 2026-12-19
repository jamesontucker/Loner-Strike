// Mic spammers, their own page under Bots (Bots › Mic spammers), with every request faked (bots.config.ts): how it
// works, the line the settings come to, the settings (off by default), the soundboard (play a sample, rename, music
// or sound, on or off, remove, add from the Sounds page or all of it, a dropped file, a dropped pack), the busy
// states; a server's own Mic spammers tab; a named bot's Mic spam in Bot people. LS_SHOTS=<folder>: pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { LIVE, micspam, open, SETTINGS, shot as picture, type Fake } from "./app-fakes";

const block = (page: Page) => page.getByRole("region", { name: "Mic spammers", exact: true });
const board = (page: Page) => block(page).locator('[data-micspam="board"]');
/** The live game, with these settings changed */
const liveWith = (vals: Record<string, string>) => ({ ...LIVE, settings: SETTINGS.map((x) => (x.cvar in vals ? { ...x, value: vals[x.cvar] } : x)) });
async function openTab(page: Page, fake: Fake) {
  const r = await open(page, { live: true, ...fake });
  await page.locator('.bots-nav .settings-nav [data-part="micspam"]').click();
  await expect(block(page)).toBeVisible();
  return r;
}

const MINE = { id: "u0a1b2c3d4e", name: "my favorite song", kind: "music", secs: 57, on: true, source: "yours", from: "" };
const TRACKS = [
  { path: "sound/roundsound/ct_win/rammstein_ctwin1.mp3", name: "rammstein ctwin1", group: "music" },
  { path: "sound/misc/headshot.wav", name: "headshot", group: "quake" },
];

test("mic spammers: its own page under Bots, off by default, how it works and what the settings come to", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await openTab(page, { posts, micspam: micspam({ clips: [...micspam().clips, MINE], sounds: TRACKS }) });
  // (its own item in the list, not on AI & voice or the Bots tab any more)
  await expect(page.locator('.bots-nav .settings-nav [data-part="micspam"]')).toHaveAttribute("aria-current", /^(page|location)$/);
  await expect(block(page).locator(".ms-how")).toContainText("chatty");
  await expect(block(page).locator(".ms-how")).toContainText("stop the music");
  await expect(block(page).locator('[data-micspam="summary"]')).toHaveText("Off: no bot plays anything on the mic. Turn it on and about 1 bot in 25 becomes a mic spammer.");
  const rows = block(page).locator(".setting .name");
  for (const [i, name] of ["Mic spammers", "How many bots", "How often they play", "Music on the mic", "Sound spam"].entries()) await expect(rows.nth(i)).toContainText(name);
  await picture(page, "micspam-page-off");
  await block(page).locator(".setting").first().getByRole("button", { name: "On", exact: true }).click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/cmd" && JSON.stringify(b).includes("gm_micspam") && JSON.stringify(b).includes('"1"'))).toBe(true);
  expect(errors).toEqual([]);
});

test("mic spammers: the line says what the settings come to", async ({ page }) => {
  for (const [vals, says] of [
    [{ gm_micspam: "1" }, "About 1 bot in 25 plays songs or spams sound clips now and then."],
    [{ gm_micspam: "1", gm_micspam_bots: "3", gm_micspam_rate: "3", gm_micspam_sounds: "0" }, "About 1 bot in 5 plays songs all the time."],
    [{ gm_micspam: "1", gm_micspam_bots: "2", gm_micspam_rate: "2", gm_micspam_music: "0" }, "About 1 bot in 11 spams sound clips often."],
    [{ gm_micspam: "1", gm_micspam_music: "0", gm_micspam_sounds: "0" }, "On, but music and sound spam are both off, so nobody plays anything."],
  ] as [Record<string, string>, string][]) {
    await openTab(page, { answers: { "/api/state": liveWith(vals) } });
    await expect(block(page).locator('[data-micspam="summary"]')).toHaveText(says);
  }
  await picture(page, "micspam-page-on");
});

test("mic spammers: the settings and the soundboard", async ({ page }) => {
  const { errors } = await openTab(page, { micspam: micspam({ clips: [...micspam().clips, MINE], sounds: TRACKS }) });
  await expect(board(page).locator(".ms-clip[data-clip]")).toHaveCount(6);
  await expect(board(page).locator('[data-clip="u0a1b2c3d4e"]')).toContainText("Yours");
  await expect(board(page).locator('[data-clip="m_airhorn"]')).toContainText(/Made by Loner\W+Strike/);
  await expect(board(page).getByText("6 of 200")).toBeVisible();
  await expect(board(page).getByText("From the Sounds page (2)")).toBeVisible();
  // (not on the Bots tab: only here)
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await picture(page, "micspam-board");
  await board(page).getByText("From the Sounds page (2)").click();
  await expect(board(page).locator(".ms-track")).toHaveCount(2);
  await picture(page, "micspam-sounds-open");
  expect(errors).toEqual([]);
});

test("mic spammers: rename, music or sound, off, remove (asks), each saving with a spinner", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  let clips = [...micspam().clips, MINE];
  const fake: Fake = {
    posts,
    slow: { "/api/micspam/set": 700 },
    handle: (path, post, body) => {
      if (!post) return undefined;
      const b = body as Record<string, unknown>;
      if (path === "/api/micspam/set") clips = clips.map((c) => (c.id === b.id ? { ...c, ...b } : c));
      else if (path === "/api/micspam/remove") clips = clips.filter((c) => c.id !== b.id);
      else return undefined;
      return micspam({ clips });
      return undefined;
    },
  };
  await openTab(page, { ...fake, micspam: micspam({ clips }) });
  const mine = board(page).locator('[data-clip="u0a1b2c3d4e"]');
  await mine.getByRole("button", { name: "Rename" }).click();
  const box = page.getByRole("textbox", { name: "Name" });
  await box.fill("Track 7");
  await page.getByRole("button", { name: "Rename", exact: true }).last().click();
  await expect(mine.getByText("Saving…")).toBeVisible();
  await expect(board(page).locator('[data-clip="u0a1b2c3d4e"] .ms-name')).toHaveText("Track 7");
  expect(posts.some(([p, b]) => p === "/api/micspam/set" && b.name === "Track 7")).toBe(true);
  await board(page).locator('[data-clip="m_siren"]').getByRole("combobox").selectOption("music");
  await expect.poll(() => posts.some(([p, b]) => p === "/api/micspam/set" && b.id === "m_siren" && b.kind === "music")).toBe(true);
  await board(page).locator('[data-clip="m_airhorn"]').getByRole("switch").click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/micspam/set" && b.id === "m_airhorn" && b.on === false)).toBe(true);
  await expect(board(page).locator('[data-clip="m_airhorn"]')).toHaveClass(/off/);
  await picture(page, "micspam-edited");
  await mine.getByRole("button", { name: "Remove" }).click();
  await expect(page.getByText("Remove Track 7 from the soundboard?")).toBeVisible();
  await page.getByRole("button", { name: "Remove", exact: true }).last().click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/micspam/remove" && b.id === "u0a1b2c3d4e")).toBe(true);
});

test("mic spammers: a dropped file is added (converting shows a spinner); a file that isn't a sound is refused", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const fake: Fake = {
    posts,
    slow: { "/api/micspam/add": 900 },
    handle: (path, post) => (post && path === "/api/micspam/add" ? micspam({ clips: [...micspam().clips, MINE], added: [MINE], musicAdded: 1, soundsAdded: 0 }) : undefined),
  };
  await openTab(page, fake);
  const drop = async (name: string, type: string) => {
    const dt = await page.evaluateHandle(([n, t]) => {
      const d = new DataTransfer();
      d.items.add(new File([new Uint8Array([73, 68, 51, 3, 0, 0, 0, 0])], n, { type: t }));
      return d;
    }, [name, type]);
    await board(page).dispatchEvent("dragover", { dataTransfer: dt });
    await board(page).dispatchEvent("drop", { dataTransfer: dt });
  };
  await drop("my favorite song.mp3", "audio/mpeg");
  await expect(board(page).getByRole("button", { name: "Adding…" })).toBeVisible();
  await picture(page, "micspam-adding");
  await expect(board(page).locator('[data-clip="u0a1b2c3d4e"]')).toBeVisible();
  const add = posts.find(([p]) => p === "/api/micspam/add");
  expect(add?.[1].name).toBe("my favorite song.mp3");
  expect(typeof add?.[1].data).toBe("string");
  await drop("notes.txt", "text/plain");
  await expect(page.getByText("notes.txt isn't a sound file the soundboard takes. Use MP3, WAV, Ogg or FLAC.")).toBeVisible();
  expect(posts.filter(([p]) => p === "/api/micspam/add")).toHaveLength(1);
});

test("mic spammers: Add from the Sounds page", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await openTab(page, {
    posts,
    micspam: micspam({ sounds: TRACKS }),
    handle: (path, post) => (post && path === "/api/micspam/add-sound" ? micspam({ clips: [...micspam().clips, { ...MINE, id: "u1", name: "headshot", kind: "sound", secs: 1.2, source: "sounds", from: "sound/misc/headshot.wav" }], sounds: [TRACKS[0]] }) : undefined),
  });
  await board(page).getByText("From the Sounds page (2)").click();
  await board(page).locator(".ms-track").filter({ hasText: "headshot" }).getByRole("button", { name: "Add" }).click();
  await expect(board(page).locator('[data-clip="u1"]')).toContainText("From Sounds");
  expect(posts.some(([p, b]) => p === "/api/micspam/add-sound" && b.path === "sound/misc/headshot.wav")).toBe(true);
});

test("mic spammers: one of your servers has its own Mic spammers tab with the settings and the soundboard", async ({ page }) => {
  const { answer, resetFake } = await import("./fake-app/fake-api");
  resetFake();
  const errors: string[] = [];
  const asked: (string | null)[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const target = (await req.headerValue("x-target")) || null;
    if (url.pathname === "/api/micspam") {
      asked.push(target);
      return r.fulfill({ json: micspam({ sounds: TRACKS }) });
    }
    return r.fulfill({ json: answer(url.pathname, post, post ? req.postDataJSON() : null, target === "local" ? null : target) ?? {} });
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
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab("micspam" as never)));
  const board = page.locator('[data-micspam="board"]');
  await expect(board).toBeVisible();
  await expect(board.getByText("This server's mic spammers play these too")).toBeVisible();
  await expect(board.locator(".ms-clip[data-clip]")).toHaveCount(5);
  // (its Sounds page tracks are the server's: asked with its target)
  expect(asked.some((t) => t && t !== "local")).toBe(true);
  const rows = page.locator('[data-micspam="page"] .setting .name');
  for (const name of ["Mic spammers", "How many bots", "How often they play", "Music on the mic", "Sound spam"]) await expect(rows.filter({ hasText: name }).first()).toBeVisible();
  await expect(page.locator('[data-micspam="summary"]')).toHaveText("About 1 bot in 25 plays songs or spams sound clips now and then.");
  await board.scrollIntoViewIfNeeded();
  await picture(page, "micspam-server");
  expect(errors).toEqual([]);
});

test("mic spammers: a dropped sound pack (zip) and Add all from the Sounds page say what they added", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const pack = { ...micspam({ sounds: TRACKS }), added: [MINE], musicAdded: 4, soundsAdded: 30, notSounds: 2, leftOut: 0, problems: [] };
  await openTab(page, {
    posts,
    micspam: micspam({ sounds: TRACKS }),
    handle: (path, post) => (post && path === "/api/micspam/add" ? pack : post && path === "/api/micspam/add-sounds" ? { ...micspam(), added: [], musicAdded: 1, soundsAdded: 1, leftOut: 0, notSounds: 0, problems: [] } : undefined),
  });
  const dt = await page.evaluateHandle(() => {
    const d = new DataTransfer();
    d.items.add(new File([new Uint8Array([80, 75, 3, 4])], "hlss_pack.zip", { type: "application/zip" }));
    return d;
  });
  await board(page).dispatchEvent("dragover", { dataTransfer: dt });
  await board(page).dispatchEvent("drop", { dataTransfer: dt });
  await expect(page.getByText("Added 34 to the soundboard: 30 sounds, 4 songs. 2 files weren't sound files.")).toBeVisible();
  expect(posts.find(([p]) => p === "/api/micspam/add")?.[1].name).toBe("hlss_pack.zip");
  await board(page).getByRole("button", { name: "Add all 2 from the Sounds page" }).click();
  await expect(page.getByText("Added 2 to the soundboard: 1 sounds, 1 songs.")).toBeVisible();
  expect(posts.some(([p]) => p === "/api/micspam/add-sounds")).toBe(true);
});

const here = dirname(fileURLToPath(import.meta.url));
test("mic spammers: a named bot's own Mic spam in Bot people", async ({ page }) => {
  const status = JSON.parse(readFileSync(join(here, "fixtures", "botchat", "people-status.json"), "utf8"));
  status.people.fixed = [
    { name: "Cliffe", arch: "-", traits: [], aim: 85, reflexes: null, aggression: null, teamwork: null, sex: "", other: [] },
    { name: "DJ Pony", arch: "-", traits: [], aim: null, reflexes: null, aggression: null, teamwork: null, sex: "", micspam: "music", other: [] },
  ];
  const posts: [string, any][] = []; // eslint-disable-line @typescript-eslint/no-explicit-any
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    const body = post ? r.request().postDataJSON() : null;
    if (post) posts.push([path, body]);
    if (path === "/api/tools/people") return r.fulfill({ json: status });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Named bots", exact: true }).click();
  const list = page.locator(".pp-named-list");
  await expect(list.locator("li").nth(1)).toContainText("Mic spam: Music");
  await list.getByRole("button", { name: "Edit" }).first().click();
  const form = page.locator(".pp-named-form");
  const pick = form.getByRole("combobox", { name: "Mic spam", exact: true });
  await expect(pick).toHaveValue("");
  await expect(pick.locator("option")).toHaveText(["By personality", "Never", "Music", "Sound clips"]);
  await pick.selectOption({ label: "Never" });
  await expect(list.locator("li").first()).toContainText("Mic spam: Never");
  if (process.env.LS_SHOTS) {
    await form.scrollIntoViewIfNeeded();
    await page.screenshot({ path: `${process.env.LS_SHOTS}/micspam-named-${page.viewportSize()!.width}.png` });
  }
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/people/save"))?.[1].people.fixed.map((f: { micspam?: string }) => f.micspam ?? "")).toEqual(["never", "music"]);
  expect(errors).toEqual([]);
});
