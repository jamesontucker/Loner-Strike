// The layout sweep's measuring (layout-sweep.spec.ts runs it on every page; with LS_SWEEP=1,
// app-fakes.ts shot() runs it too, so any spec's pictures also sweep the page they show, without
// failing: what it finds goes in LS_SHOTS/sweep.jsonl). It flags, at each width:
//   child-out  a box's child past its right or left edge (the parent doesn't clip or scroll)
//   text-out   a text box whose words run past its own edge (scrollWidth > clientWidth)
//   overlap    text drawn over other text (only what's drawn: scrolling boxes clip it)
import { expect, test, type Page } from "@playwright/test";
import { appendFileSync, mkdirSync } from "node:fs";

export const WIDTHS = (process.env.LS_SWEEP_WIDTHS || "900 1024 1180 1280 1366 1440 1600 1920").split(" ").map(Number);
const SHOTS = process.env.LS_SHOTS;
if (SHOTS) mkdirSync(SHOTS, { recursive: true });

/** what the sweep leaves alone, and why (a selector matched by the flagged box or one around it) */
const IGNORE = [
  ".sr-only", "svg", "canvas", "option", "select",
  // (drawn over a 3D stage or a picture on purpose: labels, plates, chips)
  ".team-stage", ".team-chip",
  // (horizontal scrollers and marquees clip their own rows)
  "[data-scroll-x]",
];

type Find = { kind: "child-out" | "text-out" | "overlap"; el: string; detail: string; mark?: number };

/** measures the page's own content (main.content) at the current width */
export async function measure(page: Page, ignore: string[], at = "main.content"): Promise<Find[]> {
  return page.evaluate(([ignore, at]) => {
    const root = document.querySelector(at) ?? document.body;
    const skip = ignore.join(", ");
    const label = (e: Element) => {
      const cls = typeof e.className === "string" ? e.className.trim().split(/\s+/).filter((c) => c && !/^(is-|sel$|on$|off$)/.test(c)).slice(0, 2).join(".") : "";
      const own = `${e.tagName.toLowerCase()}${cls ? "." + cls : ""}`;
      const up = e.parentElement && e.parentElement !== root ? e.parentElement : null;
      const ucls = up && typeof up.className === "string" ? up.className.trim().split(/\s+/)[0] : "";
      return ucls ? `.${ucls} > ${own}` : own;
    };
    const shown = (e: Element) => {
      const r = e.getBoundingClientRect();
      return r.width > 0 && r.height > 0 && (e as HTMLElement).checkVisibility?.({ opacityProperty: true, visibilityProperty: true }) !== false;
    };
    // (inside a box that clips or scrolls sideways: its overflow is its own business)
    const clipped = (e: Element) => {
      // (main.content itself scrolls down, which makes it a sideways scroller too: not counted)
      for (let p = e.parentElement; p && p !== root; p = p.parentElement) if (/auto|scroll|hidden|clip/.test(getComputedStyle(p).overflowX)) return true;
      return false;
    };
    const floating = (e: Element) => {
      for (let p: Element | null = e; p && p !== root; p = p.parentElement) if (/absolute|fixed|sticky/.test(getComputedStyle(p).position)) return true;
      return false;
    };
    const out: Find[] = [];
    const seen = new Set<string>();
    // (the box to picture for each, marked data-sweep=<n>)
    document.querySelectorAll("[data-sweep]").forEach((e) => e.removeAttribute("data-sweep"));
    const add = (f: Find, box: Element) => {
      const k = `${f.kind} ${f.el}`;
      if (seen.has(k)) return;
      seen.add(k);
      if (!box.hasAttribute("data-sweep")) box.setAttribute("data-sweep", String(out.length));
      out.push({ ...f, mark: Number(box.getAttribute("data-sweep")) });
    };
    const all = [...root.querySelectorAll("*")].filter((e) => !(skip && e.closest(skip)) && shown(e));
    for (const e of all) {
      const s = getComputedStyle(e);
      const r = e.getBoundingClientRect();
      // child-out: only boxes that lay out their children (grid, flex, block), not clipping ones
      if (!/auto|scroll|hidden|clip/.test(s.overflowX) && !floating(e) && !clipped(e)) {
        for (const c of e.children) {
          if ((skip && c.matches(skip)) || !shown(c)) continue;
          const cs = getComputedStyle(c);
          if (/absolute|fixed/.test(cs.position) || cs.transform !== "none") continue;
          const cr = c.getBoundingClientRect();
          // (negative margins pull a box out of its parent on purpose)
          const ml = parseFloat(cs.marginLeft) || 0, mr = parseFloat(cs.marginRight) || 0;
          const past = Math.max(cr.right - r.right + Math.min(mr, 0), r.left - cr.left + Math.min(ml, 0));
          if (past > 3) add({ kind: "child-out", el: label(c), detail: `${Math.round(past)}px past ${label(e)} (${Math.round(r.width)}px wide)` }, e);
        }
      }
      // text-out: a box with its own words, wider inside than it is
      const words = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent!.trim());
      if (words && s.display !== "inline" && !/auto|scroll|hidden|clip/.test(s.overflowX) && s.textOverflow !== "ellipsis" && !clipped(e)) {
        const he = e as HTMLElement;
        if (he.scrollWidth > he.clientWidth + 3 && he.clientWidth > 0) add({ kind: "text-out", el: label(e), detail: `${he.scrollWidth}px of text in ${he.clientWidth}px` }, e.parentElement ?? e);
      }
    }
    // overlap: text runs (per line) of different boxes drawn on each other
    type Run = { el: Element; r: DOMRect };
    const runs: Run[] = [];
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const el = n.parentElement;
      if (!el || !n.textContent!.trim() || (skip && el.closest(skip)) || !shown(el) || floating(el)) continue;
      // (what a scrolling or clipping box hides isn't drawn: only the part of a run inside them counts)
      let view = new DOMRect(-1e6, -1e6, 2e6, 2e6);
      for (let p: Element | null = el; p && p !== document.body; p = p.parentElement)
        if (getComputedStyle(p).overflow !== "visible") {
          const c = p.getBoundingClientRect();
          const l = Math.max(view.left, c.left), t = Math.max(view.top, c.top);
          view = new DOMRect(l, t, Math.min(view.right, c.right) - l, Math.min(view.bottom, c.bottom) - t);
        }
      const range = document.createRange();
      range.selectNodeContents(n);
      for (const q of range.getClientRects()) {
        const l = Math.max(q.left, view.left), t = Math.max(q.top, view.top);
        const r = new DOMRect(l, t, Math.min(q.right, view.right) - l, Math.min(q.bottom, view.bottom) - t);
        if (r.width > 2 && r.height > 2) runs.push({ el, r });
      }
    }
    runs.sort((a, b) => a.r.top - b.r.top);
    for (let i = 0; i < runs.length; i++) {
      const a = runs[i];
      for (let j = i + 1; j < runs.length && runs[j].r.top < a.r.bottom; j++) {
        const b = runs[j];
        if (a.el === b.el || a.el.contains(b.el) || b.el.contains(a.el)) continue;
        const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
        const h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
        if (w > 4 && h > 3 && h > Math.min(a.r.height, b.r.height) * 0.4) add({ kind: "overlap", el: label(a.el), detail: `over ${label(b.el)} (${Math.round(w)}x${Math.round(h)}px)` }, (() => {
          let up: Element = a.el;
          while (up.parentElement && !up.contains(b.el)) up = up.parentElement;
          return up;
        })());
      }
    }
    return out.slice(0, 40);
  }, [ignore, at] as const);
}

