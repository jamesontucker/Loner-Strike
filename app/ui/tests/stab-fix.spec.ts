// stab-fix-app-120: the 2.0 stability review's UI findings (STAB-ui.md), each a check that failed before
// its fix. Every request faked (app-fakes.ts):
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/stab-fix.config.ts stab-fix
import { expect, test, type Page } from "@playwright/test";
import { LIVE, micspam, MODES, open } from "./app-fakes";

/** a WAV of `secs` seconds (8 kHz, 8-bit, a quiet tone) */
function wav(secs: number) {
  const n = 8000 * secs;
  const b = Buffer.alloc(44 + n);
  b.write("RIFF", 0); b.writeUInt32LE(36 + n, 4); b.write("WAVE", 8); b.write("fmt ", 12);
  b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(8000, 24); b.writeUInt32LE(8000, 28); b.writeUInt16LE(1, 32); b.writeUInt16LE(8, 34);
  b.write("data", 36); b.writeUInt32LE(n, 40);
  for (let i = 0; i < n; i++) b[44 + i] = 128 + Math.round(20 * Math.sin(i / 9));
  return b;
}
const SONG = { id: "u0a1b2c3d4e", name: "my favorite song", kind: "music", secs: 30, on: true, source: "yours", from: "" };
const SONG2 = { id: "u0a1b2c3d4f", name: "second song", kind: "music", secs: 30, on: true, source: "yours", from: "" };
const board = (page: Page) => page.getByRole("region", { name: "Mic spammers", exact: true });
const media = (page: Page) => page.evaluate(() => ((window as unknown as { __media?: HTMLMediaElement[] }).__media ?? []).map((m) => ({ src: m.src.replace(/^.*sample\//, ""), paused: m.paused })));

test("UI-02: a Mic spammers sample stops when its page closes, and only one plays at a time", async ({ page, browserName }) => {
  test.skip(browserName === "webkit", "WebKit on Windows has no media playback in Playwright");
  await page.addInitScript(() => {
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (this: HTMLMediaElement) {
      const w = window as unknown as { __media?: HTMLMediaElement[] };
      (w.__media ??= []).push(this);
      return play.call(this);
    };
  });
  await open(page, { live: true, micspam: micspam({ clips: [...micspam().clips, SONG, SONG2] }) });
  const tone = wav(30);
  await page.route("**/api/micspam/sample/**", (r) => r.fulfill({ body: tone, contentType: "audio/wav" }));
  await page.locator('.bots-nav .settings-nav [data-part="micspam"]').click();
  await board(page).locator(`[data-clip="${SONG.id}"] .ms-play`).click();
  await expect.poll(async () => (await media(page))[0]?.paused, { timeout: 8000 }).toBe(false);
  // one at a time on the page: the second Play stops the first
  await board(page).locator(`[data-clip="${SONG2.id}"] .ms-play`).click();
  await expect.poll(async () => (await media(page)).filter((m) => !m.paused).map((m) => m.src.slice(0, 11))).toEqual([SONG2.id]);
  await expect(board(page).locator(`[data-clip="${SONG.id}"] .ms-play`)).toHaveText("Play");
  // leaving Mic spammers stops what it plays
  await page.locator('.bots-nav .settings-nav [data-part^="bots:"]').first().click();
  await expect(board(page)).toHaveCount(0);
  await expect.poll(async () => (await media(page)).filter((m) => !m.paused).length).toBe(0);
  // back: Play, and one again (none left over from before)
  await page.locator('.bots-nav .settings-nav [data-part="micspam"]').click();
  await expect(board(page).locator(`[data-clip="${SONG2.id}"] .ms-play`)).toHaveText("Play");
  await board(page).locator(`[data-clip="${SONG.id}"] .ms-play`).click();
  await expect.poll(async () => (await media(page)).filter((m) => !m.paused).length).toBe(1);
});

test("UI-03: one file that can't be read is named, and the files after it still go", async ({ page }) => {
  await page.addInitScript(() => {
    const read = FileReader.prototype.readAsDataURL;
    FileReader.prototype.readAsDataURL = function (this: FileReader, f: Blob) {
      // (a file that went away or can't be read: an iCloud placeholder, one deleted meanwhile)
      if ((f as File).name === "b.wav") {
        setTimeout(() => this.onerror?.(new ProgressEvent("error") as ProgressEvent<FileReader>), 0);
        return;
      }
      return read.call(this, f);
    };
  });
  const posts: [string, Record<string, unknown>][] = [];
  const b = micspam({ clips: micspam().clips });
  await open(page, {
    live: true, posts, micspam: b,
    handle: (path, post, body) => (post && path === "/api/micspam/add" ? { ...b, clips: [...b.clips, { ...SONG, id: `u${(body as { name: string }).name}`, name: (body as { name: string }).name }], soundsAdded: 1, musicAdded: 0 } : undefined),
  });
  await page.locator('.bots-nav .settings-nav [data-part="micspam"]').click();
  const tone = wav(1);
  await board(page).locator('input[type="file"][accept]').setInputFiles([
    { name: "a.wav", mimeType: "audio/wav", buffer: tone },
    { name: "b.wav", mimeType: "audio/wav", buffer: tone },
    { name: "c.wav", mimeType: "audio/wav", buffer: tone },
  ]);
  await expect.poll(() => posts.filter(([p]) => p === "/api/micspam/add").map(([, x]) => x.name)).toEqual(["a.wav", "c.wav"]);
  await expect(page.getByText(/Couldn't add b\.wav/)).toBeVisible();
  await expect(page.getByText(/Added 2/)).toBeVisible();
  await expect(page.getByText("Couldn't reach the app. Try again.")).toHaveCount(0);
});

// ---- the Rules page's tables (UI-05) ----------------------------------------------------------------
const HEROES = {
  mode: "shero",
  tables: [{
    id: "sh_heroes",
    cols: [{ key: "health", kind: "int", min: 1, max: 1000 }, { key: "gravity", kind: "float", min: 0.1, max: 3 }],
    rows: [{ id: "batman", label: "Batman", values: { health: "125", gravity: "1.0" }, defaults: { health: "125", gravity: "1.0" } }],
  }],
};
async function rules(page: Page, tables: () => "fail" | object) {
  const posts: [string, Record<string, unknown>][] = [];
  const modes = [...MODES, { ...MODES[0], id: "shero", name: "SuperHero" }];
  // (the Rules page's mode tab shows with one of the mode's own settings: SuperHero's top level)
  const top = { cvar: "sh_maxlevels", name: "Top level", cat: 2, scope: 2, value: "10", values: "5 10 20", labels: "5|10|20", visible: 1 };
  const live = { ...LIVE, modes, state: { ...LIVE.state, mode: "shero" }, settings: [...LIVE.settings, top] };
  const r = await open(page, { live: true, modes, posts, handle: (path, post) => (!post && path === "/api/state" ? live : undefined) });
  // (after the page is up: this answer wins over the fake app's)
  await page.route("**/api/app/mode-tables*", (x) => {
    if (x.request().method() === "POST") {
      posts.push(["/api/app/mode-tables", x.request().postDataJSON() as Record<string, unknown>]);
      return x.fulfill({ json: { ok: true, changed: 1 } });
    }
    const t = tables();
    return t === "fail" ? x.fulfill({ status: 500, body: "no" }) : x.fulfill({ json: t });
  });
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().go("match")));
  return { ...r, posts };
}

test("UI-05: the tables say when they couldn't load, with Try again", async ({ page }) => {
  let fail = true;
  const { errors } = await rules(page, () => (fail ? "fail" : HEROES));
  const err = page.getByText("Couldn't load these tables.", { exact: false });
  await expect(err).toBeVisible({ timeout: 15_000 });
  fail = false;
  await page.getByRole("alert").filter({ hasText: "Couldn't load these tables." }).getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("heading", { name: "Heroes" })).toBeVisible();
  await expect(err).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("UI-05: a value the app would round or refuse is marked, said, and never sent", async ({ page }) => {
  const { posts, errors } = await rules(page, () => HEROES);
  await expect(page.getByRole("heading", { name: "Heroes" })).toBeVisible({ timeout: 15_000 });
  const health = page.getByRole("spinbutton", { name: "Batman: Health" });
  const save = page.locator(".mode-table").getByRole("button", { name: "Save" });
  await health.fill("1.5");
  await expect(health).toHaveAttribute("aria-invalid", "true");
  await expect(page.getByTestId("table-bad")).toHaveText("Batman (Health): type a whole number from 1 to 1000.");
  await expect(save).toBeDisabled();
  await health.fill("99999");
  await expect(page.getByTestId("table-bad")).toHaveText("Batman (Health): type a number from 1 to 1000.");
  await expect(save).toBeDisabled();
  await page.getByRole("spinbutton", { name: "Batman: Gravity" }).fill("0.05");
  await health.fill("200");
  await expect(health).not.toHaveAttribute("aria-invalid", "true");
  await expect(page.getByTestId("table-bad")).toHaveText("Batman (Gravity): type a number from 0.1 to 3.");
  await page.getByRole("spinbutton", { name: "Batman: Gravity" }).fill("0.8");
  await expect(page.getByTestId("table-bad")).toHaveCount(0);
  await save.click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/app/mode-tables").map(([, b]) => b.rows)).toEqual([[{ id: "batman", values: { health: "200", gravity: "0.8" } }]]);
  expect(errors).toEqual([]);
});

test("UI-06: Jump to finds Auto radar (Settings › Game)", async ({ page }) => {
  await open(page, { section: "play" });
  await page.locator(".jump-btn").click();
  const jump = page.getByRole("dialog", { name: "Jump to" });
  for (const word of ["radar", "overview"]) {
    await jump.getByRole("combobox").fill(word);
    await expect(jump.getByRole("option").filter({ hasText: /^Game/ }).filter({ hasText: "Settings" })).toHaveCount(1);
  }
});
