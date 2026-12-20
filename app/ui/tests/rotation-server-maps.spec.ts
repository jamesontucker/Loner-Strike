// A server's rotation maps it doesn't have (RotationMaps in MapCopy.tsx, under Rotation & extras' list):
// how many, Copy them for the ones your game has (the same copy as "Copy to a server", with its
// busy label), the GameBanana page and Get maps for the others, and what was copied over, each with
// Remove. Turning a mode on for a server on this computer starts its copy in the app, and the
// server's Modes tab shows it running ("Copying 1 map for Zombie Escape…").
// The app's own page with the whole fake app behind it (fake-app/fake-api.ts):
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/srvmaps.config.ts
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

type Body = Record<string, unknown>;
const ZE = ["ze_glacial_facility_dp", "ze_jurassicpark4", "ze_mario_tower_lg", "ze_dustwood_lb"];
const SERVER_MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_train", "ze_glacial_facility_dp"];
const RECORD = { mod: -7, section: "maps", name: "ze_jurassicpark4", maps: ["ze_jurassicpark4"], local: true, copied: true };

/** The fake app with server s1 ("Dust2 only", on this computer) playing Zombie Escape without a
 *  list of its own. `job`: the setup job, asked each time. */
async function app(page: Page, o: { job?: () => Body; own?: Record<string, string[]>; more?: Body[] } = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: [string, Body][] = [];
  const s = { copied: false };
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? ((req.postDataJSON() as Body | null) ?? {}) : null;
    if (post) posts.push([url.pathname, body ?? {}]);
    const target = (await req.headerValue("x-target")) || null;
    const srv = target && target !== "local" ? target : null;
    const p = url.pathname;
    if (srv === "s1") {
      if (p === "/api/extras") {
        const a = answer(p, post, body, srv) as Body;
        return r.fulfill({ json: { ...a, modes: [...(a.modes as Body[]), { id: "ze", name: "Zombie Escape" }], current_mode: "ze", rotation: { ...(a.rotation as Body), modes: o.own ?? {} } } });
      }
      if (p === "/api/maps") return r.fulfill({ json: [...SERVER_MAPS, ...(s.copied ? ["ze_jurassicpark4"] : [])].map((name) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "download", fav: false, hidden: false, recent: -1 })).concat((o.more ?? []) as never[]) });
      if (p === "/api/modes/ze/maps") return r.fulfill({ json: ZE });
      if (p === "/api/gb/installed") return r.fulfill({ json: s.copied ? [RECORD] : [] });
      if (p === "/api/gb/uninstall") {
        s.copied = false;
        return r.fulfill({ json: { ok: true, maps: ["ze_jurassicpark4"] } });
      }
      if (p === "/api/cmd") return r.fulfill({ json: { ok: true, output: [], copying: { job: "j1", maps: ["ze_jurassicpark4"], label: "Copying 1 map for Zombie Escape" } } });
    }
    if (p === "/api/mapcopy/missing") {
      const asked = (url.searchParams.get("maps") ?? "").split(",").filter(Boolean);
      const all = [
        { name: "ze_jurassicpark4", copy: true, czOnly: false, mod: 98191 },
        { name: "ze_mario_tower_lg", copy: false, mod: 98226 },
        { name: "ze_dustwood_lb", copy: false, mod: null },
      ];
      return r.fulfill({ json: { missing: all.filter((m) => asked.includes(m.name)), game: "cstrike", local: true } });
    }
    if (p === "/api/mapcopy" && post) {
      s.copied = true;
      return r.fulfill({ json: { ok: true, job: "j2" } });
    }
    if (p === "/api/mapcopy") return r.fulfill({ json: { result: { message: "Copied ze_jurassicpark4 to Dust2 only.", copied: 1 } } });
    if (p === "/api/setup/job" && o.job) return r.fulfill({ json: o.job() });
    return r.fulfill({ json: answer(p, post, body, srv) ?? {} });
  });
  await page.addInitScript(() => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", "play");
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    localStorage.setItem("ls.extrasTab", "rotation");
  });
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  const host = page.locator("aside").locator(".hub-head", { hasText: "Host" });
  if (!(await page.locator("aside .side-server").first().isVisible().catch(() => false))) await host.click();
  await page.locator("aside .side-server", { hasText: "Dust2 only" }).click();
  await expect(page.locator(".server-title")).toContainText("Dust2 only");
  return { errors, posts, s };
}
const openTab = (page: Page, tab: string) => page.evaluate((t) => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab(t as never)), tab);
const block = (page: Page) => page.getByTestId("rot-server-maps");
async function zeRotation(page: Page) {
  await openTab(page, "extras");
  const pick = page.getByRole("combobox", { name: /Which rotation/ });
  await pick.waitFor({ timeout: 20_000 });
  await pick.selectOption("ze");
}
const running = (label: string, server = "s1") => ({ id: "j", state: "running", kind: "mapcopy", server, progress: 0.3, steps: [{ id: "cstrike/copy-0", label, state: "running" }] });
const done = { id: "j", state: "done", kind: "mapcopy", progress: 1, steps: [] };

