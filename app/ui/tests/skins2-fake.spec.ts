// Skin Studio follow-ups (skins2-120) in the app's own page with every request faked (no Rust side):
//   npx playwright test -c tests/bots.config.ts skins2-fake
// - a server's player model for one class (Library › Skins & models: "GIGN only"), an older one for
//   the whole team, the choice sent as {class} to /api/servercontent/set;
// - Skin Studio's Servers list for a Condition Zero class's skin and a 1.6 server;
// - Community's weapon filter for weapon skins, and a search by the weapon's name.
// LS_SHOTS=<folder> also saves pictures (1440 and 1024).
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";
import { skinsAnswer, skinWeapons } from "./skin-fakes";

type Post = [string, Record<string, unknown> | null];
type Own = (path: string, query: URLSearchParams, body: Record<string, unknown> | null) => unknown;

async function app(page: Page, section: string, own: Own, init: Record<string, string> = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: Post[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    if (post) posts.push([url.pathname, body]);
    const mine = own(url.pathname, url.searchParams, body);
    if (mine instanceof Buffer) return r.fulfill({ body: mine, contentType: "application/octet-stream" });
    if (mine !== undefined) return r.fulfill({ json: mine });
    const target = (await req.headerValue("x-target")) || null;
    return r.fulfill({ json: answer(url.pathname, post, body, target === "local" ? null : target) ?? {} });
  });
  await page.addInitScript(([s, extra]) => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    for (const [k, v] of Object.entries(extra)) localStorage.setItem(k, v);
  }, [section, init] as const);
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  return { errors, posts };
}

