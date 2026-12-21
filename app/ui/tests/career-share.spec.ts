// Career's share buttons (FLAGS.share; share/cards.ts templates): each screen posts its card to
// /api/cards/render with the template's fields and nothing private, and the Trophy cabinet's
// "Make the skins" (FLAGS.skinStudio) sends the earned looks' sticker pictures. Every request is faked.
import { expect, test, type Page } from "@playwright/test";
import { moreCareer, openMore, type MoreFake } from "./more-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const PRIVATE = /^(ip|steamid|steam_id|email|password|token|webhook|account|port)$/i;
const W5 = (2004 - 2000) * 2 * 40 + 5;

/** the career fake, answering the share dialog too; `renders` are the cards it was sent */
function sharing(c: MoreFake) {
  const renders: any[] = [];
  const handle = c.handle;
  c.handle = (path: string, post: boolean, body: any) => {
    if (path === "/api/cards") return { templates: [], name: null, discord: false, share_sheet: false };
    if (path === "/api/cards/render") {
      renders.push(body);
      return { png: DOT, width: 1200, height: 675, hidden: 0, file: `loner-strike-${body.template}.png` };
    }
    return handle(path, post, body);
  };
  return renders;
}

/** every key at any depth (pictures aside) */
function keys(v: any, out: string[] = []): string[] {
  if (Array.isArray(v)) v.forEach((x) => keys(x, out));
  else if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) if (k !== "images") (out.push(k), keys(x, out));
  return out;
}

async function share(page: Page, renders: any[], scope = page.locator("body")) {
  await scope.getByRole("button", { name: "Share a card of this" }).first().click();
  await expect.poll(() => renders.length).toBeGreaterThan(0);
  const card = renders[renders.length - 1];
  expect(keys(card).filter((k) => PRIVATE.test(k))).toEqual([]);
  expect(JSON.stringify(card.data)).not.toMatch(/STEAM_|\d+\.\d+\.\d+\.\d+|discord\.com\/api\/webhooks/);
  return card;
}

test("trophy cabinet: the cabinet's card", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.looks.unlocks.push({ id: "cup1", kind: "trophy", who: "", args: { kind: "cup", name: "Go4Frags Cup" }, year: 2004, season: "spring", week: 4 });
  });
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "m-cabinet");
  const card = await share(page, renders, page.locator('[data-more="Cabinet"]'));
  expect(card.template).toBe("trophy_cabinet");
  expect(card.data.clan).toMatchObject({ name: c.view.career.clan.name, tag: "aSc" });
  expect(card.data.clan.colors).toHaveLength(3);
  expect(card.data.trophies).toEqual([{ name: "Go4Frags Cup", year: "2004", kind: "cup" }]);
  expect(errors).toEqual([]);
});

test("rivals: the rivalry card with the head-to-head", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    Object.assign(v.more.rivalry.rivals.find((x: any) => x.clan === "ns"), { heat: 84, active: true, label: "grudge", w: 1, l: 3 });
  });
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "m-rivals");
  const card = await share(page, renders, page.locator("[data-focus]"));
  expect(card.template).toBe("rivalry");
  expect(card.data.head_to_head).toBe("1-3");
  expect(card.data.clan.tag).toBe("aSc");
  expect(card.data.rival.name).toBe(c.view.career.others.find((o: any) => o.id === "ns").name);
  expect(errors).toEqual([]);
});

test("claim: the verdict card says not proven", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.accuse = { claim: { who: "nap", name: "Sable", by: "cad", night: "w2", week: W5, sent: true, state: "decided", verdict: "notProven" }, hasDemo: true, past: [] };
    if (!Array.isArray(v.career.events)) v.career.events = [];
  });
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "m-claim");
  // (careerux: the claim's app page is a sheet over the Browser)
  await page.getByRole("button", { name: "Answer the claim or file one…" }).click();
  const card = await share(page, renders, page.locator(".ls-browser-sheet"));
  expect(card.template).toBe("verdict");
  expect(card.data).toMatchObject({ accused: "Sable [aSc]", verdict: "notProven" });
  expect(errors).toEqual([]);
});

