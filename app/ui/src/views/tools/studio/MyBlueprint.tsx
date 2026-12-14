// The left panel, like Unreal's "My Blueprint": the mode's events, functions and variables, and
// the snippet library. + buttons add; click focuses (or shows the variable in Details); drag a
// variable onto the canvas for Get/Set, a snippet to drop it in.

import { useEffect, useRef, useState, type ReactNode } from "react";
import { useStudio } from "./store";
import { nodeDef, typeColor } from "./registry";
import { addCustomEvent, addTimeline, addEnum, addEventGraph, addFunction, addLocal, addMacro, addMarker, addStruct, addVariable, makeSnippet, removeEventGraph, renameEventGraph, type Snippet } from "./graphOps";
import { addFromLibrary, DRAG_LIB, DRAG_PART, DRAG_SNIPPET, DRAG_VAR, type CanvasApi } from "./Canvas";
import { extractItem, itemFile, itemId, LIBRARY_SET, readItem, type LibItem } from "./library";
import { deleteItem, saveItem } from "./libraryApi";
import { LABEL_CHARS } from "./schema";
import { Sheet } from "../../../ui";
import { isMenuKey, useContextMenu, type MenuItem } from "./ContextMenu";
import { deletePart, duplicatePart, partName, partOf, renamePart, usesOf, whereText, type PartRef } from "./parts";
import { nodeById, typeLabel } from "./pins";
import { shownVarName } from "./limits";
import { saveSnippet, deleteSnippet } from "./snippets";
import { afterSheetBack, useAskText, useConfirm } from "../../../ui";
import { askDelete } from "./DeleteDialog";
import { addTable } from "./tables";
import { dragHint } from "./dropOps";
import { openTableEditor } from "./TableEditor";
import { quoted, serverText, tr } from "../../../i18n";

function Section({ title, count, onAdd, addTitle, children, open: start = true }: { title: string; count: number; onAdd?: () => void; addTitle?: string; children: ReactNode; open?: boolean }) {
  const [open, setOpen] = useState(start);
  return (
    <section className="st-mb-section">
      <div className="st-mb-head">
        <button type="button" className="st-mb-toggle" aria-expanded={open} onClick={() => setOpen(!open)}>
          <span className="st-mb-caret">{open ? "▾" : "▸"}</span> {title} <span className="st-muted">{count}</span>
        </button>
        {onAdd && (
          <button
            type="button"
            className="st-mb-add"
            onClick={() => {
              // (what was just added shows)
              setOpen(true);
              onAdd();
            }}
            title={addTitle}
            aria-label={addTitle}
          >
            +
          </button>
        )}
      </div>
      {open && <div className="st-mb-body">{children}</div>}
    </section>
  );
}

const clean = (s: string, max: number) => [...s].filter((c) => LABEL_CHARS.test(c)).join("").slice(0, max);

