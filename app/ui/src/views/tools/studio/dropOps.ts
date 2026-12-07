// What dropping something from My mode onto the canvas makes (Blueprint-style), by what it is
// and the key held: variables (Ctrl or Cmd: Get, Alt: Set, none: ask), Functions and Macros
// (a call), custom events (Ctrl: Call, none: Call or Set Timer by Event), events (its node, or
// the one already on this graph), Timelines (its node, or the one already placed), data tables
// (Get Row, Alt: For Each Row), enums (Switch, Ctrl: a value), structs (Make, Alt: Break), map
// markers (Find Marker). Pure, so it's tested without a page.

import { nodeDef } from "./registry";
import { tr } from "../../../i18n";
import { allVariables } from "./pins";
import { shownVarName } from "./limits";
import type { Graph } from "./schema";
import { keyVars } from "../../../i18n/keys";

export type Mods = { ctrl: boolean; alt: boolean };
export type Make = { type: string; params: Record<string, string | number | boolean> };
export type DropPlan =
  | { kind: "add"; make: Make }
  | { kind: "choose"; title: string; options: { label: string; make: Make }[] }
  | { kind: "jump"; node: string; message: string }
  | { kind: "error"; message: string };

const HINTS = ["var", "cevent", "event", "tline", "table", "enum", "struct"];

/** The drag hint a My mode item shows in its tooltip (`inHelp`: the wording inside a node's help,
 *  "From My mode: drag the item onto the canvas: ..."). */
export function dragHint(what: string, inHelp = false): string {
  if (!HINTS.includes(what)) return tr("studio:drop.toCall");
  return tr(inHelp ? "studio:drop.leadInHelp" : "studio:drop.lead", { what: tr(`studio:drop.what.${what}`, keyVars()) });
}

/** The event node already on this tab that matches (same kind and, for named events, the same
 *  name, command or custom event). */
export function sameEventHere(g: Graph, tab: string, type: string, params: Record<string, unknown>): string | null {
  const key = (p: Record<string, unknown>) => JSON.stringify([p.event ?? "", p.name ?? "", p.command ?? ""]);
  const want = key(params);
  return g.nodes.find((n) => n.type === type && (n.graph ?? "") === tab && key(n.params) === want)?.id ?? null;
}

/** What a drop makes. `payload` is "<kind>:<id>"; `tab` the graph tab dropped on. */
export function dropPlan(g: Graph, payload: string, mods: Mods, tab: string): DropPlan {
  const i = payload.indexOf(":");
  const kind = payload.slice(0, i);
  const id = payload.slice(i + 1);
  const inFn = (g.functions ?? []).some((f) => f.id === tab);
  switch (kind) {
    case "var": {
      const v = allVariables(g).find((x) => x.id === id);
      if (!v) return { kind: "error", message: tr("studio:drop.varGone") };
      const get: Make = { type: "var.get", params: { var: id } };
      const set: Make = { type: "var.set", params: { var: id } };
      if (mods.ctrl) return { kind: "add", make: get };
      if (mods.alt) return { kind: "add", make: set };
      const name = shownVarName(v);
      return { kind: "choose", title: name, options: [{ label: tr("studio:nodeName.get", { name }), make: get }, { label: tr("studio:nodeName.set", { name }), make: set }] };
    }
    case "fn": {
      const f = (g.functions ?? []).find((x) => x.id === id);
      if (!f) return { kind: "error", message: tr("studio:drop.fnGone") };
      if (id === tab) return { kind: "error", message: tr("studio:drop.selfCall") };
      return { kind: "add", make: { type: f.pure ? "fn.call_pure" : "fn.call", params: { func: id } } };
    }
    case "macro":
      if (id === tab) return { kind: "error", message: tr("studio:drop.selfCall") };
      return { kind: "add", make: { type: "macro.use", params: { macro: id } } };
    case "cevent": {
      const c = (g.customEvents ?? []).find((x) => x.id === id);
      if (!c) return { kind: "error", message: tr("studio:drop.ceventGone") };
      const call: Make = { type: "event.call", params: { event: id } };
      const handler = (): DropPlan => {
        if (inFn) return { kind: "error", message: tr("studio:drop.eventsInFunction") };
        const here = sameEventHere(g, tab, "event.custom", { event: id });
        return here ? { kind: "jump", node: here, message: tr("studio:drop.alreadyHere") } : { kind: "add", make: { type: "event.custom", params: { event: id } } };
      };
      if (mods.ctrl) return { kind: "add", make: call };
      if (mods.alt) return handler();
      const options = [{ label: tr("studio:palette.callEvent", { name: c.name }), make: call }];
      if (c.inputs.length === 0) options.push({ label: tr("studio:palette.setTimer", { name: c.name }), make: { type: "timer.by_event", params: { event: id } } });
      if (!inFn) options.push({ label: tr("studio:palette.customEvent", { name: c.name }), make: { type: "event.custom", params: { event: id } } });
      return { kind: "choose", title: c.name, options };
    }
    case "event": {
      // an event entry: one like it on this graph, else a new one with the same settings
      const n = g.nodes.find((x) => x.id === id);
      if (!n) return { kind: "error", message: tr("studio:drop.eventGone") };
      if (inFn) return { kind: "error", message: tr("studio:drop.eventsInFunction") };
      const here = sameEventHere(g, tab, n.type, n.params);
      if (here) return { kind: "jump", node: here, message: tr("studio:drop.alreadyHere") };
      return { kind: "add", make: { type: n.type, params: { ...n.params } } };
    }
    case "tline": {
      const placed = g.nodes.find((n) => n.type === "timeline.play" && n.params.timeline === id);
      // (a Timeline keeps its own time: one node plays it, so a second drop finds the first)
      if (placed) return { kind: "jump", node: placed.id, message: tr("studio:drop.timelinePlaced") };
      return { kind: "add", make: { type: "timeline.play", params: { timeline: id } } };
    }
    case "table":
      return { kind: "add", make: { type: mods.alt ? "table.for_each" : "table.get_row", params: { table: id } } };
    case "enum":
      return { kind: "add", make: mods.ctrl ? { type: "enum.value", params: { enum: id, value: 0 } } : { type: "flow.switch_enum", params: { enum: id } } };
    case "make":
    case "struct":
      return { kind: "add", make: { type: mods.alt ? "struct.break" : "struct.make", params: { struct: id } } };
    case "break":
      return { kind: "add", make: { type: "struct.break", params: { struct: id } } };
    case "marker":
      return { kind: "add", make: { type: "marker.find", params: { marker: id } } };
  }
  return { kind: "error", message: tr("studio:drop.cantGoOnCanvas") };
}

/** A drop's node type exists in the registry (a guard for old payloads). */
export const knownMake = (m: Make) => !!nodeDef(m.type);
