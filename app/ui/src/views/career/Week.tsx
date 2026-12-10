// The Week tab (mockup v5 06-week): the week's nights, what's being played, results, reputation.
import { Week as WeekParts } from "./parts";
import type { TabProps } from "./tabProps";

export default function Week(p: TabProps) {
  return <WeekParts {...p} />;
}