test("the maps Zombie Escape's rotation names that the server lacks: Copy them, the way to get the others, then the added list with Remove", async ({ page }) => {
  let polls = 0;
  let copying = false;
  const { errors, posts, s } = await app(page, { job: () => (copying && polls++ < 3 ? running("Copying maps to Dust2 only") : done) });
  await zeRotation(page);
  await expect(page.getByTestId("rot-not-here")).toHaveText("3 maps in this rotation aren't on this server.");
  await expect(page.getByTestId("rot-can-copy")).toContainText("Your game has ze_jurassicpark4.");
  const get = page.getByTestId("rot-get");
  await expect(get.getByRole("listitem")).toHaveText(["ze_mario_tower_lg · GameBanana page", "ze_dustwood_lb"]);
  await expect(get.getByRole("link", { name: "GameBanana page" })).toHaveAttribute("href", "https://gamebanana.com/mods/98226");
  await expect(get.getByRole("button", { name: "Get maps" })).toBeVisible();

  copying = true;
  const copy = page.getByTestId("rot-can-copy").getByRole("button");
  await copy.click();
  // busy while it runs: the spinner and Copying…
  await expect(page.getByTestId("rot-copying")).toContainText("Copying maps to Dust2 only…");
  await expect(page.getByTestId("rot-copying").locator(".spinner")).toBeVisible();
  const sent = posts.find(([p]) => p === "/api/mapcopy");
  expect(sent?.[1]).toEqual({ maps: ["ze_jurassicpark4"], servers: ["s1"] });
  // then: copied and listed, with Remove; the two the game doesn't have are still listed
  await expect(page.getByTestId("rot-added")).toContainText("ze_jurassicpark4");
  await expect(page.getByTestId("rot-copying")).toHaveCount(0);
  await expect(page.getByTestId("rot-not-here")).toHaveText("2 maps in this rotation aren't on this server.");
  await expect(page.getByTestId("rot-can-copy")).toHaveCount(0);
  await page.getByTestId("rot-added").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/gb/uninstall" && b.mod === -7 && b.section === "maps")).toBe(true);
  await expect(page.getByTestId("rot-added")).toHaveCount(0);
  expect(s.copied).toBe(false);
  if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/srvmaps-rotation-${page.viewportSize()!.width}.png` });
  expect(errors).toEqual([]);
});

test("a copy the app started for the server (a mode turned on) shows on its rotation with its label", async ({ page }) => {
  let polls = 0;
  const { errors } = await app(page, { job: () => (polls++ < 6 ? running("Copying 1 map for Zombie Escape") : done) });
  await zeRotation(page);
  await expect(page.getByTestId("rot-copying")).toHaveText("Copying 1 map for Zombie Escape…");
  expect(errors).toEqual([]);
});

test("turning a mode on for the server: the copy the app starts shows under its modes", async ({ page }) => {
  let started = false;
  let polls = 0;
  const { errors, posts } = await app(page, { job: () => (started && polls++ < 8 ? running("Copying 1 map for Zombie Escape") : done) });
  await openTab(page, "modes");
  await page.locator("button.mode", { hasText: "Surf" }).first().click();
  const sheet = page.locator(".switch-mode");
  await expect(sheet).toBeVisible();
  started = true;
  await sheet.locator(".btn.primary").click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/cmd" && b.cmd === "gm_mode")).toBe(true);
  await expect(page.getByTestId("rot-copying")).toHaveText("Copying 1 map for Zombie Escape…");
  await expect(page.getByTestId("rot-copying")).toHaveCount(0, { timeout: 15_000 });
  expect(errors).toEqual([]);
});

test("another server's copy doesn't show on this one", async ({ page }) => {
  const { errors } = await app(page, { job: () => running("Copying 1 map for Zombie Escape", "s4") });
  await zeRotation(page);
  await expect(page.getByTestId("rot-not-here")).toBeVisible();
  await expect(page.getByTestId("rot-copying")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("STAB UI-04: a copy naming no server (to several servers, or started elsewhere) doesn't show on this one", async ({ page }) => {
  const { errors } = await app(page, { job: () => ({ ...running("Copying maps to Dust2 only"), server: null }) });
  await zeRotation(page);
  await expect(page.getByTestId("rot-not-here")).toBeVisible();
  await page.waitForTimeout(1500);
  await expect(page.getByTestId("rot-copying")).toHaveCount(0);
  // and its Remove buttons and the like aren't held busy by it
  expect(errors).toEqual([]);
});

test("a mode switched in game: the copy the app starts by itself shows, then what it added", async ({ page }) => {
  const box: { s?: { copied: boolean }; at?: number } = {};
  // (nothing for a few seconds, the switch is seen, the copy runs a few polls, then it's done)
  const job = () => {
    if (!box.at) return { state: "idle", steps: [], progress: 0 };
    const n = Date.now() - box.at;
    if (n < 3000) return { state: "idle", steps: [], progress: 0 };
    if (n < 6000) return running("Copying 1 map for Zombie Escape");
    if (box.s) box.s.copied = true;
    return done;
  };
  const { errors, s, posts } = await app(page, { job });
  box.s = s;
  await zeRotation(page);
  await expect(page.getByTestId("rot-can-copy")).toBeVisible();
  box.at = Date.now();
  await expect(page.getByTestId("rot-copying")).toHaveText("Copying 1 map for Zombie Escape…", { timeout: 12_000 });
  await expect(page.getByTestId("rot-added")).toContainText("ze_jurassicpark4", { timeout: 12_000 });
  await expect(page.getByTestId("rot-copying")).toHaveCount(0);
  await expect(page.getByTestId("rot-can-copy")).toHaveCount(0);
  expect(posts.some(([p]) => p === "/api/mapcopy")).toBe(false);
  expect(errors).toEqual([]);
});

test("a map that crashes the game while it loads: not offered to add, marked in a list, and the list can't be saved", async ({ page }) => {
  const broken = { name: "zm_halloween", cat: "zm", nav: false, thumb: null, by: "", source: "download", fav: false, hidden: true, recent: -1, broken: "That map crashes the game while it loads, so Loner-Strike doesn't play it." };
  const deko = { ...broken, name: "zm_deko2", hidden: false, broken: undefined };
  const { errors } = await app(page, { own: { zombie: ["zm_deko2", "zm_halloween"] }, more: [broken, deko] });
  await openTab(page, "extras");
  const pick = page.getByRole("combobox", { name: /Which rotation/ });
  await pick.waitFor({ timeout: 20_000 });
  await pick.selectOption("zombie");
  const items = page.getByRole("list", { name: "Maps in the rotation" }).getByRole("listitem");
  await expect(items).toHaveCount(2);
  await expect(items.nth(1).getByTestId("rot-broken")).toHaveText("crashes the game while it loads: take it out");
  await expect(items.nth(0).getByTestId("rot-broken")).toHaveCount(0);
  await page.getByPlaceholder(/Type part of a map/).fill("zm_");
  await expect(page.locator(".rot-matches")).not.toContainText("zm_halloween");
  // taking a map out makes it a change: still can't be saved while the broken one is in it
  await items.nth(0).getByRole("button", { name: /Remove/ }).click();
  await expect(page.getByRole("button", { name: "Save rotation" })).toBeDisabled();
  await page.getByRole("list", { name: "Maps in the rotation" }).getByRole("listitem").nth(0).getByRole("button", { name: /Remove/ }).click();
  await expect(page.getByRole("button", { name: "Save rotation" })).toBeEnabled();
  expect(errors).toEqual([]);
});
