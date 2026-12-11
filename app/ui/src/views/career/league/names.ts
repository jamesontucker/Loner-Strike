// A division's name: a league of your own names its tiers (career/custom.rs), else the ladder's own.
import type { T } from "../../../i18n";
import type { Career } from "../types";

const DIVS = ["open", "main", "premier", "invite"];

export function divName(t: T, c: Pick<Career, "customLeague"> | undefined, division: string | undefined) {
  const d = division || "open";
  const tiers = c?.customLeague?.tiers;
  if (tiers?.length) {
    const i = Math.min(Math.max(0, DIVS.indexOf(d)), tiers.length - 1);
    if (tiers[i]?.name) return tiers[i].name;
  }
  return t(`ladder.divisions.${d}`);
}
