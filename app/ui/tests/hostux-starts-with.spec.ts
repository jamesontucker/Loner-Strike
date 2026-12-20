// ux-b-120 item 3 (P2): a stopped server on this computer sets up its Rules, Bots, Effects,
// Add-ons and Mic spammers before it starts (the next start's files, saved.rs, which it applies at
// its start: checked on a bench server), in the mode picked in Start in. A Linux server still waits.
import { expect, test } from "@playwright/test";
import { fakeServers, hostApp, openServer, openTab, shot } from "./hostux-fakes";

test("a stopped server's Rules: the next start's settings, saved for that server", async ({ page }) => {
  const asked: string[] = [];
  const { errors, posts } = await hostApp(page, { over: (p, _post, _b, srv, url) => { if (p === "/api/app/saved-settings" && srv === "s4") asked.push(url.search); return undefined; } });
  await openServer(page, "My first server");
  await openTab(page, "match");
  await expect(page.getByTestId("starts-with")).toHaveText(/My first server is stopped: what you set here is what it starts with\./);
  await expect(page.getByText("These settings are read from the running server")).toHaveCount(0);
  await expect(page.getByText("Changes apply when it starts.").first()).toBeVisible();
  const row = page.locator(".setting", { hasText: "Round time" }).first();
  await expect(row).toBeVisible();
  await shot(page, "hostux-starts-with-rules");
  const other = row.getByRole("button", { pressed: false }).first();
  await other.click();
  await expect.poll(() => posts.find(([p, b]) => p === "/api/app/saved-settings" && b.cvar === "mp_roundtime")).toBeTruthy();
  const sent = posts.find(([p, b]) => p === "/api/app/saved-settings" && b.cvar === "mp_roundtime")!;
  expect(typeof sent[1].value).toBe("string");
  expect(sent[2]).toBe("s4");
  expect(asked.length).toBeGreaterThan(0);
  expect(errors).toEqual([]);
});

test("its Bots, Effects, Add-ons and Mic spammers open too, and Start the server is on the banner", async ({ page }) => {
  const { errors, posts } = await hostApp(page);
  await openServer(page, "My first server");
  for (const [tab, text] of [["bots", "Difficulty"], ["fun", "Kill sounds"], ["addons", "Add-ons"], ["micspam", "How many bots"]] as const) {
    await openTab(page, tab);
    await expect(page.getByTestId("starts-with")).toBeVisible();
    await expect(page.locator(".content").getByText(text).first()).toBeVisible();
  }
  await shot(page, "hostux-starts-with-micspam");
  await page.getByTestId("starts-with").getByRole("button", { name: "Start the server" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/servers/s4/start")).toBe(true);
  expect(errors).toEqual([]);
});

test("Start in another mode: its pages show that mode's settings", async ({ page }) => {
  const asked: string[] = [];
  const { errors } = await hostApp(page, { over: (p, _post, _b, srv, url) => { if (p === "/api/app/saved-settings" && srv === "s4") asked.push(url.searchParams.get("mode") ?? ""); return undefined; } });
  await openServer(page, "My first server");
  await page.getByRole("combobox", { name: "Mode the server starts in" }).selectOption("surf");
  await openTab(page, "match");
  await expect(page.getByTestId("starts-with")).toBeVisible();
  await expect.poll(() => asked.includes("surf")).toBe(true);
  expect(errors).toEqual([]);
});

test("a stopped Linux server and a running one: no banner; the Linux one says to start it", async ({ page }) => {
  const list = fakeServers().map((s) => (s.id === "s3" ? { ...s, state: "stopped", uptime: 0 } : s));
  const { errors } = await hostApp(page, { servers: () => list, over: (p, _post, _b, srv) => (srv === "s3" && p === "/api/state" ? { online: false, reason: "The server isn't running.", reason_key: "game.offline" } : undefined) });
  await openServer(page, "Surf EU");
  await openTab(page, "match");
  await expect(page.getByText("These settings are read from the running server. Start it to see and change them.")).toBeVisible();
  await expect(page.getByTestId("starts-with")).toHaveCount(0);
  await openServer(page, "Dust2 only");
  await openTab(page, "match");
  await expect(page.locator(".setting", { hasText: "Round time" }).first()).toBeVisible();
  await expect(page.getByTestId("starts-with")).toHaveCount(0);
  expect(errors).toEqual([]);
});
