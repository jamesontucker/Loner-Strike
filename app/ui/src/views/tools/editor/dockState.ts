// P5: where the editor's panels live. Each panel is in one place: a dock area (left, right,
// right-lower, bottom: stacked as tabs), a floating window inside the editor, a window of its
// own (popped out), or closed. Sizes and places are kept on this computer; three ready-made
// layouts (Default, Hammer, Unreal-like) and Reset.

import { create } from "zustand";
import { useP5 } from "./p5store";
import { tr } from "../../../i18n";

export type AreaId = "left" | "right" | "right2" | "bottom";
export const AREAS: { id: AreaId; label: string }[] = [
  { id: "left", get label() { return tr("editor:dockState.left"); } },
  { id: "right", get label() { return tr("editor:dockState.right"); } },
  { id: "right2", get label() { return tr("editor:dockState.rightLower"); } },
  { id: "bottom", get label() { return tr("editor:dockState.bottom"); } },
];
export type Float = { id: string; x: number; y: number; w: number; h: number };
type Area = { tabs: string[]; active: string | null };
export type DockLayout = {
  areas: Record<AreaId, Area>;
  sizes: { left: number; right: number; bottom: number; rightSplit: number };
  floats: Float[];
  popped: string[];
  /** the bottom area folded to its tab strip (the views get the room; remembered) */
  bottomFolded?: boolean;
};
export type DockPresetId = "default" | "hammer" | "unreal" | "tabs";

const area = (tabs: string[], active = tabs[0] ?? null): Area => ({ tabs, active });
const SIZES = { left: 300, right: 320, bottom: 240, rightSplit: 0.45 };
export const DOCK_PRESETS: Record<DockPresetId, { label: string; tip: string; layout: DockLayout }> = {
  // like Unreal: the outliner over the details on the right, the library (content) along the bottom
  default: {
    get label() { return tr("editor:dockState.defaultUnrealLike"); },
    get tip() { return tr("editor:dockState.outlineAboveInspect"); },
    layout: { areas: { left: area([]), right: area(["outline"]), right2: area(["inspect", "history"]), bottom: area(["content", "library", "textures", "checks", "budget", "io", "compile", "project"]) }, sizes: { ...SIZES, right: 330, bottom: 250, rightSplit: 0.42 }, floats: [], popped: [] },
  },
  hammer: {
    get label() { return tr("editor:dockState.hammer"); },
    get tip() { return tr("editor:dockState.propertiesAndTextures"); },
    layout: { areas: { left: area([]), right: area(["inspect", "textures", "library"]), right2: area(["outline", "history"]), bottom: area(["content", "checks", "budget", "io", "compile", "project"]) }, sizes: { ...SIZES, bottom: 200 }, floats: [], popped: [] },
  },
  unreal: {
    label: "Unreal-like",
    get tip() { return tr("editor:dockState.outlineAboveInspect"); },
    layout: { areas: { left: area([]), right: area(["outline"]), right2: area(["inspect", "history"]), bottom: area(["content", "library", "textures", "checks", "budget", "io", "compile", "project"]) }, sizes: { ...SIZES, right: 330, bottom: 250, rightSplit: 0.42 }, floats: [], popped: [] },
  },
  tabs: {
    get label() { return tr("editor:dockState.allOnTheRight"); },
    get tip() { return tr("editor:dockState.everyPanelAsATab"); },
    layout: { areas: { left: area([]), right: area(["inspect", "outline", "content", "textures", "library", "checks", "budget", "io", "compile", "project", "history"]), right2: area([]), bottom: area([]) }, sizes: { ...SIZES }, floats: [], popped: [] },
  },
};

type DockState = DockLayout & {
  /** a tab is being dragged (the drop zones show) */
  dragging: string | null;
  /** editor-insights: the area last opened or clicked in (a tall panel there takes the right column; not saved) */
  lastArea: AreaId | null;
  set: (p: Partial<DockLayout & { dragging: string | null }>) => void;
  /** the person clicked in an area */
  touch: (a: AreaId) => void;
};

const KEY = "ls.editor.dock2"; // (v2: the Unreal-like default; the old key is left alone)
const clone = (l: DockLayout): DockLayout => JSON.parse(JSON.stringify(l));

