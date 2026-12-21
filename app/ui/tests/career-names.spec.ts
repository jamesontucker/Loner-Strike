// 2.0's names in Career (career/world.rs, regions.rs, cups.rs; views/career/worldBadges.tsx,
// crestArt.ts): the CXL's clans to take over with their crests, the league and its badge, the World
// Cyber Gathering, a parody clan's five, the crests and badges side by side (light and dark, small and
// large), the Clan tab's crest editor with the new pieces, and a save from before 2.0's names keeping
// "World Finals". Every request faked. LS_SHOTS=<folder>: pictures at 1440.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerNav, newCareerStep } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const shot = (page: Page, name: string) => picture(page, `names-${name}`);

/** the written crests (world.rs LOGOS): [name, logo] */
const LOGOS: [string, V][] = [...readFileSync(join(here, "../../src-tauri/src/career/world.rs"), "utf8").matchAll(/\("([^"]+)", \[(\d+), (\d+), (\d+)\], \["(#\w+)", "(#\w+)", "(#\w+)"\]\)/g)].map((m) => [m[1], { sh: +m[2], pat: +m[3], sym: +m[4], c1: m[5], c2: m[6], c3: m[7] }]);

function career(view: V) {
  return {
    handle: (path: string) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("list");
      if (path === "/api/career/hall") return fixture("hall");
      if (path === "/api/career/world") return fixture("world");
      return view;
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("new career: the CXL's clans to take over, each with its crest", async ({ page }) => {
  await page.addInitScript(() => localStorage.removeItem("ls.career.inside"));
  await open(page, { section: "career", handle: career(fixture("fresh")).handle });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "Your clan");
  const list = page.getByRole("radiogroup", { name: "Take over a clan" });
  await expect(list.getByRole("radio").first()).toContainText("Ascension");
  for (const name of ["Rampage Gaming", "Lethal Injection", "Velocity Gaming", "Absolute Zero", "Kinetic", "Outlaws", "Syndicate"]) await expect(list).toContainText(name);
  await shot(page, "new-takeover");
});

test("the league: CXL Open with its badge", async ({ page }) => {
  await open(page, { section: "career", handle: career(fixture("league")).handle });
  await careerNav(page, "League").click();
  const table = page.locator(".lg-tablebox h2");
  await expect(table).toHaveText("CXL Open");
  await expect(table.locator(".world-badge")).toHaveCount(1);
  await shot(page, "league");
  // the note in Help: the World Cyber Gathering's clans and players are parodies
  await careerNav(page, "Help").click();
  await expect(page.locator("[data-parody-note]")).toHaveText("Teams and players at the World Cyber Gathering are affectionate parodies of the 2000s scene.");
});

test("a division up: the CXL Premier's name and badge on the League page", async ({ page }) => {
  const v = fixture("league");
  v.career.league.name = "CXL Premier";
  v.career.league.division = "premier";
  await open(page, { section: "career", handle: career(v).handle });
  await careerNav(page, "League").click();
  await expect(page.locator(".lg-tablebox h2")).toHaveText("CXL Premier");
  await expect(page.locator(".lg-tablebox h2 .world-badge")).toHaveCount(1);
  await shot(page, "league-premier");
});

test("the World Cyber Gathering: its field, badge and the world's clans", async ({ page }) => {
  // (the fixture is an Open season relabeled Invite, so its Invite final had the Open rival in it; a
  // real Invite's clans are the ladder's own: the picture names that one as an Invite clan would be)
  const v = fixture("worlds-veto");
  Object.assign(v.career.others.find((o: V) => o.id === "ns"), { name: "Midnight Ravens", tag: "MR", logo: undefined });
  await open(page, { section: "career", handle: career(v).handle });
  await careerNav(page, "League").click();
  const lan = page.locator(".career-worlds");
  await expect(lan.locator("h2")).toContainText("World Cyber Gathering");
  await expect(lan.locator("h2 .world-badge")).toHaveCount(1);
  await expect(page.locator(".career-worlds-groups")).toContainText("Pirates in Pyjamas");
  await lan.scrollIntoViewIfNeeded();
  await shot(page, "worlds");
});

test("a parody clan's five: Pirates in Pyjamas in Scouting", async ({ page }) => {
  const v = fixture("worlds-veto");
  // (tonight is the LAN's semifinal against them: every other night done)
  for (const n of v.career.nights) if (n.kind !== "lan") n.state = "done";
  const lan = v.career.nights.find((n: V) => n.state !== "done" && n.kind === "lan");
  if (lan) lan.vs = "wf1";
  else v.career.nights.push({ ...structuredClone(v.career.nights[0]), id: "lan_x", kind: "lan", vs: "wf1", state: "next" });
  v.next = null;
  await open(page, { section: "career", handle: career(v).handle });
  await careerNav(page, "Scouting").click();
  const people = page.getByRole("navigation", { name: "People to scout" });
  for (const h of ["SpawnZ", "wally", "RobbiN", "zeta", "outs"]) await expect(people).toContainText(h);
  await expect(people.locator(".sc-pers").filter({ hasText: "wally" })).toContainText("AWPer");
  await shot(page, "pip-five");
});

test("a parody clan's five: Packer Gaming in Scouting", async ({ page }) => {
  const v = fixture("worlds-veto");
  // (Packer Gaming, Asia's best, made as regions.rs top_clans makes it: tonight's LAN game against them)
  const pip = v.career.others.find((o: V) => o.id === "wf1");
  v.career.others.push({ ...structuredClone(pip), id: "was4", name: "Packer Gaming", tag: "PG", region: "cn", logo: { sh: 3, pat: 0, sym: 22, c1: "#c2452d", c2: "#8f3020", c3: "#e3b02b" } });
  const five = ["BBQ", "Qu3enZ", "bassulki", "Kozy", "foreva"];
  v.career.players.filter((p: V) => p.clan === "wf1").forEach((p: V, i: number) => v.career.players.push({ ...structuredClone(p), id: `was4p${i + 1}`, clan: "was4", name: five[i], region: "cn" }));
  for (const n of v.career.nights) if (n.kind !== "lan") n.state = "done";
  const lan = v.career.nights.find((n: V) => n.state !== "done" && n.kind === "lan");
  if (lan) lan.vs = "was4";
  else v.career.nights.push({ ...structuredClone(v.career.nights[0]), id: "lan_x", kind: "lan", vs: "was4", state: "next" });
  v.next = null;
  await open(page, { section: "career", handle: career(v).handle });
  await careerNav(page, "Scouting").click();
  const people = page.getByRole("navigation", { name: "People to scout" });
  for (const h of five) await expect(people).toContainText(h);
  await expect(people.locator(".sc-pers").filter({ hasText: "Qu3enZ" })).toContainText("AWPer");
  await shot(page, "packer-five");
});

test("the Clan tab's crest editor: the new pieces after the old, letters last", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "clan"));
  await open(page, { section: "career", handle: career(fixture("league")).handle });
  await expect(page.locator(".clan2")).toBeVisible();
  const syms = page.getByRole("group", { name: "Symbol", exact: true }).getByRole("button");
  await expect(syms).toHaveCount(43);
  await expect(syms.last()).toHaveAttribute("aria-label", "letters");
  for (const n of ["duck", "rat", "pirate", "wolf", "cube", "hexstar", "globe", "trophy", "rewind", "antibody", "snowflake", "swirl", "cloud", "sun", "wave", "flame", "snake", "spider", "kiwi", "hammer", "peak", "chevrons", "gear", "eagle", "four"]) await expect(syms.and(page.locator(`[aria-label="${n}"]`))).toHaveCount(1);
  await shot(page, "crest-editor");
});

