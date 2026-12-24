// The layout sweep (layout-sweep.config.ts): content crushed or overlapping because a grid or flex
// row keeps N columns (or a greedy neighbour) in a parent that gets narrow at some window width
// (the 2.0.0 report: Career Team's "Looking for a clan" cards squeezed to slivers at ~1180-1500 px,
// the side card on top of them). Every main page, Career page and studio/tool is opened with every
// request faked and measured at each width; it flags
//   child-out  a box's child past its right or left edge (the parent doesn't clip or scroll)
//   text-out   a text box whose words run past its own edge (scrollWidth > clientWidth)
//   overlap    text drawn over other text
// (the measuring is layout-measure.ts; intentional cases go in its IGNORE, with the reason).
// LS_SHOTS=<dir>: pictures of what it flags (LS_SWEEP_SHOTS=all: every page at every width);
// LS_SWEEP_ONLY="team clan ...": those pages only.
import { test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, careerTab } from "./app-fakes";
import { fakeAll, openTool } from "./walk-fakes";
import { sweep } from "./layout-measure";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const ONLY = process.env.LS_SWEEP_ONLY?.split(" ");

const want = (name: string) => !ONLY || ONLY.includes(name);

test.beforeEach(async ({ page }) => {
  page.on("pageerror", (e) => console.log("PAGEERROR", e.message.slice(0, 200)));
  await page.addInitScript(() => {
    if (window.top !== window) return;
    localStorage.setItem("ls.career.inside", "1");
    localStorage.setItem("ls.navMoved", "done");
  });
});

// ---- the main pages
const MAIN = ["play", "maps", "bots", "match", "fun", "players", "addons", "friends", "browser", "servers", "admins", "moderation", "stats", "extras", "welcome", "more", "mods", "skins", "sounds", "settings", "yourgame", "practice", "reviews"];
for (const section of MAIN)
  test(`main: ${section}`, async ({ page }) => {
    test.skip(!want(section));
    await open(page, { section, live: true });
    await page.waitForTimeout(1500);
    await sweep(page, `main-${section}`);
  });

// ---- Career: a career after its first match, with people looking for a clan (career-team.spec's)
type V = { career: { players: { id: string; name: string; clan: string; bench: boolean; pos: string }[] }; next: { home: string[] }; tryouts: unknown };
function careerView(big = false): V {
  const v = fixture("after-match") as V;
  const t = fixture("own-tryouts") as V;
  const trial = t.career.players.filter((p) => p.clan === "trial");
  v.career.players.push(...trial.slice(0, 5));
  // (big: a later clan with three on the bench and nine looking, the 2.0.0 report's Team tab)
  if (big) {
    const ethan = v.career.players.find((p) => p.id === "ethan")!;
    v.career.players.push({ ...structuredClone(ethan), id: "ethan2", name: "Bartholomew" }, { ...structuredClone(ethan), id: "ethan3", name: "Wrenfield", pos: "awp" });
    v.career.players.push(...trial.slice(0, 4).map((p, i) => ({ ...structuredClone(p), id: `${p.id}x`, name: ["Cobalt", "Mercer", "Maced", "Zedorov"][i] })));
  }
  v.tryouts = { ...(t.tryouts as object), signed: 5, ready: true, tag: "aSc" };
  return v;
}
function careerFake(view: V) {
  return (path: string) => {
    if (!path.startsWith("/api/career")) return undefined;
    if (path === "/api/career") return fixture("list");
    if (path === "/api/career/world") return fixture("world");
    if (path === "/api/career/hall") return fixture("hall");
    return view;
  };
}
const CAREER: [string, string, boolean?][] = [
  ["home", "Home"], ["locker", "Locker room"], ["team", "Team"], ["team-big", "Team", true], ["league", "League"], ["web", "Web"], ["clan", "Clan"], ["settings", "Career settings"],
  ["practice", "practice"], ["scouting", "scouting"], ["tryouts", "tryouts"], ["lineup", "lineup"], ["past", "past"],
];
for (const [name, tab, big] of CAREER)
  test(`career: ${name}`, async ({ page }) => {
    test.skip(!want(name) && !want(`career-${name}`));
    await open(page, { section: "career", handle: careerFake(careerView(!!big)) });
    await careerTab(page, tab);
    await page.waitForTimeout(2000);
    await sweep(page, `career-${name}`);
  });

// ---- the studios and tools (walk-studio.spec's way in)
const TOOLS = ["editor", "studio", "weapons", "classes", "creatures", "plugins", "skins", "health", "balance", "doctor", "navfix", "callouts", "tactics", "radar", "map", "assets", "replay", "demos", "playercfg", "people", "botchat", "spray", "community"];
for (const tool of TOOLS)
  test(`tool: ${tool}`, async ({ page }) => {
    test.skip(!want(tool) && !want(`tool-${tool}`));
    await fakeAll(page);
    await openTool(page, tool, false);
    await page.waitForTimeout(3500);
    await sweep(page, `tool-${tool}`);
  });