function load(): DockLayout {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "null") as DockLayout | null;
    if (!v || typeof v !== "object" || !v.areas) return fresh();
    const out = clone(DOCK_PRESETS.default.layout);
    for (const a of AREAS) {
      const x = v.areas[a.id];
      if (x && Array.isArray(x.tabs)) out.areas[a.id] = { tabs: x.tabs.filter((t) => typeof t === "string"), active: typeof x.active === "string" ? x.active : null };
    }
    const n = (x: unknown, lo: number, hi: number, f: number) => (typeof x === "number" && x >= lo && x <= hi ? x : f);
    out.sizes = { left: n(v.sizes?.left, 180, 900, SIZES.left), right: n(v.sizes?.right, 200, 900, SIZES.right), bottom: n(v.sizes?.bottom, 100, 800, SIZES.bottom), rightSplit: n(v.sizes?.rightSplit, 0.15, 0.85, SIZES.rightSplit) };
    out.floats = Array.isArray(v.floats) ? v.floats.filter((f) => f && typeof f.id === "string").map((f) => ({ id: f.id, x: n(f.x, 0, 4000, 80), y: n(f.y, 0, 3000, 80), w: n(f.w, 200, 2000, 360), h: n(f.h, 150, 2000, 480) })) : [];
    // windows don't survive a reload: those panels come back as floats
    for (const id of Array.isArray(v.popped) ? v.popped : []) if (typeof id === "string" && !out.floats.some((f) => f.id === id)) out.floats.push({ id, x: 120, y: 120, w: 380, h: 520 });
    out.popped = [];
    out.bottomFolded = v.bottomFolded === true;
    // P5: the Budget panel came later: after Checks (or last) in the bottom area
    if (!AREAS.some((x) => out.areas[x.id].tabs.includes("budget")) && !out.floats.some((f) => f.id === "budget")) {
      const at = out.areas.bottom.tabs.length ? "bottom" : "right";
      const tabs = [...out.areas[at].tabs];
      const i = tabs.indexOf("checks");
      tabs.splice(i >= 0 ? i + 1 : tabs.length, 0, "budget");
      out.areas[at] = { ...out.areas[at], tabs };
    }
    // P5: the I/O panel came later too: after the Budget
    if (!AREAS.some((x) => out.areas[x.id].tabs.includes("io")) && !out.floats.some((f) => f.id === "io")) {
      const at = AREAS.find((x) => out.areas[x.id].tabs.includes("budget"))?.id ?? (out.areas.bottom.tabs.length ? "bottom" : "right");
      const tabs = [...out.areas[at as keyof typeof out.areas].tabs];
      const i = tabs.indexOf("budget");
      tabs.splice(i >= 0 ? i + 1 : tabs.length, 0, "io");
      out.areas[at as keyof typeof out.areas] = { ...out.areas[at as keyof typeof out.areas], tabs };
    }
    // P5: the Content Browser came after this layout was saved: first in the bottom area
    const anywhere = AREAS.some((x) => out.areas[x.id].tabs.includes("content")) || out.floats.some((f) => f.id === "content");
    if (!anywhere) {
      const at = out.areas.bottom.tabs.length ? "bottom" : "right";
      out.areas[at] = { ...out.areas[at], tabs: ["content", ...out.areas[at].tabs] };
    }
    return out;
  } catch {
    return fresh();
  }
}

/** The first layout: the default; in a short window the bottom dock starts folded to its tabs
 *  (1.0.1: at 1024×680 the 3D view was 170px tall; a click on a tab opens the dock at its full
 *  size, where the Content browser's rows fit; a lower dock cut them off). B-W8 (c13 Windows
 *  bench): a maximized window on a 1280×800 screen (the Steam Deck's) is about 730 px inside, over
 *  the old 720 line, and its 3D view was about 115 px tall with the dock open: folded below 900. */
const SHORT_WINDOW = 900;
function fresh(): DockLayout {
  const l = clone(DOCK_PRESETS.default.layout);
  if (typeof window !== "undefined" && window.innerHeight < SHORT_WINDOW) l.bottomFolded = true;
  return l;
}