test("a save from before 2.0's names keeps the World Finals", async ({ page }) => {
  const v = fixture("worlds-veto");
  v.career.worldNames = 1;
  await open(page, { section: "career", handle: career(v).handle });
  await careerNav(page, "League").click();
  const lan = page.locator(".career-worlds");
  await expect(lan.locator("h2")).toContainText("World Finals");
  await expect(lan.locator("h2")).not.toContainText("World Cyber Gathering");
  await expect(lan.locator("h2 .world-badge")).toHaveCount(0);
});

/** every written crest and every badge, light and dark, at the sizes crests show (20, 28, 64, 128) */
for (const dark of [false, true]) {
  test(`crests and badges side by side (${dark ? "dark" : "light"})`, async ({ page }) => {
    await open(page, { section: "career", handle: career(fixture("league")).handle });
    await page.locator(".career-menu").waitFor();
    const n = await page.evaluate(
      async ({ logos, dark }) => {
        const load = new Function("p", "return import(p)") as (p: string) => Promise<V>;
        const art = await load("/src/views/career/art.tsx");
        const wb = await load("/src/views/career/worldBadges.tsx");
        const svg = (logo: V, tag: string, size: number, id: string) => `<svg viewBox="0 0 100 100" width="${size}" height="${size}">${art.crestSvg(logo, tag, id)}</svg>`;
        const cell = (name: string, logo: V, tag: string, i: string) =>
          `<figure style="margin:0;display:grid;grid-template-columns:auto auto;gap:6px 10px;align-items:center;justify-items:start">${svg(logo, tag, 64, `a${i}`)}<span style="display:grid;gap:6px">${svg(logo, tag, 28, `b${i}`)}${svg(logo, tag, 20, `c${i}`)}</span><figcaption style="grid-column:1/3;font:600 12px system-ui">${name}</figcaption></figure>`;
        const fg = dark ? "#e0e5db" : "#1d1f19";
        const bg = dark ? "#1b1e17" : "#f4f1e8";
        const big = logos.filter(([n]: [string]) => ["Pirates in Pyjamas", "ratsports", "Team 4D", "WeMade WOLF", "Hexagram", "Absolute Zero"].includes(n));
        const grid = (items: string[]) => `<div style="display:grid;grid-template-columns:repeat(8,minmax(0,1fr));gap:18px 14px">${items.join("")}</div>`;
        document.body.innerHTML = `<main style="background:${bg};color:${fg};padding:28px;min-height:100vh;font:14px system-ui">
          <h2>Large (team page, World Cyber Gathering)</h2><div style="display:flex;gap:28px;flex-wrap:wrap">${big.map(([name, logo]: [string, V], i: number) => `<figure style="margin:0;text-align:center">${svg(logo, "", 128, `g${i}`)}<figcaption>${name}</figcaption></figure>`).join("")}</div>
          <h2>Leagues, cups and the World Cyber Gathering</h2>${grid(wb.ALL_BADGES.map(([name, b]: [string, V], i: number) => cell(name, b.logo, b.tag, `w${i}`)))}
          <h2>Clans</h2>${grid(logos.map(([name, logo]: [string, V], i: number) => cell(name, logo, "", `k${i}`)))}
        </main>`;
        return logos.length + wb.ALL_BADGES.length;
      },
      { logos: LOGOS, dark },
    );
    expect(n).toBeGreaterThan(80);
    if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/names-crests-${dark ? "dark" : "light"}-1440.png`, fullPage: true });
  });
}

/** the badges alone, each at 128, 64, 28 and 20 px with its name (a league with its four divisions' names) */
for (const dark of [false, true]) {
  test(`league, cup and World Cyber Gathering badges (${dark ? "dark" : "light"})`, async ({ page }) => {
    await open(page, { section: "career", handle: career(fixture("league")).handle });
    await page.locator(".career-menu").waitFor();
    const n = await page.evaluate(
      async ({ dark }) => {
        const load = new Function("p", "return import(p)") as (p: string) => Promise<V>;
        const art = await load("/src/views/career/art.tsx");
        const wb = await load("/src/views/career/worldBadges.tsx");
        const svg = (logo: V, tag: string, size: number, id: string) => `<svg viewBox="0 0 100 100" width="${size}" height="${size}">${art.crestSvg(logo, tag, id)}</svg>`;
        const fg = dark ? "#e0e5db" : "#1d1f19";
        const bg = dark ? "#1b1e17" : "#f4f1e8";
        const shorts: Record<string, string> = { "CXL – Cyberstrike Amateur League": "CXL", "ClanHub EuroLeague": "EuroLeague", "Eastern Cyber League": "ECL", "Liga Latina de Clanes": "LLC", "PC Bang Pro League": "PC Bang", "NetWeb Gaming League": "NetWeb", "CyberFragger League": "CFL" };
        const row = ([name, b]: [string, V], i: number) => {
          const divs = shorts[name] ? `<small style="display:block;opacity:.75">${["Open", "Main", "Premier", "Invite"].map((d) => `${shorts[name]} ${d}`).join(" · ")}</small>` : "";
          return `<div style="display:flex;align-items:center;gap:14px;padding:8px 0;border-bottom:1px solid ${dark ? "#333a2c" : "#ddd8c6"}">${svg(b.logo, b.tag, 128, `a${i}`)}${svg(b.logo, b.tag, 64, `b${i}`)}${svg(b.logo, b.tag, 28, `c${i}`)}${svg(b.logo, b.tag, 20, `d${i}`)}<span style="font:600 15px system-ui">${name}${divs}</span></div>`;
        };
        document.body.innerHTML = `<main style="background:${bg};color:${fg};padding:24px;font:14px system-ui;display:grid;grid-template-columns:1fr 1fr;gap:0 32px">${wb.ALL_BADGES.map(row).join("")}</main>`;
        return wb.ALL_BADGES.length;
      },
      { dark },
    );
    expect(n).toBe(23);
    if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/names-badges-${dark ? "dark" : "light"}-1440.png`, fullPage: true });
  });
}
