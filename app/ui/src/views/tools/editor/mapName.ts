// P5 (QA4-A): the map name check the Compile panel says before a compile (the app checks the same:
// compile.rs map_name_problem). Tested by scripts/mapname.test.ts.
import { tr } from "../../../i18n";

/** A problem with a map name: a key in the editor catalog and its values. */
export type MapNameProblem = { key: string; vars?: Record<string, number | string> };

/** What's wrong with a map name (null = nothing; empty = the suggested one): the app's own check
 *  (compile.rs map_name_problem), said before a compile starts. P5 (QA4-A). */
export function mapNameProblem(n: string): MapNameProblem | null {
  if (!n) return null;
  if (!/^[A-Za-z0-9_-]{1,31}$/.test(n)) return { key: "editor:mapNameCheck.characters", vars: { max: 31 } };
  if (!/[A-Za-z0-9]/.test(n)) return { key: "editor:mapNameCheck.needsLetter" };
  if (/^(con|prn|aux|nul|com[0-9]|lpt[0-9])$/i.test(n)) return { key: "editor:mapNameCheck.windowsDevice" };
  return null;
}

/** The problem said in the app's language ("" = none). */
export const mapNameProblemText = (p: MapNameProblem | null) => (p ? tr(p.key, p.vars) : "");
