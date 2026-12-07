// What the studios share for someone new: "New…" as cards to start from (also the empty page), and
// the head over the preview (the name, the modes it's on in, what to do next).

import { Component, useId, type ReactNode } from "react";
import { useNav } from "../../../store";
import { BusyButton, Sheet } from "../../../ui";
import { MenuButton } from "./Menu";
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

/** The name of what's on show, where it's on, and the one thing to do next. */
export function StudioHead({ name, state, action }: { name: string; /** none: nothing to say yet */ state?: { text: string; on: boolean; onClick?: () => void } | null; action?: ReactNode }) {
  const body = state && (
    <>
      <i className="sk-dot" aria-hidden="true" />
      {state.text}
    </>
  );
  return (
    <header className="sk-head">
      <h3 title={name}>{name}</h3>
      {state &&
        (state.onClick ? (
          <button type="button" className={`sk-state${state.on ? " on" : ""}`} title={tx("kit.seeModes")} onClick={state.onClick}>
            {body}
          </button>
        ) : (
          <span className={`sk-state${state.on ? " on" : ""}`}>{body}</span>
        ))}
      {action && <div className="sk-act">{action}</div>}
    </header>
  );
}

/** What a studio's head says and offers (both work alike): the modes it's on in, then Try it, Turn it
 *  on or Start a game, whichever comes next. */
export function useHead({ modes, onIn, part, saved, live, loaded, busy, trying, server, texts, onModes, onTurnOn, onTry }: {
  /** this game's modes (none yet: not read) */
  modes: { id: string; name: string }[] | null;
  onIn: { id: string; name: string }[];
  /** only another weapon's: no mode needed */
  part?: boolean;
  saved: boolean;
  live?: { running: boolean; plugin?: boolean };
  /** the running map has it */
  loaded: boolean;
  busy: boolean;
  trying: boolean;
  server?: boolean;
  texts: { saveFirst: string; changeMap: string; noPlugin: string; notRunning: string; trying: string; turningOn: string };
  onModes: () => void;
  onTurnOn: (id: string) => void;
  onTry: () => void;
}) {
  const state = part
    ? { text: tx("kit.partOnly"), on: true }
    : !modes
      ? null
      : { on: onIn.length > 0, onClick: onModes, text: !onIn.length ? tx("kit.offAll") : onIn.length === modes.length ? tx("kit.onAll") : onIn.length === 1 ? tx("kit.onOne", { mode: onIn[0].name }) : tx("kit.onSome", { count: onIn.length }) };
  const off = (modes ?? []).filter((m) => !onIn.some((x) => x.id === m.id));
  const small = "btn small";
  const action =
    live?.running && live.plugin && loaded && saved ? (
      <BusyButton className={small} busy={trying} disabled={busy} label={tx("kit.try")} busyLabel={texts.trying} onClick={onTry} />
    ) : !saved ? (
      <WaitButton className={small} label={tx("kit.try")} why={texts.saveFirst} />
    ) : modes && !part && !onIn.length ? (
      <MenuButton className={`${small} primary`} icon={false} disabled={busy} label={busy ? texts.turningOn : tx("kit.turnOn")} items={off.map((m) => ({ label: m.name, onClick: () => onTurnOn(m.id) }))} />
    ) : live && !live.running && !server ? (
      <button type="button" className={small} title={texts.notRunning} onClick={() => useNav.getState().go("play")}>
        {tx("kit.play")}
      </button>
    ) : (
      <WaitButton className={small} label={tx("kit.try")} why={!live ? "…" : !live.running ? texts.notRunning : !live.plugin ? texts.noPlugin : texts.changeMap} />
    );
  return { state, action };
}

export type Step = { title: string; done: boolean; /** what it says, and what to press */ children: ReactNode };

/** The way into the game, step by step (the older head: Class Studio until it uses StudioHead). */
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