async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${page.viewportSize()!.width}.png` });
}

async function noSideScroll(page: Page) {
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide, "no page wider than the window").toBeLessThanOrEqual(1);
}

const CLASSES_CS = ["urban", "gsg9", "sas", "gign", "terror", "leet", "arctic", "guerilla"];

test("a server's player model can be for one class; an older one stays for the whole team", async ({ page }) => {
  const items = [
    { mod: 9_123_456_789, section: "players", name: "Pink GIGN", author: "", url: "", date: 1765600000, local: false, files: 1, who: "ct", class: "gign", classes: CLASSES_CS, on: true, server: true },
    { mod: 5, section: "players", name: "Old CT model", author: "modeler", url: "https://gamebanana.com/mods/5", date: 1765000000, local: false, files: 2, who: "ct", class: null, classes: CLASSES_CS, on: true, server: true },
    { mod: 51, section: "skins", name: "AK-47 Redline", author: "skinner", url: "https://gamebanana.com/mods/51", date: 1763000000, local: false, files: 3, who: "all", on: true, server: true },
  ];
  const { errors, posts } = await app(page, "play", (path) => {
    if (path === "/api/gb/installed") return items;
    if (path === "/api/servercontent") return { items: items.map((i) => ({ mod: i.mod, section: i.section })), slots: { map: "de_dust2", models: 183, sounds: 311, generic: 11 }, limit: 512, ours: 4 };
    if (path === "/api/servercontent/set") return { ok: true };
    return undefined;
  });
  const side = page.locator("aside");
  const host = side.locator(".hub-head", { hasText: "Host" });
  if (!(await side.locator(".side-server").first().isVisible().catch(() => false))) await host.click();
  await side.locator(".side-server", { hasText: "Dust2 only" }).click();
  await page.locator(".sec-bar .sec-btn", { hasText: "Library" }).click();
  await page.locator(".sec-tabs").getByRole("tab", { name: "Skins & models", exact: true }).click();

  const gign = page.getByRole("combobox", { name: "Who sees Pink GIGN" });
  await expect(gign).toHaveValue("class:gign");
  await expect(gign.locator("option:checked")).toHaveText("GIGN only");
  const old = page.getByRole("combobox", { name: "Who sees Old CT model" });
  await expect(old).toHaveValue("ct");
  // a weapon skin has no classes to pick
  await expect(page.getByRole("combobox", { name: "Who sees AK-47 Redline" }).locator("optgroup")).toHaveCount(0);
  await shot(page, "skins2-server-classes");
  await noSideScroll(page);

  // the older model goes to one class: {class}; back to the whole team: {who}
  await old.selectOption("class:sas");
  await expect.poll(() => posts.find(([p]) => p === "/api/servercontent/set")?.[1]).toEqual({ mod: 5, section: "players", class: "sas" });
  await old.selectOption("t");
  await expect.poll(() => posts.filter(([p]) => p === "/api/servercontent/set").at(-1)?.[1]).toEqual({ mod: 5, section: "players", who: "t" });
  await gign.click();
  await shot(page, "skins2-server-classes-open");
  expect(errors).toEqual([]);
});

test("Skin Studio's Servers: a Condition Zero class's skin can't go to a 1.6 server, and says why", async ({ page }) => {
  const saved = [{ id: "pink-spetsnaz-1", name: "Pink Spetsnaz", weapon: "player:spetsnaz", created: 2, applied: false, textures: 1, stickers: 1, thumb: null, earned: null }];
  const weapons = skinWeapons();
  weapons.game = "czero";
  weapons.weapons.push({ id: "player:spetsnaz", label: "Spetsnaz", custom: false, kind: "player", team: "ct", models: [{ slot: "m", path: "models/player/gign/gign.mdl", exists: true }] } as never);
  const { errors } = await app(page, "tools", (path, query, body) => {
    if (path === "/api/tools/skins/weapons") return weapons;
    if (path === "/api/tools/skins/list") return { game: "czero", skins: saved };
    if (path === "/api/tools/skins/servers") return { servers: [
      { id: "s1", name: "Dust2 only", remote: false, game: "cstrike", on: false, fits: false },
      { id: "s4", name: "CZ clan nights", remote: true, game: "czero", on: false, fits: true },
    ] };
    const a = skinsAnswer(path, query, body, saved);
    return a ? a.bytes ?? a.json : undefined;
  }, { "ls.tools.tool": "skins" });
  await expect(page.getByRole("heading", { name: "Skin Studio", level: 2 })).toBeVisible({ timeout: 20_000 });
  const yours = page.getByRole("button", { name: /^Your skins/ });
  if ((await yours.getAttribute("aria-expanded")) !== "true") await yours.click();
  await page.getByRole("button", { name: "More for Pink Spetsnaz" }).click();
  await page.getByRole("menuitem", { name: /Send to my server/ }).click();
  const list = page.getByRole("list", { name: "Servers" });
  const cs = list.locator("li", { hasText: "Dust2 only" });
  await expect(cs).toContainText("Condition Zero class");
  await expect(cs.getByRole("button", { name: "Send" })).toBeDisabled();
  await expect(list.locator("li", { hasText: "CZ clan nights" }).getByRole("button", { name: "Send" })).toBeEnabled();
  await expect(list).toContainText("a player model is worn only by its own class");
  await list.scrollIntoViewIfNeeded();
  await shot(page, "skins2-studio-servers");
  await noSideScroll(page);
  expect(errors).toEqual([]);
});

/** Community's list as the app answers it (community.rs merge, only_weapon, skin_weapons). */
function browse(query: URLSearchParams) {
  const row = (id: number, name: string, author: string, weapon: string | null, label: string, kind = "skin") => ({
    model: "Mod", id, key: `mod:${id}`, kind, name, author, summary: "", category: "", image: null, likes: id % 17, added: 1765000000 + id, updated: 1765000000 + id, listed: true,
    map: null, modes: [], have: false, badges: ["checked"], bots: "", trust: { level: "checked", allowed: true, risks: [] }, canTry: true, url: `https://gamebanana.com/mods/${id}`, games: ["cstrike"],
    skin: weapon ? { weapon, label } : null,
  });
  const all = [
    row(501, "Gold Dragon", "jam", "awp", "AWP"), row(502, "Redline", "skinner", "ak47", "AK-47"), row(503, "Tiger stripes", "mo", "ak47", "AK-47"),
    row(504, "Pink camo", "jam", "m4a1", "M4A1"), row(505, "Night vest", "kit", "player:gign", "GIGN"), row(506, "Arctic gloves", "mo", "hands", "Hands"),
    row(507, "Disc launcher look", "jam", "custom:gb7_disc", "gb7_disc"), row(508, "Cobble rework", "mapper", null, "", "map"),
  ];
  const kind = query.get("kind") ?? "";
  const q = (query.get("q") ?? "").toLowerCase().replace(/[^a-z0-9]/g, "");
  let items = all.filter((r) => (!kind || r.kind === kind) && (!q || r.name.toLowerCase().replace(/[^a-z0-9]/g, "").includes(q) || (r.skin && (r.skin.weapon + r.skin.label).toLowerCase().replace(/[^a-z0-9]/g, "").includes(q))));
  const counts = new Map<string, { weapon: string; label: string; count: number }>();
  for (const r of items) {
    if (!r.skin) continue;
    const w = r.skin.weapon.startsWith("custom:") ? "custom" : r.skin.weapon;
    const c = counts.get(w) ?? { weapon: w, label: w === "custom" ? "Weapon Studio weapons" : r.skin.label, count: 0 };
    c.count++;
    counts.set(w, c);
  }
  const weapon = query.get("weapon") ?? "";
  if (weapon) items = items.filter((r) => r.skin && (r.skin.weapon === weapon || (weapon === "custom" && r.skin.weapon.startsWith("custom:"))));
  return { game: "cstrike", items, skinWeapons: [...counts.values()], index: "live", gamebanana: "live", indexUpdated: 1765600000, tag: "Software Used: LonerStrike" };
}

