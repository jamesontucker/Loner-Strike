// Shared fakes for the Career additions' specs (views/career/more/, mockups v6). The views are real:
// fixtures/career/more-*.json come from career/more.rs `career_more_fixtures` (a Full world half a
// season in, a fresh Standard career, a Focused world, a Custom world). A spec can change its copy
// (`edit`) for states a short season doesn't reach (a claim, a cup bracket, an offer).
import type { Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
export const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

/* eslint-disable @typescript-eslint/no-explicit-any */
export type MoreFake = ReturnType<typeof moreCareer>;

/** Career's answers for one open career from a more-* fixture. POST /more applies the simple settings
 *  (world, events, site, siteMute, rest) and answers with the view; `answer` overrides a "do". */
export function moreCareer(name = "more-full", edit?: (v: any) => void, answer: Record<string, (v: any, body: any) => unknown> = {}) {
  const v = fixture(name);
  edit?.(v);
  const posts: [string, any][] = [];
  return {
    view: v,
    posts,
    morePosts: () => posts.filter(([p]) => p.endsWith("/more")).map(([, b]) => b),
    handle: (path: string, post: boolean, body: any) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return { careers: [{ ...fixture("list").careers[0], id: v.career.id }] };
      if (path.includes("/site-file/")) return undefined;
      if (post && path.endsWith("/more")) {
        const own = answer[body.do];
        if (own) return own(v, body);
        const m = v.more;
        if (body.do === "world") {
          m.world.preset = body.preset;
          const f = body.features ?? {};
          const on: Record<string, string[]> = { focused: ["site"], standard: ["site", "news", "hltv", "cups", "burnout"], full: m.world.features.map((x: any) => x.id) };
          m.world.features = m.world.features.map((x: any) => ({ id: x.id, on: x.id in f ? f[x.id] : on[body.preset].includes(x.id) }));
        } else if (body.do === "events") {
          m.events.freq = body.freq;
          m.events.off = body.off ?? [];
        } else if (body.do === "site") {
          m.site.custom = { ...(m.site.custom ?? {}), ...body.custom, music: { ...(m.site.custom?.music ?? {}), ...(body.custom?.music ?? {}) } };
        } else if (body.do === "siteMute") {
          m.site.music.muted = !!body.on;
        } else if (body.do === "rest") {
          const n = v.career.nights.find((x: any) => x.kind === "rest" && x.state !== "done");
          if (n) (n.state = "done"), (n.how = "rested");
          return { ...structuredClone(v), did: { rested: n?.id } };
        }
        return { ...structuredClone(v), did: {} };
      }
      return structuredClone(v);
    },
  };
}

/** Opens the career on a tab or a more page ("m-site"), with the page's argument */
export async function openMore(page: Page, c: MoreFake, tab: string, arg = "") {
  await page.addInitScript(
    ([tab, arg, id]) => {
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
      localStorage.setItem("ls.career.more.arg", arg);
    },
    [tab, arg, c.view.career.id],
  );
  return open(page, { section: "career", handle: c.handle });
}

/** The pictures: `career-more-<name>-<width>.png` (LS_SHOTS) */
export const shot = (page: Page, name: string) => picture(page, `career-more-${name}`);
/** the phone (the mockups' *-phone PNGs are 390 wide) */
export async function phone(page: Page) {
  await page.setViewportSize({ width: 390, height: 844 });
}
export const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
