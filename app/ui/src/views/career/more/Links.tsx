// The way into the Career additions' pages from their tab: a short strip of links, only for the
// Living world features that are on (Settings > Living world and events).
import type { TabProps } from "../tabProps";
import { MORE_PAGES, type MoreTab } from "./pages";

/** the Living world feature a page needs (none: always there) */
const NEEDS: Partial<Record<MoreTab, string>> = { "m-site": "site", "m-gear": "gear", "m-forum": "site", "m-claim": "claims", "m-cup": "cups", "m-hltv": "hltv", "m-life": "life", "m-transfers": "transfers", "m-pickup": "pickup" };
/** pages opened from another page, not from the strip */
const INNER: MoreTab[] = ["m-custom", "m-thread", "m-rivalsite"];

export const featureOn = (view: TabProps["view"], f: string) => view.more?.world.features.find((x) => x.id === f)?.on ?? false;

export function morePagesFor(view: TabProps["view"], tab: string): MoreTab[] {
  if (!view.more) return [];
  return (Object.keys(MORE_PAGES) as MoreTab[]).filter((p) => MORE_PAGES[p] === tab && !INNER.includes(p) && (!NEEDS[p] || featureOn(view, NEEDS[p]!)));
}

/** (careerux) The pages that used to sit in a pill strip on their tab are in the career's menu in
 *  the sidebar now, under their item; the strip is gone. Kept as a component so the tabs don't change. */
export default function MoreLinks(_: Pick<TabProps, "view" | "openTab"> & { tab: string }) {
  return null;
}
