// 2.0 (J.A.C.K.'s background image): a picture behind a flat view (a floor plan, a screenshot to
// build over) with its size, place and strength, saved with the project. The dialog sets them
// (each change is one undo step in the app; changes in a row on one view fold into one), and each
// flat pane draws its view's picture behind the grid.

import { useEffect, useMemo, useRef, useState } from "react";
import * as THREE from "three";
import { useThree } from "@react-three/fiber";
import { ROOT_ROTATION, type Vec3 } from "../viewer/coords";
import { DialogSection, EditorDialog, Field } from "./EditorDialog";
import { backgroundUrl, MAX_PICTURE_BYTES, type Background, type FlatViewId } from "./editorApi";
import { editBackground, useExtras } from "./extrasStore";
import { flatAxes } from "./FlatHandles";
import { useEditor } from "./store";
import { tr } from "../../../i18n";
import { NumBox } from "../../../numberSlider";

const VIEWS: FlatViewId[] = ["top", "front", "side"];
const AXES: Record<FlatViewId, [string, string]> = { top: ["X", "Y"], front: ["X", "Z"], side: ["Y", "Z"] };

/** The picture behind one flat pane (in GoldSrc units, under the scene's root rotation). */
export function BackgroundPicture({ view, bounds }: { view: FlatViewId; bounds: [Vec3, Vec3] }) {
  const bg = useEditor((s) => s.doc?.editor?.backgrounds?.find((b) => b.view === view) ?? null);
  const invalidate = useThree((s) => s.invalidate);
  const [tex, setTex] = useState<THREE.Texture | null>(null);
  const key = bg?.picture ?? null;
  useEffect(() => {
    if (!key) return setTex(null);
    let dead = false;
    new THREE.TextureLoader().load(
      backgroundUrl(key),
      (t) => {
        if (dead) return t.dispose();
        t.colorSpace = THREE.SRGBColorSpace;
        t.anisotropy = 4;
        setTex(t);
        invalidate();
      },
      undefined,
      () => !dead && setTex(null),
    );
    return () => {
      dead = true;
    };
  }, [key, invalidate]);
  useEffect(() => () => tex?.dispose(), [tex]);
  const { axis, u, v } = flatAxes(view);
  // behind the grid (which is 64 units behind the map), so brushes and the grid draw over it
  const depth = view === "front" ? bounds[1][axis] + 96 : bounds[0][axis] - 96;
  const geo = useMemo(() => {
    if (!bg?.width || !bg.height) return null;
    const hw = (bg.width * bg.scale) / 2;
    const hh = (bg.height * bg.scale) / 2;
    const g = new THREE.BufferGeometry();
    const pos: number[] = [];
    // the picture's top left at (middle - half width, middle + half height): unmirrored on screen
    // (each flat view has its across axis to the right and its up axis up)
    for (const [a, b] of [
      [-hw, -hh],
      [hw, -hh],
      [hw, hh],
      [-hw, hh],
    ]) {
      const p: Vec3 = [0, 0, 0];
      p[u] = bg.offset[0] + a;
      p[v] = bg.offset[1] + b;
      p[axis] = depth;
      pos.push(...p);
    }
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute([0, 0, 1, 0, 1, 1, 0, 1], 2));
    g.setIndex([0, 1, 2, 0, 2, 3]);
    return g;
  }, [bg?.width, bg?.height, bg?.scale, bg?.offset, u, v, axis, depth]);
  useEffect(() => () => geo?.dispose(), [geo]);
  useEffect(() => invalidate(), [bg?.opacity, bg?.visible, geo, invalidate]);
  if (!bg || !bg.visible || !tex || !geo) return null;
  return (
    <group rotation={ROOT_ROTATION}>
      <mesh geometry={geo} renderOrder={-3} frustumCulled={false} raycast={() => null}>
        <meshBasicMaterial map={tex} transparent opacity={bg.opacity} depthWrite={false} side={THREE.DoubleSide} toneMapped={false} />
      </mesh>
    </group>
  );
}

