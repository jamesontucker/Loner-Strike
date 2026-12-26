// The prefab library (Content > Prefabs): your own prefabs and the starter ones, with search.
// Drag a row onto the map (a see-through box shows where it lands) or press Place and click
// (R turns it a quarter, Shift keeps placing, Esc stops). Prefabs stand on floors, hang from
// ceilings and face out of walls, corner on the grid. Save what's picked as a prefab (a
// picture of it from the 3D view becomes its thumbnail), share one as a package for Tools >
// Community, or add one from a file. Rows never clip: names and details shorten with "…" and
// show in full on hover; the less used actions are in the row's ⋯ menu.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import * as api from "./editorApi";
import type { Prefab } from "./editorApi";
import { DialogSection, EditorDialog, Field } from "./EditorDialog";
import { selectionIds } from "./EditorScene";
import { dragging, snapshot, useP4 } from "./extras";
import { PREFAB_MIME } from "./P4Scene";
import { selectionBounds, useEditor } from "./store";
import "./p4.css";
import "./p5.css";
import { CommunityChip, CommunityLink, communityPrefab, OriginTag, useCommunity, useOrigins } from "../community/chip";
import { serverList, serverText, splitList, tr } from "../../../i18n";

const AUTHOR_KEY = "ls.editor.prefabAuthor";

function savedAuthor() {
  try {
    return localStorage.getItem(AUTHOR_KEY) ?? "";
  } catch {
    return "";
  }
}

/** Every word of the search somewhere in the name, tags, textures or author (any case; _ and - don't matter). */
function matches(p: Prefab, q: string) {
  const norm = (s: string) => s.toLowerCase().replace(/[_-]+/g, " ");
  const hay = norm([p.name, serverText(p, "name"), p.author, p.description, serverText(p, "description"), ...p.tags, ...p.textures].join(" "));
  return norm(q).split(/\s+/).filter(Boolean).every((w) => hay.includes(w));
}

const sizeText = (p: Prefab) => p.size.map((x) => Math.round(x)).join(" × ");

