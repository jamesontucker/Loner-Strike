// The Career stability review's UI findings (loner-strike-bench/stab/STAB-career.md): IA-1 (Needs
// you's fund check), STAB-C4 (an earlier season whose file won't read), STAB-C5 (the earlier-seasons
// cache across careers). Every request is faked; fixtures from the Rust side (tests/fixtures/career).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { guideOff, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

/** a career on one of its pages, every request faked (`more` answers first) */
async function visit(page: Page, v: V, tab: string, more: (path: string, post: boolean) => unknown = () => undefined) {
  await page.addInitScript(
    ([tab, id]) => {
      if (sessionStorage.getItem("stab.once")) return;
      sessionStorage.setItem("stab.once", "1");
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
    },
    [tab, v.career.id] as const,
  );
  await guideOff(page, [v.career.id]);
  const r = await open(page, {
    section: "career",
    handle: (path: string, post: boolean) => {
      if (!path.startsWith("/api/career")) return undefined;
      const x = more(path, post);
      if (x !== undefined) return x;
      if (path === "/api/career") {
        const l = fixture("list");
        l.careers = [{ ...l.careers[0], id: v.career.id, name: v.career.clan.name }, ...l.careers.slice(1)];
        return l;
      }
      if (path === "/api/career/hall") return fixture("hall");
      if (path.includes("/coach-map/")) return { ok: false, error: "no map" };
      return structuredClone(v);
    },
  });
  await page.locator(".career").first().waitFor();
  return r;
}

/** a career whose last match week brought in $8 and paid the $10 server and Vent, then `extra`
 *  (an entry of its own: gear, a cup prize) after it; the fund `fund` now */
function withLedger(fund: number, extra: V) {
  const v = fixture("fresh");
  v.career.fund = fund;
  const w = { week: 3, season: "spring", year: 2004, night: "w3" };
  v.money.ledger = [
    { ...w, fund: fund + 5, lines: [{ key: "chipIn", amount: 8, count: 4 }, { key: "server", amount: -8 }, { key: "vent", amount: -2 }] },
    { ...w, night: "", fund, lines: [extra] },
  ];
  return v;
}

test("IA-1: gear bought after the week's money isn't the week: no false \"can't pay\"", async ({ page }) => {
  // ($5 left after $40 of gear; next week's $8 of chip-ins pays the $10 of bills)
  const errors = (await visit(page, withLedger(5, { key: "gear", amount: -40, item: "headset" }), "week")).errors;
  const needs = page.locator(".hm-needs");
  await expect(needs).toBeVisible();
  await expect(needs.locator("[data-need=fund]")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("IA-1: a cup prize after the week's money doesn't hide a real shortfall", async ({ page }) => {
  // ($1 in the fund; the week brings $8 and the bills are $10: it can't pay. The $30 prize is in the $1 already)
  await visit(page, withLedger(1, { key: "cupPrize", amount: 30 }), "week");
  await expect(page.locator(".hm-needs [data-need=fund]")).toHaveCount(1);
  await expect(page.locator(".hm-needs [data-need=fund]")).toHaveClass(/urgent/);
});
