// P5: the entity form's asset buttons (Unreal's asset picker): beside a model, sprite or sound
// key, "Choose…" opens a searchable list of that kind with thumbnails, ↗ shows the file in the
// Content Browser, and "Use selected" takes what's picked there.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { EmptyImport, ImportBar, ImportZone, ProjectFilesGroup, useAssetImport, useFocusRefresh } from "../common/AssetImport"; // T1fix: asset pickers
import { assetList, keyValue, revealAsset, sameAsset, spriteUrl, useBrowser, used, type AssetItem, type AssetKind } from "./contentApi";
import { cachedThumb, modelThumb } from "./modelThumbs";
import { showPanel } from "./dockState";
import { dragging } from "./extras";
import "./p5.css";
import { tr } from "../../../i18n";

function SmallThumb({ a }: { a: AssetItem }) {
  const [url, setUrl] = useState(() => (a.kind === "model" ? cachedThumb(a) : undefined));
  useEffect(() => {
    if (a.kind !== "model" || url !== undefined) return;
    let live = true;
    void modelThumb(a).then((u) => live && setUrl(u));
    return () => {
      live = false;
    };
  }, [a, url]);
  if (a.kind === "sprite") return <img className="p5-ap-thumb" src={spriteUrl(a)} alt="" loading="lazy" />;
  if (a.kind === "sound") return <span className="p5-ap-thumb p5-cb-sound" aria-hidden="true">♪</span>;
  return url ? <img className="p5-ap-thumb" src={url} alt="" /> : <span className="p5-ap-thumb">{url === null ? "" : <span className="spinner" aria-hidden="true" />}</span>;
}

/** A key field that takes a file dragged from the Content Browser (its tile's drag id,
 *  "asset:<kind>:<folder>:<path>", is known while dragging through extras' `dragging`). */
export function useAssetDrop(kind: AssetKind | null, set: (v: string) => void) {
  const [hot, setHot] = useState(false);
  const fits = () => {
    const id = dragging.current?.id ?? "";
    const m = /^asset:(model|sprite|sound):[^:]+:(.+)$/.exec(id);
    return m && m[1] === kind ? m[2] : null;
  };
  if (!kind) return { hot: false, props: {} };
  return {
    hot,
    props: {
      onDragOver: (e: React.DragEvent) => {
        if (!fits()) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = "copy";
        if (!hot) setHot(true);
      },
      onDragLeave: () => setHot(false),
      onDrop: (e: React.DragEvent) => {
        const path = fits();
        setHot(false);
        if (!path) return;
        e.preventDefault();
        e.stopPropagation();
        const a = { kind: kind as AssetKind, path };
        set(keyValue(a));
        used(a);
      },
    },
  };
}

/** The buttons for one key: `value` now, `set` writes the key. */
export function AssetButtons({ kind, value, set, label }: { kind: AssetKind; value: string; set: (v: string) => void; label: string }) {
  const [open, setOpen] = useState(false);
  const selected = useBrowser((s) => s.selected);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    // (the rename dialog of an import is outside: it doesn't close the list)
    const away = (e: PointerEvent) => !box.current?.contains(e.target as Node) && !(e.target as HTMLElement).closest?.('[role="alertdialog"]') && setOpen(false);
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc);
    };
  }, [open]);
  const fits = selected?.kind === kind;
  return (
    <span className="p5-ap" ref={box}>
      <button type="button" className="btn small" aria-haspopup="listbox" aria-expanded={open} title={tr(`editor:assetPicker.pickFromGame.${kind}`)} onClick={() => setOpen(!open)}>
        {tr("editor:assetPicker.choose")}
      </button>
      <button
        type="button"
        className="btn small icon"
        aria-label={tr("editor:assetPicker.showInTheContentBrowser", { label })}
        title={tr("editor:assetPicker.showItInTheContent")}
        disabled={!value.trim()}
        onClick={() => {
          showPanel("content");
          revealAsset(kind, kind === "sound" && !/^sound\//i.test(value.trim()) ? `sound/${value.trim()}` : value.trim());
        }}
      >
        ↗
      </button>
      <button
        type="button"
        className="btn small"
        disabled={!fits}
        title={fits ? tr("editor:assetPicker.usePickedInTheContent", { path: selected!.path }) : tr(`editor:assetPicker.pickInContentFirst.${kind}`)}
        onClick={() => {
          if (!selected) return;
          set(keyValue(selected));
          used(selected);
        }}
      >
        {tr("editor:assetPicker.useSelected")}
      </button>
      {open && (
        <Chooser
          kind={kind}
          value={value}
          onPick={(a) => {
            set(keyValue(a));
            used(a);
            setOpen(false);
          }}
        />
      )}
    </span>
  );
}

function Chooser({ kind, value, onPick }: { kind: AssetKind; value: string; onPick: (a: AssetItem) => void }) {
  const [items, setItems] = useState<AssetItem[] | null>(null);
  const [q, setQ] = useState("");
  const [n, setN] = useState(0);
  useEffect(() => {
    let live = true;
    void assetList(kind, n > 0).then((r) => live && setItems(r.items));
    return () => {
      live = false;
    };
  }, [kind, n]);
  // T1fix: Import… (or a file dropped here) and your map projects' files go into the game, then picked
  const rescan = useCallback(() => setN((x) => x + 1), []);
  useFocusRefresh(rescan);
  const imp = useAssetImport(kind, (path) => onPick({ kind, path, folder: "", name: path.replace(/^.*\//, ""), size: 0, source: "mine", page: null }), rescan);
  const shown = useMemo(() => {
    const words = q.toLowerCase().split(/\s+/).filter(Boolean);
    return (items ?? []).filter((a) => words.every((w) => a.path.toLowerCase().includes(w))).slice(0, 150);
  }, [items, q]);
  return (
    <div className="p5-ap-pop" role="dialog" aria-label={tr(`editor:assetPicker.chooseKind.${kind}`)}>
      <ImportZone imp={imp}>
      <input autoFocus type="search" placeholder={tr(`editor:contentBrowser.searchIn.${kind}`)} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr(`editor:contentBrowser.searchIn.${kind}`)} />
      <ImportBar kind={kind} imp={imp} onRefresh={rescan} />
      {!items ? (
        <p className="small-note muted" role="status">
          <span className="spinner" aria-hidden="true" /> {tr("editor:assetPicker.readingTheGamesFolders")}
        </p>
      ) : !shown.length ? (
        <EmptyImport kind={kind} imp={imp} />
      ) : (
        <ul role="listbox" aria-label={`${kind}s`}>
          {shown.map((a) => (
            <li key={`${a.folder}/${a.path}`} role="option" aria-selected={sameAsset(value, a)}>
              <button type="button" onClick={() => onPick(a)} title={a.path}>
                <SmallThumb a={a} />
                <span className="p5-ap-name">{a.path.replace(/^(models|sprites|sound)\//, "")}</span>
                <span className="muted small-note">{a.source === "game" ? "game" : a.source === "downloaded" ? a.page?.name ?? "downloaded" : a.source}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      <ProjectFilesGroup kind={kind} q={q} imp={imp} />
      </ImportZone>
    </div>
  );
}
