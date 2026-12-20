// ux-b-120 item 1: a running server whose console doesn't answer says so the same way in the top
// bar and its page's header (serverLive.ts), and a crashed or half-set-up server's sidebar dot is a
// red marker, never the running one.
import { expect, test } from "@playwright/test";
import { fakeServers, hostApp, NOT_ANSWERING, openServer, shot } from "./hostux-fakes";

test("a running server that doesn't answer: Connecting first, then Not answering in the top bar and Running · not answering in the header", async ({ page }) => {
  const { errors } = await hostApp(page, { over: (p, _post, _b, srv) => (srv === "s1" && p === "/api/state" ? NOT_ANSWERING : undefined) });
  await openServer(page, "Dust2 only");
  const bar = page.locator(".strip .live");
  await expect(bar).toHaveText("Connecting…");
  await expect(page.locator(".server-top .live")).toContainText("Running");
  await expect(bar).toHaveText("Not answering", { timeout: 9000 });
  await expect(bar).toHaveClass(/off-line/);
  await expect(page.locator(".server-top .live.off-line")).toHaveText("Running · not answering");
  await shot(page, "hostux-not-answering");
  expect(errors).toEqual([]);
});

test("a server that answers: no not-answering anywhere", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Dust2 only");
  await page.waitForTimeout(6500);
  await expect(page.locator(".server-top .live.on")).toContainText("Running");
  await expect(page.getByText("not answering", { exact: false })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a stopped server's top bar still says Not running", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "My first server");
  await page.waitForTimeout(6500);
  await expect(page.locator(".strip .live")).toHaveText("Not running");
  expect(errors).toEqual([]);
});

test("crashed and failed servers: a red marker in the sidebar and a red state, not the running dot", async ({ page }) => {
  const list = fakeServers().map((s) => (s.id === "s4" ? { ...s, state: "failed", ready: false, error: "SteamCMD couldn't download the server." } : s.id === "s2" ? { ...s, state: "crashed" } : s));
  const { errors } = await hostApp(page, { section: "servers", servers: () => list });
  const dot = (name: string) => page.locator("aside .side-server", { hasText: name }).locator(".side-dot");
  await expect(dot("Zombie night")).toHaveClass(/warn/);
  await expect(dot("My first server")).toHaveClass(/warn/);
  await expect(dot("Dust2 only")).toHaveClass(/\bon\b/);
  const look = (name: string) => dot(name).evaluate((e) => { const c = getComputedStyle(e); return { bg: c.backgroundColor, shadow: c.boxShadow, transform: c.transform }; });
  const crashed = await look("Zombie night");
  const running = await look("Dust2 only");
  expect(crashed.bg).not.toBe(running.bg);
  expect(crashed.shadow).toContain("242, 195, 178"); // --danger
  expect(crashed.transform).not.toBe("none"); // a diamond, not a dot
  await expect(page.locator(".server .live.bad", { hasText: "Stopped (crashed)" })).toBeVisible();
  await shot(page, "hostux-trouble-dots");
  expect(errors).toEqual([]);
});
