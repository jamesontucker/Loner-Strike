// Share cards for things made in the studios: a weapon, a creature (with a picture of its 3D
// preview when there is one).
import { tr } from "../i18n";
import type { Creature } from "../views/tools/creatures/creaturesApi";
import type { Weapon } from "../views/tools/weapons/weaponsApi";
import { canvasIn, card, type Pair } from "./cards";

const F = (k: string) => tr(`share:facts.${k}`);
const num = (v: number, d = 0) => (Number.isFinite(v) ? (d ? v.toFixed(d) : Math.round(v).toLocaleString("en-US")) : "-");

export function weaponCard(w: Weapon, preview: Element | null | undefined) {
  const kind = [w.class ? tr(`weapons:class.${w.class}`) : "", w.fire_mode ? tr(`weapons:mode.${w.fire_mode}`) : ""].filter(Boolean).join(" · ");
  const facts: Pair[] = [[F("damage"), num(w.damage)]];
  if (w.rate > 0) facts.push([F("rpm"), num(60 / w.rate)]);
  if (w.clip > 0) facts.push([F("clip"), num(w.clip)]);
  if (w.headshot > 0) facts.push([F("headshot"), `×${num(w.headshot, w.headshot % 1 ? 1 : 0)}`]);
  const main = canvasIn(preview);
  return card("weapon", { name: w.display || w.name, kind, facts }, main ? { images: { main } } : {});
}

export function creatureCard(c: Creature, preview: Element | null | undefined) {
  const facts: Pair[] = [[F("health"), num(c.hp)], [F("speed"), num(c.speed)]];
  if (c.damage > 0) facts.push([F("damage"), num(c.damage)]);
  const main = canvasIn(preview);
  return card("creature", { name: c.display || c.name, kind: c.category, facts }, main ? { images: { main } } : {});
}
