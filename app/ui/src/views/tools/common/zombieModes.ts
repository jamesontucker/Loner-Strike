// 2.0 (UX audit C): the zombie modes offer what the studios make through Zombie Plague's own menus,
// not /class or /weapons (docs/CLASSES.md gm_lsczp, docs/WEAPONS.md gm_lswzp). "zombie" runs ZP
// 4.3; "zp5" (ZP Advanced) and "ze" (Zombie Escape) run ZP 5.0.
import { tr, type Vars } from "../../../i18n";

export const ZOMBIE_MODES = ["zombie", "zp5", "ze"];
export const isZombieMode = (id: string) => ZOMBIE_MODES.includes(id);
const zp5 = (id: string) => id === "zp5" || id === "ze";
const t = (k: string, v?: Vars) => tr(`toolsCommon:zp.${k}`, v);

type Named = { id: string; name: string };
const names = (ms: Named[]) => ms.map((m) => m.name).join(", ");

/** How a class reaches players in the zombie modes among `modes` ("" when none of them is one).
 *  side "zombie": a ZP zombie class; otherwise ZP 5.0's human class menu, or (ZP 4.3) /class for humans. */
export function zombieClassHow(side: string, modes: Named[]): string {
  const zs = modes.filter((m) => isZombieMode(m.id));
  if (!zs.length) return "";
  if (side === "zombie") return t("classZombie", { modes: names(zs) });
  const five = zs.filter((m) => zp5(m.id));
  const four = zs.filter((m) => !zp5(m.id));
  return [five.length ? t("classHuman5", { modes: names(five) }) : "", four.length ? t("classHuman4", { modes: names(four) }) : ""].filter(Boolean).join(" ");
}

/** How a weapon reaches players in the zombie modes among `modes`: a ZP extra item ("" when none). */
export function zombieWeaponHow(modes: Named[]): string {
  const zs = modes.filter((m) => isZombieMode(m.id));
  return zs.length ? t("weapon", { modes: names(zs) }) : "";
}

/** A how-line with the zombie modes' own way: theirs alone when every mode is one, else both. */
export const withZombie = (usual: string, zombie: string, allZombie: boolean) => (!zombie ? usual : allZombie ? zombie : `${usual} ${zombie}`);
