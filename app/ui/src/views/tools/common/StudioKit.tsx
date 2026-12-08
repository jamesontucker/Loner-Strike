// What the studios share for someone new: "New…" as cards to start from (also the empty page), and
// the head over the preview (the name, the modes it's on in, what to do next).

import { Component, useId, type ReactNode } from "react";
import { useNav } from "../../../store";
import { BusyButton, Sheet } from "../../../ui";
import "./studiokit.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

/** A preview that fails says so in its own place: the form beside it, and what's unsaved in it, stay.
 *  It's tried again when `reset` changes. */
export class PreviewBoundary extends Component<{ reset: string; children: ReactNode }, { failed: string | null }> {
  state = { failed: null as string | null };
  static getDerivedStateFromError = () => ({ failed: "" });
  componentDidCatch(e: unknown) {
    console.error("preview:", e);
    this.setState({ failed: this.props.reset });
  }
  componentDidUpdate() {
    const f = this.state.failed;
    if (f && f !== this.props.reset) this.setState({ failed: null });
  }
  render() {
    if (this.state.failed === null) return this.props.children;
    return (
      <div className="sk-failed" role="alert">
        <p>{tx("kit.previewFailed")}</p>
        <button type="button" className="btn small" onClick={() => this.setState({ failed: null })}>
          {tx("kit.tryAgain")}
        </button>
      </div>
    );
  }
}

export type Starter = { id: string; title: string; text?: string; /** a row of its own */ wide?: boolean };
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
              <button key={c.id} type="button" className={`sk-card${c.wide ? " wide" : ""}`} data-starter={c.id} onClick={() => onPick(c.id)}>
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
      <div className="sheet-body">
        <div className="sk-sheet-head">
          <h2>{title}</h2>
          <button type="button" className="btn small" onClick={onClose}>
            {tx("kit.cancel")}
          </button>
        </div>
        {extra}
        <Starters groups={groups} onPick={onPick} />
      </div>
    </Sheet>
  );
}

/** A button that can't be pressed yet still takes the focus, and says why (hovered or focused). */
export function WaitButton({ label, why, className = "btn" }: { label: string; why: string; className?: string }) {
  const id = useId();
  return (
    <span className="sk-wait">
      <button type="button" className={className} aria-disabled="true" aria-describedby={id}>
        {label}
      </button>
      <span role="tooltip" id={id} className="sk-tip">
        {why}
      </span>
    </span>
  );
}

/** The modes something is on in, as a chip that opens them (both studios). */
export function ModesChip({ modes, onIn, pending, className = "", onClick }: { modes: { id: string }[]; onIn: { name: string }[]; /** not saved yet */ pending?: boolean; className?: string; onClick: () => void }) {
  return (
    <button type="button" className={`sk-state ${onIn.length ? "on" : ""} ${className}`} title={tx("kit.seeModes")} aria-haspopup="dialog" onClick={onClick}>
      <i className="sk-dot" aria-hidden="true" />
      {!onIn.length ? tx("kit.off") : onIn.length === modes.length ? tx("kit.onAll") : onIn.length === 1 ? tx("kit.onOne", { mode: onIn[0].name }) : tx("kit.onSome", { count: onIn.length })}
      {pending && ` ${tr("classes:where.onceSaved")}`}
    </button>
  );
}
/** The button beside it; the one thing to do while it's in none. */
export const AddToModes = ({ on, busy, className = "btn", onClick }: { on: boolean; busy: boolean; className?: string; onClick: () => void }) => (
  <button type="button" className={`${className}${on ? "" : " primary"}`} aria-haspopup="dialog" disabled={busy} onClick={onClick}>
    {tx("kit.turnOn")}
  </button>
);
/** Under them: that nobody can use it yet, or how players get it. */
export const ModesLine = ({ on, how }: { on: boolean; how: string }) => <p className={`sk-how${on ? "" : " off"}`}>{on ? how : tx("kit.offLine")}</p>;

/** The title's second row: what to know, and what's done to the open one itself (the save bar is for all of them). */
export function ItemRow({ name, full, busy, onDuplicate, onRemove, children }: { name: string; /** there can't be more of them */ full?: boolean; busy: boolean; /** none: not yours to change */ onDuplicate?: () => void; onRemove?: () => void; children?: ReactNode }) {
  return (
    <div className="sk-item">
      {children}
      {onDuplicate && onRemove && (
        <span className="sk-own">
          <button type="button" className="btn small" aria-label={tr("classes:duplicateOne", { name })} title={tr("classes:duplicateOne", { name })} disabled={busy || full} onClick={onDuplicate}>
            {tr("weapons:duplicate")}
          </button>
          <button type="button" className="btn small danger" title={tr("classes:removeOne", { name })} disabled={busy} onClick={onRemove}>
            {tr("classes:removeOne", { name })}
          </button>
        </span>
      )}
    </div>
  );
}

/** The name of what's on show, where it's on, and the one thing to do next. */
export function StudioHead({ name, state, action }: { name: string; state?: ReactNode; action?: ReactNode }) {
  return (
    <header className="sk-head">
      <h3 title={name}>{name}</h3>
      {state}
      {action && <div className="sk-act">{action}</div>}
    </header>
  );
}

/** What Weapon Studio's head says and offers: the modes it's on in, Add to modes…, then Try it or Start a
 *  game, whichever comes next. */
export function useHead({ modes, onIn, part, pending, saved, live, loaded, busy, trying, server, texts, onModes, onTry }: {
  /** this game's modes (none yet: not read) */
  modes: { id: string; name: string }[] | null;
  onIn: { id: string; name: string }[];
  /** only another weapon's: no mode needed */
  part?: boolean;
  /** its modes aren't saved yet */
  pending?: boolean;
  saved: boolean;
  live?: { running: boolean; plugin?: boolean };
  /** the running map has it */
  loaded: boolean;
  busy: boolean;
  trying: boolean;
  server?: boolean;
  texts: { saveFirst: string; changeMap: string; noPlugin: string; notRunning: string; trying: string };
  /** opens the modes to choose from */
  onModes: () => void;
  onTry: () => void;
}) {
  const state = part ? (
    <span className="sk-state on">
      <i className="sk-dot" aria-hidden="true" />
      {tx("kit.partOnly")}
    </span>
  ) : (
    modes && <ModesChip modes={modes} onIn={onIn} pending={pending} onClick={onModes} />
  );
  const small = "btn small";
  const next =
    live?.running && live.plugin && loaded && saved ? (
      <BusyButton className={small} busy={trying} disabled={busy} label={tx("kit.try")} busyLabel={texts.trying} onClick={onTry} />
    ) : modes && !part && !onIn.length ? null : !saved ? (
      <WaitButton className={small} label={tx("kit.try")} why={texts.saveFirst} />
    ) : live && !live.running && !server ? (
      <button type="button" className={small} title={texts.notRunning} onClick={() => useNav.getState().go("play")}>
        {tx("kit.play")}
      </button>
    ) : (
      <WaitButton className={small} label={tx("kit.try")} why={!live ? "…" : !live.running ? texts.notRunning : !live.plugin ? texts.noPlugin : texts.changeMap} />
    );
  const action = (
    <>
      {modes && !part && <AddToModes className={small} on={onIn.length > 0} busy={busy} onClick={onModes} />}
      {next}
    </>
  );
  return { state, action };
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
