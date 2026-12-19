// A person's Looks in Career (views/career/looksKit.tsx, career/persona.rs): Change photo (a picture
// checked by its bytes, cropped to a square, Saving…, then the photo everywhere the person shows),
// Use the default, the Model on each side with its preview, and the Voice (only the ones that fit).
// Also the Voice on Bot people's Named bots and a bot friend's card, set back to Automatic when Man or
// woman or the age changes. Every request faked (tests/bots.config.ts); LS_MODEL_API: the game's own
// models for the previews. LS_SHOTS=<folder>: pictures before and after, at 1440 and the phone's 390.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";
import { careerNav, open, shot as picture } from "./app-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const here = dirname(fileURLToPath(import.meta.url));
const fixture = (dir: string, name: string) => JSON.parse(readFileSync(join(here, "fixtures", dir, `${name}.json`), "utf8"));
const shot = async (page: Page, name: string) => {
  await page.mouse.move(2, 2);
  await picture(page, `career-looks-${name}`);
};

// (Chromium's software WebGL flags, for Chromium only: given to WebKit too they forced a fresh WebKit launch for this file, and late
// in the long WebKit run that launch hung - test 372 of play-wk, install 3)
test.use({ launchOptions: [async ({ browserName }, use) => use(browserName === "chromium" ? { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } : {}), { scope: "worker" }] });
test.beforeEach(async ({ page }) => {
  test.setTimeout(300_000);
  page.on("console", (m) => m.type() === "error" && !/404|Failed to load resource/.test(m.text()) && console.log("CONSOLE", m.text().slice(0, 300)));
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

// ---- a picture to pick: a PNG made here (a face on a colored ground, wider than tall) -----------------
function crc32(b: Buffer) {
  let c = ~0;
  for (const x of b) {
    c ^= x;
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return ~c >>> 0;
}
function chunk(type: string, data: Buffer) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
function facePng(w = 480, h = 320) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 0;
    for (let x = 0; x < w; x++) {
      const i = y * (w * 3 + 1) + 1 + x * 3;
      const dx = (x - w / 2) / (h * 0.28), dy = (y - h * 0.42) / (h * 0.34);
      const face = dx * dx + dy * dy < 1;
      const eye = [-0.35, 0.35].some((ex) => (dx - ex) ** 2 + (dy + 0.25) ** 2 < 0.012);
      const mouth = Math.abs(dy - 0.35) < 0.05 && Math.abs(dx) < 0.4;
      const [r, g, b] = eye || mouth ? [40, 30, 30] : face ? [232, 190, 150] : y > h * 0.8 ? [60, 90, 140] : [80 + (x * 120) / w, 140, 170];
      raw[i] = r;
      raw[i + 1] = g;
      raw[i + 2] = b;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 2;
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]);
}

// ---- the voice pack's cast and the fit (botvoice/live.rs) -----------------------------------------------
const VOICES = {
  installed: true,
  ages: ["kid", "teen", "adult", "old"],
  bands: [[16, 21], [17, 24], [22, 41], [40, 66]],
  voices: [
    { id: "lk_m19", sex: "m", age: 19, language: "English", preview: true },
    { id: "lk_m24", sex: "m", age: 24, language: "English", preview: true },
    { id: "lk_m33", sex: "m", age: 33, language: "Russian", preview: true },
    { id: "lk_m50", sex: "m", age: 50, language: "English", preview: true },
    { id: "lk_f22", sex: "f", age: 22, language: "English", preview: true },
    { id: "lk_f30", sex: "f", age: 30, language: "English", preview: true },
  ],
};
const fitFor = (sex: string, age: string) => {
  const band = ["kid", "teen", "adult", "old"].indexOf(age);
  const b = band >= 0 ? VOICES.bands[band] : /^\d+$/.test(age) ? VOICES.bands[+age <= 16 ? 0 : +age <= 19 ? 1 : +age >= 40 ? 3 : 2] : null;
  return VOICES.voices.filter((v) => v.sex === sex && (!b || (v.age >= b[0] && v.age <= b[1]))).map((v) => v.id);
};
const voiceAnswers = (path: string, q: URLSearchParams) => {
  if (path === "/api/botvoice/voices") return VOICES;
  if (path === "/api/botvoice/fit") return { installed: true, lang: "en", langName: "English", voices: fitFor(q.get("sex") ?? "", q.get("age") ?? "") };
  return undefined;
};

// ---- Career: the after-match career with candidates, and the Looks routes ---------------------------------
const ID = "c-20430-1";
const OPTIONS = {
  ct: [
    ...["urban", "gsg9", "sas", "gign"].map((m) => ({ value: m, label: { urban: "SEAL Team 6", gsg9: "GSG-9", sas: "SAS", gign: "GIGN" }[m], kind: "stock", model: m })),
    { value: "custom:vader", label: "vader", kind: "custom", model: "vader" },
  ],
  t: [
    ...["terror", "leet", "arctic", "guerilla"].map((m) => ({ value: m, label: { terror: "Phoenix Connexion", leet: "Elite Crew", arctic: "Arctic Avengers", guerilla: "Guerilla Warfare" }[m], kind: "stock", model: m })),
    { value: "skin:my-leet", label: "Leet, chrome", kind: "skin", base: "leet", model: "leet" },
    { value: "custom:vader", label: "vader", kind: "custom", model: "vader" },
  ],
};

function looksCareer() {
  const v = fixture("career", "after-match");
  const t = fixture("career", "own-tryouts");
  v.career.players.push(...t.career.players.filter((p: any) => p.clan === "trial").slice(0, 3));
  v.tryouts = { ...t.tryouts, signed: 5, ready: true, tag: "bH" };
  const photos = new Map<string, Buffer>();
  const posts: [string, any][] = [];
  let now = v;
  let n = 0;
  const person = (who: string) => (who === "you" ? (now.career.you ??= {}) : now.career.players.find((p: any) => p.id === who));
  const looks = (who: string) => {
    const p = person(who);
    const fit = who === "you" ? null : { installed: true, lang: "en", langName: "English", sex: p.g ?? "m", age: "adult", voices: fitFor(p.g ?? "m", "adult") };
    return { ok: true, who, photo: p.photo ?? "", models: { ct: p.models?.ct?.pick ?? "", t: p.models?.t?.pick ?? "" }, missing: { ct: false, t: false }, options: OPTIONS, voice: p.voice ?? "", voices: fit, micspam: who === "you" ? null : p.micspam ?? "", photoSide: 256 };
  };
  const handle = (path: string, post: boolean, body: any, q: URLSearchParams) => {
    const va = voiceAnswers(path, q);
    if (va) return va;
    if (!path.startsWith("/api/career")) return undefined;
    if (post && !path.endsWith("/crest")) posts.push([path, body]);
    if (path === "/api/career") return fixture("career", "list");
    const m = /^\/api\/career\/[^/]+\/photo\/([0-9a-f]{16})\.png$/.exec(path);
    if (m) return photos.get(m[1]) ?? Buffer.alloc(0);
    if (path.endsWith("/looks")) {
      if (!post) return looks(q.get("who") ?? "");
      const p = person(body.who);
      if (body.photo) {
        const stamp = (++n).toString(16).padStart(16, "0");
        photos.set(stamp, Buffer.from(String(body.photo).split("base64,")[1], "base64"));
        p.photo = stamp;
      } else if (body.clearPhoto) delete p.photo;
      else if (body.side) {
        p.models ??= {};
        const o = OPTIONS[body.side as "ct" | "t"].find((x) => x.value === body.model);
        if (o) p.models[body.side] = { pick: o.value, model: o.model };
        else delete p.models[body.side];
      } else if (body.voice !== undefined) p.voice = body.voice;
      else if (body.micspam !== undefined) {
        if (body.micspam) p.micspam = body.micspam;
        else delete p.micspam;
      }
      now = structuredClone(now);
      return { ...now, looks: looks(body.who) };
    }
    return now;
  };
  return { handle, posts, photos, view: () => now };
}

async function openCareer(page: Page, c: ReturnType<typeof looksCareer>, slow = 0) {
  await open(page, { section: "career", handle: c.handle, slow: slow ? { [`/api/career/${ID}/looks`]: slow } : undefined });
  // (the photo route answers a PNG, not JSON: open() sends a Buffer as bytes)
  await page.route((u) => /\/api\/career\/[^/]+\/photo\//.test(u.pathname), async (r) => {
    const b = c.handle(new URL(r.request().url()).pathname, false, null, new URLSearchParams()) as Buffer;
    return b?.length ? r.fulfill({ body: b, contentType: "image/png" }) : r.fulfill({ status: 404, body: "" });
  });
  // (the Model preview: Creature Studio's model route, from LS_MODEL_API when it's set)
  await page.route((u) => u.pathname.startsWith("/api/tools/creatures/model") || u.pathname.startsWith("/api/tools/assets/"), async (r) => {
    const api = process.env.LS_MODEL_API;
    const u = new URL(r.request().url());
    const res = api ? await r.fetch({ url: api + u.pathname + u.search }).catch(() => null) : null;
    return res ? r.fulfill({ response: res }) : r.fulfill({ status: 404, body: "" });
  });
}

