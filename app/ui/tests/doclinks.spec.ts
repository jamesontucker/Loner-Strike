// The docs links 2.0 added where a page had none (doclinks-120): each page's "Docs" button goes to
// its own section of lonerstrike.com/docs (scripts/site-docs-links.py on the site checks the ids
// exist). Every request is faked. LS_SHOTS=<folder>: a picture of each page at the project's width.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { botsTab, features, open, settingsPart, shot } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
// (the Docs button, or Settings › Help's own "Docs" button)
const docs = (page: Page, id: string) => page.locator(`main a[href="https://lonerstrike.com/docs#${id}"]`).first();

test("Settings: Overlay, Downloads, Setup, Backup, Storage, Privacy, Help and Career's notifications", async ({ page }) => {
  await open(page, {
    section: "settings",
    answers: {
      "/api/features": features(),
      "/api/backup/auto": { on: true, dir: "C:\\Loner-Strike\\Backups", servers: [] },
      "/api/safety/changed": { files: [], usage: { bytes: 0, files: 0, versions: 0, cap: 500e6 } },
    },
  });
  for (const [part, id] of [["overlay", "overlay"], ["downloads", "specs"], ["setup", "what-setup-installs"], ["backup", "backups"], ["storage", "where-files"], ["privacy", "bots-remember"], ["help", "something-wrong"], ["notifications", "career-notifications"]]) {
    await settingsPart(page, part);
    await expect(docs(page, id), `Settings › ${part}`).toBeVisible();
    if (part === "overlay" || part === "downloads") await shot(page, `doclinks-settings-${part}`);
  }
});

test("Play: Practice and Match reviews", async ({ page }) => {
  await open(page, { section: "practice", answers: { "/api/practice": { kinds: [], drills: [], maps: [], last: null, running: false, career: { host: null, joined: [], per_week: 2, min_active_minutes: 10 } } } });
  await expect(docs(page, "practice")).toBeVisible();
  await shot(page, "doclinks-practice");
  await open(page, { section: "reviews", answers: { "/api/coach": { on: false, keep: 15, cap_mb: 300, modes: ["classic"], recording: false, disk_mb: 0, reviews: [] } } });
  await expect(docs(page, "coach")).toBeVisible();
  await shot(page, "doclinks-reviews");
});

test("Bots: Memory has its own section", async ({ page }) => {
  await open(page);
  await expect(docs(page, "bot-settings")).toBeVisible();
  await botsTab(page, "Memory").click();
  await expect(docs(page, "bot-memory")).toBeVisible();
});

test("Career: the first page and the list", async ({ page }) => {
  // (as career-rooms.spec.ts answers: the list, the hall, the world, and any one career is "fresh")
  const careers = (list: unknown) => (path: string) =>
    !path.startsWith("/api/career") ? undefined : path === "/api/career" ? list : path === "/api/career/hall" ? fixture("hall") : path === "/api/career/world" ? fixture("world") : fixture("fresh");
  await open(page, { section: "career", handle: careers({ careers: [] }) });
  // (a first-timer gets How to play, the full Career guide, beside Start)
  await expect(docs(page, "career-guide")).toBeVisible();
  await shot(page, "doclinks-career-first");
  await open(page, { section: "career", handle: careers(fixture("rooms-list")) });
  await expect(docs(page, "career-guide")).toBeVisible();
  await expect(docs(page, "career")).toBeVisible();
  await shot(page, "doclinks-career-list");
});
