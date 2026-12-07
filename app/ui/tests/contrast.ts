// What on the page can't be read: every visible text (HTML and SVG), placeholder and chart mark
// against the color really behind it (opacity and half-clear backgrounds worked in), WCAG AA: 4.5:1,
// 3:1 for large text, chart marks and switched-off controls. Text over a 3D picture is left out: it
// wears a black outline instead.
import type { Page } from "@playwright/test";

export const unreadable = (page: Page, root = "main, .tl-page, body") =>
  page.evaluate((sel) => {
    type C = [number, number, number, number];
    const ctx = document.createElement("canvas").getContext("2d", { willReadFrequently: true })!;
    const seen = new Map<string, C>();
    const parse = (s: string): C => {
      let c = seen.get(s);
      if (!c) {
        ctx.clearRect(0, 0, 1, 1);
        ctx.fillStyle = "#000";
        ctx.fillStyle = s;
        ctx.fillRect(0, 0, 1, 1);
        const d = ctx.getImageData(0, 0, 1, 1).data;
        seen.set(s, (c = [d[0], d[1], d[2], d[3] / 255]));
      }
      return c;
    };
    const over = (a: C, b: C): C => [0, 1, 2].map((i) => a[i] * a[3] + b[i] * (1 - a[3])).concat(1) as C;
    const lum = (c: C) => [0, 1, 2].map((i) => c[i] / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
    const ratio = (a: C, b: C) => (Math.max(lum(a), lum(b)) + 0.05) / (Math.min(lum(a), lum(b)) + 0.05);
    /** the color behind an element, its own background included */
    const bgs = new Map<Element | null, C>(), fades = new Map<Element, number>();
    const behind = (el: Element | null): C => {
      const have = bgs.get(el);
      if (have) return have;
      const list: C[] = [];
      for (let e = el; e; e = e.parentElement) {
        if (e.tagName === "DETAILS" || e instanceof SVGElement && e.tagName !== "svg") continue;
        const c = parse(getComputedStyle(e).backgroundColor);
        if (c[3] > 0) list.push(c);
        if (c[3] >= 1) break;
      }
      const c = list.reverse().reduce((b, x) => over(x, b), [62, 70, 55, 1] as C);
      bgs.set(el, c);
      return c;
    };
    const faded = (el: Element): number => {
      let o = fades.get(el);
      if (o === undefined) fades.set(el, (o = Number(getComputedStyle(el).opacity) * (el.parentElement ? faded(el.parentElement) : 1)));
      return o;
    };
    const out: string[] = [];
    const bad = (what: string, el: Element, r: number, need: number) => out.push(`${what} ${r.toFixed(2)} < ${need}: ${el.tagName.toLowerCase()}.${(el.getAttribute("class") ?? "").replace(/\s+/g, ".")}${el.textContent ? ` "${el.textContent.trim().slice(0, 40)}"` : ""}`);
    const top = document.querySelector(sel.split(",")[0]) ?? document.querySelector(sel.split(",")[1]) ?? document.body;
    const shown = (el: Element) => {
      const b = el.getBoundingClientRect(), s = getComputedStyle(el);
      return b.width > 0 && b.height > 0 && s.visibility === "visible" && s.display !== "none" && el.checkVisibility?.() !== false;
    };
    const walk = document.createTreeWalker(top, NodeFilter.SHOW_TEXT);
    const texts = new Set<Element>();
    while (walk.nextNode()) if (walk.currentNode.textContent?.trim() && walk.currentNode.parentElement) texts.add(walk.currentNode.parentElement);
    for (const el of texts) {
      if (/^(SCRIPT|STYLE|TITLE|OPTION|OPTGROUP|NOSCRIPT)$/i.test(el.tagName) || !shown(el) || el.closest(".rg-over, .sr-only, .monaco-editor")) continue;
      const s = getComputedStyle(el), svg = el instanceof SVGElement;
      const size = parseFloat(s.fontSize), large = size >= 24 || (size >= 18.66 && Number(s.fontWeight) >= 700);
      if (s.textShadow !== "none" && el.closest(".rg-frame")) continue;
      const color = parse(svg ? s.fill : s.color);
      if (svg && s.stroke !== "none" && el.tagName === "text") {
        out.push(`an outline drawn over the letters (${s.stroke}): text.${el.getAttribute("class")} "${el.textContent?.trim().slice(0, 40)}"`);
        continue;
      }
      if (svg && /^tspan$/.test(el.tagName) && /^[●■]/.test(el.textContent?.trim() ?? "")) continue;
      const bg = behind(el.closest("svg") ?? el), o = faded(el);
      const r = ratio(over([color[0], color[1], color[2], color[3] * o], bg), bg);
      const need = el.closest(":disabled, [aria-disabled=true]") || large ? 3 : 4.5;
      if (r < need) bad("text", el, r, need);
    }
    for (const el of top.querySelectorAll<HTMLInputElement>("input[placeholder], textarea[placeholder]")) {
      if (!shown(el) || el.value) continue;
      const s = getComputedStyle(el, "::placeholder"), c = parse(s.color), bg = behind(el);
      const r = ratio(over([c[0], c[1], c[2], c[3] * faded(el) * Number(s.opacity || 1)], bg), bg);
      if (r < (el.matches(":disabled") ? 3 : 4.5)) bad(`placeholder "${el.placeholder}"`, el, r, 4.5);
    }
    // a chart's own marks (grid lines, hover targets and what's meant to be quiet aside)
    for (const el of top.querySelectorAll<SVGElement>(".ws-svg :is(polyline, rect, circle, line), .ws-target :is(circle, line)")) {
      if (!shown(el) || el.matches(".ws-gridline, .cl-hit, .ws-quiet, .ws-cross, .ws-blast")) continue;
      const s = getComputedStyle(el), bg = behind(el.closest("svg"));
      const paints = [s.fill, s.stroke].filter((p) => p !== "none").map(parse).filter((c) => c[3] > 0);
      const best = Math.max(0, ...paints.map((c) => ratio(over([c[0], c[1], c[2], c[3] * faded(el)], bg), bg)));
      if (best < 3) bad("mark", el, best, 3);
    }
    return [...new Set(out)];
  }, root);
