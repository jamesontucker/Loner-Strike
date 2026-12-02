// Parity A: the Vertex tool's extra actions in the tool bar: Merge corners (the picked corners
// of a brush become one) and how to split an edge or a face.
import { useState } from "react";
import { mergePickedCorners } from "./extrude";
import { useEditor } from "./store";
import { tr } from "../../../i18n";
import { keyName } from "../../../i18n/keys";

const MAC = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

export function VertexActions() {
  const verts = useEditor((s) => s.verts);
  const [busy, setBusy] = useState(false);
  const counts = new Map<number, number>();
  for (const v of verts) counts.set(v.brush, (counts.get(v.brush) ?? 0) + 1);
  const can = [...counts.values()].some((n) => n >= 2);
  return (
    <>
      <button
        type="button"
        disabled={!can || busy}
        title={tr("editor:vertexActions.thePickedCorners")}
        onClick={async () => {
          setBusy(true);
          try {
            await mergePickedCorners();
          } finally {
            setBusy(false);
          }
        }}
      >
        {busy ? (
          <>
            <span className="spinner" aria-hidden="true" /> {tr("editor:vertexActions.merging")}
          </>
        ) : (
          tr("editor:vertexActions.mergeCorners")
        )}
      </button>
      <span className="muted">{tr("editor:vertexActions.keyDragToSplit", { key: MAC ? "⌘" : keyName("Ctrl") })}</span>
    </>
  );
}
