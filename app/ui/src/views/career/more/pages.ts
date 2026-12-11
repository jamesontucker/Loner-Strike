// The Career additions' pages (mockups v6): each opens inside a tab of the career (that tab stays lit).
// Open one with `openMore(openTab, "m-thread", threadId)`; the page reads its argument with `moreArg()`.
export const MORE_PAGES = {
  "m-site": "clan",
  "m-custom": "clan",
  "m-gear": "clan",
  "m-cabinet": "clan",
  "m-scrapbook": "clan",
  "m-forum": "league",
  "m-thread": "league",
  "m-rivalsite": "league",
  "m-rivals": "league",
  "m-claim": "league",
  "m-cup": "league",
  "m-hltv": "week",
  "m-life": "team",
  "m-transfers": "team",
  "m-make": "team",
  "m-pickup": "locker",
  "m-world": "settings",
} as const;
export type MoreTab = keyof typeof MORE_PAGES;
export const isMore = (t: string): t is MoreTab => t in MORE_PAGES;
/** the tab a page belongs to (lit in the strip), or the tab itself */
export const parentTab = (t: string): string => (isMore(t) ? MORE_PAGES[t] : t);

const ARG = "ls.career.more.arg";
export function moreArg(): string {
  try {
    return localStorage.getItem(ARG) ?? "";
  } catch {
    return "";
  }
}
export function openMore(openTab: (t: never) => void, page: MoreTab, arg = "") {
  try {
    localStorage.setItem(ARG, arg);
  } catch {
    /* private window: the page shows its first item */
  }
  (openTab as (t: MoreTab) => void)(page);
}
