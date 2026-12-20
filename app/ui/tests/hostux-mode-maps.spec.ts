// ux-b-120 item 5 (P6): switching a server to Zombie Escape or Battle Royale says which of the mode's
// maps it lacks (in the switch, and under the modes while it plays, with Copy them), and Rotation &
// extras opens on the mode that's playing when that mode plays maps made for it.
import { expect, test, type Page } from "@playwright/test";
import { answer } from "./fake-app/fake-api";
import { hostApp, openServer, openTab, shot, type Body } from "./hostux-fakes";

const ZE = ["ze_glacial_facility_dp", "ze_jurassicpark4", "ze_mario_tower_lg", "ze_dustwood_lb"];
const SERVER_MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_train", "ze_glacial_facility_dp"];
const MISSING: Body[] = [
  { name: "ze_jurassicpark4", copy: true, czOnly: false, mod: 98191 },
  { name: "ze_mario_tower_lg", copy: false, mod: 98226 },
  { name: "ze_dustwood_lb", copy: false, mod: null },
  { name: "br_valley", copy: true, czOnly: false, mod: null },
  { name: "br_dunes", copy: false, mod: 99001 },
];
const mapRow = (name: string) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "download", fav: false, hidden: false, recent: -1 });

async function app(page: Page, playing = "classic") {
  const st = { mode: playing };
  const r = await hostApp(page, {
    over: (p, post, body, srv, url) => {
      if (srv === "s1") {
        if (p === "/api/state") {
          const a = answer(p, false, null, "s1") as Body;
          return { ...a, modes: [...a.modes, { id: "ze", name: "Zombie Escape", desc: "", flags: "", own: false }, { id: "br", name: "Battle Royale", desc: "", flags: "", own: false }], state: { ...a.state, mode: st.mode } };
        }
        if (p === "/api/extras" && !post) {
          const a = answer(p, post, body, srv) as Body;
          return { ...a, modes: [...a.modes, { id: "ze", name: "Zombie Escape" }, { id: "br", name: "Battle Royale" }], current_mode: st.mode, rotation: { ...a.rotation, modes: {} } };
        }
        if (p === "/api/maps") return SERVER_MAPS.map(mapRow);
        if (p === "/api/modes/ze/maps") return ZE;
        if (p === "/api/modes/br/maps") return [];
        if (p === "/api/cmd" && post && body?.cmd === "gm_mode") {
          st.mode = String((body.args as string[])?.[0] ?? "ze");
          return { ok: true, output: [] };
        }
      }
      // your game's maps: Battle Royale's br_ ones are there
      if (!srv && p === "/api/maps") return [...SERVER_MAPS, "br_valley", "br_dunes", "cs_italy"].map(mapRow);
      if (p === "/api/mapcopy/missing") {
        const asked = (url.searchParams.get("maps") ?? "").split(",").filter(Boolean);
        return { missing: MISSING.filter((m) => asked.includes(m.name)), game: "cstrike", local: true };
      }
      if (p === "/api/mapcopy" && post) return { ok: true, job: "j2" };
      if (p === "/api/setup/job") return { state: "idle", steps: [], progress: 0 };
      return undefined;
    },
  });
  await openServer(page, "Dust2 only");
  return { ...r, st };
}

test("switching to Zombie Escape: the maps it lacks, the ones copied as it switches, then under the modes with Copy them", async ({ page }) => {
  const { errors, posts } = await app(page);
  await openTab(page, "modes");
  await page.locator("button.mode", { hasText: "Zombie Escape" }).first().click();
  const before = page.locator(".switch-mode").getByTestId("mode-maps-before");
  await expect(before).toContainText("3 of Zombie Escape's maps aren't on this server.");
  await expect(before).toContainText("Your game has ze_jurassicpark4. They're copied to the server as it switches.");
  await expect(before).toContainText("ze_mario_tower_lg, ze_dustwood_lb");
  await shot(page, "hostux-switch-ze");
  await page.locator(".switch-mode .btn.primary").first().click();
  const after = page.getByTestId("mode-maps-after");
  await expect(after).toContainText("Zombie Escape is playing, and 3 of its maps aren't on this server.", { timeout: 10_000 });
  await shot(page, "hostux-modes-ze-after");
  await after.getByRole("button", { name: "Copy them" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/mapcopy")?.[1]).toEqual({ maps: ["ze_jurassicpark4"], servers: ["s1"] });
  expect(errors).toEqual([]);
});

test("Battle Royale has no map list: your game's br_ maps the server lacks, copied from the Modes page", async ({ page }) => {
  const { errors } = await app(page);
  await openTab(page, "modes");
  await page.locator("button.mode", { hasText: "Battle Royale" }).first().click();
  const before = page.locator(".switch-mode").getByTestId("mode-maps-before");
  await expect(before).toContainText("2 of Battle Royale's maps aren't on this server.");
  await expect(before).toContainText("Your game has br_valley. Copy them from the Modes page once it's switched.");
  await expect(before).not.toContainText("cs_italy");
  expect(errors).toEqual([]);
});

test("Rotation & extras opens on Zombie Escape while it plays, with the maps the server lacks; Classic opens on the main rotation", async ({ page }) => {
  const { errors } = await app(page, "ze");
  await openTab(page, "extras");
  const pick = page.getByRole("combobox", { name: /Which rotation/ });
  await expect(pick).toHaveValue("ze", { timeout: 20_000 });
  await expect(page.getByTestId("rot-not-here")).toHaveText("3 maps in this rotation aren't on this server.");
  await shot(page, "hostux-rotation-ze");
  expect(errors).toEqual([]);
});

test("Classic playing with every map there: no missing-maps note, and the main rotation", async ({ page }) => {
  const { errors } = await app(page, "classic");
  await openTab(page, "modes");
  await expect(page.locator("button.mode").first()).toBeVisible();
  await expect(page.getByTestId("mode-maps-after")).toHaveCount(0);
  await openTab(page, "extras");
  await expect(page.getByRole("combobox", { name: /Which rotation/ })).toHaveValue("", { timeout: 20_000 });
  expect(errors).toEqual([]);
});