/** "Save to my library": a name, a short description and a category for the part. */
function SaveToLibrary({ partId, onDone, toast }: { partId: string; onDone: () => void; toast: (text: string, error?: boolean) => void }) {
  const graph = useStudio((s) => s.graph)!;
  const library = useStudio((s) => s.library);
  const start = [...(graph.functions ?? []), ...(graph.macros ?? []), ...(graph.structs ?? []), ...(graph.enums ?? [])].find((x) => x.id === partId);
  // saving a part that came from the library again: the same item, a new version
  const fromItem = start && "from" in start && start.from ? library.find((x) => x.id === start.from!.lib) : undefined;
  const [name, setName] = useState(fromItem?.name ?? start?.name ?? "");
  const [description, setDescription] = useState(fromItem?.description ?? "");
  const [category, setCategory] = useState(fromItem?.category ?? tr("studio:defaults.category"));
  const [busy, setBusy] = useState(false);
  const save = async () => {
    const x = extractItem(graph, partId);
    if ("error" in x) return toast(serverText(x), true);
    const id = fromItem?.id ?? itemId(name, library.map((l) => l.id));
    setBusy(true);
    const r = await saveItem(id, { ...itemFile({ name: name.trim(), description, category: category.trim() || tr("studio:defaults.category"), kind: x.kind, root: partId, body: x.body }), ...(graph.mode.uid ? { fromMode: graph.mode.uid } : {}) });
    setBusy(false);
    if (r.error) return toast(serverText(r), true);
    // this copy is now that version of the item
    useStudio.getState().edit((g) => {
      const mark = { from: { lib: id, version: r.version ?? 1 } };
      const put = <T extends { id: string }>(l?: T[]) => l?.map((p) => (p.id === partId ? { ...p, ...mark } : p));
      return { ...g, functions: put(g.functions), macros: put(g.macros), structs: put(g.structs), enums: put(g.enums) };
    });
    await useStudio.getState().reloadLibrary();
    toast((r.version ?? 1) > 1 ? tr("studio:myBlueprint.keptVersion", { name: name.trim(), version: r.version }) : tr("studio:myBlueprint.kept", { name: name.trim() }));
    onDone();
  };
  return (
    <Sheet label={tr("studio:myBlueprint.saveToMyLibrary")} onClose={onDone}>
      <div className="st-libform">
        <h3>{tr("studio:myBlueprint.saveToMyLibrary")}</h3>
        <p className="st-muted">{tr("studio:myBlueprint.useItInYourOther")}</p>
        <label className="st-side-field">
          <span>{tr("studio:myBlueprint.name")}</span>
          <input className="st-field" value={name} maxLength={40} onChange={(e) => setName(clean(e.target.value, 40))} autoFocus />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:myBlueprint.description")}</span>
          <input className="st-field" value={description} maxLength={160} onChange={(e) => setDescription(clean(e.target.value, 160))} placeholder={tr("studio:myBlueprint.whatItDoes")} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:myBlueprint.category")}</span>
          <input className="st-field" value={category} maxLength={30} list="st-lib-cats" onChange={(e) => setCategory(clean(e.target.value, 30))} />
          <datalist id="st-lib-cats">
            {[...new Set(library.map((l) => l.category))].map((c) => (
              <option key={c} value={c} />
            ))}
          </datalist>
        </label>
        <div className="st-libform-buttons">
          <button type="button" className="btn" onClick={onDone}>
            {tr("studio:myBlueprint.cancel")}
          </button>
          <button type="button" className="btn primary" disabled={!name.trim() || busy} onClick={() => void save()}>
            {busy ? tr("studio:myBlueprint.saving") : fromItem ? tr("studio:myBlueprint.saveANewVersion") : tr("studio:myBlueprint.save")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}

/** My library: what you kept to reuse; double-click or drag one in, export, import, delete. */
function LibrarySection({ api, toast }: { api: CanvasApi | null; toast: (text: string, error?: boolean) => void }) {
  const library = useStudio((s) => s.library);
  const [q, setQ] = useState("");
  const file = useRef<HTMLInputElement>(null);
  const ask = useConfirm();
  const cm = useContextMenu();
  useEffect(() => {
    void useStudio.getState().reloadLibrary();
  }, []);
  const f = q.trim().toLowerCase();
  const shown = library.filter((it) => !f || `${it.name} ${it.description} ${it.category} ${it.kind}`.toLowerCase().includes(f));
  const add = (it: LibItem) => {
    const g = useStudio.getState().graph;
    if (!g) return;
    const r = addFromLibrary(g, it, null);
    useStudio.getState().edit(() => r.graph);
    toast(serverText(r, "message"));
    void api;
  };
  const download = (data: object, name: string) => {
    const blob = new Blob([JSON.stringify(data, null, 1)], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  const dropItem = async (it: LibItem) => {
    // (one that ships with the app stays: it can only be added)
    if (it.builtIn) return;
    if (!(await ask(tr("studio:myBlueprint.deleteFromYourLibraryModes", { name: it.name }), { ok: tr("studio:myBlueprint.delete"), danger: true }))) return;
    const r = await deleteItem(it.id);
    if (r.error) toast(serverText(r), true);
    await useStudio.getState().reloadLibrary();
  };
  const exportItem = (it: LibItem) => download(itemFile(it), `${it.id}.lib.json`);
  // the whole library in one file (Import takes it back, item by item)
  // (both read the library from the app first: it can change outside this page, from MCP, another
  // window or a file, and a stale list made imports land as "<id>_2": QA4-B F4)
  const exportAll = async () => {
    await useStudio.getState().reloadLibrary();
    const items = useStudio.getState().library;
    download({ schema: LIBRARY_SET, version: 1, items: items.filter((it) => !it.builtIn).map((it) => ({ id: it.id, item: itemFile(it) })) }, "my-studio-library.lib.json");
  };
  const importFiles = async (files: FileList | null) => {
    await useStudio.getState().reloadLibrary();
    for (const fl of [...(files ?? [])]) {
      let v: unknown;
      try {
        v = JSON.parse(await fl.text());
      } catch {
        toast(tr("studio:myBlueprint.isntALibraryFile", { name: fl.name }), true);
        continue;
      }
      // one item, or a whole library exported at once
      const set = v && typeof v === "object" && (v as { schema?: string }).schema === LIBRARY_SET ? ((v as { items?: { id?: string; item?: unknown }[] }).items ?? []).slice(0, 500) : [{ id: fl.name.replace(/\.lib\.json$|\.json$/, ""), item: v }];
      let n = 0;
      for (const x of set) {
        const it = readItem("import", x.item);
        if (!it) {
          toast(tr("studio:myBlueprint.thatIsntAGameMode", { name: fl.name }), true);
          continue;
        }
        const taken = useStudio.getState().library.map((l) => l.id);
        const id = itemId(typeof x.id === "string" ? x.id : it.name, taken);
        const r = await saveItem(id, itemFile({ ...it, itemVersion: undefined }));
        if (r.error) toast(serverText(r), true);
        else n++;
        await useStudio.getState().reloadLibrary();
      }
      if (n) toast(tr("studio:myBlueprint.imported", { count: n }));
    }
    await useStudio.getState().reloadLibrary();
  };
  let cat = "";
  return (
    <Section title={tr("studio:myBlueprint.myLibrary")} count={library.length}>
      <input className="st-field st-mb-filter" placeholder={tr("studio:myBlueprint.findInMyLibrary")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("studio:myBlueprint.findInMyLibrary")} />
      {library.length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.rightClickAFunctionMacro")}</p>}
      {shown.map((it) => {
        const head = it.category !== cat ? it.category : null;
        cat = it.category;
        return (
          <div key={it.id}>
            {head && <div className="st-mb-cat">{head}</div>}
            <div className="st-mb-snippet">
              <button
                type="button"
                draggable
                onDragStart={(e) => {
                  e.dataTransfer.setData(DRAG_LIB, it.id);
                  e.dataTransfer.effectAllowed = "copy";
                }}
                className="st-mb-item"
                onDoubleClick={() => add(it)}
                onContextMenu={(e) =>
                  cm.open(e, it.name, [
                    { get label() { return tr("studio:myBlueprint.addToThisMode"); }, run: () => add(it) },
                    { get label() { return tr("studio:myBlueprint.exportAsAFile"); }, run: () => exportItem(it) },
                    ...(it.builtIn ? [] : ["-" as const, { get label() { return tr("studio:myBlueprint.deleteFromMyLibrary2"); }, danger: true, run: () => void dropItem(it) }]),
                  ])
                }
                onKeyDown={(e) => {
                  if (e.key === "Delete" || e.key === "Backspace") {
                    e.preventDefault();
                    void dropItem(it);
                  }
                }}
                onMouseUp={(e) => e.button === 0 && e.currentTarget.focus({ preventScroll: true })}
                title={tr(it.builtIn ? "studio:myBlueprint.comesWithTheApp" : "studio:myBlueprint.itemTip", { description: it.description || it.name, version: it.itemVersion })}
              >
                <span className={`st-mb-dot ${it.kind === "function" ? "fn" : it.kind === "macro" ? "mac" : it.kind === "struct" ? "st" : "en"}`} /> {it.name}
                <span className="st-muted st-mb-note">{it.builtIn ? tr("studio:myBlueprint.built") : `v${it.itemVersion}`}</span>
              </button>
              <button type="button" className="st-mb-add" title={tr("studio:myBlueprint.exportAsAFile")} aria-label={tr("studio:a11y.exportName", { name: it.name })} onClick={() => exportItem(it)}>
                ⤓
              </button>
              {!it.builtIn && (
                <button
                  type="button"
                  className="st-mb-add"
                  title={tr("studio:myBlueprint.deleteFromMyLibrary")}
                  aria-label={tr("studio:a11y.deleteName", { name: it.name })}
                  onClick={() => void dropItem(it)}
                >
                  ×
                </button>
              )}
            </div>
          </div>
        );
      })}
      <div className="st-mb-row">
        <button type="button" className="btn small" onClick={() => file.current?.click()}>
          {tr("studio:myBlueprint.import")}
        </button>
        <button type="button" className="btn small" disabled={!library.length} onClick={() => void exportAll()} title={tr("studio:myBlueprint.everyItemInOneFile")}>
          {tr("studio:myBlueprint.exportAll")}
        </button>
      </div>
      {cm.menu}
      <input ref={file} type="file" accept=".json,application/json" multiple hidden onChange={(e) => void importFiles(e.target.files).then(() => (e.target.value = ""))} />
    </Section>
  );
}

export function MyBlueprint({ api, snippets, reloadSnippets, toast }: { api: CanvasApi | null; snippets: Snippet[]; reloadSnippets: () => void; toast: (text: string, error?: boolean) => void }) {
  const graph = useStudio((s) => s.graph);
  const selected = useStudio((s) => s.selected);
  const selectedVar = useStudio((s) => s.selectedVar);
  const part = useStudio((s) => s.part);
  const tab = useStudio((s) => s.tab);
  const { edit, selectVar, setFuncFocus, selectPart, openTab } = useStudio.getState();
  const askText = useAskText();
  const ask = useConfirm();
  const [filter, setFilter] = useState("");
  const cm = useContextMenu();
  const [saving, setSaving] = useState<string | null>(null);
  if (!graph) return null;
  const now = () => useStudio.getState().graph!;
  const findUses = (p: PartRef) => {
    const g = now();
    const u = usesOf(g, p);
    const name = partName(g, p);
    if (!u.nodes.length) return toast(u.others.length ? tr("studio:myBlueprint.hasNoNodesUsing", { name, others: u.others.join(", ") }) : tr("studio:myBlueprint.nothingUsesYet", { name }));
    api?.focus(u.nodes[0].id);
    const home = u.nodes[0].graph ?? "";
    useStudio.getState().select(u.nodes.filter((n) => (n.graph ?? "") === home).map((n) => n.id));
    toast(tr("studio:myBlueprint.whereUsed", { name: quoted(name), where: whereText(g, u) }));
  };
  const del = async (p: PartRef) => {
    const g = now();
    const name = partName(g, p);
    if (p.kind === "event") {
      edit((x) => deletePart(x, p));
      return;
    }
    if (p.kind === "var" || p.kind === "fn") {
      if (await askDelete({ kind: p.kind, id: p.id })) {
        selectPart(null);
        selectVar(null);
      }
      return;
    }
    const u = usesOf(g, p);
    const used = u.nodes.length + u.others.length;
    const q = used
      ? tr(`studio:myBlueprint.deleteUsed.${p.kind}`, { name, where: whereText(g, u) })
      : tr(`studio:myBlueprint.deleteUnused.${p.kind}`, { name });
    if (!(await ask(q, { ok: tr("studio:myBlueprint.delete"), danger: true }))) return;
    edit((x) => deletePart(x, p));
    selectPart(null);
    selectVar(null);
  };
  const rename = async (p: PartRef) => {
    const g = now();
    const name = await askText(tr(`studio:myBlueprint.renameKind.${p.kind}`), { get label() { return tr("studio:myBlueprint.name"); }, placeholder: partName(g, p), max: 30 }, { ok: tr("studio:myBlueprint.rename3") });
    const clean = [...(name ?? "").trim()].filter((c) => LABEL_CHARS.test(c)).join("").slice(0, 30);
    if (!clean) return;
    edit((x) => renamePart(x, p, clean));
  };
  const duplicate = (p: PartRef) => {
    const r = duplicatePart(now(), p);
    if (!r) return toast(tr("studio:myBlueprint.thatCantBeCopied"), true);
    edit(() => r.graph);
    if (p.kind === "var") selectVar(r.id);
    else selectPart(r.id);
  };
  const dropSnippet = async (s: Snippet) => {
    if (!(await ask(tr("studio:myBlueprint.deleteYourSnippet", { name: s.name }), { ok: tr("studio:myBlueprint.delete"), danger: true }))) return;
    const r = await deleteSnippet(s.id);
    if (r.error) toast(serverText(r), true);
    reloadSnippets();
  };
  /** The same menu for every item of this mode. */
  const itemMenu = (sid: string): (MenuItem | "-")[] => {
    const p = partOf(now(), sid);
    if (!p) return [];
    const libOk = p.kind === "fn" || p.kind === "macro" || p.kind === "struct" || p.kind === "enum";
    if (p.kind === "event")
      return [
        { get label() { return tr("studio:myBlueprint.findOnTheGraph"); }, run: () => api?.focus(p.id) },
        "-",
        { get label() { return tr("studio:myBlueprint.delete"); }, keys: "Del", danger: true, run: () => void del(p) },
      ];
    return [
      { get label() { return tr("studio:myBlueprint.rename"); }, run: () => void rename(p) },
      { get label() { return tr("studio:myBlueprint.duplicate"); }, run: () => duplicate(p) },
      { get label() { return tr("studio:myBlueprint.findUses"); }, run: () => findUses(p) },
      // (only where it applies: UX review L9)
      ...(libOk ? [{ get label() { return tr("studio:myBlueprint.saveToMyLibrary2"); }, run: () => setSaving(p.id) }] : []),
      "-",
      { get label() { return tr("studio:myBlueprint.delete2"); }, keys: "Del", danger: true, run: () => void del(p) },
    ];
  };
  /** Right-click, Shift+F10 / the menu key, Delete or Backspace on an item. */
  const itemKeys = (sid: string, label: string) => ({
    // (WebKit doesn't give a clicked button the keyboard: it needs it for Delete)
    onMouseUp: (e: React.MouseEvent<HTMLElement>) => e.button === 0 && e.currentTarget.focus({ preventScroll: true }),
    onContextMenu: (e: React.MouseEvent) => cm.open(e, label, itemMenu(sid)),
    onKeyDown: (e: React.KeyboardEvent<HTMLElement>) => {
      if (isMenuKey(e)) {
        e.preventDefault();
        cm.openAt(e.currentTarget, label, itemMenu(sid));
      } else if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        e.stopPropagation();
        const p = partOf(now(), sid);
        if (p) void del(p);
      }
    },
  });
  const events = graph.nodes.filter((n) => nodeDef(n.type)?.event && !["func.define", "fn.entry", "macro.entry"].includes(n.type));
  const funcs = graph.nodes.filter((n) => n.type === "func.define");
  const functions = graph.functions ?? [];
  const macros = graph.macros ?? [];
  const tabFn = functions.find((x) => x.id === tab);
  /** drag props for a My mode item: what it is, for the canvas's drop (dropOps.ts) */
  const dragAs = (payload: string) => ({
    draggable: true,
    onDragStart: (e: React.DragEvent) => {
      e.dataTransfer.setData(DRAG_PART, payload);
      e.dataTransfer.effectAllowed = "copy";
    },
  });
  const varItem = (v: (typeof graph.variables)[number], local = false) => (
    <button
      key={v.id}
      type="button"
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAG_VAR, v.id);
        e.dataTransfer.effectAllowed = "copy";
      }}
      className={`st-mb-item${selectedVar === v.id ? " on" : ""}`}
      onClick={() => selectVar(v.id)}
      {...itemKeys(v.id, v.name)}
      title={`${local ? tr("studio:myBlueprint.typeLocal", { type: typeLabel(graph, v.type) }) : typeLabel(graph, v.type)}. ${dragHint("var")}`}
    >
      <span className={`st-mb-pin${/^array</.test(v.type) ? " arr" : /^map</.test(v.type) ? " map" : ""}`} style={{ background: typeColor(v.type) }} /> {shownVarName(v)}
      <span className="st-muted st-mb-note">{v.scope === "player" ? tr("studio:myBlueprint.perPlayer") : v.scope === "team" ? tr("studio:myBlueprint.perTeam") : ""}</span>
    </button>
  );
  const partItem = (id: string, name: string, dot: string, drag: string | null, note = "", openable = false) => (
    <button
      key={id}
      type="button"
      draggable={!!drag}
      onDragStart={(e) => {
        if (!drag) return;
        e.dataTransfer.setData(DRAG_PART, drag);
        e.dataTransfer.effectAllowed = "copy";
      }}
      className={`st-mb-item${part === id ? " on" : ""}${tab === id ? " open" : ""}`}
      onClick={() => selectPart(id)}
      onDoubleClick={() => openable && openTab(id)}
      {...itemKeys(id, name)}
      title={openable ? tr("studio:myBlueprint.doubleClickToOpen", { hint: dragHint("fn") }) : drag?.startsWith("make:") ? dragHint("struct") : drag?.startsWith("enum:") ? dragHint("enum") : drag ? tr("studio:myBlueprint.dragOntoTheCanvas") : undefined}
    >
      <span className={`st-mb-dot ${dot}`} /> {name}
      {note && <span className="st-muted st-mb-note">{note}</span>}
    </button>
  );
  const f = filter.trim().toLowerCase();
  const shown = snippets.filter((s) => !f || `${s.name} ${s.description}`.toLowerCase().includes(f));

  const label = (id: string) => {
    // (by id: one find through 2000 nodes for each event and function listed made each key typed lag)
    const n = nodeById(graph, id)!;
    const d = nodeDef(n.type);
    const extra = n.type === "func.define" ? String(n.params.name ?? "") : n.type === "event.chat_command" ? `!${String(n.params.command ?? "")}` : "";
    return extra ? `${d?.title ?? n.type}: ${extra}` : d?.title ?? n.type;
  };

  const saveSelection = async () => {
    const ids = useStudio.getState().selected;
    if (!ids.length) return toast(tr("studio:myBlueprint.selectTheNodesToKeep"), true);
    const name = await askText(tr("studio:myBlueprint.whatsTheSnippetCalled"), { get label() { return tr("studio:myBlueprint.name"); }, get placeholder() { return tr("studio:myBlueprint.mySnippet"); }, max: 40 }, { ok: tr("studio:myBlueprint.saveSnippet") });
    if (!name?.trim()) return;
    const clean = [...name.trim()].filter((c) => /[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$]/u.test(c)).join("").slice(0, 40);
    const snippet = makeSnippet(graph, ids, clean || tr("studio:myBlueprint.mySnippet"));
    if (!snippet) return toast(tr("studio:myBlueprint.nothingToKeep"), true);
    const id = (clean.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "") || "snippet").replace(/^([^a-z])/, "s_$1").slice(0, 24);
    const r = await saveSnippet(id.length < 2 ? "my_snippet" : id, snippet);
    if (r.error) return toast(serverText(r), true);
    toast(tr("studio:myBlueprint.keptInYourSnippets", { name: clean }));
    reloadSnippets();
  };

  return (
    <aside className="st-mb" aria-label={graph.mode.weapon ? tr("studio:studioPage.myWeaponLogic") : tr("studio:myBlueprint.myMode")}>
      {cm.menu}
      {saving && <SaveToLibrary partId={saving} onDone={() => setSaving(null)} toast={toast} />}
      {/* (the order: what's used most first; UX review L3) */}
      <Section
        title={tr("studio:myBlueprint.graphs")}
        count={1 + (graph.eventGraphs ?? []).length}
        onAdd={async () => {
          const name = await askText(tr("studio:myBlueprint.whatsTheNewEventGraph"), { get label() { return tr("studio:myBlueprint.name"); }, get placeholder() { return tr("studio:myBlueprint.rounds"); }, max: 30 }, { ok: tr("studio:myBlueprint.addGraph") });
          if (name === null || name === undefined) return;
          const clean = [...name.trim()].filter((c) => /[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$]/u.test(c)).join("").slice(0, 30);
          const r = addEventGraph(useStudio.getState().graph ?? graph, clean || undefined);
          edit(() => r.graph);
          // (once the question's dialog has taken its history entry off: in WebKit that Back
          // came after the new tab and was taken for a Back to the Event Graph)
          await afterSheetBack();
          openTab(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAnEventGraph")}
      >
        <button type="button" className={`st-mb-item${tab === "" ? " open" : ""}`} onClick={() => openTab("")} title={tr("studio:myBlueprint.theFirstEventGraph")}>
          <span className="st-mb-dot ev" /> {tr("studio:myBlueprint.eventGraph")}
        </button>
        {(graph.eventGraphs ?? []).map((e) => (
          <button
            key={e.id}
            type="button"
            className={`st-mb-item${tab === e.id ? " open" : ""}`}
            onClick={() => openTab(e.id)}
            onContextMenu={(ev) =>
              cm.open(ev, e.name, [
                {
                  get label() { return tr("studio:myBlueprint.rename"); },
                  run: async () => {
                    const name = await askText(tr("studio:myBlueprint.renameTheEventGraph"), { get label() { return tr("studio:myBlueprint.name"); }, placeholder: e.name, max: 30 }, { ok: tr("studio:myBlueprint.rename3") });
                    const clean = [...(name ?? "").trim()].filter((c) => /[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$]/u.test(c)).join("").slice(0, 30);
                    if (clean) edit((g) => renameEventGraph(g, e.id, clean));
                  },
                },
                {
                  get label() { return tr("studio:myBlueprint.delete2"); },
                  danger: true,
                  run: async () => {
                    const n = graph.nodes.filter((x) => x.graph === e.id).length;
                    if (n && !(await ask(tr("studio:myBlueprint.deleteGraphAsk", { name: e.name, count: n }), { ok: tr("studio:myBlueprint.deleteGraph"), danger: true }))) return;
                    if (tab === e.id) openTab("");
                    edit((g) => removeEventGraph(g, e.id));
                  },
                },
              ])
            }
            title={tr("studio:myBlueprint.rightClickToRename")}
          >
            <span className="st-mb-dot ev" /> {e.name}
          </button>
        ))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.functions")}
        count={functions.length + funcs.length}
        onAdd={() => {
          const r = addFunction(graph);
          edit(() => r.graph);
          selectPart(r.id);
          useStudio.getState().setRenameNew(r.id);
          openTab(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAFunctionItsOwn")}
      >
        {functions.length + funcs.length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.piecesYouCallFromSeveral")}</p>}
        {functions.map((f) => partItem(f.id, f.name, "fn", `fn:${f.id}`, f.pure ? "pure" : "", true))}
        {funcs.map((n) => (
          <button
            key={n.id}
            type="button"
            className={`st-mb-item${selected.includes(n.id) ? " on" : ""}`}
            onClick={() => {
              api?.focus(n.id);
              setFuncFocus(n.id);
            }}
            {...itemKeys(n.id, String(n.params.name ?? n.id))}
          >
            <span className="st-mb-dot fn" /> {String(n.params.name ?? n.id)}
          </button>
        ))}
      </Section>
      {tabFn && (
        <Section
          title={tr("studio:myBlueprint.localVariables", { name: tabFn.name })}
          count={tabFn.locals?.length ?? 0}
          onAdd={() => {
            const r = addLocal(graph, tabFn.id, { name: tr("studio:defaults.local", { number: (tabFn.locals?.length ?? 0) + 1 }), type: "number", scope: "mode", default: 0 });
            edit(() => r.graph);
            selectVar(r.id);
            useStudio.getState().setRenameNew(r.id);
          }}
          addTitle={tr("studio:myBlueprint.addALocalVariable")}
        >
          {!tabFn.locals?.length && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.valuesOnlyThisFunctionSees")}</p>}
          {(tabFn.locals ?? []).map((v) => varItem(v, true))}
        </Section>
      )}
      <Section
        title={tr("studio:myBlueprint.variables")}
        count={graph.variables.length}
        onAdd={() => {
          const r = addVariable(graph, { name: tr("studio:defaults.variable", { number: graph.variables.length + 1 }), type: "number", scope: "mode", default: 0 });
          edit(() => r.graph);
          selectVar(r.id);
          useStudio.getState().setRenameNew(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAVariable")}
      >
        {graph.variables.length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.valuesTheModeKeeps")}</p>}
        {graph.variables.map((v) => varItem(v))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.customEvents")}
        count={(graph.customEvents ?? []).length}
        onAdd={() => {
          const r = addCustomEvent(graph);
          edit(() => r.graph);
          // its Custom Event node in the middle of the view, as in Unreal (UX review M7)
          api?.addAtCenter("event.custom", { event: r.id });
          selectPart(r.id);
          useStudio.getState().setRenameNew(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addACustomEventCall")}
        open={(graph.customEvents ?? []).length > 0}
      >
        {(graph.customEvents ?? []).length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.yourOwnEventsCall")}</p>}
        {(graph.customEvents ?? []).map((c) => (
          <button key={c.id} type="button" className={`st-mb-item${part === c.id ? " on" : ""}`} onClick={() => selectPart(c.id)} title={tr("studio:myBlueprint.inputsAndWhether", { hint: dragHint("cevent") })} {...dragAs(`cevent:${c.id}`)}>
            <span className="st-mb-dot ev" /> {c.name}
            {c.map && <span className="st-muted st-mb-note">{tr("studio:myBlueprint.map")}</span>}
          </button>
        ))}
      </Section>
      <Section title={tr("studio:myBlueprint.events")} count={events.length} onAdd={() => api?.search("Events")} addTitle={tr("studio:myBlueprint.addAnEvent")}>
        {events.length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.nothingStartsThisModeYet")}</p>}
        {events.map((n) => (
          <button key={n.id} type="button" className={`st-mb-item${selected.includes(n.id) ? " on" : ""}`} onClick={() => api?.focus(n.id)} {...itemKeys(n.id, label(n.id))} title={dragHint("event")} {...dragAs(`event:${n.id}`)}>
            <span className="st-mb-dot ev" /> {label(n.id)}
            {(() => {
              // two of the same event: which one (UX review L1)
              const same = events.filter((x) => label(x.id) === label(n.id));
              return same.length > 1 ? <span className="st-muted"> ({same.indexOf(n) + 1})</span> : null;
            })()}
          </button>
        ))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.macros")}
        count={macros.length}
        onAdd={() => {
          const r = addMacro(graph);
          edit(() => r.graph);
          selectPart(r.id);
          useStudio.getState().setRenameNew(r.id);
          openTab(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAMacro")}
        open={macros.length > 0}
      >
        {macros.length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.piecesCopiedInWhereTheyre")}</p>}
        {macros.map((m) => partItem(m.id, m.name, "mac", `macro:${m.id}`, "", true))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.timelines")}
        count={(graph.timelines ?? []).length}
        onAdd={() => {
          const r = addTimeline(graph);
          edit(() => r.graph);
          useStudio.getState().setRenameNew(r.id);
          setTimeout(() => openTab(r.id), 0);
        }}
        addTitle={tr("studio:myBlueprint.addATimelineValuesOver")}
        open={(graph.timelines ?? []).length > 0}
      >
        {(graph.timelines ?? []).length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.valuesThatChangeOverTime")}</p>}
        {(graph.timelines ?? []).map((t) => (
          <button key={t.id} type="button" className={`st-mb-item${tab === t.id ? " open" : ""}`} onClick={() => openTab(t.id)} title={tr("studio:myBlueprint.openItsEditor", { hint: dragHint("tline") })} {...dragAs(`tline:${t.id}`)}>
            <span className="st-mb-dot fn" /> {t.name}
            <span className="st-muted st-mb-note">{t.length} s</span>
          </button>
        ))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.dataTables")}
        count={(graph.dataTables ?? []).length}
        onAdd={() => {
          const r = addTable(graph);
          useStudio.getState().setRenameNew(r.id);
          edit(() => r.graph);
          setTimeout(() => openTableEditor(r.id), 0);
        }}
        addTitle={tr("studio:myBlueprint.addADataTableRows")}
        open={(graph.dataTables ?? []).length > 0}
      >
        {(graph.dataTables ?? []).length === 0 && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.rowsOfValuesToLook")}</p>}
        {(graph.dataTables ?? []).map((t) => (
          <button key={t.id} type="button" className="st-mb-item" onClick={() => openTableEditor(t.id)} title={tr("studio:myBlueprint.openTheTable", { hint: dragHint("table") })} {...dragAs(`table:${t.id}`)}>
            <span className="st-mb-dot struct" /> {t.name}
            <span className="st-muted st-mb-note">{tr("studio:myBlueprint.nRows", { count: t.rows.length })}</span>
          </button>
        ))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.structs")}
        count={graph.structs?.length ?? 0}
        onAdd={() => {
          const r = addStruct(graph);
          edit(() => r.graph);
          useStudio.getState().setRenameNew(r.id);
          selectPart(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAStruct")}
        open={!!graph.structs?.length}
      >
        {!graph.structs?.length && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.recordsOfNamedValues")}</p>}
        {(graph.structs ?? []).map((st) => partItem(st.id, st.name, "st", `make:${st.id}`, `${st.fields.length} fields`))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.enums")}
        count={graph.enums?.length ?? 0}
        onAdd={() => {
          const r = addEnum(graph);
          edit(() => r.graph);
          useStudio.getState().setRenameNew(r.id);
          selectPart(r.id);
        }}
        addTitle={tr("studio:myBlueprint.addAnEnum")}
        open={!!graph.enums?.length}
      >
        {!graph.enums?.length && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.namedChoicesClassScoutTank")}</p>}
        {(graph.enums ?? []).map((e) => partItem(e.id, e.name, "en", `enum:${e.id}`, `${e.values.length} values`))}
      </Section>
      <Section
        title={tr("studio:myBlueprint.mapMarkers")}
        count={graph.markers?.length ?? 0}
        onAdd={() => {
          const r = addMarker(graph);
          edit(() => r.graph);
          selectPart(`mk:${r.id}`);
        }}
        addTitle={tr("studio:myBlueprint.addAMapMarker")}
        open={!!graph.markers?.length}
      >
        {!graph.markers?.length && <p className="st-muted st-mb-empty">{tr("studio:myBlueprint.whatAMap")}</p>}
        {(graph.markers ?? []).map((m) => (
          <button
            key={m.id}
            type="button"
            draggable
            onDragStart={(e) => {
              e.dataTransfer.setData(DRAG_PART, `marker:${m.id}`);
              e.dataTransfer.effectAllowed = "copy";
            }}
            className={`st-mb-item${part === `mk:${m.id}` ? " on" : ""}`}
            onClick={() => selectPart(`mk:${m.id}`)}
            {...itemKeys(`mk:${m.id}`, m.label)}
            title={tr("studio:myBlueprint.findMarker")}
          >
            <span className="st-mb-dot mk" style={{ background: m.colour || undefined }} /> {m.label}
            <span className="st-muted st-mb-note">{m.type}</span>
          </button>
        ))}
        <button type="button" className={`st-mb-item${part === "mk:" ? " on" : ""}`} onClick={() => selectPart("mk:")}>
          <span className="st-mb-dot mk" /> {tr("studio:myBlueprint.mapAdvice")}
          <span className="st-muted st-mb-note">{tr("studio:myBlueprint.sizePlayers")}</span>
        </button>
      </Section>
      <LibrarySection api={api} toast={toast} />
      <Section title={tr("studio:myBlueprint.snippets")} count={snippets.length}>
        <input className="st-field st-mb-filter" placeholder={tr("studio:myBlueprint.findASnippet")} value={filter} onChange={(e) => setFilter(e.target.value)} aria-label={tr("studio:myBlueprint.findASnippet")} />
        {shown.map((s) => (
          <div key={s.id} className="st-mb-snippet">
            <button
              type="button"
              draggable
              onDragStart={(e) => {
                e.dataTransfer.setData(DRAG_SNIPPET, s.id);
                e.dataTransfer.effectAllowed = "copy";
              }}
              className="st-mb-item"
              onClick={() => api?.snippetAtCenter(s)}
              onContextMenu={(e) =>
                cm.open(e, s.name, [
                  { get label() { return tr("studio:myBlueprint.addToTheGraph"); }, run: () => api?.snippetAtCenter(s) },
                  ...(s.mine
                    ? (["-", { get label() { return tr("studio:myBlueprint.delete2"); }, danger: true, run: () => void dropSnippet(s) }] as const)
                    : [{ get label() { return tr("studio:myBlueprint.delete"); }, disabled: true, get help() { return tr("studio:myBlueprint.builtInSnippetsStay"); }, run: () => {} }]),
                ])
              }
              title={tr("studio:myBlueprint.clickOrDrag", { description: s.description })}
            >
              <span className="st-mb-dot sn" /> {s.name}
              {s.mine && <span className="st-muted st-mb-note">{tr("studio:myBlueprint.yours")}</span>}
            </button>
            {s.mine && (
              <button
                type="button"
                className="st-mb-add"
                title={tr("studio:myBlueprint.deleteThisSnippet")}
                aria-label={tr("studio:a11y.deleteName", { name: s.name })}
                onClick={() => void dropSnippet(s)}
              >
                ×
              </button>
            )}
          </div>
        ))}
        <button type="button" className="btn small st-mb-save" onClick={() => void saveSelection()}>
          {tr("studio:myBlueprint.saveTheSelection")}
        </button>
      </Section>
    </aside>
  );
}
