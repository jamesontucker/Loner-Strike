// "Send my weapons to…" names the modes it changes on each server, before and after.
import { expect, test } from "@playwright/test";
import { classStatus, fakeStudios, weapon, weaponStatus } from "./studio-fakes";

test("sending says which modes change, and taking one off asks", async ({ page }) => {
  await fakeStudios(page, { weapons: weaponStatus({ weapons: [weapon("rifle")] }), classes: classStatus() });
  const sent: Record<string, unknown>[] = [];
  await page.route("**/api/tools/weapons/servers", (r) => r.fulfill({ json: { servers: [{ id: "a", name: "Home", remote: false, game: "cstrike", sameGame: true, weapons: [{ name: "rifle", state: "changed" }], modes: [{ id: "classic", name: "Classic", on: ["rifle"], has: [] }, { id: "gg", name: "GunGame", on: [], has: ["rifle"] }] }] } }));
  await page.route("**/api/tools/weapons/send", (r) => {
    sent.push(r.request().postDataJSON());
    return r.fulfill({ json: { ok: true, message: "Sent to 1 server.", results: [{ id: "a", name: "Home", ok: true, sent: ["rifle"], modes: ["Classic"], modesOff: [] }] } });
  });
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("button", { name: "Send to servers…" }).click();
  const sheet = page.getByRole("dialog", { name: "Send my weapons to…" });
  await sheet.getByLabel("Home").first().check();
  await sheet.getByLabel("rifle").check();
  await expect(sheet.getByText("Home: Classic.")).toBeVisible();
  await sheet.getByRole("button", { name: "Send", exact: true }).click();
  await expect(sheet.getByText("added to Classic")).toBeVisible();
  expect(sent[0]).toMatchObject({ weapons: ["rifle"], modes: true });
  // an update alone changes no mode
  await sheet.getByRole("button", { name: "Update" }).click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ modes: false });
  await sheet.getByRole("button", { name: "Remove" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Also takes it out of GunGame.");
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => sent.length).toBe(3);
  expect(sent[2]).toMatchObject({ remove: ["rifle"], modes: false });
});

test("sending classes says which modes change, and taking one off asks", async ({ page }) => {
  await fakeStudios(page, { weapons: weaponStatus(), classes: classStatus() });
  const sent: Record<string, unknown>[] = [];
  await page.route("**/api/tools/classes/servers", (r) => r.fulfill({ json: { servers: [{ id: "a", name: "Home", remote: false, game: "cstrike", sameGame: true, classes: [{ name: "scout", state: "changed" }], modes: [{ id: "classic", name: "Classic", on: ["scout"], has: [] }, { id: "gg", name: "GunGame", on: [], has: ["scout"] }] }] } }));
  await page.route("**/api/tools/classes/send", (r) => {
    sent.push(r.request().postDataJSON());
    return r.fulfill({ json: { ok: true, message: "Sent to 1 server.", results: [{ id: "a", name: "Home", ok: true, sent: ["scout"], modes: ["Classic"], modesOff: [] }] } });
  });
  await page.goto("/tools-dev.html?open=classes");
  await page.getByRole("button", { name: "Options" }).click();
  await page.getByRole("menuitem", { name: "Send to servers…" }).click();
  const sheet = page.getByRole("dialog", { name: "Send my classes to…" });
  await sheet.getByLabel("Home").first().check();
  await sheet.getByRole("checkbox", { name: "scout" }).check();
  await expect(sheet.getByText("Home: Classic.")).toBeVisible();
  await sheet.getByRole("button", { name: "Send", exact: true }).click();
  await expect(sheet.getByText("added to Classic")).toBeVisible();
  expect(sent[0]).toMatchObject({ classes: ["scout"], modes: true });
  // an update alone changes no mode
  await sheet.getByRole("button", { name: "Update" }).click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent[1]).toMatchObject({ modes: false });
  await sheet.getByRole("button", { name: "Remove" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Also takes it out of GunGame.");
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => sent.length).toBe(3);
  expect(sent[2]).toMatchObject({ remove: ["scout"], modes: false });
});
