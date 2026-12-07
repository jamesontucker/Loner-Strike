// A sprite, sound or model picked from the game's files: the button says what's picked (a sprite with
// its picture, a sound with Play), and opens a list to search, with Import…, Make sprite… and a box
// to type a path in. Sounds are named from inside sound/, the way the game reads them.

import { useCallback, useEffect, useMemo, useState } from "react";
import { assetList, keyValue, spriteUrl, type AssetItem } from "../editor/contentApi";
import { playSound } from "../creatures/Pickers";
import { EmptyImport, ImportBar, ImportZone, ProjectFilesGroup, useAssetImport, useFocusRefresh, type ImportKind } from "./AssetImport";
import { Popover } from "./Popover";
import { matches, searchWords } from "./search";
import "../creatures/creatures.css";
import "./filepick.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

/** where the game looks for a file */
const FOLDERS = ["cstrike", "cstrike_downloads", "czero", "valve"];

/** A sprite's first picture (nothing when the game doesn't have it). `folder`: where it is, if known. */
export function SpriteThumb({ path, folder, className = "fp-thumb" }: { path: string; folder?: string; className?: string }) {
  const list = folder ? [folder] : FOLDERS;
  const [i, setI] = useState(0);
  useEffect(() => setI(0), [path, folder]);
  if (!path || i >= list.length) return <span className={className} aria-hidden="true" />;
  return <img className={className} loading="lazy" alt="" src={spriteUrl({ folder: list[i], path })} onError={() => setI(i + 1)} />;
}

export function FilePick({ kind, value, label, empty, spriteSize, adding, onChange }: {
  kind: ImportKind;
  value: string;
  /** what it's for, for a screen reader */
  label: string;
  /** shown while nothing is picked */
  empty: string;
  spriteSize?: [number, number];
  /** a list's "Add…": it keeps no value of its own */
  adding?: boolean;
  onChange: (v: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");
  const [typed, setTyped] = useState("");
  const [items, setItems] = useState<AssetItem[] | null>(null);
  const [fetching, setFetching] = useState(false);
  const load = useCallback(
    (fresh: boolean) => {
      setFetching(true);
      void assetList(kind, fresh).then((r) => {
        setItems(Array.isArray(r.items) ? r.items : []);
        setFetching(false);
      });
    },
    [kind],
  );
  useEffect(() => {
    if (open && !items) load(false);
    if (open) setTyped(value);
  }, [open]); // eslint-disable-line react-hooks/exhaustive-deps
  const rescan = useCallback(() => load(true), [load]);
  useFocusRefresh(useCallback(() => open && load(true), [open, load]));
  const take = (v: string) => {
    onChange(v);
    setOpen(false);
    setQ("");
  };
  const imp = useAssetImport(kind, (path) => take(keyValue({ kind, path })), rescan);
  const shown = useMemo(() => {
    const w = searchWords(q);
    return (items ?? []).filter((a) => matches(w, a.path)).slice(0, 120);
  }, [items, q]);
  const short = value.replace(/^(models|sprites|sound)\//, "");
  return (
    <div className="fp" {...imp.dropProps}>
      <span className="cs-pop-anchor fp-anchor">
        <button type="button" className={adding ? "btn small" : "btn fp-btn"} aria-label={adding ? label : `${label}: ${short || empty}`} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
          {kind === "sprite" && !adding && value && <SpriteThumb path={value} />}
          <span className="fp-name">{adding ? empty : short || empty}</span>
          {!adding && <span aria-hidden="true">▾</span>}
        </button>
        <Popover open={open} onClose={() => setOpen(false)} label={label}>
          <ImportZone imp={imp}>
            <input className="search" type="search" autoFocus placeholder={tx(`assetKind.${kind}.search`)} value={q} aria-label={tx(`assetKind.${kind}.search`)} onChange={(e) => setQ(e.target.value)} />
            <ImportBar kind={kind} imp={imp} onRefresh={rescan} refreshing={fetching} spriteSize={spriteSize} />
            {!items ? (
              <p className="muted" role="status">
                <span className="spinner" aria-hidden="true" /> {tx("readingGamesFolders")}
              </p>
            ) : (
              <ul className="cs-pop-list">
                {shown.map((a) => {
                  const v = keyValue(a);
                  return (
                    <li key={`${a.folder}/${a.path}`} className="cs-pop-sound">
                      {kind === "sound" && (
                        <button type="button" className="cs-chip-btn" aria-label={tx("kit.playFile", { file: v })} onClick={() => playSound(v)}>
                          ▶
                        </button>
                      )}
                      <button type="button" className={`cs-pick${v === value ? " on" : ""}`} title={a.path} onClick={() => take(v)}>
                        {kind === "sprite" && <SpriteThumb path={a.path} folder={a.folder} />}
                        <span>{a.path.replace(/^(models|sprites|sound)\//, "")}</span>
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
            {items && shown.length === 0 && <EmptyImport kind={kind} imp={imp} />}
            <ProjectFilesGroup kind={kind} q={q} imp={imp} />
            <form
              className="fp-type"
              onSubmit={(e) => {
                e.preventDefault();
                take(typed.trim());
              }}
            >
              <input className="search mono" value={typed} placeholder={tx("kit.orType")} aria-label={tx("kit.orType")} onChange={(e) => setTyped(e.target.value)} />
              <button type="submit" className="btn small" disabled={typed.trim() === value}>
                {tx("kit.use")}
              </button>
            </form>
          </ImportZone>
        </Popover>
      </span>
      {!adding && value && (
        <>
          {kind === "sound" && (
            <button type="button" className="btn small" aria-label={tx("kit.playFile", { file: short })} onClick={() => playSound(value)}>
              ▶
            </button>
          )}
          <button type="button" className="btn small" aria-label={tx("kit.takeOut", { name: short })} title={tx("kit.takeOut", { name: short })} onClick={() => onChange("")}>
            ×
          </button>
        </>
      )}
    </div>
  );
}
