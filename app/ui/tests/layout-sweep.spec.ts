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
import { test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ai, AI_ON, botsTab, open, careerTab } from "./app-fakes";
import { fakeAll, openTool } from "./walk-fakes";
import { sweep } from "./layout-measure";
import { mainAnswer, toolAnswer } from "./layout-sweep-fakes";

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
// (Moderation, Stats, Rotation & extras, Welcome page, Skins & models, Sounds, Practice and Match
// reviews: with the fuller answers below)
const MAIN = ["play", "maps", "bots", "match", "fun", "players", "addons", "friends", "browser", "servers", "admins", "more", "mods", "settings", "yourgame"];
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
// (Skin Studio, Bot people, Bot chat and Spray maker: with the fuller answers below)
const TOOLS = ["editor", "studio", "weapons", "classes", "creatures", "plugins", "health", "balance", "doctor", "navfix", "callouts", "tactics", "radar", "map", "assets", "replay", "demos", "playercfg", "community"];
for (const tool of TOOLS)
  test(`tool: ${tool}`, async ({ page }) => {
    test.skip(!want(tool) && !want(`tool-${tool}`));
    await fakeAll(page);
    await openTool(page, tool, false);
    await page.waitForTimeout(3500);
    await sweep(page, `tool-${tool}`);
  });

// ---- pages the bare answers left on an error card, with fuller ones (layout-sweep-fakes.ts: the fake
// app's, other specs' fixtures, long names and many rows), each part a page opens on its own
type Full = {
  /** a main page (section) or a tool */
  section?: string;
  tool?: string;
  /** localStorage / sessionStorage before the page opens (the part it opens on) */
  local?: Record<string, string>;
  session?: Record<string, string>;
  /** then clicked into */
  go?: (page: Page) => Promise<unknown>;
  /** measured instead of the page (a dialog's body) */
  root?: string;
  welcome?: "custom";
  /** answers of its own, first */
  answers?: Record<string, unknown>;
};
const TRY_REPLIES = [
  { bot: "Grandpa Joe the Third", persona: "Chill regular who has played since 2001", mood: "happy", text: "sure, I'll come along, but if you run in without a flash again I'm saving my AK and watching from spawn", ms: 1840 },
  { bot: "xX_HeadshotMachine_2004_Xx", persona: "Tryhard", mood: "annoyed", text: "rush b no stop cyka blyat", ms: 920 },
  { bot: "Señor Defuse-Kit", persona: "Helpful vet", mood: "calm", text: null, error: "It wrote something a bot wouldn't say, so it was left out.", rejected: "As an AI language model, I can't play Counter-Strike, but here is a detailed strategy for rushing B site", ms: 2310 },
];
const tab = (part: string, key: string, ids: string[]) => Object.fromEntries(ids.map((id) => [`${part}-${id}`, { section: part, local: { [key]: id } }])) as Record<string, Full>;
const click = (sel: string) => (page: Page) => page.locator(sel).first().click();
const FULL: Record<string, Full> = {
  ...tab("extras", "ls.extrasTab", ["rotation", "chat", "commands", "kickers", "people", "downloads"]),
  ...tab("sounds", "ls.soundTab", ["music", "quake", "packs", "yours"]),
  ...tab("practice", "ls.practice.mode", ["grenades", "prefire", "aim", "review", "build"]),
  ...Object.fromEntries(["reports", "chat", "mod", "bans", "history"].map((id) => [`moderation-${id}`, { section: "moderation", local: { "ls.communityTab.moderation": id } }])),
  ...Object.fromEntries(["stats", "matches"].map((id) => [`stats-${id}`, { section: "stats", local: { "ls.communityTab.stats": id } }])),
  welcome: { section: "welcome" },
  "welcome-custom": { section: "welcome", welcome: "custom" },
  skins: { section: "skins" },
  reviews: { section: "reviews" },
  "reviews-open": { section: "reviews", go: click(".coach-card") },
  // (Bots › AI & voice › Try it: three bots' replies to a message)
  "bots-tryit": {
    section: "bots",
    answers: { "/api/smartchat": ai(true, AI_ON("ready")), "/api/smartchat/try": { replies: TRY_REPLIES } },
    go: async (page: Page) => {
      await botsTab(page, "AI & voice").click();
      await page.getByRole("button", { name: "Try it" }).first().click();
      await page.getByRole("textbox", { name: "Your message" }).fill("who wants to rush b with me this round?");
      await page.getByRole("textbox", { name: "Your message" }).press("Enter");
      await page.locator(".sc-replies").waitFor();
    },
    root: ".sheet .sheet-body",
  },
  "tool-skins": { tool: "skins" },
  ...Object.fromEntries(["kinds", "weights", "hobbies", "never", "names", "named", "played", "friends"].map((id) => [`tool-people-${id}`, { tool: "people", go: click(`.people-nav [data-part="${id}"]`) }])),
  "tool-botchat": { tool: "botchat" },
  "tool-spray": { tool: "spray" },
  "tool-spray-start": { tool: "spray", go: click(".sc-bar > button.btn"), root: ".sc-start" },
  ...Object.fromEntries(["Damage", "Timing", "Recoil", "Money"].map((t) => [`tool-weapons-${t.toLowerCase()}`, { tool: "weapons", go: (page: Page) => page.locator(".ws-range-head").getByRole("button", { name: t, exact: true }).click() }])),
};
for (const [name, f] of Object.entries(FULL))
  test(`full: ${name}`, async ({ page }) => {
    test.skip(!want(name) && !want(f.section ?? `tool-${f.tool}`));
    await page.addInitScript(([local, session]) => {
      if (window.top !== window) return;
      for (const [k, v] of Object.entries(local)) localStorage.setItem(k, v);
      for (const [k, v] of Object.entries(session)) sessionStorage.setItem(k, v);
    }, [f.local ?? {}, f.session ?? {}] as const);
    if (f.section) await open(page, { section: f.section, live: true, handle: ((main) => (path: string, post: boolean, body: unknown) => (f.answers && path in f.answers ? f.answers[path] : main(path, post, body)))(mainAnswer({ welcome: f.welcome })) });
    else {
      await fakeAll(page);
      // (over fakeAll's: registered later, asked first)
      await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
        const url = new URL(r.request().url());
        const post = r.request().method() === "POST";
        let body: Record<string, unknown> | null = null;
        try {
          body = post ? r.request().postDataJSON() : null;
        } catch {
          body = null;
        }
        const a = toolAnswer(url.pathname, post, body, url.searchParams);
        if (!a) return r.fallback();
        return (a.bytes ? r.fulfill({ body: a.bytes, contentType: "application/octet-stream" }) : r.fulfill({ json: a.json })).catch(() => undefined);
      });
      await openTool(page, f.tool!, false);
    }
    await page.waitForTimeout(f.section ? 1500 : 3500);
    if (f.go) {
      await f.go(page);
      await page.waitForTimeout(1500);
    }
    await sweep(page, name.startsWith("tool-") ? name : `main-${name}`, { root: f.root });
  });