export function PrefabPanel() {
  const toast = useToast();
  const ask = useConfirm();
  const sel = useEditor((s) => s.sel);
  const rev = useP4((s) => s.prefabRev);
  const [list, setList] = useState<Prefab[] | null>(null);
  const [updates, setUpdates] = useState<api.PrefabUpdate[]>([]); // P5
  const [error, setError] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [saving, setSaving] = useState(false);
  const [editing, setEditing] = useState<Prefab | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  // (Add from a file shows its busy state on its own button, not in the status line)
  const [adding, setAdding] = useState(false);

  const load = useCallback(async () => {
    const r = await api.getPrefabs();
    if (r.error) return setError(serverText(r));
    setError(null);
    setList(r.prefabs);
    setUpdates(r.pending ?? []);
  }, []);
  useEffect(() => {
    void load();
  }, [load, rev]);

  const shown = useMemo(() => (list ?? []).filter((p) => matches(p, q)), [list, q]);
  // (origin: Yours can be narrowed to what you made, what came from Community, or what you added from a file)
  const origins = useOrigins();
  const [from, setFrom] = useState("all");
  const mine = shown.filter((p) => !p.builtin && (from === "all" || (origins?.prefabs[p.id]?.kind ?? "mine") === from));
  const starters = shown.filter((p) => p.builtin);
  const hasSel = sel.brushes.length + sel.entities.length > 0;
  const bump = () => useP4.getState().set({ prefabRev: useP4.getState().prefabRev + 1 });

  const doImport = async () => {
    setAdding(true);
    const r = await api.importPrefab().finally(() => setAdding(false));
    if (r.error) return toast(serverText(r), true);
    if (r.cancelled) return;
    // r4 U-069: a file with nothing usable in it says so (it used to just stop being busy)
    if (!r.prefabs?.length && !r.copies?.length && !r.waiting?.length && !r.skipped?.length && !r.notes?.length) return toast(tr("editor:prefabPanel.nothingAdded"), true);
    // P5: an update of one you have (same source) waits below for a yes; one with a borrowed id is a copy
    if (r.prefabs?.length) toast(r.wads?.length ? tr("editor:prefabPanel.addedWithWads", { names: r.prefabs.join(", "), wads: r.wads.join(", ") }) : tr("editor:prefabPanel.added", { names: r.prefabs.join(", ") }));
    for (const c of serverList(r, "copies")) toast(c);
    // 2.0: Hammer / J.A.C.K. libraries: invalid solids triangulated, prefabs that couldn't be read
    for (const n of serverList(r, "notes")) toast(n);
    if (r.skipped?.length) toast(tr("editor:prefabPanel.someSkipped", { list: r.skipped.slice(0, 4).join("; ") }), true);
    if (r.waiting?.length) toast(tr("editor:prefabPanel.aNewerIsWaitingBelow", { name: r.waiting.join(", ") }));
    bump();
  };

  const share = async (p: Prefab) => {
    setBusy(tr("editor:prefabPanel.packingName", { name: p.name }));
    const r = await api.exportPrefab(p.id);
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    if (!r.cancelled) toast(tr("editor:prefabPanel.savedUploadItToGamebananas", { file: r.file }));
  };

  const remove = async (p: Prefab) => {
    if (!(await ask(tr("editor:prefabPanel.deleteThePrefabMaps", { name: p.name }), { ok: tr("editor:prefabPanel.delete"), danger: true }))) return;
    const r = await api.deletePrefab(p.id);
    if (r.error) return toast(serverText(r), true);
    void load();
  };

  return (
    <div className="p4-prefabs">
      <input className="p4-search" type="search" placeholder={tr("editor:prefabPanel.searchPrefabs")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:prefabPanel.searchPrefabs")} />
      <div className="p4-actions">
        <button type="button" className="btn small primary" disabled={!hasSel} title={hasSel ? tr("editor:prefabPanel.saveThePickedBrushes") : tr("editor:prefabPanel.pickSomeBrushesOrEntities")} onClick={() => setSaving(true)}>
          {tr("editor:prefabPanel.saveWhatsPicked")}
        </button>
        <BusyButton className="btn small" busy={adding} label={tr("editor:prefabPanel.addFromAFile")} busyLabel={tr("editor:prefabPanel.adding")} onClick={() => void doImport()} />
        <CommunityLink kind="prefab" label={tr("editor:prefabPanel.communityPrefabs")} />{/* (community) */}
      </div>
      {busy && (
        <p className="small-note muted" role="status">
          <span className="spinner" aria-hidden="true" />
          {busy}
        </p>
      )}
      {error && <p className="banner">{error}</p>}
      {updates.map((u) => (
        <div key={u.uid} className="banner p5-prefab-update" role="group" aria-label={tr("editor:prefabPanel.updateForName", { name: u.name })}>
          <span>
            {tr("editor:prefabPanel.newerWaiting", { name: u.name, changes: u.changes.join("; ") })}
          </span>
          <span className="p4-actions">
            <button
              type="button"
              className="btn small primary"
              onClick={async () => {
                if (!(await ask(tr("editor:prefabPanel.updateYourItChangesMaps", { name: u.name, changes: u.changes.join("; ") }), { ok: tr("editor:prefabPanel.updateName", { name: u.name }) }))) return;
                const r = await api.settlePrefabUpdate(u.uid, true);
                if (r.error) return toast(serverText(r), true);
                toast(tr("editor:prefabPanel.updatedName", { name: r.name ?? u.name }));
                bump();
              }}
            >
              {tr("editor:prefabPanel.update")}{" "}{u.name}
            </button>
            <button
              type="button"
              className="btn small"
              onClick={async () => {
                const r = await api.settlePrefabUpdate(u.uid, false);
                if (r.error) return toast(serverText(r), true);
                bump();
              }}
            >
              {tr("editor:prefabPanel.keepMine")}
            </button>
          </span>
        </div>
      ))}
      {!list && !error && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:prefabPanel.loadingPrefabs")}
        </p>
      )}
      {list && (
        <>
          <h4 className="p4-head">
            {tr("editor:prefabPanel.yours")}{mine.length ? ` (${mine.length})` : ""}
            <select className="p4-from" value={from} onChange={(e) => setFrom(e.target.value)} aria-label={tr("editor:prefabPanel.showPrefabs")} style={{ marginLeft: 8, fontSize: 12 }}>
              <option value="all">{tr("editor:prefabPanel.all")}</option>
              <option value="mine">{tr("editor:prefabPanel.madeByMe")}</option>
              <option value="community">{tr("editor:prefabPanel.fromCommunity")}</option>
              <option value="file">{tr("editor:prefabPanel.fromAFile")}</option>
            </select>
          </h4>
          {mine.length === 0 && <p className="small-note muted">{q ? tr("editor:prefabPanel.noneOfYoursMatch") : tr("editor:prefabPanel.pickSomeBrushesAndEntities")}</p>}
          <ul className="p4-rows">
            {mine.map((p) => (
              <Row key={p.id} p={p} rev={rev} onShare={() => void share(p)} onEdit={() => setEditing(p)} onDelete={() => void remove(p)} />
            ))}
          </ul>
          <h4 className="p4-head">{tr("editor:prefabPanel.starterPrefabs")}</h4>
          {starters.length === 0 && <p className="small-note muted">{tr("editor:prefabPanel.noneMatch")}</p>}
          <ul className="p4-rows">
            {starters.map((p) => (
              <Row key={p.id} p={p} rev={rev} onShare={() => void share(p)} />
            ))}
          </ul>
          <p className="small-note muted">{tr("editor:prefabPanel.dragOneOntoTheMap")}</p>
        </>
      )}
      {saving && <SaveDialog taken={(list ?? []).filter((p) => !p.builtin)} onClose={() => setSaving(false)} onSaved={() => void load()} />}
      {editing && <EditDialog p={editing} onClose={() => setEditing(null)} onSaved={() => void load()} />}
    </div>
  );
}

