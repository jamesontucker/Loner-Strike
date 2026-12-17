// Parity A: the Vertex tool's extra actions in the tool bar: Merge corners (the picked corners
// of a brush become one) and how to split an edge or a face.
import { useMemo, useState } from "react";
import { mergePickedCorners } from "./extrude";
import { useEditor } from "./store";
import { pickedInvalid, setAllowInvalid, triangulate, useExtras } from "./extrasStore";
import { tr } from "../../../i18n";
import { keyName } from "../../../i18n/keys";

const MAC = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

export function VertexActions() {
  const verts = useEditor((s) => s.verts);
  const [busy, setBusy] = useState(false);
  const counts = new Map<number, number>();
  for (const v of verts) counts.set(v.brush, (counts.get(v.brush) ?? 0) + 1);
  const can = [...counts.values()].some((n) => n >= 2);
  // 2.0: J.A.C.K.'s way: moves may bend faces (an invalid solid), then Triangulate fixes it
  const allow = useExtras((s) => s.allowInvalid);
  // (asked again whenever the map's invalid solids or the picks change)
  const invalidIds = useEditor((s) => (s.doc?.brushes ?? []).filter((b) => b.invalid).map((b) => b.id).join(","));
  const picked = useEditor((s) => s.sel.brushes.join(",") + "|" + s.verts.map((v) => v.brush).join(","));
  const invalid = useMemo(() => pickedInvalid(), [invalidIds, picked]); // eslint-disable-line react-hooks/exhaustive-deps
  const [tri, setTri] = useState(false);
  return (
    <>
      <label className="editor-check" title={tr("editor:vertexActions.allowInvalidTip")}>
        <input type="checkbox" data-testid="allow-invalid" checked={allow} onChange={(e) => setAllowInvalid(e.target.checked)} /> {tr("editor:vertexActions.allowInvalid")}
      </label>
      <button
        type="button"
        className="btn small"
        data-testid="triangulate"
        disabled={!invalid.length || tri}
        title={invalid.length ? tr("editor:vertexActions.triangulateTip") : tr("editor:vertexActions.triangulateNone")}
        onClick={async () => {
          setTri(true);
          try {
            await triangulate(invalid);
          } finally {
            setTri(false);
          }
        }}
      >
        {tri ? (
          <>
            <span className="spinner" aria-hidden="true" /> {tr("editor:vertexActions.triangulating")}
          </>
        ) : (
          tr("editor:vertexActions.triangulate")
        )}
      </button>
      <button
        type="button"
        className="btn small"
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
