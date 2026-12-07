// One picker for every field that names a weapon: the stock ones and this game's custom weapons
// (Weapon Studio, as lsw:<name>). Game Mode Studio's Give Weapon and weapon table cells, the
// map editor's weapon spawners and pickups, and anything else that hands out a weapon by name.

import { useQuery } from "@tanstack/react-query";
import { tryGet } from "./api";
import { tr } from "../../../i18n";

export type CustomWeapon = { name: string; display: string; item?: boolean; model?: string };

/** The floor models of this game's custom weapons and items, by name (the map editor draws them
 *  where a spawner hands one out): filled as the list is read. */
export const customModels = new Map<string, string>();

/** This game's custom weapons and items (empty while loading or when the game isn't set up). */
export function useCustomWeapons(): CustomWeapon[] {
  const q = useQuery({
    queryKey: ["tools", "weapons", "names"],
    queryFn: async ({ signal }) => {
      const r = await tryGet<{ weapons: CustomWeapon[] }>("/api/tools/weapons/names", signal);
      for (const w of r?.weapons ?? []) if (w.model) customModels.set(w.name, w.model);
      return r;
    },
    staleTime: 15_000,
  });
  return Array.isArray(q.data?.weapons) ? q.data!.weapons : [];
}

/** A custom weapon's value in a field ("lsw:<name>"), and the name back out of one. */
export const customValue = (name: string) => `lsw:${name}`;
export const customName = (v: string) => (v.startsWith("lsw:") ? v.slice(4) : null);

/**
 * A select of the stock weapons (`stock`: [value, label]) then "Your weapons". A value that's a
 * custom weapon this game doesn't have stays listed, marked, so nothing is lost silently.
 */
export function WeaponPicker({ value, stock, onChange, label, className = "st-field" }: { value: string; stock: [string, string][]; onChange: (v: string) => void; label: string; className?: string }) {
  const custom = useCustomWeapons();
  const missing = customName(value) && !custom.some((c) => customValue(c.name) === value) ? value : null;
  return (
    <select className={className} aria-label={label} value={value} onChange={(e) => onChange(e.target.value)}>
      <optgroup label={tr("toolsCommon:weaponPicker.stock")}>
        {stock.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </optgroup>
      {(custom.length > 0 || missing) && (
        <optgroup label={tr("toolsCommon:weaponPicker.yours")}>
          {custom.map((c) => (
            <option key={c.name} value={customValue(c.name)}>
              {c.item ? tr("toolsCommon:weaponPicker.item", { name: c.display || c.name }) : c.display || c.name}
            </option>
          ))}
          {missing && <option value={missing}>{tr("toolsCommon:weaponPicker.missing", { name: customName(missing) })}</option>}
        </optgroup>
      )}
    </select>
  );
}

/** A select of this game's custom weapons only (Game Mode Studio's custom weapon nodes), as
 *  lsw:<name>; `empty` is what no weapon means there. A plain name (typed by hand, or an agent's)
 *  is shown as that weapon. */
export function CustomWeaponPicker({ value, onChange, label, empty, className = "st-field" }: { value: string; onChange: (v: string) => void; label: string; empty: string; className?: string }) {
  const custom = useCustomWeapons();
  const at = value && !customName(value) ? customValue(value) : value;
  const missing = at && !custom.some((c) => customValue(c.name) === at) ? at : null;
  return (
    <select className={className} aria-label={label} value={at} onChange={(e) => onChange(e.target.value)}>
      <option value="">{empty}</option>
      {custom.map((c) => (
        <option key={c.name} value={customValue(c.name)}>
          {c.item ? tr("toolsCommon:weaponPicker.item", { name: c.display || c.name }) : c.display || c.name}
        </option>
      ))}
      {missing && <option value={missing}>{tr("toolsCommon:weaponPicker.missing", { name: customName(missing) ?? "" })}</option>}
    </select>
  );
}