/** One prefab: thumbnail, name and size, Place, and a ⋯ menu for the rest. Drag it onto the map. */
function Row({ p, rev, onShare, onEdit, onDelete }: { p: Prefab; rev: number; onShare: () => void; onEdit?: () => void; onDelete?: () => void }) {
  const img = useRef<HTMLImageElement>(null);
  const meta = `${sizeText(p)}${p.tags.length ? ` · ${p.tags.join(", ")}` : ""}${p.author && !p.builtin ? ` · ${p.author}` : ""}`;
  const cm = communityPrefab(useCommunity(), p.id); // (community chip)
  const origin = useOrigins()?.prefabs[p.id]; // (origin: made by me / from a file)
  return (
    <li
      className="p4-row"
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(PREFAB_MIME, p.id);
        e.dataTransfer.setData("text/plain", p.name);
        e.dataTransfer.effectAllowed = "copy";
        if (img.current) e.dataTransfer.setDragImage(img.current, 36, 27);
        dragging.current = { id: p.id, size: p.size };
      }}
      onDragEnd={() => (dragging.current = null)}
      title={[serverText(p, "name"), serverText(p, "description"), tr("editor:prefabPanel.sizeLine", { size: sizeText(p), what: [tr("editor:count.brushes", { count: p.brushes }), p.entities ? tr("editor:count.entities", { count: p.entities }) : ""].filter(Boolean).join(", ") }), p.wads.length ? tr("editor:prefabPanel.textures", { wads: p.wads.join(", ") }) : "", tr("editor:prefabPanel.dragToPlace")].filter(Boolean).join("\n")}
    >
      <img ref={img} className="p4-row-thumb" src={`${p.thumb}?r=${rev}`} alt="" draggable={false} loading="lazy" />
      <span className="p4-row-text">
        <span className="p4-row-name ed-ellipsis">{serverText(p, "name")}</span>
        <span className="p4-row-meta ed-ellipsis muted">{meta}</span>
        {cm ? <CommunityChip chip={cm} /> : !p.builtin && origin && <OriginTag o={origin} />}
      </span>
      <span className="p4-row-actions">
        <button type="button" className="btn small" title={tr("editor:prefabPanel.thenClickOnTheMap")} onClick={() => useP4.getState().set({ placing: { id: p.id, name: p.name, size: p.size }, turn: 0 })}>
          {tr("editor:prefabPanel.place")}
        </button>
        <RowMenu name={p.name} items={[[tr("editor:prefabPanel.shareAsAPackage"), onShare], ...(onEdit ? [[tr("editor:prefabPanel.renameAndTags"), onEdit] as [string, () => void]] : []), ...(onDelete ? [[tr("editor:prefabPanel.deleteAsk"), onDelete] as [string, () => void]] : [])]} />
      </span>
    </li>
  );
}