/** every width: measure, and (LS_SHOTS) a picture of what was flagged. `root`: what to measure
 *  instead of the page's content (a dialog's scrolling body: inside a scroller nothing is counted) */
export async function sweep(page: Page, name: string, o: { ignore?: string[]; fail?: boolean; root?: string } = {}) {
  const ignore = o.ignore ?? [];
  const was = page.viewportSize() ?? { width: 1440, height: 900 };
  const found: (Find & { width: number })[] = [];
  for (const w of WIDTHS) {
    await page.setViewportSize({ width: w, height: 1000 });
    await page.waitForTimeout(700);
    const f = await measure(page, [...IGNORE, ...ignore], o.root);
    found.push(...f.map((x) => ({ ...x, width: w })));
    // a close-up of each flagged box
    if (SHOTS)
      for (const m of [...new Set(f.map((x) => x.mark))].slice(0, 4)) {
        const box = page.locator(`[data-sweep="${m}"]`).first();
        await box.scrollIntoViewIfNeeded().catch(() => undefined);
        await box.screenshot({ path: `${SHOTS}/${test.info().project.name}-${name}-${w}-near${m}.png` }).catch(() => undefined);
      }
    if (SHOTS && (f.length || process.env.LS_SWEEP_SHOTS === "all")) {
      await page.setViewportSize({ width: w, height: 1650 });
      await page.waitForTimeout(300);
      await page.screenshot({ path: `${SHOTS}/${test.info().project.name}-${name}-${w}.png` });
    }
  }
  await page.setViewportSize(was);
  await page.waitForTimeout(300);
  // one line per thing flagged, with the widths it shows at
  const by = new Map<string, { kind: string; el: string; detail: string; widths: number[] }>();
  for (const f of found) {
    const k = `${f.kind} ${f.el}`;
    if (!by.has(k)) by.set(k, { kind: f.kind, el: f.el, detail: f.detail, widths: [] });
    by.get(k)!.widths.push(f.width);
  }
  const lines = [...by.values()].map((v) => `${v.kind} ${v.el}: ${v.detail} @ ${v.widths.join(",")}`);
  if (SHOTS) appendFileSync(`${SHOTS}/sweep.jsonl`, JSON.stringify({ project: test.info().project.name, page: name, found: [...by.values()] }) + "\n");
  if (lines.length) console.log(`SWEEP ${name}\n  ${lines.join("\n  ")}`);
  if (o.fail !== false) expect(lines, `${name}: crushed or overlapping layout`).toEqual([]);
  return lines;
}