test("cup: the bracket card", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.cups.cup = {
      id: `c${W5}`, name: "Go4Frags Cup", state: "on", entry: 5, prize: 30, offered: W5, slots: ["bh", "sr", "56k", "duh", "nsn", "cad", "pr", "lb"], round: 2, alive: ["bh", "duh", "cad", "pr"],
      games: [{ r: 1, a: "bh", b: "sr", sa: 13, sb: 7 }, { r: 1, a: "56k", b: "duh", sa: 9, sb: 13 }, { r: 1, a: "nsn", b: "cad", sa: 11, sb: 13 }, { r: 1, a: "pr", b: "lb", sa: 13, sb: 5 }],
    };
  });
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "m-cup");
  const card = await share(page, renders);
  expect(card.template).toBe("cup_bracket");
  expect(card.data.cup).toBe("Go4Frags Cup");
  expect(card.data.rounds).toHaveLength(3);
  expect(card.data.rounds[0][0]).toMatchObject({ sa: 13, sb: 7 });
  expect(errors).toEqual([]);
});

test("transfers: a signed player's card", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.more.transfers.on = true;
    v.more.transfers.log = [{ approach: "kevin", name: "Kevin", clan: "ns", quiet: true, answer: "yes" }];
  });
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "m-transfers");
  const card = await share(page, renders, page.locator("[data-moves]"));
  expect(card.template).toBe("transfer");
  expect(card.data).toMatchObject({ kind: "signed", player: "Kevin" });
  expect(card.data.to.tag).toBe("aSc");
  expect(errors).toEqual([]);
});

test("result: the match card", async ({ page }) => {
  const c = moreCareer("more-full");
  const renders = sharing(c);
  const { errors } = await openMore(page, c, "result");
  const card = await share(page, renders, page.locator(".wk-rs-btns"));
  expect(card.template).toBe("match");
  expect(card.data.teams).toHaveLength(2);
  expect(card.data.teams[0].name).toBe(c.view.career.clan.name);
  expect(typeof card.data.map).toBe("string");
  expect(errors).toEqual([]);
});

test("trophy cabinet: Make the skins sends a sticker picture per earned look", async ({ page }) => {
  const plan = ["urban", "gsg9", "sas", "gign", "terror", "leet", "arctic", "guerilla"].map((m) => ({ unlock: "lan1", target: `player:${m}`, spot: "back", size: 0.6, opacity: 1, show: { crest: true, star: true, style: "star" }, skin: null, gone: null, earned: { source: "career", unlock: "lan1", label: "[aSc] LAN star" } }));
  const c = moreCareer(
    "more-full",
    (v) => {
      v.more.looks.unlocks.push({ id: "lan1", kind: "lan_gold", who: "", args: { name: "World Cyber Gathering" }, year: 2004, season: "spring", week: 9 });
      v.more.looks.skins = plan;
    },
    { skins: (v) => ((v.more.looks.skins = v.more.looks.skins.map((p: any) => ({ ...p, skin: "s" }))), { ...structuredClone(v), did: { made: 8, deleted: 0, failed: [] } }) },
  );
  const { errors } = await openMore(page, c, "m-cabinet");
  const row = page.locator('[data-skin-studio="on"]');
  await expect(row).toContainText("8 earned looks");
  await row.getByRole("button", { name: "Make the skins" }).click();
  await expect.poll(() => c.morePosts().length).toBe(1);
  const body = c.morePosts()[0];
  expect(body.do).toBe("skins");
  expect(body.made).toHaveLength(8);
  expect(body.made.every((m: any) => m.unlock === "lan1" && m.png.startsWith("data:image/png"))).toBe(true);
  await expect(row).toContainText("in Skin Studio");
  await expect(row.getByRole("button", { name: "Make the skins" })).toHaveCount(0);
  expect(errors).toEqual([]);
});
