import { tr } from "../i18n";
import { SectionHead } from "../ui";
import { DocsLink } from "./DocsLink";

// What people can say to the bots (gm_botchat), its own section on the Bots page: a group's
// heading (misc:botCommands.group.<id>) and its examples (misc:botCommands.lines.<id>, comma
// separated; English is what the bots understand). Kept in step with clause_intent in
// plugins/scripting/gm_botchat.sma.
const GROUPS = ["moving", "time", "teamwork", "buying", "grenades", "callouts", "bomb", "questions", "games", "fun"];

/** `folded`: behind its own heading (your own game's AI & voice tab). */
export function BotCommands({ folded = false }: { folded?: boolean }) {
  const list = (
      <dl>
        {GROUPS.map((group) => (
          <div key={group}>
            <dt>{tr(`misc:botCommands.group.${group}`)}</dt>
            <dd>{tr(`misc:botCommands.lines.${group}`)}</dd>
          </div>
        ))}
      </dl>
  );
  if (folded) {
    return (
      <details className="advanced bot-commands talk-fold">
        <summary>{tr("misc:botCommands.title")}</summary>
        <p className="muted small-note">
          {tr("misc:botCommands.note")} <DocsLink to="talking-to-bots" what={tr("misc:botCommands.title")} />
        </p>
        {list}
      </details>
    );
  }
  return (
    <section className="bot-commands">
      <SectionHead
        docs="talking-to-bots"
        title={tr("misc:botCommands.title")}
        note={tr("misc:botCommands.note")}
      />
      {list}
    </section>
  );
}
