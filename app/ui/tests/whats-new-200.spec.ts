// 2.0.0's What's new after an update: the app's version (package.json, the same as tauri.conf.json)
// has its "## 2.0.0" section in CHANGELOG.md, so someone coming from 1.1.0, or from one of the
// 1.2.0-labeled test builds, sees it once; Got it puts it away for good. (bots.config.ts: Vite only)
//   npx playwright test -c tests/bots.config.ts whats-new-200
import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { open } from "./app-fakes";
import { withoutComments } from "../src/views/notesText";

const VERSION: string = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")).version;
const app = { version: VERSION, update: null, game: { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed: ["core", "foundation"] }, bots: 9, lastmap: "de_dust2" };

test("the app is 2.0.1 and CHANGELOG.md has its section", () => {
  expect(VERSION).toBe("2.0.1");
  const conf = JSON.parse(readFileSync(new URL("../../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  expect(conf.version).toBe(VERSION);
  const changelog = readFileSync(new URL("../../../CHANGELOG.md", import.meta.url), "utf8");
  expect(changelog.split(/\r?\n/).some((l) => l.trim() === `## ${VERSION}`)).toBe(true);
});

test("HTML comments in the notes are never shown", () => {
  const notes = "### Bots\n- One <!-- 66: TBD -->\n<!-- bb TBD -->\n- Two\n<!--\nmore lines\n-->\n- Three";
  expect(withoutComments(notes)).toBe("### Bots\n- One\n- Two\n- Three");
  expect(withoutComments("- a <!-- x --> b")).toBe("- a  b");
  expect(withoutComments("- no comment")).toBe("- no comment");
  expect(withoutComments("- open <!-- never closed")).toBe("- open <!-- never closed");
});

for (const from of ["2.0.0", "1.1.0", "1.2.0"]) {
  test(`an update from ${from} shows What's new in ${VERSION} once`, async ({ page }) => {
    // (open() remembers 1.2.0 as the last version seen; the 1.1.0 case swaps that write)
    if (from !== "1.2.0") {
      await page.addInitScript((was) => {
        const set = Storage.prototype.setItem;
        Storage.prototype.setItem = function (k: string, v: string) {
          return set.call(this, k, k === "ls-seen-version" && v === "1.2.0" ? was : v);
        };
      }, from);
    }
    const { errors } = await open(page, { handle: (path) => (path === "/api/app" ? app : undefined) });
    const box = page.locator(".whats-new");
    await expect(box.getByRole("heading", { name: `What's new in ${VERSION}` })).toBeVisible();
    await expect(box.locator(".release-notes li").first()).toBeVisible();
    expect(await box.locator(".release-notes").innerText()).not.toContain("<!--");
    await box.getByRole("button", { name: "Got it" }).click();
    await expect(box).toHaveCount(0);
    expect(await page.evaluate(() => localStorage.getItem("ls-seen-version"))).toBe(VERSION);
    expect(errors).toEqual([]);
  });
}
