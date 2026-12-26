// A slider's number, typed (2.0.1, asked on Discord: "anything with numbers should be editable with
// keyboard/numpad too, not just sliders"). NumBox is the small box that stands where a slider's
// number was shown; NumberSlider is a slider with one beside it.
//
// The box:
// - shows the value (times `scale`, with `suffix` after it) and takes typing, the numpad and paste
//   ("1,5" and "50 %" read as 1.5 and 50);
// - Up/Down step it (Shift: ten steps, PageUp/PageDown too); a step is sent at once, through
//   `onStep` (default `onChange`);
// - what's typed is sent only on Enter or leaving the box, through `onChange`, fitted into min..max
//   and onto the `snap` grid; Escape puts the value back; anything that isn't a number goes back
//   to the last good value (never NaN);
// - is named by `label` (the setting's own name) and opens the number keypad on a phone.
import { useRef, useState, type ChangeEvent, type CSSProperties, type FocusEvent, type KeyboardEvent, type ReactNode } from "react";

export type NumBoxProps = {
  /** the setting's value, in its own units (null or NaN: the box is empty) */
  value: number | null | undefined;
  /** a typed value, on Enter or leaving the box: fitted, snapped, and only when it differs */
  onChange: (n: number) => void;
  /** an arrow-key step (default onChange): a call site whose slider saves after a quiet moment can pass its slider handler */
  onStep?: (n: number) => void;
  min: number;
  max: number;
  /** one arrow step, in the setting's units (default 1) */
  step?: number;
  /** the grid a typed number is put onto (default `step`; 0: none) */
  snap?: number;
  /** Shift+arrow and PageUp/Down, in the setting's units (default ten steps) */
  bigStep?: number;
  /** shown = value × scale (1 → 100 shows a share as a percentage) */
  scale?: number;
  /** decimals shown (default: the step's) */
  digits?: number;
  /** keep the trailing zeros ("12.0"); without it 0.30 shows as 0.3 */
  fixed?: boolean;
  /** after the number: %, °, s, ×, u/s … */
  suffix?: ReactNode;
  /** the setting's name (the box's accessible name) */
  label: string;
  /** what a screen reader says for the value (as the slider's aria-valuetext) */
  valueText?: string;
  id?: string;
  className?: string;
  disabled?: boolean;
  busy?: boolean;
  describedBy?: string;
  /** e2e hook */
  testId?: string;
};

const decimals = (n: number) => {
  // (0.05 * 100 is 5.000000000000001: six places is plenty for a step)
  const s = String(Number(Number.isFinite(n) ? n.toFixed(6) : 0));
  return Math.min(4, (s.split(".")[1] ?? "").length);
};

/** The first number in what was typed or pasted: "1,5" → 1.5, "50 %" → 50, "−3" → -3; null when none. */
export function readNumber(s: string): number | null {
  const m = s.replace(/[\u2212\u2013]/g, "-").replace(/\s/g, "").match(/[-+]?(\d+([.,]\d*)?|[.,]\d+)/);
  if (!m) return null;
  const n = Number(m[0].replace(",", "."));
  return Number.isFinite(n) ? n : null;
}

/** n fitted into lo..hi and onto the grid from lo by `grid` (in shown units), rounded to `d` decimals */
export function fitNumber(n: number, lo: number, hi: number, grid: number, d: number): number {
  let v = Math.min(hi, Math.max(lo, n));
  if (grid > 0) {
    v = lo + Math.round((v - lo) / grid) * grid;
    // (a grid point past the top: the one below it)
    if (v > hi + 1e-9) v -= grid;
    v = Math.min(hi, Math.max(lo, v));
  }
  return Number(v.toFixed(d));
}

