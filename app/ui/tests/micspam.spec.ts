// Mic spammers on the Bots page's AI & voice tab, with every request faked (bots.config.ts): the settings, the
// soundboard (play a sample, rename, music or sound, on or off, remove, add from the Sounds page, a dropped
// file), the busy states. LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { botsTab, micspam, open, shot as picture, type Fake } from "./app-fakes";

const block = (page: Page) => page.getByRole("region", { name: "Mic spammers", exact: true });
const board = (page: Page) => block(page).locator('[data-micspam="board"]');
async function openTab(page: Page, fake: Fake) {
  const r = await open(page, { live: true, ...fake });
  await botsTab(page, "AI & voice").click();
  await expect(block(page)).toBeVisible();
  await block(page).scrollIntoViewIfNeeded();
  return r;
}

const MINE = { id: "u0a1b2c3d4e", name: "my favorite song", kind: "music", secs: 57, on: true, source: "yours", from: "" };
const TRACKS = [
  { path: "sound/roundsound/ct_win/rammstein_ctwin1.mp3", name: "rammstein ctwin1", group: "music" },
  { path: "sound/misc/headshot.wav", name: "headshot", group: "quake" },
];

test("mic spammers: the settings and the soundboard", async ({ page }) => {
  const { errors } = await openTab(page, { micspam: micspam({ clips: [...micspam().clips, MINE], sounds: TRACKS }) });
  const rows = block(page).locator(".setting .name");
  for (const [i, name] of ["Mic spammers", "Music on the mic", "Sound spam"].entries()) await expect(rows.nth(i)).toContainText(name);
  await expect(board(page).locator(".ms-clip[data-clip]")).toHaveCount(6);
  await expect(board(page).locator('[data-clip="u0a1b2c3d4e"]')).toContainText("Yours");
  await expect(board(page).locator('[data-clip="m_airhorn"]')).toContainText(/Made by Loner\W+Strike/);
  await expect(board(page).getByText("6 of 40")).toBeVisible();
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
    handle: (path, post) => (post && path === "/api/micspam/add" ? micspam({ clips: [...micspam().clips, MINE], clip: MINE }) : undefined),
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

test("mic spammers: one of your servers' Bots page has the settings and the soundboard", async ({ page }) => {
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
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab("bots" as never)));
  const board = page.locator('[data-micspam="board"]');
  await expect(board).toBeVisible();
  await expect(board.getByText("This server's mic spammers play these too")).toBeVisible();
  await expect(board.locator(".ms-clip[data-clip]")).toHaveCount(5);
  // (its Sounds page tracks are the server's: asked with its target)
  expect(asked.some((t) => t && t !== "local")).toBe(true);
  const talking = page.locator('section[data-group="talking"] .setting .name');
  for (const name of ["Mic spammers", "Music on the mic", "Sound spam"]) await expect(talking.filter({ hasText: name }).first()).toBeVisible();
  await board.scrollIntoViewIfNeeded();
  await picture(page, "micspam-server");
  expect(errors).toEqual([]);
});
