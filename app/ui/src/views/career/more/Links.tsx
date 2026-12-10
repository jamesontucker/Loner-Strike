// The way into the Career additions' pages from their tab: a short strip of links, only for the
// Living world features that are on (Settings > Living world and events).
import { useT } from "../../../i18n";
import type { TabProps } from "../tabProps";
import { MORE_PAGES, openMore, type MoreTab } from "./pages";

/** the Living world feature a page needs (none: always there) */
const NEEDS: Partial<Record<MoreTab, string>> = { "m-site": "site", "m-gear": "gear", "m-forum": "site", "m-claim": "claims", "m-cup": "cups", "m-hltv": "hltv", "m-life": "life", "m-transfers": "transfers", "m-pickup": "pickup" };
/** pages opened from another page, not from the strip */
const INNER: MoreTab[] = ["m-custom", "m-thread", "m-rivalsite"];

export const featureOn = (view: TabProps["view"], f: string) => view.more?.world.features.find((x) => x.id === f)?.on ?? false;

export function morePagesFor(view: TabProps["view"], tab: string): MoreTab[] {
  if (!view.more) return [];
  return (Object.keys(MORE_PAGES) as MoreTab[]).filter((p) => MORE_PAGES[p] === tab && !INNER.includes(p) && (!NEEDS[p] || featureOn(view, NEEDS[p]!)));
}

export default function MoreLinks({ view, openTab, tab }: Pick<TabProps, "view" | "openTab"> & { tab: string }) {
  const { t } = useT("career");
  const pages = morePagesFor(view, tab);
  if (!pages.length) return null;
  return (
    <nav className="more-links" aria-label={t("moreLinks.label")}>
      {pages.map((p) => (
        <button key={p} type="button" className="btn" data-more-link={p} onClick={() => openMore(openTab as never, p)}>
          {t(`moreLinks.${p}`)}
        </button>
      ))}
    </nav>
  );
}