export function NumBox({ value, onChange, onStep, min, max, step = 1, snap, bigStep, scale = 1, digits, fixed, suffix, label, valueText, id, className, disabled, busy, describedBy, testId }: NumBoxProps) {
  // what's typed, while it's being typed (null: the box shows the value)
  const [draft, setDraft] = useState<string | null>(null);
  const picked = useRef(false);
  const d = digits ?? Math.max(decimals(step * scale), decimals(min * scale));
  const lo = Number((Math.min(min, max) * scale).toFixed(6));
  const hi = Number((Math.max(min, max) * scale).toFixed(6));
  const grid = (snap ?? step) * scale;
  const ok = value != null && Number.isFinite(value);
  const shown = ok ? Number((value * scale).toFixed(d)) : null;
  const text = (n: number) => (fixed ? n.toFixed(d) : String(Number(n.toFixed(d))));
  /** a shown number back in the setting's units ((0.1 * 3 is 0.30000000000000004: what's sent is the number shown) */
  const back = (n: number) => Number((n / scale).toFixed(Math.min(8, d + decimals(scale) + 2)));
  const finish = () => {
    if (draft === null) return;
    setDraft(null);
    const n = readNumber(draft);
    if (n === null) return;
    const v = fitNumber(n, lo, hi, grid, d);
    if (v !== shown) onChange(back(v));
  };
  const stepBy = (by: number) => {
    const from = (draft !== null ? readNumber(draft) : null) ?? shown ?? lo;
    const onGrid = grid > 0 && Math.abs(by / grid - Math.round(by / grid)) < 1e-6;
    const v = fitNumber(from + by, lo, hi, onGrid ? grid : 0, d);
    setDraft(null);
    if (v !== shown) (onStep ?? onChange)(back(v));
  };
  const key = (e: KeyboardEvent<HTMLInputElement>) => {
    const one = step * scale;
    const big = (bigStep ?? step * 10) * scale;
    const moves: Record<string, number> = { ArrowUp: e.shiftKey ? big : one, ArrowDown: -(e.shiftKey ? big : one), PageUp: big, PageDown: -big };
    if (e.key in moves) {
      e.preventDefault();
      stepBy(moves[e.key]);
    } else if (e.key === "Enter") {
      if (draft !== null) e.preventDefault();
      finish();
    } else if (e.key === "Escape" && draft !== null) {
      // (only what was typed: the sheet or dialog around stays open)
      e.preventDefault();
      e.stopPropagation();
      setDraft(null);
    }
  };
  // wide enough for the longest number it can hold
  const chars = Math.max(lo.toFixed(d).length, hi.toFixed(d).length, 1);
  const style = { "--nsl-ch": `${chars}ch` } as CSSProperties;
  return (
    <span className={`nsl-box${className ? ` ${className}` : ""}`} style={style}>
      <input
        id={id}
        type="text"
        className="nsl-input"
        // (a minus sign isn't on a phone's decimal keypad)
        inputMode={lo < 0 ? "text" : "decimal"}
        enterKeyHint="done"
        autoComplete="off"
        spellCheck={false}
        role="spinbutton"
        aria-label={label}
        aria-valuemin={lo}
        aria-valuemax={hi}
        aria-valuenow={shown ?? undefined}
        aria-valuetext={valueText}
        aria-busy={busy || undefined}
        aria-describedby={describedBy}
        data-testid={testId}
        disabled={disabled}
        value={draft ?? (shown === null ? "" : text(shown))}
        onChange={(e: ChangeEvent<HTMLInputElement>) => setDraft(e.target.value)}
        // (focused, it's all selected, so what's typed takes its place; a click's mouse-up would undo that)
        onFocus={(e: FocusEvent<HTMLInputElement>) => ((picked.current = true), e.currentTarget.select())}
        onMouseUp={(e) => {
          if (picked.current) e.preventDefault();
          picked.current = false;
        }}
        onBlur={finish}
        onKeyDown={key}
      />
      {suffix != null && suffix !== "" && <span className="nsl-unit" aria-hidden="true">{suffix}</span>}
    </span>
  );
}

export type NumberSliderProps = Omit<NumBoxProps, "id" | "testId"> & {
  /** the slider's own ends, when they're narrower than what can be typed (the box goes min..max) */
  bottom?: number;
  top?: number;
  /** the slider's id (a <label htmlFor> names it) */
  id?: string;
  /** the slider moved: by default the same as a typed value */
  onSlide?: (n: number) => void;
  /** the slider let go (pointer up, a key up): for a call site that saves only then */
  onRelease?: () => void;
  /** the box's name, when it isn't the slider's (an existing "… number" label) */
  boxLabel?: string;
  /** the slider has its own label element, so it takes no aria-label */
  labelled?: boolean;
  /** wraps the two in a span with this class; without it they're two siblings in the call site's layout */
  wrap?: string;
  sliderClassName?: string;
  boxClassName?: string;
  testId?: string;
};

/** A slider with its number box beside it. */
export function NumberSlider({ bottom, top, id, onSlide, onRelease, boxLabel, labelled, wrap, sliderClassName, boxClassName, testId, ...box }: NumberSliderProps) {
  const { value, min, max, step = 1, scale = 1, label, valueText, disabled, busy, describedBy, onChange } = box;
  const s0 = bottom ?? min;
  const s1 = top ?? max;
  const ok = value != null && Number.isFinite(value);
  const slide = onSlide ?? onChange;
  const sliderKeys = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"];
  const tidy = (n: number) => Number((n / scale).toFixed(8));
  const parts = (
    <>
      <input
        id={id}
        type="range"
        className={sliderClassName}
        min={s0 * scale}
        max={s1 * scale}
        step={step * scale}
        value={ok ? Math.min(Math.max(value, s0), s1) * scale : s0 * scale}
        aria-label={labelled ? undefined : label}
        aria-valuetext={valueText}
        aria-busy={busy || undefined}
        aria-describedby={describedBy}
        disabled={disabled}
        data-testid={testId}
        onChange={(e) => slide(tidy(Number(e.target.value)))}
        onPointerUp={onRelease}
        onKeyUp={onRelease ? (e) => sliderKeys.includes(e.key) && onRelease() : undefined}
      />
      <NumBox {...box} label={boxLabel ?? label} className={boxClassName} testId={testId ? `${testId}-box` : undefined} />
    </>
  );
  return wrap ? <span className={wrap}>{parts}</span> : parts;
}
