// One picker for every field that names a player class (Class Studio): Game Mode Studio's Set
// Class and the class events' filter, and the mode panel's Classes list. It lists this game's
// classes (your own and installed ones, gb<id>_<name>); a class this game doesn't have stays
// listed, marked, so nothing is lost silently.

import { useQuery } from "@tanstack/react-query";
import { tryGet } from "./api";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type ClassName = { name: string; display: string; team: string; side?: string; role?: string };

/** This game's classes (empty while loading or when the game isn't set up). */
export function useClassNames(): ClassName[] {
  const q = useQuery({
    queryKey: ["tools", "classes", "names"],
    queryFn: ({ signal }) => tryGet<{ classes: ClassName[] }>("/api/tools/classes/names", signal),
    staleTime: 15_000,
  });
  return Array.isArray(q.data?.classes) ? q.data!.classes : [];
}

/** A select of this game's classes; `empty` is what no class means there ("Any class", "None"). */
export function ClassPicker({ value, onChange, label, empty, className = "st-field" }: { value: string; onChange: (v: string) => void; label: string; empty: string; className?: string }) {
  const all = useClassNames();
  const missing = value && !all.some((c) => c.name === value) ? value : null;
  return (
    <select className={className} aria-label={label} value={value} onChange={(e) => onChange(e.target.value)}>
      <option value="">{empty}</option>
      {all.map((c) => (
        <option key={c.name} value={c.name}>
          {c.display && c.display !== c.name ? `${c.display} (${c.name})` : c.name}
        </option>
      ))}
      {missing && <option value={missing}>{tx("classPicker.missing", { name: missing })}</option>}
    </select>
  );
}

/** "Add a class…": appends one of this game's classes to a space-separated list (a map entity's
 *  classes key). Nothing shows when the game has no classes yet. */
export function ClassListAdd({ value, onChange, label, className = "" }: { value: string; onChange: (v: string) => void; label: string; className?: string }) {
  const all = useClassNames();
  const have = value.split(/[\s,]+/).filter(Boolean);
  const free = all.filter((c) => !have.includes(c.name));
  if (!free.length) return null;
  return (
    <select className={className} aria-label={label} value="" onChange={(e) => e.target.value && onChange([...have, e.target.value].join(" "))}>
      <option value="">{label}</option>
      {free.map((c) => (
        <option key={c.name} value={c.name}>
          {c.display && c.display !== c.name ? `${c.display} (${c.name})` : c.name}
        </option>
      ))}
    </select>
  );
}
