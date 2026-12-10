// The Scouting tab (mockup v5 15-scouting): the next opponent and players you look at.
import { ScoutReport } from "./parts";
import type { TabProps } from "./tabProps";

export default function Scouting({ view }: TabProps) {
  return <div className="stack">{view.scout && <ScoutReport c={view.career} s={view.scout} />}</div>;
}
