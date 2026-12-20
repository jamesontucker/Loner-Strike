// Round 4 batch B16 (Host and servers): timed bans listed with their time left and an Unban button
// (U-036), Unban in Player history (U-104), the chat messages' saved interval always picked (U-105),
// people and bots counted apart (U-106), "Game mode" in Community content (U-107), a stopped server's
// live tabs saying why and the Modes tab picking the mode it starts in (U-108).
// The app's own page with the whole fake app behind it (fake-app/fake-api.ts):
//   npx playwright test -c tests/bots.config.ts host-r4b16      (WebKit: -c tests/bots-webkit.config.ts)
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

type Post = [string, Record<string, unknown> | null];
/** a week's ban a Moderator made, 47 hours left, next to the fixture's bans for good */
const TIMED = { kind: "id", value: "STEAM_0:1:4242", left: 47 * 60, by: "pocket_aces" };
const TIMED_SEEN = { id: "STEAM_0:1:4242", name: "spinbot_steve", aka: [], first: 1765300000, last: 1765318000, visits: 3 };

async function app(page: Page) {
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
    const target = (await req.headerValue("x-target")) || null;
    let json = answer(url.pathname, post, body, target === "local" ? null : target) ?? {};
    if (!post && (url.pathname === "/api/admins" || url.pathname === "/api/admins/bans")) {
      const a = json as { bans: unknown[]; seen: unknown[] };
      json = { ...a, bans: [...a.bans, TIMED], seen: [TIMED_SEEN, ...a.seen] };
    }
    return r.fulfill({ json });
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
  return { errors, posts };
}
const side = (page: Page) => page.locator("aside");
const tabs = (page: Page) => page.locator(".server-nav .settings-nav");
async function openServer(page: Page, name: string) {
  const host = side(page).locator(".hub-head", { hasText: "Host" });
  if (!(await side(page).locator(".side-server").first().isVisible().catch(() => false))) await host.click();
  await side(page).locator(".side-server", { hasText: name }).click();
  await expect(page.locator(".server-title")).toContainText(name);
}
/** a server's tab: an item in its list down the left (the section is its heading) */
async function openTab(page: Page, _sec: string, tab: string | RegExp) {
  await tabs(page).getByRole("button", { name: tab }).first().click();
}
async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/r4b16-${name}-${page.viewportSize()!.width}.png`, fullPage: true });
}
const yes = async (page: Page, ok: string) => {
  const dialog = page.getByRole("alertdialog");
  await dialog.getByRole("button", { name: ok, exact: true }).click();
};

test("U-036: a ban for a set time is listed with its time left and who made it, and Unban lifts it", async ({ page }) => {
  const { errors, posts } = await app(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "Players", /^Moderation/);
  await page.getByRole("tab", { name: "Bans" }).click();
  const row = page.locator(".people li", { hasText: "spinbot_steve" });
  await expect(row).toContainText("47 h left");
  await expect(row).toContainText("by pocket_aces");
  await expect(page.locator(".people li", { hasText: "aimbot_andy" })).toContainText("for good");
  // the footnote no longer says timed bans end at a restart or aren't listed
  await expect(page.getByText(/puts them back/)).toBeVisible();
  await expect(page.getByText(/aren't listed here/)).toHaveCount(0);
  await row.scrollIntoViewIfNeeded();
  await shot(page, "bans");
  await row.getByRole("button", { name: "Unban" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Unban spinbot_steve?");
  await yes(page, "Unban");
  await expect.poll(() => posts.find(([p]) => p === "/api/admins/unban")?.[1]).toEqual({ kind: "id", value: "STEAM_0:1:4242" });
  // banning for a set time says it lasts through restarts
  await page.locator(".ban-form input").fill("STEAM_0:0:777");
  await page.locator(".ban-form select").selectOption("10080");
  await page.locator(".ban-form").getByRole("button", { name: "Ban" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("lasts through restarts and updates");
  await page.keyboard.press("Escape");
  expect(errors).toEqual([]);
});

test("U-104: Player history has Unban for a banned player (Give a role waits until then)", async ({ page }) => {
  const { errors, posts } = await app(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "Players", /^Moderation/);
  await page.getByRole("tab", { name: "Player history" }).click();
  const timed = page.locator(".people li", { hasText: "spinbot_steve" });
  await expect(timed.locator(".role-badge.banned")).toHaveText("Banned · 47 h left");
  await expect(timed.getByRole("combobox")).toBeDisabled();
  const andy = page.locator(".people li", { hasText: "aimbot_andy" });
  await expect(andy.locator(".role-badge.banned")).toHaveText("Banned");
  await expect(andy.getByRole("button", { name: "Ban", exact: true })).toHaveCount(0);
  await timed.scrollIntoViewIfNeeded();
  await shot(page, "history");
  await andy.getByRole("button", { name: "Unban" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Unban aimbot_andy?");
  await yes(page, "Unban");
  await expect.poll(() => posts.find(([p]) => p === "/api/admins/unban")?.[1]).toEqual({ kind: "id", value: "STEAM_0:0:66613" });
  // someone not banned keeps Ban and Give a role
  const jinx = page.locator(".people li", { hasText: "Jinx" }).first();
  await expect(jinx.getByRole("button", { name: "Unban" })).toHaveCount(0);
  await expect(jinx.getByRole("combobox")).toBeEnabled();
  expect(errors).toEqual([]);
});

test("U-105: chat messages saved every 4 minutes show 4 min picked", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "Game", "Rotation & extras");
  await tabs(page).locator(".settings-nav-sub", { hasText: "Chat messages" }).click();
  const how = page.getByRole("group", { name: "How often" });
  await how.scrollIntoViewIfNeeded();
  await expect(how.getByRole("button", { name: "4 min" })).toHaveAttribute("aria-pressed", "true");
  await expect(how.getByRole("button")).toHaveText(["1 min", "2 min", "3 min", "4 min", "5 min", "10 min", "15 min"]);
  await shot(page, "chat-interval");
  expect(errors).toEqual([]);
});

test("U-106: your game counts people and bots apart; the sidebar names the people", async ({ page }) => {
  const { errors } = await app(page);
  // (Play's line shows while its group is folded: Host open instead)
  await side(page).locator(".hub-head", { hasText: "Host" }).click();
  const play = side(page).locator(".hub-head", { hasText: "Play" });
  await expect(play.locator(".hub-hint")).toHaveText(/^de_dust2 · \d+ (person|people)$/);
  await side(page).locator(".side-server.your-game-row").click();
  const card = page.locator(".yg-card").first();
  await expect(card).toContainText(/Hosting de_dust2 · .* · \d+ (person|people) \+ \d+ bots? of \d+/);
  await expect(card.getByRole("button", { name: /^Who's on \(\d+ (person|people)\)$/ })).toBeVisible();
  await expect(page.getByText(/of \d+ playing/)).toHaveCount(0);
  await shot(page, "your-game");
  expect(errors).toEqual([]);
});

test("U-107: Community content names a mode as Game mode (its id in the tooltip), and says fast downloads", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "Library", "Community content");
  const ctf = page.locator(".cm-srv-row", { hasText: "Capture the Flag" });
  await expect(ctf).toContainText("Game mode");
  await expect(ctf).not.toContainText('"ctf"');
  await expect(ctf.locator("[title]", { hasText: "Game mode" })).toHaveAttribute("title", "Its id on the server: ctf");
  await expect(page.getByText(/fast downloads, when they're on/)).toBeVisible();
  await expect(page.getByText(/FastDL/)).toHaveCount(0);
  await ctf.scrollIntoViewIfNeeded();
  await shot(page, "community-content");
  expect(errors).toEqual([]);
});

test("U-108: a stopped server's Modes tab picks the mode it starts in; Rules and Bots say why they wait", async ({ page }) => {
  const { errors, posts } = await app(page);
  await openServer(page, "My first server");
  await openTab(page, "Game", "Modes");
  await expect(page.locator(".waiting")).toContainText("Pick the mode it starts in");
  const picks = page.getByRole("group", { name: "Mode it starts in" });
  await expect(picks.getByRole("button", { name: "Classic", exact: true })).toHaveAttribute("aria-pressed", "true");
  const other = picks.getByRole("button").filter({ hasNotText: /^Classic$/ }).first();
  const name = (await other.textContent())!.trim();
  await other.click();
  await expect(other).toHaveAttribute("aria-pressed", "true");
  // the same pick as "Start in" in the header
  await expect(page.getByRole("combobox", { name: "Mode the server starts in" }).locator("option:checked")).toHaveText(name);
  // the start button on its own line under the picks
  const pickBox = (await picks.boundingBox())!;
  const startBox = (await page.locator(".waiting").getByRole("button", { name: "Start the server" }).boundingBox())!;
  expect(startBox.y).toBeGreaterThan(pickBox.y + pickBox.height - 1);
  await shot(page, "stopped-modes");
  // (ux-b-120: a stopped server on this computer sets its Rules and Bots up before it starts)
  await tabs(page).getByRole("button", { name: "Rules", exact: true }).click();
  await expect(page.getByTestId("starts-with")).toContainText("what you set here is what it starts with");
  await expect(page.locator(".waiting")).toHaveCount(0);
  await tabs(page).getByRole("button", { name: "Bots", exact: true }).click();
  await expect(page.getByTestId("starts-with")).toBeVisible();
  await tabs(page).getByRole("button", { name: "Modes", exact: true }).click();
  await page.locator(".waiting").getByRole("button", { name: "Start the server" }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/start"))?.[1]).toEqual({ mode: expect.any(String) });
  expect(errors).toEqual([]);
});

test("U-109: every Health panel's first line is the same size", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "Overview", "Health");
  await expect(page.locator(".panel h3", { hasText: "Daily restart" })).toBeVisible();
  const sizes = await page.locator(".panel > h3 + p").evaluateAll((ps) => ps.map((p) => getComputedStyle(p).fontSize));
  expect(sizes.length).toBeGreaterThan(1);
  expect(new Set(sizes).size, sizes.join(", ")).toBe(1);
  await shot(page, "health");
  expect(errors).toEqual([]);
});
