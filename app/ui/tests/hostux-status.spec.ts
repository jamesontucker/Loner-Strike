// ux-b-120 item 2 (P1): a server's Overview opens on whether it's up and how friends get in
// (ServerStatus.tsx): the live state, the address to send and whether it works outside this
// network, who can find it, and Copy invite.
import { expect, test } from "@playwright/test";
import { fakeServers, hostApp, NOT_ANSWERING, openServer, openTab, shot } from "./hostux-fakes";

const card = (page: import("@playwright/test").Page) => page.getByTestId("server-status");

test("a running server on this computer: what it plays, its address, Wi-Fi only until Direct, Change and Let friends in open Who can join", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).locator("h3")).toHaveText("Up on de_dust2 · 3 people + 6 bots of 16");
  await expect(card(page).getByTestId("server-status-address")).toHaveText("192.168.1.20:27016");
  await expect(card(page)).toContainText("Only works on your Wi-Fi or LAN for now.");
  await expect(card(page)).toContainText("Listed on Steam · no password");
  await shot(page, "hostux-status-running");
  await card(page).getByRole("button", { name: "Let friends elsewhere in ›" }).click();
  await expect(page.locator(".server-nav [aria-current=page]")).toHaveText("Who can join");
  expect(errors).toEqual([]);
});

test("Direct on for this server: the internet address, and the Wi-Fi one beside it", async ({ page }) => {
  const { errors } = await hostApp(page, { over: (p, _post, _b, srv) => (srv === "s1" && p === "/api/app/direct" ? { on: true, address: "198.51.100.23:27016", error: null, shared_address: false, port: 27016 } : undefined) });
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).getByTestId("server-status-address")).toHaveText("198.51.100.23:27016");
  await expect(card(page)).toContainText("From the internet (Direct is on). On your Wi-Fi: 192.168.1.20:27016.");
  expect(errors).toEqual([]);
});

test("Direct open for another port (your game) isn't this server's way in", async ({ page }) => {
  const { errors } = await hostApp(page, { over: (p) => (p === "/api/app/direct" ? { on: true, address: "198.51.100.23:27015", error: null, shared_address: false, port: 27015 } : undefined) });
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).getByTestId("server-status-address")).toHaveText("192.168.1.20:27016");
  expect(errors).toEqual([]);
});

test("This network, and this computer's LAN address can't be told: said plainly, never 127.0.0.1 (linuxfix2-120)", async ({ page }) => {
  const list = fakeServers().map((s) => (s.id === "s1" ? { ...s, visibility: "lan", address: "127.0.0.1:27016", connect: "127.0.0.1:27016", lan_unknown: true } : s));
  const { errors } = await hostApp(page, { servers: () => list });
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).getByTestId("server-status-address-unknown")).toContainText("Couldn't tell this computer's address on your network");
  await expect(card(page).getByTestId("server-status-address-unknown")).toContainText(":27016");
  await expect(card(page)).not.toContainText("127.0.0.1");
  await expect(card(page).getByRole("button", { name: "Copy invite" })).toHaveCount(0);
  await expect(card(page)).toContainText("It's set to This network");
  expect(errors).toEqual([]);
});

test("This network with a known LAN address: that address to send", async ({ page }) => {
  const list = fakeServers().map((s) => (s.id === "s1" ? { ...s, visibility: "lan", address: "127.0.0.1:27016", connect: "192.168.1.20:27016", lan_unknown: false } : s));
  const { errors } = await hostApp(page, { servers: () => list });
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).getByTestId("server-status-address")).toHaveText("192.168.1.20:27016");
  await expect(card(page).getByRole("button", { name: "Copy invite" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("Copy invite: the steam:// link and console line with its password", async ({ page, context, browserName }) => {
  // (Playwright's WebKit has no clipboard permissions to grant: there the copied text is checked through the toast only)
  const canRead = browserName === "chromium";
  if (canRead) await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const { errors } = await hostApp(page);
  await openServer(page, "Zombie night");
  await openTab(page, "overview");
  await expect(card(page).locator("h3")).toHaveText("Stopped");
  await expect(card(page)).toContainText("Anyone with the address · password brains");
  await card(page).getByRole("button", { name: "Copy invite" }).click();
  await expect(page.getByText("Invite copied. Paste it to your friends.")).toBeVisible();
  if (canRead) {
    const text = await page.evaluate(() => navigator.clipboard.readText());
    expect(text).toContain('"Zombie night"');
    expect(text).toContain("steam://connect/192.168.1.20:27017/brains");
    expect(text).toContain("password brains; connect 192.168.1.20:27017");
  }
  expect(errors).toEqual([]);
});

test("running but not answering, and stopped after a crash: said first, with Health", async ({ page }) => {
  const list = fakeServers().map((s) => (s.id === "s2" ? { ...s, state: "crashed" } : s));
  const { errors } = await hostApp(page, { servers: () => list, over: (p, _post, _b, srv) => (srv === "s1" && p === "/api/state" ? NOT_ANSWERING : undefined) });
  await openServer(page, "Dust2 only");
  await openTab(page, "overview");
  await expect(card(page).locator("h3")).toHaveText("Running · connecting to it…");
  await expect(card(page).locator("h3")).toHaveText("Running, but it isn't answering", { timeout: 9000 });
  await expect(card(page)).toHaveClass(/\bbad\b/);
  await shot(page, "hostux-status-quiet");
  await openServer(page, "Zombie night");
  await openTab(page, "overview");
  await expect(card(page).locator("h3")).toHaveText("Stopped after a crash");
  await card(page).getByRole("button", { name: "Health ›" }).click();
  await expect(page.locator(".server-nav [aria-current=page]")).toHaveText(/Health/);
  expect(errors).toEqual([]);
});

test("a Linux server: its machine's address is the internet one", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Surf EU");
  await openTab(page, "overview");
  await expect(card(page).getByTestId("server-status-address")).toHaveText("surf.example.net:27015");
  await expect(card(page)).toContainText("On the internet at its machine's address.");
  await shot(page, "hostux-status-vps");
  expect(errors).toEqual([]);
});