export const useDock = create<DockState>((set, get) => ({
  ...load(),
  dragging: null,
  lastArea: null,
  touch: (a) => {
    if (get().lastArea !== a) set({ lastArea: a });
  },
  set: (p) => {
    // (the area whose open panel changed is the one last opened)
    const was = get().areas;
    const opened = p.areas ? AREAS.find((a) => p.areas![a.id]?.active !== was[a.id]?.active)?.id : undefined;
    set(opened ? { ...p, lastArea: opened } : p);
    if (Object.keys(p).some((k) => k !== "dragging")) {
      const s = get();
      try {
        localStorage.setItem(KEY, JSON.stringify({ areas: s.areas, sizes: s.sizes, floats: s.floats, popped: s.popped, bottomFolded: !!s.bottomFolded }));
      } catch {
        /* private window */
      }
    }
  },
}));

/** Takes a panel out of wherever it is (areas, floats, windows). */
function without(l: DockLayout, id: string): DockLayout {
  const areas = { ...l.areas };
  for (const a of AREAS) {
    const x = areas[a.id];
    if (!x.tabs.includes(id)) continue;
    const tabs = x.tabs.filter((t) => t !== id);
    areas[a.id] = { tabs, active: x.active === id ? tabs[Math.max(0, x.tabs.indexOf(id) - 1)] ?? null : x.active };
  }
  return { ...l, areas, floats: l.floats.filter((f) => f.id !== id), popped: l.popped.filter((p) => p !== id) };
}

export function whereIs(id: string, l: DockLayout = useDock.getState()): AreaId | "float" | "window" | null {
  for (const a of AREAS) if (l.areas[a.id].tabs.includes(id)) return a.id;
  if (l.popped.includes(id)) return "window";
  if (l.floats.some((f) => f.id === id)) return "float";
  return null;
}

/** Puts a panel in an area as its open tab (before `before`, else at the end). */
export function dockTo(id: string, to: AreaId, before?: string) {
  const l = without(useDock.getState(), id);
  const tabs = [...l.areas[to].tabs];
  const i = before ? tabs.indexOf(before) : -1;
  if (i >= 0) tabs.splice(i, 0, id);
  else tabs.push(id);
  useDock.getState().set({ ...l, areas: { ...l.areas, [to]: { tabs, active: id } } });
}

export function floatPanel(id: string, x = 140, y = 120, w = 380, h = 520) {
  const l = without(useDock.getState(), id);
  const maxX = Math.max(0, window.innerWidth - 200);
  const maxY = Math.max(0, window.innerHeight - 120);
  useDock.getState().set({ ...l, floats: [...l.floats, { id, x: Math.min(maxX, Math.max(0, x)), y: Math.min(maxY, Math.max(0, y)), w, h }] });
}

export function closePanel(id: string) {
  useDock.getState().set(without(useDock.getState(), id));
}

/** Marks a panel as in its own window (Dock.tsx opens it). */
export function popOut(id: string) {
  const l = without(useDock.getState(), id);
  useDock.getState().set({ ...l, popped: [...l.popped, id] });
}

/** Shows a panel: its tab comes forward, a float comes to the front, a closed one opens on the right. */
export function showPanel(id: string) {
  const s = useDock.getState();
  const at = whereIs(id, s);
  if (at === "float") {
    const f = s.floats.find((x) => x.id === id)!;
    s.set({ floats: [...s.floats.filter((x) => x.id !== id), f] });
    return;
  }
  if (at === "window") {
    focusWindow(id);
    return;
  }
  if (at) {
    // (a panel asked for in the folded bottom area opens it)
    s.set({ areas: { ...s.areas, [at]: { ...s.areas[at], active: id } }, ...(at === "bottom" && s.bottomFolded ? { bottomFolded: false } : {}) });
    return;
  }
  dockTo(id, s.areas.right.tabs.length || !s.areas.left.tabs.length ? "right" : "left");
}

export function applyDockPreset(p: DockPresetId) {
  useDock.getState().set(clone(DOCK_PRESETS[p].layout));
}

/** Open windows by panel (Dock.tsx keeps it). */
export const panelWindows = new Map<string, Window>();
function focusWindow(id: string) {
  panelWindows.get(id)?.focus();
}

// Menus and old code ask for a side tab through p5store's `tab`: show that panel.
let lastTab = useP5.getState().tab;
useP5.subscribe((s) => {
  if (s.tab === lastTab) return;
  lastTab = s.tab;
  showPanel(s.tab);
});
