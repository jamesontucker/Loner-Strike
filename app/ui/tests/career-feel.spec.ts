// Career game feel (mockups v7: 13 settings, 12 after the match, 1 scrapbook, 2 the match report,
// 5 and 8 in the overlay and on the phone). The views are real: fixtures/career/feel-*.json come
// from career/feel/tests.rs `career_feel_fixtures`, with the scrapbook card and the report page the
// app drew. LS_SHOTS=<folder>: a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerMenuItem } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const file = (name: string) => readFileSync(join(here, "fixtures", "career", name));
const fixture = (name: string) => JSON.parse(file(`${name}.json`).toString("utf8"));
const shot = (page: Page, name: string) => picture(page, `career-feel-${name}`);

/* eslint-disable @typescript-eslint/no-explicit-any */
function feelCareer(name: string) {
  const v = fixture(name);
  const posts: [string, any][] = [];
  return {
    view: v,
    posts,
    handle: (path: string, post: boolean, body: any) => {
      if (!path.startsWith("/api/career") && path !== "/api/tools/recordings") return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/tools/recordings") return { recordings: [{ id: "r1", file: "career-fixture.csv" }] };
      // (as the app: the career with a night on now says so, career/mod.rs summary; the overlay reads only that one)
      if (path === "/api/career") {
        const on = (v.career.nights as { state: string; how?: string }[]).some((n) => n.state === "playing" || (n.state === "simulating" && n.how === "coop"));
        return { careers: [{ ...fixture("list").careers[0], id: v.career.id, tonight: on }] };
      }
      if (path.includes("/scrapbook/") || path.endsWith("/report")) return undefined;
      if (post && path.endsWith("/feel")) {
        const f = v.feel;
        for (const [k, val] of Object.entries(body.set ?? {})) {
          const row = f.rows.find((r: any) => r.id === k);
          const preset = row.presets[["focused", "standard", "full"].indexOf(f.preset)];
          row.value = val ?? preset;
          row.own = val !== null && val !== preset;
        }
        if ("mute" in body) f.mute = body.mute;
        if ("quakeLeague" in body) f.quakeLeague = body.quakeLeague;
        f.custom = f.rows.some((r: any) => r.own) || f.quakeLeague;
        return { ...structuredClone(v), did: {} };
      }
      return structuredClone(v);
    },
  };
}

async function openOn(page: Page, c: ReturnType<typeof feelCareer>, tab: string, arg = "") {
  await page.addInitScript(
    ([tab, arg, id]) => {
      // (init scripts run in every frame: the report's sandboxed frame has no storage)
      try {
        localStorage.setItem("ls.career.inside", "1");
        localStorage.setItem("ls.career", id);
        localStorage.setItem("ls.career.tab", tab);
        localStorage.setItem("ls.career.more.arg", arg);
      } catch {
        /* the report frame */
      }
    },
    [tab, arg, c.view.career.id],
  );
  const r = await open(page, { section: "career", handle: c.handle });
  // (the pictures and the report page: what the app drew, after the app's own routes)
  await page.route((u) => u.pathname.includes("/scrapbook/"), (rt) => rt.fulfill({ status: 200, contentType: "image/png", body: file("feel-scrap.png") }));
  await page.route((u) => u.pathname.endsWith("/report"), (rt) => rt.fulfill({ status: 200, contentType: "text/html", body: file("feel-report.html") }));
  // (the first start's asks answered before the reload: WebKit reports one answered while the page
  // reloads as a page error, "... due to access control checks", for every one of them)
  await page.waitForLoadState("networkidle");
  await page.reload();
  return r;
}

test("settings: the Living world preset sets every row, a switch makes it Custom, Quake has its own two", async ({ page }) => {
  const c = feelCareer("feel-settings");
  const { errors } = await openOn(page, c, "m-world");
  const box = page.locator("[data-feel-settings]");
  // (careerux: the table is the preset's detail, behind Customize)
  await expect(box).toBeHidden();
  await page.getByText("Customize match extras").click();
  await expect(box).toBeVisible();
  await expect(box.locator("tbody tr")).toHaveCount(14);
  await expect(box.locator("thead th.cur")).toHaveText("Lively");
  await expect(box.locator("[data-feel-custom]")).toHaveText("Custom");
  await expect(box.locator('[data-feel-row="matchinfo"] .feel-pill')).toHaveText("On");
  await expect(box.locator('[data-feel-row="salty"] .feel-pill')).toHaveText("On");
  await expect(box.locator('[data-feel-row="contracts"] .feel-pill')).toHaveText("Light");
  await expect(box.locator("[data-feel-announcer]")).toContainText("Classic");
  await shot(page, "settings");
  // the screenshot ritual back to the preset's value: no switch of its own sent
  await box.locator('[data-feel-row="ritual"] .feel-pill').click();
  await page.getByRole("menuitemcheckbox", { name: /On \(preset\)/ }).or(page.getByRole("menuitem", { name: /On \(preset\)/ })).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/feel"))?.[1]).toEqual({ set: { ritual: null } });
  await expect(box.locator('[data-feel-row="ritual"] .feel-pill')).toHaveText("On");
  // Quake sounds in league matches, and mute
  await box.locator("[data-feel-quake-league] [role=switch]").click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/feel")).map(([, b]) => b)).toContainEqual({ quakeLeague: true });
  await box.locator("[data-feel-mute] [role=switch]").click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/feel")).map(([, b]) => b)).toContainEqual({ mute: true });
  expect(errors).toEqual([]);
});

