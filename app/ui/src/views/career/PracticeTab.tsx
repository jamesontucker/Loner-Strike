// The Practice tab (mockup v5 14-practice): finding scrims, the plans, who knows them.
import { Practice } from "./parts";
import type { TabProps } from "./tabProps";

export default function PracticeTab({ view, setView }: TabProps) {
  return <div className="stack">{view.knows && <Practice view={view} setView={setView} />}</div>;
}
