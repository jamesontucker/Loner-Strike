// The app keeps weapon, class and creature numbers as 32-bit floats, and JSON hands them over as
// the nearest 64-bit number: 2.45 arrives as 2.450000047683716 and 0.0955 as 0.09549999982118607.
// Shown in a number box that read "2.4500…" and "0.0949…" after a save. A 32-bit float has about
// 7 significant digits, so rounding to those gives back the number that was typed.

/** A number from the app's 32-bit floats, as typed (whole numbers and NaN pass through). */
export const f32 = (v: number): number => (Number.isFinite(v) && !Number.isInteger(v) ? Number(v.toPrecision(7)) : v);

/** The same for every number in a plain object, and in the objects of its arrays (a class's
 *  abilities). Strings and nested objects other than arrays of objects are left as they are. */
export function f32Fields<T extends object>(o: T): T {
  const out: Record<string, unknown> = { ...(o as Record<string, unknown>) };
  for (const [k, v] of Object.entries(out)) {
    if (typeof v === "number") out[k] = f32(v);
    else if (Array.isArray(v)) out[k] = v.map((x) => (x && typeof x === "object" && !Array.isArray(x) ? f32Fields(x as object) : typeof x === "number" ? f32(x) : x));
  }
  return out as T;
}