/** A small ⋯ menu (opens below the button, closes on a pick, Esc or a click elsewhere). */
export function RowMenu({ name, items }: { name: string; items: [string, () => void][] }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => !box.current?.contains(e.target as Node) && setOpen(false);
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", key, true);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", key, true);
    };
  }, [open]);
  return (
    <span className="p4-menu" ref={box}>
      <button type="button" className="btn small icon" aria-haspopup="menu" aria-expanded={open} aria-label={tr("editor:prefabPanel.moreForName", { name })} title={tr("editor:prefabPanel.more")} onClick={() => setOpen((o) => !o)}>
        ⋯
      </button>
      {open && (
        <span className="p4-menu-list" role="menu">
          {items.map(([label, run]) => (
            <button
              key={label}
              type="button"
              role="menuitem"
              onClick={() => {
                setOpen(false);
                run();
              }}
            >
              {label}
            </button>
          ))}
        </span>
      )}
    </span>
  );
}

function EditDialog({ p, onSaved, onClose }: { p: Prefab; onSaved: () => void; onClose: () => void }) {
  const [name, setName] = useState(p.name);
  const [tags, setTags] = useState(p.tags.join(", "));
  const [desc, setDesc] = useState(p.description);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const nameError = name.trim() ? null : tr("editor:prefabPanel.giveItAName");
  const save = async () => {
    if (nameError) return;
    setBusy(true);
    const r = await api.editPrefab({ id: p.id, name, tags: splitList(tags), description: desc });
    setBusy(false);
    if (r.error) return setError(serverText(r));
    onSaved();
    onClose();
  };
  return (
    <EditorDialog title={tr("editor:prefabPanel.renamePrefab")} subtitle={sizeText(p)} size="sm" onClose={onClose} error={error} primary={{ get label() { return tr("editor:prefabPanel.save"); }, onClick: () => void save(), busy, get busyLabel() { return tr("editor:prefabPanel.saving"); }, disabled: !!nameError }}>
      <DialogSection>
        <Field label={tr("editor:prefabPanel.name")} error={nameError}>{(id) => <input id={id} autoFocus value={name} maxLength={64} onChange={(e) => setName(e.target.value)} />}</Field>
        <Field label={tr("editor:prefabPanel.tags")} note={tr("editor:prefabPanel.separateThemWithCommas")}>{(id) => <input id={id} value={tags} placeholder={tr("editor:prefabPanel.doorWall")} onChange={(e) => setTags(e.target.value)} />}</Field>
        <Field label={tr("editor:prefabPanel.about")}>{(id) => <input id={id} value={desc} maxLength={400} onChange={(e) => setDesc(e.target.value)} />}</Field>
      </DialogSection>
    </EditorDialog>
  );
}

/** The first "Name 2", "Name 3", ... that none of your prefabs uses. */
function nextFreeName(name: string, taken: Prefab[]) {
  const used = new Set(taken.map((p) => p.name.trim().toLowerCase()));
  // ("Crate 2" taken too: "Crate 3", not "Crate 2 2")
  const m = /^(.*\S)\s+\d+$/.exec(name.trim());
  const base = m && used.has(m[1].toLowerCase()) ? m[1] : name.trim();
  for (let n = 2; ; n++) if (!used.has(`${base} ${n}`.toLowerCase())) return `${base} ${n}`;
}

