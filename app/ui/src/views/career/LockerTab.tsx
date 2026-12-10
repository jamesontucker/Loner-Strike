// The Locker room tab (mockup v5 16-locker-room): the clan's IRC, events, memories.
import { Locker } from "./parts";
import type { TabProps } from "./tabProps";

export default function LockerTab({ view, setView }: TabProps) {
  return <Locker c={view.career} setView={setView} talk={!!view.talk} />;
}
