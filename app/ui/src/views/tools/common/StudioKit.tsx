// What the studios share for someone new: "New…" as cards to start from (also the empty page), and
// the line that says how far what's on show has come (saved, in a mode, in the game).

import { type ReactNode } from "react";
import { Sheet } from "../../../ui";
import "./studiokit.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type Starter = { id: string; title: string; text?: string };
export type StarterGroup = { title?: string; cards: Starter[] };

/** Ready-made ones to copy, as cards. */
export function Starters({ groups, onPick }: { groups: StarterGroup[]; onPick: (id: string) => void }) {
  return (
    <div className="sk-groups">
      {groups.filter((g) => g.cards.length).map((g, i) => (
        <section key={i} aria-label={g.title}>
          {g.title && <h4>{g.title}</h4>}
          <div className="sk-cards">
            {g.cards.map((c) => (
              <button key={c.id} type="button" className="sk-card" data-starter={c.id} onClick={() => onPick(c.id)}>
                <strong>{c.title}</strong>
                {c.text && <span>{c.text}</span>}
              </button>
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}

export function NewSheet({ title, groups, extra, onPick, onClose }: { title: string; groups: StarterGroup[]; /** above the cards */ extra?: ReactNode; onPick: (id: string) => void; onClose: () => void }) {
  return (
    <Sheet label={title} onClose={onClose} className="sheet sk-sheet">
      <h2>{title}</h2>
      {extra}
      <Starters groups={groups} onPick={onPick} />
      <div className="row">
        <button type="button" className="btn" onClick={onClose}>
          {tx("kit.cancel")}
        </button>
      </div>
    </Sheet>
  );
}

export type Step = { title: string; done: boolean; /** what it says, and what to press */ children: ReactNode };

/** The way into the game, step by step: a tick on what's done. */
export function GameSteps({ steps }: { steps: Step[] }) {
  return (
    <ol className="sk-steps" aria-label={tx("kit.steps")}>
      {steps.map((s, i) => (
        <li key={i} className={s.done ? "done" : ""} data-done={s.done}>
          <span className="sk-step-n" aria-hidden="true">
            {s.done ? "✓" : i + 1}
          </span>
          <div>
            <strong>
              {s.title}
              {s.done && <span className="sr-only"> {tx("kit.done")}</span>}
            </strong>
            {s.children}
          </div>
        </li>
      ))}
    </ol>
  );
}

/** Mode ids picked from the game's modes, as chips (a "modes" field: empty is every mode). */
export function ModesField({ value, modes, label, empty, onChange }: { value: string; modes: { id: string; name: string }[]; label: string; empty: string; onChange: (v: string) => void }) {
  const list = value.split(/[\s,]+/).filter(Boolean);
  const name = (id: string) => modes.find((m) => m.id === id)?.name ?? id;
  return (
    <div className="ws-sounds">
      {list.length === 0 && <span className="cs-label-note">{empty}</span>}
      {list.map((id) => (
        <span key={id} className="ws-chip">
          <span>{name(id)}</span>
          <button type="button" className="link inline" aria-label={tx("kit.takeOut", { name: name(id) })} onClick={() => onChange(list.filter((x) => x !== id).join(" "))}>
            ×
          </button>
        </span>
      ))}
      <select value="" aria-label={label} onChange={(e) => e.target.value && onChange([...list, e.target.value].join(" "))}>
        <option value="">{tx("kit.addMode")}</option>
        {modes.filter((m) => !list.includes(m.id)).map((m) => (
          <option key={m.id} value={m.id}>
            {m.name}
          </option>
        ))}
      </select>
    </div>
  );
}