/** View > Background pictures…: a picture per flat view, its size, place and strength. */
export function BackgroundDialog() {
  const open = useExtras((s) => s.bgOpen);
  if (!open) return null;
  return <BackgroundEditor onClose={() => useExtras.getState().set({ bgOpen: false })} />;
}

/** `inputMin`: the spinner's own floor, when it isn't `min` (U-073: steps count from it, so a
 *  scale's 0.01 floor would make 1 step to 1.01; the field still refuses below `min`). */
function NumberField({ label, hint, value, onCommit, step, min, max, inputMin, testid }: { label: string; hint?: string; value: number; onCommit: (n: number) => void; step: number; min?: number; max?: number; inputMin?: number; testid: string }) {
  const [text, setText] = useState(String(value));
  const [err, setErr] = useState<string | null>(null);
  useEffect(() => setText(String(Math.round(value * 1000) / 1000)), [value]);
  const commit = () => {
    const n = Number(text);
    if (!Number.isFinite(n) || (min != null && n < min) || (max != null && n > max)) return setErr(tr("editor:extras.bg.badNumber", { min: min ?? "", max: max ?? "" }));
    setErr(null);
    if (n !== value) onCommit(n);
  };
  return (
    <Field label={label} hint={hint} error={err}>
      {(id) => (
        <input
          id={id}
          data-testid={testid}
          type="number"
          inputMode="decimal"
          step={step}
          min={inputMin ?? min}
          max={max}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              commit();
            }
          }}
        />
      )}
    </Field>
  );
}

