// Career settings' Men to women (people.rs set_women_share): changeable any time, for the players made from
// then on only; the help text under the slider says so, and the value goes to /league {women}. Every request is
// faked (app-fakes.ts). LS_SHOTS=<folder>: pictures at the project's width and at 440.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `women-${name}`);

test("Career settings: Men to women changes new players only, and says so", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const posts: [string, unknown][] = [];
  const v = fixture("fresh");
  v.career.women = 10;
  await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path.endsWith("/league") && post) {
        v.career.women = (body as { women: number }).women;
        return v;
      }
      return v;
    },
  });
  await careerTab(page, "Career settings");
  const slider = page.getByRole("slider", { name: "Men to women" });
  await expect(slider).toBeVisible();
  await expect(page.getByText("Changes only the players made from now on: candidates, other clans and anyone new. Your current teammates and everyone you've already met keep who they are.")).toBeVisible();
  await expect(page.getByText("10% women, 90% men")).toBeVisible();
  await slider.focus();
  await slider.press("End");
  await expect.poll(() => posts.filter(([p]) => p.endsWith("/league")).length).toBe(1);
  expect(posts.find(([p]) => p.endsWith("/league"))![1]).toEqual({ women: 100 });
  await expect(page.getByText("100% women, 0% men")).toBeVisible();
  await slider.scrollIntoViewIfNeeded();
  await shot(page, "settings");
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 440, height: 900 });
  await slider.scrollIntoViewIfNeeded();
  await shot(page, "settings");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await page.setViewportSize(w);
});
