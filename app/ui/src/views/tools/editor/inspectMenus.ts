// The Inspector's right-click menus' items (InspectMenu draws them).

import { canPasteTransform, clipNow, copyProps, copyTransform, copyValue, pasteProps, pasteTransform, pasteValue, rowWord, type XfRow } from "./inspectClip";
import type { MenuItem } from "./InspectMenu";
import { keysOf } from "./Shortcuts";
import { useEditor } from "./store";
import { tr } from "../../../i18n";

const k = (id: string) => keysOf(id)[0];

/** Copy / Paste properties (onto the picked entities). */
export function propItems(): MenuItem[] {
  const ents = useEditor.getState().sel.entities.length;
  return [
    { get label() { return tr("editor:inspectMenus.copyProperties"); }, run: () => copyProps(), disabled: !ents, keys: k("edit.copyProps"), get tip() { return tr("editor:inspectMenus.itsKeysButNotIts"); } },
    { get label() { return tr("editor:inspectMenus.pasteProperties"); }, run: () => void pasteProps(), disabled: !ents || clipNow()?.kind !== "props", keys: k("edit.pasteProps"), get tip() { return tr("editor:inspectMenus.ontoEveryPickedEntityKeys"); } },
  ];
}

/** A Transform row's menu (or the whole Transform's, from its header). */
export function transformItems(row?: XfRow): MenuItem[] {
  const what = row ? rowWord(row) : "Transform";
  return [
    { label: `Copy ${what}`, run: () => copyTransform(row), keys: row ? undefined : k("edit.copyTransform") },
    { label: `Paste ${what}`, run: () => void pasteTransform(row), disabled: !canPasteTransform(row), keys: row ? undefined : k("edit.pasteTransform") },
    ...(row ? [{ get label() { return tr("editor:inspectMenus.copyTheWholeTransform"); }, run: () => copyTransform() }, { get label() { return tr("editor:inspectMenus.pasteTheWholeTransform"); }, run: () => void pasteTransform(), disabled: !canPasteTransform() }] : []),
    null,
    ...propItems(),
  ];
}

/** A key's menu: its value, then the properties. */
export function keyItems(key: string, value: string): MenuItem[] {
  const c = clipNow();
  const n = useEditor.getState().sel.entities.length;
  return [
    { label: `Copy ${key}`, run: () => copyValue(key, value), tip: value ? `"${value}"` : "(empty)" },
    { label: n > 1 ? tr("editor:inspectMenus.pasteIntoEntities", { key, n }) : tr("editor:inspectMenus.pasteInto", { key }), run: () => void pasteValue(key), disabled: c?.kind !== "value", tip: c?.kind === "value" ? `"${c.value}" (from ${c.key})` : tr("editor:inspectMenus.copyAValueFirst") },
    null,
    ...propItems(),
  ];
}