function BackgroundEditor({ onClose }: { onClose: () => void }) {
  const [view, setView] = useState<FlatViewId>(() => {
    const v = useEditor.getState().view;
    return v === "3d" ? "top" : v;
  });
  const bg: Background | null = useEditor((s) => s.doc?.editor?.backgrounds?.find((b) => b.view === view) ?? null);
  const all = useEditor((s) => s.doc?.editor?.backgrounds ?? []);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const file = useRef<HTMLInputElement>(null);
  const [opacity, setOpacity] = useState(bg ? bg.opacity : 0.5);
  useEffect(() => setOpacity(bg ? bg.opacity : 0.5), [bg?.opacity, view]); // eslint-disable-line react-hooks/exhaustive-deps
  const [ax, ay] = AXES[view];

  const run = async (label: string, body: Parameters<typeof editBackground>[0]) => {
    setBusy(label);
    setError(null);
    try {
      const r = await editBackground(body);
      if (r.error) setError(r.error);
    } finally {
      setBusy(null);
    }
  };
  const pick = async (f: File | undefined) => {
    if (!f) return;
    setError(null);
    // (said at once: a picture over the app's limit isn't sent at all)
    if (f.size > MAX_PICTURE_BYTES) {
      setError(tr("editor:extras.bg.tooBig", { size: Math.round(f.size / (1 << 20)) }));
      if (file.current) file.current.value = "";
      return;
    }
    setBusy("load");
    try {
      const r = await editBackground({ view, action: "load" }, f);
      if (r.error) setError(r.error);
    } catch {
      setError(tr("editor:extras.bg.couldntRead"));
    } finally {
      setBusy(null);
      if (file.current) file.current.value = "";
    }
  };
  const set = (p: Partial<Pick<Background, "scale" | "offset" | "opacity" | "visible">>) => void run("set", { view, action: "set", ...p });

  return (
    <EditorDialog title={tr("editor:extras.bg.title")} subtitle={tr("editor:extras.bg.subtitle")} size="md" onClose={onClose} error={error} footerNote={tr("editor:extras.bg.footer")}>
      <div className="seg" role="group" aria-label={tr("editor:extras.bg.whichView")}>
        {VIEWS.map((v) => (
          <button key={v} type="button" aria-pressed={view === v} data-testid={`bg-view-${v}`} onClick={() => setView(v)}>
            {tr(`editor:extras.bg.view.${v}`)}
            {all.some((b) => b.view === v) ? " •" : ""}
          </button>
        ))}
      </div>
      <input ref={file} type="file" accept="image/png,image/jpeg,image/bmp,image/webp,.tga" hidden data-testid="bg-file" onChange={(e) => void pick(e.target.files?.[0])} />
      {!bg ? (
        <DialogSection>
          <p className="small-note">{tr("editor:extras.bg.none", { view: tr(`editor:extras.bg.view.${view}`) })}</p>
          <p>
            <button type="button" className="btn primary small" data-testid="bg-load" disabled={!!busy} onClick={() => file.current?.click()}>
              {busy === "load" ? (
                <>
                  <span className="spinner" aria-hidden="true" /> {tr("editor:extras.bg.loading")}
                </>
              ) : (
                tr("editor:extras.bg.load")
              )}
            </button>
          </p>
        </DialogSection>
      ) : (
        <>
          <DialogSection
            title={bg.name || tr("editor:extras.bg.picture")}
            aside={
              <span className="small-note muted">
                {tr("editor:extras.bg.size", { w: bg.width ?? 0, h: bg.height ?? 0, uw: Math.round((bg.width ?? 0) * bg.scale), uh: Math.round((bg.height ?? 0) * bg.scale) })}
              </span>
            }
          >
            <img className="bg-thumb" src={backgroundUrl(bg.picture)} alt="" style={{ maxWidth: "100%", maxHeight: 140, objectFit: "contain", opacity: bg.visible ? 1 : 0.4 }} />
          </DialogSection>
          <DialogSection cols={2}>
            <NumberField label={tr("editor:extras.bg.scale")} hint={tr("editor:extras.bg.scaleHint")} value={bg.scale} step={0.25} min={0.01} inputMin={0} max={64} testid="bg-scale" onCommit={(n) => set({ scale: n })} />
            <Field label={tr("editor:extras.bg.opacity")} hint={tr("editor:extras.bg.opacityHint")}>
              {(id) => (
                <span className="row">
                  <input
                    id={id}
                    data-testid="bg-opacity"
                    type="range"
                    min={0}
                    max={100}
                    value={Math.round(opacity * 100)}
                    onChange={(e) => setOpacity(Number(e.target.value) / 100)}
                    onPointerUp={() => opacity !== bg.opacity && set({ opacity })}
                    onKeyUp={() => opacity !== bg.opacity && set({ opacity })}
                  />
                  <NumBox value={opacity} min={0} max={1} step={0.01} scale={100} suffix="%" label={tr("editor:extras.bg.opacity")} testId="bg-opacity-box" onChange={(n) => (setOpacity(n), n !== bg.opacity && set({ opacity: n }))} />
                </span>
              )}
            </Field>
            <NumberField label={tr("editor:extras.bg.middle", { axis: ax })} hint={tr("editor:extras.bg.middleHint")} value={bg.offset[0]} step={16} min={-65536} max={65536} testid="bg-x" onCommit={(n) => set({ offset: [n, bg.offset[1]] })} />
            <NumberField label={tr("editor:extras.bg.middle", { axis: ay })} hint={tr("editor:extras.bg.middleHint")} value={bg.offset[1]} step={16} min={-65536} max={65536} testid="bg-y" onCommit={(n) => set({ offset: [bg.offset[0], n] })} />
          </DialogSection>
          <div className="row wrap">
            <label className="editor-check">
              <input type="checkbox" data-testid="bg-visible" checked={bg.visible} onChange={(e) => set({ visible: e.target.checked })} /> {tr("editor:extras.bg.show")}
            </label>
            <span className="push" />
            {busy && busy !== "load" && (
              <span className="small-note muted" role="status">
                <span className="spinner" aria-hidden="true" /> {tr("editor:extras.bg.saving")}
              </span>
            )}
            <button type="button" className="btn small" data-testid="bg-change" disabled={!!busy} onClick={() => file.current?.click()}>
              {busy === "load" ? (
                <>
                  <span className="spinner" aria-hidden="true" /> {tr("editor:extras.bg.loading")}
                </>
              ) : (
                tr("editor:extras.bg.change")
              )}
            </button>
            <button type="button" className="btn small danger" data-testid="bg-remove" disabled={!!busy} onClick={() => void run("remove", { view, action: "remove" })}>
              {tr("editor:extras.bg.remove")}
            </button>
          </div>
        </>
      )}
    </EditorDialog>
  );
}
