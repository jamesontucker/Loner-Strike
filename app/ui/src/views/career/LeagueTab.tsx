// The League tab (mockup v5 09-league): the table, the road, the ladder, the world.
import { League } from "./parts";
import type { TabProps } from "./tabProps";

export default function LeagueTab({ view, setView }: TabProps) {
  return <League view={view} setView={setView} />;
}