/** the places a person's picture shows, pictured (Team, the Locker room, Scouting, Home, League) */
async function everywhere(page: Page, tag: string) {
  for (const [nav, name] of [["Team", "team"], ["Locker room", "locker"], ["Scouting", "scouting"], ["Home", "home"], ["League", "league"]] as const) {
    await careerNav(page, nav).click();
    await page.waitForTimeout(900);
    await shot(page, `${name}-${tag}`);
  }
}

test("Looks: a photo of your own, a model on each side and a voice, shown everywhere the person is", async ({ page }) => {
  const c = looksCareer();
  await openCareer(page, c, 700);
  await everywhere(page, "before");
  await careerNav(page, "Team").click();
  // Leek's sheet: Looks
  await page.locator('.team-tab [data-person="leek"]').first().click();
  await page.locator('.team-sheet [data-looks="leek"]').click();
  const dlg = page.locator('[data-looks-dialog="leek"]');
  await expect(dlg).toBeVisible();
  await expect(dlg.getByRole("heading", { name: "Leek: looks" })).toBeVisible();
  await expect(dlg).toContainText("Right now it's their model's picture.");
  await shot(page, "dialog-before");
  // a file that isn't a picture: a plain message, nothing sent
  const file = dlg.locator('[data-looks="photo-file"]');
  await file.setInputFiles({ name: "notes.png", mimeType: "image/png", buffer: Buffer.from("this is text, not a picture") });
  await expect(page.getByText("That file isn't a PNG, JPG or WebP picture.")).toBeVisible();
  // a huge one: refused before it's read
  await file.setInputFiles({ name: "huge.jpg", mimeType: "image/jpeg", buffer: Buffer.alloc(21 << 20, 0xff) });
  await expect(page.getByText("That picture is too big. Pick one under 20 MB.")).toBeVisible();
  expect(c.posts.filter(([p]) => p.endsWith("/looks"))).toEqual([]);
  // a real one: the square crop, dragged and zoomed, then Save photo (Saving… while it goes)
  await file.setInputFiles({ name: "me.png", mimeType: "image/png", buffer: facePng() });
  const crop = dlg.locator('[data-looks="crop"]');
  await expect(crop).toBeVisible();
  await dlg.getByRole("slider", { name: "Zoom" }).fill("1.4");
  const box = (await crop.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2 + 30, box.y + box.height / 2, { steps: 4 });
  await page.mouse.up();
  await shot(page, "dialog-crop");
  await dlg.getByRole("button", { name: "Save photo" }).click();
  await expect(dlg.getByRole("button", { name: "Saving…" })).toBeVisible();
  await expect(page.getByText("Photo saved.")).toBeVisible();
  const sent = c.posts.find(([p, b]) => p.endsWith("/looks") && b.photo)![1];
  expect(sent.who).toBe("leek");
  expect(sent.photo).toMatch(/^data:image\/png;base64,/);
  // (the square: 256 x 256)
  const png = Buffer.from(sent.photo.split(",")[1], "base64");
  expect([png.readUInt32BE(16), png.readUInt32BE(20)]).toEqual([256, 256]);
  await expect(dlg.locator('.career-portrait[data-photo="1"]')).toBeVisible();
  await expect(dlg).toContainText("Use the default");
  // the Model: CT side SAS, T side a custom model, with the preview
  const ct = dlg.locator('[data-looks="model-ct"]');
  await ct.selectOption("sas");
  await expect.poll(() => c.view().career.players.find((p: any) => p.id === "leek").models?.ct?.pick).toBe("sas");
  await expect(dlg.locator(".lk-preview")).not.toContainText("Automatic has no preview");
  await page.waitForTimeout(process.env.LS_MODEL_API ? 4000 : 300);
  await shot(page, "dialog-model-ct");
  await dlg.getByRole("tab", { name: "T side", exact: true }).click();
  await dlg.locator('[data-looks="model-t"]').selectOption("custom:vader");
  await expect(dlg).toContainText("A custom model from your game's models folder.");
  await page.waitForTimeout(process.env.LS_MODEL_API ? 4000 : 300);
  await shot(page, "dialog-model-t");
  // the Voice: a man's, of his age group (an adult: not the teen's, not the old man's)
  const voice = dlg.locator('[data-make="voice"]');
  const offered = await voice.locator("option").evaluateAll((o) => o.map((x) => (x as HTMLOptionElement).value));
  expect(offered).toEqual(["", "lk_m24", "lk_m33"]);
  await voice.selectOption("lk_m24");
  await expect.poll(() => c.view().career.players.find((p: any) => p.id === "leek").voice).toBe("lk_m24");
  await expect(dlg.getByRole("button", { name: "Play sample" })).toBeEnabled();
  await shot(page, "dialog-after");
  await dlg.getByRole("button", { name: "Close" }).click();
  // your own: photo and model; your voice is your mic
  await page.locator('.team-tab [data-person="you"]').first().click();
  await page.locator('.team-sheet [data-looks="you"]').click();
  const me = page.locator('[data-looks-dialog="you"]');
  await expect(me).toContainText("Your voice is your own: your microphone.");
  await me.locator('[data-looks="photo-file"]').setInputFiles({ name: "me.webp", mimeType: "image/png", buffer: facePng(300, 420) });
  await me.getByRole("button", { name: "Save photo" }).click();
  await expect(page.getByText("Photo saved.")).toBeVisible();
  await me.locator('[data-looks="model-ct"]').selectOption("gsg9");
  await shot(page, "dialog-you");
  await me.getByRole("button", { name: "Close" }).click();
  // a rival from Scouting
  await careerNav(page, "Scouting").click();
  const rival = page.locator(".sc-cmpw [data-looks]").first();
  const rid = (await rival.getAttribute("data-looks"))!;
  await rival.click();
  const rd = page.locator(`[data-looks-dialog="${rid}"]`);
  await rd.locator('[data-looks="photo-file"]').setInputFiles({ name: "rival.jpg", mimeType: "image/png", buffer: facePng(320, 320) });
  await rd.getByRole("button", { name: "Save photo" }).click();
  await expect(page.getByText("Photo saved.")).toBeVisible();
  await rd.getByRole("button", { name: "Close" }).click();
  // the photos everywhere they show
  await everywhere(page, "after");
  // (Scouting: the rival's and Leek's photos side by side, and the rival's in the list)
  await careerNav(page, "Scouting").click();
  await expect.poll(() => page.locator('.career-portrait[data-photo="1"]').count()).toBeGreaterThanOrEqual(3);
  // (the Locker room: Leek's whois)
  await careerNav(page, "Locker room").click();
  await page.locator(".career-irc-nick").filter({ hasText: /^[@+]?Leek$/ }).first().click();
  await expect(page.locator(".career-person .career-portrait[data-photo]")).toBeVisible();
  await page.waitForTimeout(500);
  await shot(page, "locker-leek");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(600);
  await shot(page, "locker-phone");
  // and back to the default picture
  await page.setViewportSize({ width: 1440, height: 900 });
  await careerNav(page, "Team").click();
  await page.locator('.team-tab [data-person="leek"]').first().click();
  await page.locator('.team-sheet [data-looks="leek"]').click();
  await page.locator('[data-looks-dialog="leek"]').getByRole("button", { name: "Use the default" }).click();
  await expect(page.getByText("Back to the default picture.")).toBeVisible();
  expect(c.view().career.players.find((p: any) => p.id === "leek").photo).toBeUndefined();
});

