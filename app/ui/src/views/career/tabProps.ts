// What every Career tab gets from Career.tsx.
import type { View } from "./types";
import type { Tab } from "./parts";
export type TabProps = { view: View; setView: (v: View) => void; openTab: (t: Tab) => void };
