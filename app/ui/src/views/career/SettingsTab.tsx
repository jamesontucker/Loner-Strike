// Season settings (mockup v5 22-settings): recordings on disk and this career's settings.
import { RecordingsPanel } from "./parts";
import type { TabProps } from "./tabProps";

export default function SettingsTab({ view, setView }: TabProps) {
  return <div className="stack">{view.recordings && <RecordingsPanel view={view} setView={setView} />}</div>;
}
