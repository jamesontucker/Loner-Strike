// The Clan tab (mockup v5 17-clan): name, tag, how you wear it, the logo editor.
import { Crest } from "./art";
import type { TabProps } from "./tabProps";

export default function ClanTab({ view }: TabProps) {
  const c = view.career;
  return (
    <section className="panel">
      <Crest clan={c.clan} size={120} />
      <h2>{c.clan.name}</h2>
    </section>
  );
}
