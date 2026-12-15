// A number field that takes typing the way a person types: a minus sign first, a cleared field,
// a number on its way to the one they want. (c13 Windows bench B-W2: the Terrain corners turned
// a typed "-" into 0, because the field was read back as a number on every key: Chromium gives
// "" for a lone "-", and Number("") is 0; a field holding 512 could run up to the 4096 limit
// while a digit was added.)
//
// While the field is being typed in, what's typed stays as it is. A finite number inside min..max
// (and whole, when it has to be) goes to `onChange` right away, so what it changes follows along;
// anything else waits for Enter or leaving the field, where it's fitted into min..max (or the field
// goes back to the value it had, when what's there isn't a number).
import { useState, type ChangeEvent, type FocusEvent, type InputHTMLAttributes, type KeyboardEvent } from "react";

type Base = Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "onChange" | "type" | "min" | "max">;

export type NumInputProps = Base & {
  value: number | null | undefined;
  /** a number typed or stepped to: inside min..max, and whole when `whole` */
  onChange: (n: number) => void;
  min?: number;
  max?: number;
  /** whole numbers only (rounded when the field is left) */
  whole?: boolean;
  /** an emptied field means "none" (Auto): called then. Without it, an empty field goes back to the value. */
  onEmpty?: () => void;
  /** only on Enter or leaving the field, not while typing (for a change that's sent somewhere) */
  commitOnBlur?: boolean;
};

const parse = (s: string): number | null => {
  if (s.trim() === "") return null;
  const n = Number(s);
  return Number.isFinite(n) ? n : null;
};

export function NumInput({ value, onChange, min, max, whole, onEmpty, commitOnBlur, onBlur, onKeyDown, ...rest }: NumInputProps) {
  // what's typed, while the field is being typed in (null: it shows the value)
  const [draft, setDraft] = useState<string | null>(null);
  const fits = (n: number) => (min == null || n >= min) && (max == null || n <= max) && (!whole || Number.isInteger(n));
  const fit = (n: number) => {
    let v = whole ? Math.round(n) : n;
    if (min != null) v = Math.max(min, v);
    if (max != null) v = Math.min(max, v);
    return v;
  };
  /** Enter or leaving the field: what's typed, fitted; an empty or half-typed field ("-") goes back */
  const finish = (el: HTMLInputElement) => {
    if (draft === null) return;
    const n = parse(draft);
    if (n !== null) {
      const v = fit(n);
      if (v !== value) onChange(v);
    } else if (draft.trim() === "" && !el.validity.badInput && onEmpty && value != null) {
      onEmpty();
    }
    setDraft(null);
  };
  const change = (e: ChangeEvent<HTMLInputElement>) => {
    const s = e.target.value;
    setDraft(s);
    if (commitOnBlur) return;
    const n = parse(s);
    if (n !== null && fits(n)) {
      if (n !== value) onChange(n);
    } else if (s === "" && !e.target.validity.badInput && onEmpty && value != null) {
      onEmpty();
    }
  };
  const shown = draft ?? (value == null || !Number.isFinite(value) ? "" : String(value));
  return (
    <input
      {...rest}
      type="number"
      min={min}
      max={max}
      value={shown}
      onChange={change}
      onBlur={(e: FocusEvent<HTMLInputElement>) => {
        finish(e.currentTarget);
        onBlur?.(e);
      }}
      onKeyDown={(e: KeyboardEvent<HTMLInputElement>) => {
        if (e.key === "Enter") finish(e.currentTarget);
        else if (e.key === "Escape" && draft !== null) setDraft(null);
        onKeyDown?.(e);
      }}
    />
  );
}