test("Community: weapon skins by weapon, and a search finds a skin by its weapon's name", async ({ page }) => {
  const asked: string[] = [];
  const { errors } = await app(page, "tools", (path, query) => {
    if (path === "/api/tools/community/browse") {
      asked.push(query.toString());
      return browse(query);
    }
    return undefined;
  }, { "ls.tools.tool": "community" });
  await expect(page.getByRole("list", { name: "Creations" })).toBeVisible({ timeout: 20_000 });
  // the weapon choice only for skins
  await expect(page.getByTestId("cm-weapon")).toHaveCount(0);
  await page.getByRole("radio", { name: "Skins", exact: true }).or(page.getByRole("button", { name: "Skins", exact: true })).first().click();
  const pick = page.getByTestId("cm-weapon");
  await expect(pick).toBeVisible();
  await expect(pick.locator("option")).toHaveText(["Any weapon", "AWP (1)", "AK-47 (2)", "M4A1 (1)", "GIGN (1)", "Hands (1)", "Weapon Studio weapons (1)"]);
  await expect(page.getByTestId("cm-card-skin").first()).toBeVisible();
  await shot(page, "skins2-community-skins");
  await noSideScroll(page);

  await pick.selectOption("ak47");
  await expect.poll(() => asked.at(-1)).toContain("weapon=ak47");
  const cards = page.getByRole("list", { name: "Creations" }).getByRole("listitem");
  await expect(cards).toHaveCount(2);
  await expect(page.getByTestId("cm-card-skin")).toHaveText(["For AK-47", "For AK-47"]);
  // (the choice keeps its other weapons while the filtered list shows)
  await expect(pick.locator("option")).toHaveCount(7);
  await shot(page, "skins2-community-ak47");

  // a search by the weapon's name, any spelling
  await pick.selectOption("");
  await page.getByRole("searchbox", { name: "Search creations" }).fill("awp");
  await expect(cards).toHaveCount(1);
  await expect(cards.first()).toContainText("Gold Dragon");
  await expect(page.getByRole("searchbox", { name: "Search creations" })).toHaveAttribute("placeholder", "Search names, authors, modes, weapons");
  await shot(page, "skins2-community-search");
  await noSideScroll(page);
  expect(errors).toEqual([]);
});