const FRIENDS_TAB = (JSON.parse(readFileSync(join(here, "..", "src", "locales", "en", "botfriends.json"), "utf8")) as any).people.tab as string;

// ---- Bot people: Named bots' Voice and a bot friend's card ----------------------------------------------
async function openPeople(page: Page, posts: [string, any][]) {
  const status = fixture("botchat", "people-status");
  status.people.fixed = [
    { name: "Cliffe", arch: "-", traits: [{ key: "age", value: "adult" }], aim: 85, reflexes: 75, aggression: null, teamwork: null, sex: "man", voice: "lk_m24", other: [] },
    { name: "Anna", arch: "-", traits: [], aim: 60, reflexes: null, aggression: null, teamwork: null, sex: "", other: [] },
  ];
  const friends = fixture("botfriends", "list");
  friends.friends[1].card.voice = "lk_f22";
  friends.friends[1].card.age = 22;
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const u = new URL(r.request().url());
    const path = u.pathname;
    const post = r.request().method() === "POST";
    const body = post ? r.request().postDataJSON() : null;
    if (post) posts.push([path, body]);
    const va = voiceAnswers(path, u.searchParams);
    if (va) return r.fulfill({ json: va });
    if (path === "/api/tools/people") return r.fulfill({ json: status });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    if (path === "/api/tools/people/hobby-words") return r.fulfill({ json: fixture("botchat", "hobby-words-en") });
    if (path.startsWith("/api/botfriends")) {
      const f = friends.friends.find((x: any) => x.id === body?.id);
      if (path.endsWith("/update") && f) {
        if (body.gender !== undefined) {
          if (f.card.voice && body.gender !== f.card.gender) f.card.voice = "";
          f.card.gender = body.gender;
        }
        if (body.voice !== undefined) f.card.voice = body.voice;
      }
      return r.fulfill({ json: { ...friends, invited: friends.friends.filter((x: any) => x.invited).length } });
    }
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  return friends;
}

