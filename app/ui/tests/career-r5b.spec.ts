// Review 2.0 round 5, the owner's calls (K-15, K-27): a Hardcore week is broke when the bills go
// unpaid, and the career file carries everything (recordings, scrapbook pictures, the clan site),
// its size said before it's saved. Fixtures from the Rust side (tests/fixtures/career).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot, guideOff } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const MB = 1 << 20;
const SIZE = { ok: true, total: 245 * MB, career: 2 * MB, recordings: 230 * MB, pictures: 9 * MB, site: 4 * MB, files: { recordings: 23, pictures: 14, site: 2 }, max: 24 << 30, fits: true };

async function visit(page: Page, v: V, tab: string, more: (path: string, post: boolean, body: unknown) => unknown = () => undefined) {
  const posts: [string, unknown][] = [];
  await page.addInitScript(
    ([tab, id]) => {
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
    },
    [tab, v.career.id] as const,
  );
  await guideOff(page, [v.career.id]);
  const r = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      const x = more(path, post, body);
      if (x !== undefined) return x;
      if (path === "/api/career") {
        const l = fixture("list");
        l.careers = [{ ...l.careers[0], id: v.career.id, name: v.career.clan.name, consequences: v.consequences?.level ?? "standard" }, ...l.careers.slice(1)];
        return l;
      }
      if (path === "/api/career/hall") return fixture("hall");
      return structuredClone(v);
    },
  });
  return { ...r, posts };
}

async function more(page: Page, clan: string) {
  await page.locator(".career-menu-all").click();
  await page.locator(".rooms-hero").getByRole("button", { name: `More for ${clan}` }).click();
}

test("K-27: Export says the career file's size first, then saves it with everything", async ({ page }) => {
  const v = fixture("fresh");
  const { errors, posts } = await visit(page, v, "week", (path) => {
    if (path.endsWith("/export/size")) return SIZE;
    if (path.endsWith("/export/save")) return { ok: true, file: "BH-spring2004.lscareer", size: 201 * MB };
    return undefined;
  });
  await more(page, v.career.clan.name);
  await page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Goes with it: the career and its past seasons, people's photos, its recordings, the Scoreboards pictures and your clan site's banner and music.");
  await expect(ask).toContainText("about 245 MB: 23 recordings (230 MB), pictures 9 MB, the site 4 MB");
  await shot(page, "career-r5b-export-ask");
  await ask.getByRole("button", { name: "Save the career" }).click();
  await expect(page.getByText("Saved the career as BH-spring2004.lscareer (201 MB), with its recordings")).toBeVisible();
  expect(posts.map((p) => p[0])).toEqual([`/api/career/${v.career.id}/export/save`]);
  await expect(page.getByText("stay on this computer")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-27: a career too big for one file says so before anything is made", async ({ page }) => {
  const v = fixture("fresh");
  const { posts } = await visit(page, v, "week", (path) => (path.endsWith("/export/size") ? { ...SIZE, total: 25 << 30, fits: false } : undefined));
  await more(page, v.career.clan.name);
  await page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" }).click();
  await expect(page.getByText("more than one career file holds (24 GB)")).toBeVisible();
  expect(posts).toEqual([]);
});

test("K-27: on a phone the career file downloads in parts, joined into one file", async ({ page }) => {
  const v = fixture("fresh");
  const a = Buffer.alloc(16 * MB, 1);
  const b = Buffer.from("the rest");
  const { errors } = await visit(page, v, "week", (path) => {
    if (path.endsWith("/export/size")) return SIZE;
    if (path.endsWith("/export/make")) return { ok: true, name: "BH-spring2004.lscareer", size: a.length + b.length };
    if (path.endsWith("/export/part/0")) return { __raw: a, headers: { "X-Total-Size": String(a.length + b.length) } };
    if (path.endsWith("/export/part/1")) return { __raw: b, headers: { "X-Total-Size": String(a.length + b.length) } };
    return undefined;
  });
  const url = new URL(page.url());
  await page.goto(`${url.protocol}//phone.localhost:${url.port}/`);
  await more(page, v.career.clan.name);
  await page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" }).click();
  const download = page.waitForEvent("download");
  await page.getByRole("alertdialog").getByRole("button", { name: "Save the career" }).click();
  const got = await download;
  expect(got.suggestedFilename()).toBe("BH-spring2004.lscareer");
  expect(readFileSync((await got.path())!).length).toBe(a.length + b.length);
  expect(errors).toEqual([]);
});

test("K-27: Import sends the career file's bytes as they are, never read as text", async ({ page }) => {
  const v = fixture("fresh");
  const bytes = Buffer.concat([Buffer.from("PK\u0003\u0004"), Buffer.alloc(64, 0xff)]);
  // what the page hands fetch: the file itself (a Blob), its bytes kept here. (WebKit sends a File
  // body whole, checked at a real server, but Playwright's WebKit can't show a Blob body:
  // postDataBuffer() is null there, so the bytes are read in the page)
  await page.addInitScript(() => {
    const f = window.fetch.bind(window);
    window.fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
      if (String(input).endsWith("/api/career/import-file")) {
        const body = init?.body;
        const w = window as unknown as { __k27: { blob: boolean; bytes: number[] } };
        w.__k27 = { blob: body instanceof Blob, bytes: body instanceof Blob ? [...new Uint8Array(await body.arrayBuffer())] : [] };
      }
      return f(input, init);
    };
  });
  await visit(page, v, "week", (path) => (path === "/api/career/import-file" ? structuredClone(v) : undefined));
  await page.locator(".career-menu-all").click();
  const sent = page.waitForRequest((r) => r.url().endsWith("/api/career/import-file"));
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Import a career file" }).click();
  await (await chooser).setFiles({ name: "BH.lscareer", mimeType: "application/zip", buffer: bytes });
  const r = await sent;
  expect(r.headers()["content-type"]).toBe("application/octet-stream");
  const handed = await page.evaluate(() => (window as unknown as { __k27: { blob: boolean; bytes: number[] } }).__k27);
  expect(handed.blob).toBe(true);
  expect(Buffer.from(handed.bytes).equals(bytes)).toBe(true);
  // (where the browser shows the body, Chromium: the same bytes on the request)
  const posted = r.postDataBuffer();
  if (posted) expect(posted.equals(bytes)).toBe(true);
});

test("K-27: the Hardcore transfer asks with the file's size, and everything goes with it", async ({ page }) => {
  const v = fixture("hardcore-warn");
  const { posts } = await visit(page, v, "week", (path) => (path.endsWith("/export/size") ? SIZE : undefined));
  await more(page, v.career.clan.name);
  await page.getByRole("menuitem", { name: "Move to another computer…" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Goes with it: the career and its past seasons, people's photos, its recordings, the Scoreboards pictures and your clan site's banner and music.");
  await expect(ask).toContainText("about 245 MB");
  await expect(ask).not.toContainText("don't go with it");
  expect(posts).toEqual([]);
});

test("K-15: the Fund says what going broke is: bills it can't pay, a whole season of them on Hardcore", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "fund");
  await expect(page.locator(".career-fund-panel")).toContainText("When the fund can't pay the server or Vent you keep, that week goes without them.");
  await expect(page.locator(".career-fund-panel")).not.toContainText("If it hits $0");
  expect(errors).toEqual([]);
});
