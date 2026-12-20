// ux-b-120's specs (hostux-*.spec.ts): the app's own page with the whole fake app behind it
// (fake-app/fake-api.ts), each spec's own answers on top, and pictures with LS_SHOTS.
import { expect, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

export type Body = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
export type Over = (p: string, post: boolean, body: Body | null, srv: string | null, url: URL) => unknown;

/** The fake app: `servers` replaces the list, `over` any answer (undefined: the fake's). */
export async function hostApp(page: Page, o: { section?: string; servers?: () => Body[]; over?: Over; init?: Record<string, string> } = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: [string, Body, string | null][] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    let body: Body | null = null;
    try {
      body = post ? ((req.postDataJSON() as Body | null) ?? {}) : null;
    } catch {
      body = {};
    }
    const target = (await req.headerValue("x-target")) || null;
    if (post) posts.push([url.pathname, body ?? {}, target]);
    const srv = target && target !== "local" ? target : null;
    const mine = o.over?.(url.pathname, post, body, srv, url);
    if (mine !== undefined) return r.fulfill({ json: mine });
    if (url.pathname === "/api/servers" && !post && o.servers) return r.fulfill({ json: { servers: o.servers() } });
    return r.fulfill({ json: answer(url.pathname, post, body, srv) ?? {} });
  });
  await page.addInitScript(([s, init]) => {
    if (sessionStorage.getItem("hostux-init")) return;
    sessionStorage.setItem("hostux-init", "1");
    localStorage.setItem("ls.section", s as string);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    localStorage.setItem("ls.careerHint", "1");
    for (const [k, v] of Object.entries(init as Record<string, string>)) localStorage.setItem(k, v);
  }, [o.section ?? "play", o.init ?? {}] as const);
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  return { errors, posts };
}

/** The fake's servers (fake-api.ts SERVERS), to change one for a test. */
export const fakeServers = () => (answer("/api/servers", false, null, null) as Body).servers as Body[];

/** Opens a server from the sidebar's Host list. */
export async function openServer(page: Page, name: string) {
  if (!(await page.locator("aside .side-server").first().isVisible().catch(() => false))) await page.locator("aside .hub-head", { hasText: "Host" }).first().click();
  await page.locator("aside .side-server", { hasText: name }).first().click();
  await expect(page.locator(".server-title")).toContainText(name);
}

/** A tab of the open server's page (its id), as other pages' links open it. */
export const openTab = (page: Page, tab: string) => page.evaluate((t) => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab(t as never)), tab);
export const goTo = (page: Page, section: string) => page.evaluate((s) => import("/src/store.ts").then((m) => m.useNav.getState().go(s as never)), section);

/** A picture when LS_SHOTS is set: <name>-<width>.png */
export async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${page.viewportSize()!.width}.png` });
}

/** A server's live answer when it runs but its console doesn't answer. */
export const NOT_ANSWERING = { online: false, reason: "The server isn't answering on 127.0.0.1:27016 (rcon).", reason_key: "game.offline" };