test("Looks: Mic spam per person (By personality, Never, Music, Sound clips), saved on them; never yours", async ({ page }) => {
  const c = looksCareer();
  await openCareer(page, c, 700);
  await careerNav(page, "Team").click();
  await page.locator('.team-tab [data-person="leek"]').first().click();
  await page.locator('.team-sheet [data-looks="leek"]').click();
  const dlg = page.locator('[data-looks-dialog="leek"]');
  const part = dlg.locator('[data-looks-part="micspam"]');
  await expect(part.getByRole("heading", { name: "Mic spam" })).toBeVisible();
  const pick = part.getByRole("combobox", { name: "Mic spam" });
  await expect(pick).toHaveValue("");
  await expect(pick.locator("option")).toHaveText(["By personality", "Never", "Music", "Sound clips"]);
  await pick.selectOption("music");
  await expect.poll(() => c.view().career.players.find((p: any) => p.id === "leek").micspam).toBe("music");
  expect(c.posts.find(([p, b]) => p.endsWith("/looks") && b.micspam !== undefined)?.[1]).toEqual({ who: "leek", micspam: "music" });
  await expect(pick).toHaveValue("music");
  await part.scrollIntoViewIfNeeded();
  await shot(page, "dialog-micspam");
  // back to By personality: nothing kept on them
  await pick.selectOption("");
  await expect.poll(() => "micspam" in c.view().career.players.find((p: any) => p.id === "leek")).toBe(false);
  await dlg.getByRole("button", { name: "Close" }).click();
  // your own: no Mic spam (your mic is your own)
  await page.locator('.team-tab [data-person="you"]').first().click();
  await page.locator('.team-sheet [data-looks="you"]').click();
  await expect(page.locator('[data-looks-dialog="you"] [data-looks-part="micspam"]')).toHaveCount(0);
});

