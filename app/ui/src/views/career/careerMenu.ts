// Career's menu (careerux): inside a career, the clan's pages live in the app's own sidebar, under
// the Career hub (HubNav's CareerMenu), instead of tabs, pill strips and top-bar buttons. Career.tsx
// publishes what the menu shows here; the sidebar reads it and calls back to move.
import { create } from "zustand";

export type MenuSub = { id: string; label: string; count?: number };
export type MenuItem = { id: string; /** where the item opens, when not its own page (Clan: the fund) */ go?: string; label: string; icon: string; count?: number; subs?: MenuSub[]; divider?: boolean };

type CareerMenuState = {
  /** inside a career: the menu shows; outside (the careers list, New career): it doesn't */
  inside: boolean;
  clan?: { name: string; tag: string; colors?: string[]; logo?: unknown };
  /** "Spring 2004 · week 5 · 4th in Open" */
  line?: string;
  fund?: string;
  items: MenuItem[];
  /** the page you're on, and the menu item it belongs to */
  current: string;
  parent: string;
  go: (id: string) => void;
  switchCareer: () => void;
  openFund?: () => void;
  /** the result the "why" page shows (won, lost or tied): its breadcrumb says How you won / Why you lost */
  whyOutcome?: "won" | "lost" | "tied";
  set: (s: Partial<CareerMenuState>) => void;
};

export const useCareerMenu = create<CareerMenuState>((set) => ({
  inside: false,
  items: [],
  current: "",
  parent: "",
  go: () => {},
  switchCareer: () => {},
  set: (s) => set(s),
}));

/** The Career item (the sidebar's hub, the phone's tab) pressed while you're already in Career:
 *  inside a career it goes to the careers list, the section's own first page, like every other
 *  hub's item goes to its first page. True when it did. */
export function careersFromInside(): boolean {
  const m = useCareerMenu.getState();
  if (!m.inside) return false;
  m.switchCareer();
  return true;
}
