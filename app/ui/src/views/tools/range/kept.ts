// A choice remembered on this computer (a distance, what the target does).
import { useState } from "react";

export function useKept<T>(key: string, first: T, ok: (v: unknown) => boolean): [T, (v: T) => void] {
  const [v, set] = useState<T>(() => {
    try {
      const s = JSON.parse(localStorage.getItem(`ls.range.${key}`) ?? "null");
      return ok(s) ? (s as T) : first;
    } catch {
      return first;
    }
  });
  return [
    v,
    (n: T) => {
      set(n);
      try {
        localStorage.setItem(`ls.range.${key}`, JSON.stringify(n));
      } catch {
        /* not kept */
      }
    },
  ];
}