test("Voice on Named bots and bot friends: only the ones that fit, back to Automatic when Man or woman changes", async ({ page }) => {
  const posts: [string, any][] = [];
  const friends = await openPeople(page, posts);
  await page.getByRole("button", { name: "Named bots", exact: true }).click();
  const list = page.locator(".pp-named-list");
  await list.getByRole("button", { name: "Edit" }).first().click();
  const form = page.locator(".pp-named-form");
  const voice = form.locator('[data-named="voice"] [data-make="voice"]');
  await expect(voice).toHaveValue("lk_m24");
  // an adult man: the adult men's voices (the teen's and the old man's aren't offered)
  // (polled: the voices that fit come from /api/botvoice/fit for that sex, a moment after the form)
  const offered = () => voice.locator("option").evaluateAll((o) => o.map((x) => (x as HTMLOptionElement).value));
  await expect.poll(offered).toEqual(["", "lk_m24", "lk_m33"]);
  if (process.env.LS_SHOTS) await form.screenshot({ path: `${process.env.LS_SHOTS}/career-looks-named-before-${page.viewportSize()!.width}.png` });
  // Woman now: the voice goes back to Automatic, and says so
  await form.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
  await expect(form.locator("[data-voice-reset]")).toContainText("The voice went back to Automatic");
  await expect(voice).toHaveValue("");
  await expect.poll(offered).toEqual(["", "lk_f22", "lk_f30"]);
  await voice.selectOption("lk_f30");
  if (process.env.LS_SHOTS) await form.screenshot({ path: `${process.env.LS_SHOTS}/career-looks-named-after-${page.viewportSize()!.width}.png` });
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/people/save"))?.[1].people.fixed[0]).toMatchObject({ sex: "woman", voice: "lk_f30" });
  // Anna, Man or woman automatic: pick one first
  await list.locator("li").nth(1).getByRole("button", { name: "Edit" }).click();
  await expect(page.locator(".pp-named-form [data-voice-need]")).toContainText("Pick Man or Woman first");
  // a bot friend's card: Mira, a woman of 22 with a voice
  await page.getByRole("button", { name: FRIENDS_TAB, exact: true }).click();
  const mira = page.locator('.bf-card[aria-label="Mira"]');
  const fv = mira.locator('[data-friend="voice"] [data-make="voice"]');
  await expect(fv).toHaveValue("lk_f22");
  if (process.env.LS_SHOTS) await mira.screenshot({ path: `${process.env.LS_SHOTS}/career-looks-friend-before-${page.viewportSize()!.width}.png` });
  await mira.locator('[data-friend="sex"]').getByRole("combobox").selectOption({ label: "Man" });
  await expect(page.getByText("The voice went back to Automatic")).toBeVisible();
  expect(friends.friends[1].card.voice).toBe("");
  await expect(fv).toHaveValue("");
  await fv.selectOption("lk_m24");
  await expect.poll(() => posts.find(([p, b]) => p.endsWith("/update") && b.voice)?.[1]).toMatchObject({ id: "f2", voice: "lk_m24" });
  if (process.env.LS_SHOTS) await mira.screenshot({ path: `${process.env.LS_SHOTS}/career-looks-friend-after-${page.viewportSize()!.width}.png` });
});
