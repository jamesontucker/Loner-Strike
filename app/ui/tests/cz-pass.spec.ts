// cz-pass (2026-12-19, CZ-PASS.md Z-13..Z-16): with Condition Zero chosen, Crosshair & config opens on CZ's config,
// New server starts on Condition Zero, Friends names the game friends need, and the career page's people wear CZ's
// models (their files asked from czero). The app's own page with every request faked (Vite only).
//   npx playwright test -c tests/cz-pass.config.ts        (LS_SHOTS=<folder>: pictures)
import { expect, test } from "@playwright/test";
import { open, shot } from "./app-fakes";

const GAME = (id: string) => ({ id, dir: `/fake/${id}`, hl: "/fake", installed: ["core", "foundation"], outdated: [], unmanaged: [], unbuilt: [], others: [], dedicated: false });
const APP = (id: string) => ({ version: "1.2.0", update: null, game: GAME(id), bots: 9, lastmap: id === "czero" ? "de_dust2_cz" : "de_dust2" });
const SCAN = {
  installs: [{ hl: "/fake", kind: "steam", games: [
    { id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core", "foundation"], foreign: false },
    { id: "czero", name: "Condition Zero", installed: true, components: ["core", "foundation"], foreign: false },
  ] }],
  catalog: [], native_mac: false,
};
const current = { crosshair: "1", cl_crosshair_color: "50 250 50", cl_crosshair_size: "auto", cl_crosshair_translucent: "1", cl_dynamiccrosshair: "1", cl_observercrosshair: "1", sensitivity: "2.5", zoom_sensitivity_ratio: "1.2", m_rawinput: "1", m_filter: "0", volume: "0.6", voice_enable: "1", voice_scale: "1" };
const cfg = (game: string, label: string, sens: string) => ({ game, label, exists: true, current: { ...current, sensitivity: sens }, binds: {}, ours: { settings: {}, binds: [] }, hasBlock: false, ownLines: 0, overridden: [], canRestore: false });

for (const id of ["czero", "cstrike"]) {
  test(`Crosshair & config opens on the game the app is on (${id})`, async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("ls.tools.tool", "playercfg"));
    const { errors } = await open(page, {
      section: "tools",
      handle: (path) => {
        if (path === "/api/app") return APP(id);
        if (path === "/api/setup/scan") return SCAN;
        // (the backend lists CS 1.6 first: tools/playercfg.rs)
        if (path === "/api/tools/playercfg") return { games: [cfg("cstrike", "Counter-Strike 1.6", "2.5"), cfg("czero", "Condition Zero", "3.1")], running: false };
        return undefined;
      },
    });
    const picker = page.getByRole("button", { name: "CZ", exact: true });
    await expect(picker).toBeVisible({ timeout: 20_000 });
    await expect(picker).toHaveAttribute("aria-pressed", id === "czero" ? "true" : "false");
    await shot(page, `cz-playercfg-${id}`);
    expect(errors).toEqual([]);
  });
}

test("New server starts on Condition Zero when the app is on it", async ({ page }) => {
  const { errors } = await open(page, {
    handle: (path) => {
      if (path === "/api/app") return APP("czero");
      if (path === "/api/setup/scan") return SCAN;
      return undefined;
    },
  });
  await page.locator("aside .hub-head", { hasText: "Host" }).click({ timeout: 30_000 });
  await page.locator(".side-server.add").click();
  const sheet = page.locator(".new-server");
  await expect(sheet.getByRole("button", { name: "Condition Zero", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(sheet.getByRole("button", { name: "Counter-Strike 1.6", exact: true })).toHaveAttribute("aria-pressed", "false");
  if (process.env.LS_SHOTS) await sheet.screenshot({ path: `${process.env.LS_SHOTS}/cz-new-server-${page.viewportSize()?.width}.png` });
  expect(errors).toEqual([]);
});

test("Friends names the game friends need: Condition Zero", async ({ page }) => {
  const share = { installed: true, connected: true, claim: null, phase: "online", error: "", address: { host: "fuzzy-panda.playit.gg", ip: "147.185.221.10", port: 41234 }, account: "you@example.com", name: "Loner-Strike", password: "", method: "playit", tailscale: { installed: false }, port: 27015, shared_port: 27015 };
  const { errors } = await open(page, {
    section: "friends",
    live: true,
    answers: { "/api/share": share, "/api/app/vlans": {} },
    handle: (path) => {
      if (path === "/api/app") return APP("czero");
      if (path === "/api/setup/scan") return SCAN;
      return undefined;
    },
  });
  await expect(page.getByText("They need Condition Zero installed.", { exact: false })).toBeVisible({ timeout: 20_000 });
  await expect(page.getByText("They need Counter-Strike installed.", { exact: false })).toHaveCount(0);
  await expect(page.locator("textarea.invite").first()).toHaveValue(/^Join my Condition Zero game/);
  await shot(page, "cz-friends");
  expect(errors).toEqual([]);
});

test("the career page's people wear Condition Zero's models on CZ", async ({ page }) => {
  const asked: string[] = [];
  page.on("request", (r) => {
    if (r.url().includes("/api/tools/assets/model")) asked.push(r.url());
  });
  const { errors } = await open(page, {
    section: "career",
    handle: (path) => {
      if (path === "/api/app") return APP("czero");
      if (path === "/api/setup/scan") return SCAN;
      if (path === "/api/career") return { careers: [] };
      return undefined;
    },
  });
  await expect(page.locator(".rooms-first-art .career-portrait").first()).toBeAttached({ timeout: 20_000 });
  await expect.poll(() => asked.length, { timeout: 15_000 }).toBeGreaterThan(0);
  expect(asked.every((u) => u.includes("czero")), asked.join("\n")).toBe(true);
  await shot(page, "cz-career-first");
  expect(errors).toEqual([]);
});
