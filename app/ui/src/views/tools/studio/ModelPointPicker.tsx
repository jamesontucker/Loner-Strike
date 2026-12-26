// Get Bone Position / Get Attachment Position (Y): the bones (by name) or attachments (by number)
// of the node's Model, read from the game by the app (GET /api/tools/studio/model-points).
import { useEffect, useState } from "react";
import { getJson } from "../../../api";
import { serverText, tr } from "../../../i18n";

type Points = { bones?: string[]; attachments?: { index: number; name: string; bone: string }[]; fallback?: boolean; error?: string };

export function ModelPointPicker({ kind, model, value, onChange }: { kind: "bone" | "attachment"; model: string; value: string | number; onChange: (v: string | number) => void }) {
  const [pts, setPts] = useState<Points | null>(null);
  useEffect(() => {
    let live = true;
    setPts(null);
    getJson<Points>(`/api/tools/studio/model-points?model=${encodeURIComponent(model || "models/player.mdl")}`)
      // (the app's own words, in the app's language: serverText)
      .then((p) => live && setPts(p.error ? { ...p, error: serverText(p) } : p))
      .catch(() => live && setPts({ get error() { return tr("studio:modelPointPicker.couldntReadTheModelsList"); } }));
    return () => {
      live = false;
    };
  }, [model]);
  if (!pts)
    return (
      <span className="st-muted">
        <span className="spinner" aria-hidden="true" />
        {tr("studio:modelPointPicker.readingTheModel")}
      </span>
    );
  if (kind === "bone") {
    const list = pts.bones ?? [];
    const cur = String(value);
    return (
      <>
        <select className="st-field" value={list.includes(cur) ? cur : ""} onChange={(e) => onChange(e.target.value)} aria-label={tr("studio:modelPointPicker.bone")}>
          <option value="">{list.length ? (cur && !list.includes(cur) ? tr("studio:modelPointPicker.notInThisModel", { point: cur }) : tr("studio:modelPointPicker.pickABone")) : pts.error ?? tr("studio:modelPointPicker.thisModelHasNoBones")}</option>
          {list.map((b) => (
            <option key={b} value={b}>
              {b}
            </option>
          ))}
        </select>
        {pts.fallback && <p className="st-side-help">{tr("studio:modelPointPicker.theStandardPlayerSkeleton")}</p>}
      </>
    );
  }
  const atts = pts.attachments ?? [];
  const cur = Number(value) || 0;
  return (
    <select className="st-field" value={String(cur)} onChange={(e) => onChange(Number(e.target.value))} aria-label={tr("studio:modelPointPicker.attachment")}>
      {atts.length === 0 && <option value={String(cur)}>{pts.error ?? (pts.fallback ? tr("studio:modelPointPicker.attachmentN", { n: cur }) : tr("studio:modelPointPicker.thisModelHasNoAttachments"))}</option>}
      {atts.map((a) => (
        <option key={a.index} value={String(a.index)}>
          {a.bone ? tr(a.name ? "studio:modelPointPicker.attachmentNamedOn" : "studio:modelPointPicker.attachmentOn", { n: a.index, name: a.name, bone: a.bone }) : tr(a.name ? "studio:modelPointPicker.attachmentNamed" : "studio:modelPointPicker.attachmentN", { n: a.index, name: a.name })}
        </option>
      ))}
    </select>
  );
}