function SaveDialog({ taken, onClose, onSaved }: { taken: Prefab[]; onClose: () => void; onSaved: () => void }) {
  const toast = useToast();
  const [name, setName] = useState("");
  const [touched, setTouched] = useState(false);
  const [tags, setTags] = useState("");
  const [desc, setDesc] = useState("");
  const [author, setAuthor] = useState(savedAuthor);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const ids = useMemo(() => selectionIds(), []);
  // r4 U-025: picked invalid solids are saved as Triangulate's valid brushes: said before saving
  const invalid = useMemo(() => {
    const picked = new Set(ids.brushes);
    return (useEditor.getState().doc?.brushes ?? []).filter((b) => b.invalid && picked.has(b.id)).length;
  }, [ids]);
  // the thumbnail: what's picked, from the 3D view's direction, drawn without the pick highlight
  const [thumb, setThumb] = useState<string | null>(null);
  useEffect(() => {
    const b = selectionBounds();
    if (!b) return;
    const s = useEditor.getState();
    const keep = s.sel;
    s.select({ brushes: [], entities: [], face: null, faces: [] });
    let id = requestAnimationFrame(() => {
      id = requestAnimationFrame(() => {
        setThumb(snapshot(b));
        useEditor.getState().select(keep);
      });
    });
    return () => {
      cancelAnimationFrame(id);
      useEditor.getState().select(keep);
    };
  }, []);
  const nameError = touched && !name.trim() ? tr("editor:prefabPanel.giveItAName") : null;
  // P5: a name you already use asks: replace that prefab, or keep both (this one gets "Name 2")
  const same = taken.find((p) => p.name.trim().toLowerCase() === name.trim().toLowerCase());
  const [clash, setClash] = useState<"replace" | "both">("both");
  const saveAs = same && clash === "both" ? nextFreeName(name, taken) : name.trim();
  const save = async () => {
    setTouched(true);
    if (!name.trim()) return;
    setBusy(true);
    try {
      localStorage.setItem(AUTHOR_KEY, author.trim());
    } catch {
      /* private window */
    }
    // P5: Replace keeps the old prefab's uid (and its place in the library); Keep both makes a new one
    const replace = same && clash === "replace" ? same.id : undefined;
    const r = await api.savePrefab({ name: saveAs, tags: splitList(tags), author, description: desc, brushes: ids.brushes, entities: ids.entities, thumb, replace });
    setBusy(false);
    if (r.error) return setError(serverText(r));
    toast([tr(same && clash === "replace" ? "editor:prefabPanel.replacedPrefab" : "editor:prefabPanel.savedPrefab", { name: r.name }), r.note ?? ""].filter(Boolean).join(" "));
    useP4.getState().set({ prefabRev: useP4.getState().prefabRev + 1 });
    onSaved();
    onClose();
  };
  const what = [tr("editor:count.brushes", { count: ids.brushes.length }), ids.entities.length ? tr("editor:count.entities", { count: ids.entities.length }) : ""].filter(Boolean).join(", ");
  return (
    <EditorDialog title={tr("editor:prefabPanel.saveAsAPrefab")} subtitle={tr("editor:prefabPanel.whatsPicked", { what })} onClose={onClose} error={error} primary={{ label: same && clash === "replace" ? tr("editor:prefabPanel.replacePrefab") : tr("editor:prefabPanel.savePrefab"), onClick: () => void save(), busy, get busyLabel() { return tr("editor:prefabPanel.saving"); } }} footerNote={tr("editor:prefabPanel.keptInYourPrefabLibrary")}>
      <div className="ed-thumb-pick">
        {thumb ? <img src={thumb} alt={tr("editor:prefabPanel.thePrefabsPicture")} /> : <div className="p4-nothumb">{tr("editor:prefabPanel.aPictureIsDrawn")}</div>}
        <DialogSection>
          <Field
            label={tr("editor:prefabPanel.name")}
            error={nameError}
            note={
              same && (
                <span className="p5-clash">
                  {tr("editor:prefabPanel.youAlreadyHave", { name: same.name })}{" "}
                  <span className="seg" role="group" aria-label={tr("editor:prefabPanel.aPrefabWithThisName")}>
                    <button type="button" aria-pressed={clash === "both"} onClick={() => setClash("both")}>
                      {tr("editor:prefabPanel.keepBothAs", { name: nextFreeName(name, taken) })}
                    </button>
                    <button type="button" aria-pressed={clash === "replace"} onClick={() => setClash("replace")}>
                      {tr("editor:prefabPanel.replace")}
                    </button>
                  </span>
                </span>
              )
            }
          >
            {(id) => <input id={id} autoFocus value={name} maxLength={64} placeholder={tr("editor:prefabPanel.marketStall")} onChange={(e) => setName(e.target.value)} onBlur={() => setTouched(true)} />}
          </Field>
          <Field label={tr("editor:prefabPanel.tags")} note={tr("editor:prefabPanel.theyHelpSearch")}>
            {(id) => <input id={id} value={tags} placeholder={tr("editor:prefabPanel.coverWood")} onChange={(e) => setTags(e.target.value)} />}
          </Field>
        </DialogSection>
      </div>
      {invalid > 0 && (
        <p className="small-note muted" role="note">
          {tr("editor:prefabPanel.pickedInvalid", { count: invalid })}
        </p>
      )}
      <DialogSection cols={2}>
        <Field label={tr("editor:prefabPanel.about")} wide>{(id) => <input id={id} value={desc} maxLength={400} placeholder={tr("editor:prefabPanel.oneLine")} onChange={(e) => setDesc(e.target.value)} />}</Field>
        <Field label={tr("editor:prefabPanel.yourName")} hint={tr("editor:prefabPanel.shownWhenYouShare")}>{(id) => <input id={id} value={author} maxLength={48} onChange={(e) => setAuthor(e.target.value)} />}</Field>
      </DialogSection>
    </EditorDialog>
  );
}
