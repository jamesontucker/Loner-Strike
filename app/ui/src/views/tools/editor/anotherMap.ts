// Per-map page state (a terrain at hand, a ramp being edited, the bots' heat map...) belongs to the
// map it was made on. `onAnotherMap` runs a reset when another map opens: the document id changes
// from one open map to another (New, Open, Import...). Not for the first map, and not while none
// is open (a map closed and opened again keeps its state until another one opens).

import { useEditor } from "./store";

export function onAnotherMap(reset: (now: number, before: number) => void): () => void {
  let seen: number | null = useEditor.getState().doc?.docId ?? null;
  return useEditor.subscribe((s) => {
    const id = s.doc?.docId;
    if (id == null || id === seen) return;
    const before = seen;
    seen = id;
    if (before != null) reset(id, before);
  });
}

/** The open map's document id now (null: none open). */
export const openDocId = () => useEditor.getState().doc?.docId ?? null;
