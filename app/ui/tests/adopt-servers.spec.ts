// Add one you already run, A Linux server (VPS): servers Loner-Strike set up on a machine from another
// computer are found there and added as they are (adopt.rs). The Host hub's own entry opens it; Check
// the machine shows the fingerprint; Look for servers says how many it found, which can be added and
// why not, and what will and won't happen, before anything does; Add sends only the picked ones with
// the confirmed fingerprint, then shows the copy's progress until it's done.
//   npx playwright test adopt-servers --project=large --project=small
//   (LS_SHOT_DIR=<folder>: also screenshots of the found list, at the project's width)
import { expect, test, type Page } from "@playwright/test";

/** A computer with the game set up and no servers yet */
async function computer(page: Page) {
  await page.route(/\/api\/state(\?|$)/, (r) => r.fulfill({ json: { online: false, reason: "not running" } }));
  await page.route(/\/api\/servers(\?|$)/, (r) => r.fulfill({ json: { servers: [] } }));
  await page.route(/\/api\/setup\/scan(\?|$)/, (r) =>
    r.fulfill({ json: { installs: [{ hl: "/fake/Half-Life", kind: "linux", bottle: null, games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core", "foundation"], foreign: false }] }], catalog: [], native_mac: false } }),
  );
  await page.route(/\/api\/app(\?|$)/, (r) =>
    r.fulfill({ json: { version: "2.0.0", game: { id: "cstrike", dir: "/fake/Half-Life/cstrike", hl: "/fake/Half-Life", dedicated: false, installed: ["core", "foundation"], outdated: [], unmanaged: [], unbuilt: [], others: [] } } }),
  );
  await page.route(/\/api\/servers\/machines(\?|$)/, (r) => r.fulfill({ json: { machines: [] } }));
}

test("servers already on a machine are found and added as they are", async ({ page }) => {
  const sent: Record<string, Record<string, unknown>> = {};
  let job: Record<string, unknown> = { state: "idle", steps: [], progress: 0 };
  await computer(page);
  await page.route(/\/api\/setup\/job(\?|$)/, (r) => r.fulfill({ json: job }));
  await page.route(/\/api\/servers\/remote\/probe$/, async (r) => {
    sent.probe = r.request().postDataJSON();
    await r.fulfill({ json: { ok: true, fingerprint: "SHA256:box", known: false, arch: "x86_64", x86: true, port: 27017, used: [] } });
  });
  await page.route(/\/api\/servers\/remote\/scan$/, async (r) => {
    sent.scan = r.request().postDataJSON();
    await r.fulfill({
      json: {
        ok: true,
        servers: [
          { id: "loner-strike-alone-together", name: "Loner-Strike | Classic | Human-like Bots", game: "cstrike", port: 27015, running: true, visibility: "listed", bytes: 2_200_000_000, files: 18_000, outdated: true, hltv: false, voice: true, ai: false, website: true, status: "ok", why: "" },
          { id: "loner-strike-battle-royale-last", name: "Loner-Strike | Battle Royale + Last Stand", game: "cstrike", port: 27016, running: true, visibility: "listed", bytes: 900_000_000, files: 3_000, outdated: true, hltv: false, voice: false, ai: false, website: true, status: "ok", why: "" },
          { id: "friday", name: "Friday frags", game: "cstrike", port: 27017, running: false, visibility: "unlisted", bytes: 0, files: 0, outdated: null, hltv: false, voice: false, ai: false, website: false, status: "unsupported", why: "Loner-Strike's record of what's installed isn't in its folder, so it can't be updated from here." },
        ],
      },
    });
  });
  await page.route(/\/api\/servers\/remote\/adopt$/, async (r) => {
    sent.adopt = r.request().postDataJSON();
    job = { id: "j1", state: "running", kind: "adopt", steps: [{ id: "cstrike/adopt-loner-strike-battle-royale-last", label: "Copying Loner-Strike | Battle Royale + Last Stand from 203.0.113.10 (858 MB)", state: "running" }], progress: 0.4 };
    await r.fulfill({ json: { ok: true, job: "j1" } });
  });

  await page.goto("/");
  await page.locator("aside .hub-head", { hasText: "Host" }).click({ timeout: 30_000 });
  await page.getByTestId("side-add-existing").click();
  const sheet = page.locator(".new-server");
  await expect(sheet.getByRole("heading", { name: "Add a server you already run" })).toBeVisible();
  // (a Linux machine is the first choice: a folder here is the other)
  await expect(sheet.getByRole("button", { name: "A Linux server (VPS)" })).toHaveAttribute("aria-pressed", "true");

  await sheet.getByPlaceholder("Like 146.235.20.10").fill("203.0.113.10");
  await sheet.getByPlaceholder("ubuntu or root").fill("cs");
  await sheet.getByPlaceholder("Pick your key file").fill("/home/me/.ssh/loner-strike");
  await expect(sheet.getByRole("button", { name: "Look for servers" })).toHaveCount(0);
  await sheet.getByRole("button", { name: "Check the machine" }).click();
  await expect(sheet.locator(".probe > code")).toHaveText("SHA256:box");
  await sheet.getByRole("button", { name: "Look for servers" }).click();
  expect(sent.scan).toMatchObject({ host: "203.0.113.10", user: "cs", key: "/home/me/.ssh/loner-strike", host_key: "SHA256:box" });

  const found = sheet.getByTestId("adopt-found");
  await expect(found.getByRole("heading", { level: 3 })).toHaveText("Found 3 servers on 203.0.113.10");
  const boxes = found.getByRole("checkbox");
  await expect(boxes).toHaveCount(3);
  await expect(boxes.nth(0)).toBeChecked();
  await expect(boxes.nth(1)).toBeChecked();
  await expect(boxes.nth(2)).toBeDisabled();
  await expect(found).toContainText("can't be updated from here");
  // what will and won't happen, before anything does
  const what = sheet.getByTestId("adopt-what");
  await expect(what).toContainText("same names, ports and ids");
  await expect(what).toContainText("No new servers are made");
  await expect(what).toContainText("website status page on the machine keeps running as it is");
  await expect(what).toContainText("the update to this version");
  // (bench proof: the app writes the servers' service files and its helpers there within a minute)
  await expect(what).toContainText("No server is restarted");
  await expect(what).not.toContainText("Nothing on the machine changes");
  await expect(sheet.getByRole("button", { name: "Add 2 servers" })).toBeEnabled();
  const dir = process.env.LS_SHOT_DIR;
  if (dir) {
    await sheet.screenshot({ path: `${dir}/adopt-servers-found-${page.viewportSize()?.width}.png` });
    await what.scrollIntoViewIfNeeded();
    await sheet.screenshot({ path: `${dir}/adopt-servers-what-${page.viewportSize()?.width}.png` });
  }

  // only the picked ones go, with the fingerprint the person saw
  await boxes.nth(0).uncheck();
  await sheet.getByRole("button", { name: "Add 1 server" }).click();
  await expect.poll(() => sent.adopt).toMatchObject({ host: "203.0.113.10", user: "cs", host_key: "SHA256:box", ids: ["loner-strike-battle-royale-last"] });
  await expect(sheet.getByTestId("adopt-progress")).toBeVisible();
  await expect(sheet.getByTestId("adopt-progress")).toContainText("Copying 1 server from 203.0.113.10");
  job = { ...job, state: "done", progress: 1 };
  await expect(page.getByText("Added 1 server.")).toBeVisible({ timeout: 15_000 });
});

test("a folder on this computer is still the other way in", async ({ page }) => {
  await computer(page);
  await page.goto("/");
  await page.locator("aside .hub-head", { hasText: "Host" }).click({ timeout: 30_000 });
  await page.getByTestId("side-add-existing").click();
  const sheet = page.locator(".new-server");
  await sheet.getByRole("button", { name: "A folder on this computer" }).click();
  await expect(sheet.getByPlaceholder("Server folder")).toBeVisible();
  await expect(sheet).not.toContainText("use New server instead");
});
