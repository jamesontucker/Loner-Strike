// The Team tab (mockup v5 07-team, 08-kick): the five, the bench, who's looking for a clan.
import { Lineup, RolePanel } from "./parts";
import type { TabProps } from "./tabProps";

export default function Team({ view, setView }: TabProps) {
  const c = view.career;
  const next = c.nights.find((n) => n.state !== "done");
  return (
    <div className="stack">
      {view.next && next && <Lineup c={c} home={view.next.home} away={view.next.away} vs={next.vs} youPos={view.you_pos} youPlay={view.next.you_play !== false && view.role?.kind !== "coach"} />}
      {view.role && <RolePanel view={view} setView={setView} />}
    </div>
  );
}