test("settings on a phone: the table fits", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const c = feelCareer("feel-settings");
  await openOn(page, c, "m-world");
  await page.getByText("Customize match extras").click();
  await expect(page.locator("[data-feel-settings]")).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await shot(page, "settings-phone");
});

test("after the match: highlights into a Replay playlist, the report, goals, the look, the scrapbook, the Hall of Fame", async ({ page }) => {
  const c = feelCareer("feel-after");
  const { errors } = await openOn(page, c, "result");
  const after = page.locator("[data-feel-after]");
  await expect(after).toBeVisible();
  await expect(after.locator(".feel-hl button")).toHaveCount(4);
  await expect(after.locator(".feel-hl")).toContainText("R24");
  await expect(after.locator("[data-feel-goals] li")).toHaveCount(2);
  await expect(after.locator("[data-feel-goals] li.done")).toContainText("Done: B held 3 times");
  await expect(after.locator("[data-feel-goals]")).toContainText("Missed: kill 2 flashed enemies (1 of 2)");
  await expect(after.locator("[data-feel-looks]")).toContainText("Clutch decal");
  await expect(after.locator("[data-feel-hof]")).toBeVisible();
  await expect(after.locator(".feel-scrap-mini")).toBeVisible();
  await after.locator("[data-feel-report]").click();
  await expect(after.locator("iframe.feel-report")).toBeVisible();
  await expect(page.frameLocator("iframe.feel-report").locator("body")).toContainText("16 : 14");
  await shot(page, "after");
  // the Hall of Fame asks first, then posts the round
  await after.locator("[data-feel-hof] button").first().click();
  await page.getByRole("button", { name: "Add it" }).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/feel"))?.[1]).toEqual({ do: "hof", night: "w1", round: 24 });
  // every highlight as Replay's playlist
  const asked = page.waitForRequest((r) => r.url().endsWith("/api/tools/recordings"));
  await after.getByRole("button", { name: /Watch all 4 in Replay/ }).click();
  await asked;
  // (the harness's init scripts leave the report's sandboxed frame alone, so no errors at all)
  expect(errors).toEqual([]);
});

test("the scrapbook: the final scoreboard card", async ({ page }) => {
  const c = feelCareer("feel-after");
  const { errors } = await openOn(page, c, "m-scrapbook", "w1");
  const book = page.locator("[data-feel-scrapbook]");
  await expect(book.locator(".feel-polaroid img")).toBeVisible();
  await expect(book.locator(".feel-polaroid figcaption")).toContainText("16 - 14");
  await expect(careerMenuItem(page, "Clan")).toHaveAttribute("data-open", "true");
  await shot(page, "scrapbook");
  expect(errors).toEqual([]);
});

// R-010: Next season kept last season's scrapbook (calendar.rs): this season's week 1 (uid w1_c2)
// and last season's week 1 (uid w1) are two nights, each with its own picture
test("the scrapbook keeps past seasons' nights", async ({ page }) => {
  const c = feelCareer("feel-after");
  const book0 = c.view.feel.scrapbook;
  book0[0] = { ...book0[0], night: "w1_c2", id: "w1", pictures: ["w1_c2.png"] };
  book0.push({ night: "w1", id: "w1", kind: "match", vs: "", vsName: "Rampage Gaming", score: [16, 9], map: "de_inferno", pictures: ["w1.png"], lines: [], past: true, season: "spring", year: 2003 });
  // (After the match opens this season's night by its uid)
  const { errors } = await openOn(page, c, "m-scrapbook", "w1_c2");
  const book = page.locator("[data-feel-scrapbook]");
  await expect(book.locator(".feel-polaroid figcaption")).toContainText("16 - 14");
  await expect(book.locator("[data-scrap-past]")).toHaveCount(0);
  await book.getByRole("button", { name: /16 - 9 Rampage Gaming/ }).click();
  await expect(book.locator(".feel-polaroid figcaption")).toContainText("16 - 9 Rampage Gaming");
  await expect(book.locator("[data-scrap-past]")).toHaveText("From Spring 2003");
  await expect(book.locator(".feel-polaroid img")).toHaveAttribute("src", /\/scrapbook\/w1\.png$/);
  await book.getByRole("button", { name: "Delete" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect.poll(() => c.posts.find(([p, b]) => p.endsWith("/feel") && b.do === "scrapDelete")?.[1].night).toBe("w1");
  expect(errors).toEqual([]);
});

test("the overlay window over a Career night: HLTV viewers and the coach's goals with his reason", async ({ page }) => {
  const c = feelCareer("feel-live");
  await page.setViewportSize({ width: 440, height: 760 });
  await open(page, { section: "career", live: true, state: { lsc: 1 }, handle: c.handle, query: "overlay=1" });
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.locator("[data-ov-hltv]")).toContainText("912");
  await expect(panel.locator("[data-ov-goals] li").first()).toContainText("Coach:");
  await expect(panel.locator("[data-ov-goals] li small").first()).not.toBeEmpty();
  await shot(page, "overlay");
});

test("the overlay preview's phone shows the viewers and a goal", async ({ page }) => {
  const c = feelCareer("feel-after");
  // (careerux: no Overlay page in Career; the Match night page opens the preview)
  await openOn(page, c, "night");
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await pg.getByRole("button", { name: /A Career match/ }).click();
  await pg.getByRole("button", { name: /Phone/ }).first().click();
  const phone = pg.locator(".ovphone-in .phn");
  await expect(phone.locator("[data-ov-hltv]")).toContainText("912");
  await expect(phone.locator("[data-ov-goals]")).toContainText("hold B 3 times");
  await shot(page, "phone");
});
