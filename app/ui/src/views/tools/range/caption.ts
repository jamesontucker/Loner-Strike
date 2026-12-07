// What an edit changed, in a few words over the range: "Auto: 600 rounds a minute", "Clip: 30 to 8".

import type { Weapon } from "../weapons/weaponsApi";
import { parseBehaviors } from "./rules";
import { tr, type Vars } from "../../../i18n";
const wx = (k: string, v?: Vars) => tr(k, v, "weapons");
const tx = (k: string, v?: Vars) => tr(k, v, "range");

const UNIT: Record<string, string> = { spread_deg: "°", headshot: "×", recoil: "×", reload: " s", proj_life: " s", proj_fuse: " s", proj_arm: " s", proj_return: " s", proj_split_time: " s", proj_home_cone: "°", ricochet_angle: "°", cone_area: "°", proj_split_spread: "°" };
/** settings whose values have words */
const WORDS: Record<string, string> = { class: "class", spread: "spread", projectile: "proj", effect: "effect", zoom: "zoom" };
/** a string when the words are missing is its key: then the value itself */
const word = (k: string, v: string) => {
  const t = wx(k);
  return !t || t.endsWith(k) ? v : t;
};
const label = (k: string) => word(`key.${k}`, "") || word(`layer.key.${k}`, "");
const n = (v: unknown) => String(Math.round(Number(v) * 1000) / 1000);
const rpm = (w: Weapon) => Math.round(60 / Math.max(0.03, w.rate));

/** The words for an edit ("" when there's nothing short to say). */
export function caption(a: Weapon, b: Weapon): string {
  const x = { ...a, ...(a.more ?? {}) } as Record<string, unknown>, y = { ...b, ...(b.more ?? {}) } as Record<string, unknown>;
  const k = [...new Set([...Object.keys(x), ...Object.keys(y)])].find((k) => !["more", "picked", "summary", "modes", "name", "display", "cost", "ammo_cost", "team", "hud"].includes(k) && JSON.stringify(x[k]) !== JSON.stringify(y[k]));
  if (!k) return "";
  if (k === "fire_mode") return `${wx(`mode.${b.fire_mode}`)}: ${["auto", "burst"].includes(b.fire_mode) ? tx("caption.rpm", { n: rpm(b) }) : tx("caption.onePress")}`;
  if (k === "rate") return tx("caption.rpmWas", { was: rpm(a), n: rpm(b) });
  const on = k.match(/^on_(\w+)/);
  if (on) return `${word(`trg.${on[1]}`, on[1])}: ${parseBehaviors(String(y[k] ?? "")).map((p) => word(`bh.${p.kind}`, p.kind)).join(", ") || tx("caption.nothing")}`;
  const l = k === "spread_deg" ? tx("caption.spread") : label(k);
  if (!l || /^(model_|snd_|fx_|pattern|base|proj_model)/.test(k)) return l;
  if (WORDS[k]) return `${l}: ${word(`${WORDS[k]}.${y[k]}`, String(y[k]))}`;
  const num = (v: unknown) => v === undefined || v === "" || Number.isFinite(Number(v));
  if (!num(x[k]) || !num(y[k])) return l;
  const u = UNIT[k] ?? "";
  // (a setting with no value yet was at its default, which isn't always 0)
  return x[k] === undefined || x[k] === "" ? `${l}: ${n(y[k])}${u}` : y[k] === undefined || y[k] === "" ? l : tx("caption.to", { label: l, a: n(x[k]) + u, b: n(y[k]) + u });
}
