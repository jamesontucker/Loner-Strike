// 2.0 review R-014, R-016: a Linux server set up by 1.1, after the update. Why its service couldn't be
// written (a folder of the owner's linked where the game's fence won't follow) is said on its page,
// and the links in its folder its game can't follow any more are listed in its settings (Advanced),
// beside the folders it may be allowed to read, with a button that puts the note aside.
// The app's own page with the whole fake app behind it:   npx playwright test -c tests/bots.config.ts server-moved-links
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

const PROBLEM = "On the server's machine, /home/cs/loner-strike/servers/s3 is a link to /home/cs/old-surf, which the game's fence won't follow: that's the home folder, a folder above it, or a folder inside it on the same disk. Move that folder to one of your own outside the home folder (like /srv/cs) or on a disk of its own and link it again, then start the server. Until then it keeps its service from the older Loner-Strike.";
const BLOCKED = ["cstrike/maps_custom -> /home/cs/mymaps", "cstrike/maps/fy_x.bsp -> /home/cs/mymaps/fy_x.bsp"];

async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/moved-links-${name}-${page.viewportSize()!.width}.png`, fullPage: true });
}

test("a Linux server from 1.1: why its service wasn't written, and the links its game can't follow any more", async ({ page }) => {
  // (two full-page pictures on the small screen take a while)
  test.setTimeout(45_000);
  resetFake();
  const errors: string[] = [];
  const posts: [string, unknown][] = [];
  let blocked = BLOCKED;
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    if (post) posts.push([url.pathname, body]);
    if (post && url.pathname === "/api/servers/s3" && body?.dismiss_blocked) blocked = [];
    const target = (await req.headerValue("x-target")) || null;
    let json = answer(url.pathname, post, body, target === "local" ? null : target) ?? {};
    if (url.pathname === "/api/servers" && !post) {
      const j = json as { servers: Record<string, unknown>[] };
      json = { ...j, servers: j.servers.map((s) => (s.id === "s3" ? { ...s, service_stale: true, service_problem: PROBLEM, suggested_folders: ["/srv/cs/models"], blocked_links: blocked } : s)) };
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
  const side = page.locator("aside");
  if (!(await side.locator(".side-server").first().isVisible().catch(() => false))) await side.locator(".hub-head", { hasText: "Host" }).click();
  await side.locator(".side-server", { hasText: "Surf EU" }).click();
  await expect(page.locator(".server-title")).toContainText("Surf EU");
  // on its page: the reason, in place of "applied before it next starts"
  // (the app keeps "Loner-Strike" on one line with a word joiner: a part of it is matched)
  await expect(page.locator("p.err-text", { hasText: "is a link to /home/cs/old-surf, which the game's fence won't follow" })).toBeVisible();
  await expect(page.getByText("The server's settings will be applied on the machine before it next starts.")).toHaveCount(0);
  await shot(page, "page");
  // its settings: the links its game can't follow, and the folder it may be allowed to read
  await page.locator("details.advanced > summary").first().click();
  const note = page.locator(".banner", { hasText: "can't follow these links" });
  await expect(note).toBeVisible();
  await expect(note.locator("li code")).toHaveText(BLOCKED);
  await expect(page.locator(".banner", { hasText: "linked from this server's folder" }).locator("li code")).toHaveText(["/srv/cs/models"]);
  await note.scrollIntoViewIfNeeded();
  await shot(page, "settings");
  await note.getByRole("button", { name: "Got it" }).click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/servers/s3" && (b as { dismiss_blocked?: boolean })?.dismiss_blocked === true)).toBe(true);
  await expect(note).toHaveCount(0);
  expect(errors).toEqual([]);
});
