// Key names in shortcuts, in the app's language (docs/TRANSLATING.md, Key names): keyboards
// differ ("Strg", "Umschalt" and "Entf" on a German one, "Maj" and "Suppr" on a French one),
// so the names come from common:keyNames.*, English by default. On a Mac the modifiers are its
// symbols (⌘ ⌥ ⇧), the same in every language.
import { tr } from ".";

export const MAC = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);

/** key names as the app writes them -> common:keyNames.* */
const NAMES: Record<string, string> = {
  ctrl: "ctrl", control: "ctrl", mod: "ctrl", cmd: "cmd", meta: "cmd", shift: "shift", alt: "alt", option: "alt",
  delete: "delete", del: "delete", backspace: "backspace", enter: "enter", return: "enter", esc: "esc", escape: "esc",
  space: "space", tab: "tab", insert: "insert", ins: "insert", home: "home", end: "end", pageup: "pageUp", "page up": "pageUp", pgup: "pageUp",
  pagedown: "pageDown", "page down": "pageDown", pgdn: "pageDown", capslock: "capsLock", "caps lock": "capsLock", pause: "pause",
  arrowup: "up", up: "up", arrowdown: "down", down: "down", arrowleft: "left", left: "left", arrowright: "right", right: "right",
};
// ("Mod" is ⌘ there; a written "Ctrl" means the Control key: ⌃)
const MAC_MOD: Record<string, string> = { mod: "⌘", cmd: "⌘", meta: "⌘", ctrl: "⌃", control: "⌃", alt: "⌥", option: "⌥", shift: "⇧" };

/** One key's name ("Delete" -> "Entf" in German); letters, digits and F-keys stay as they are. */
export function keyName(k: string): string {
  const id = NAMES[k.toLowerCase()];
  return id ? tr(`common:keyNames.${id}`) : k;
}

/** A shortcut as shown: "Mod+Shift+Z" -> "Ctrl+Shift+Z" ("Strg+Umschalt+Z" in German),
 *  "⌘⇧Z" on a Mac. "Mod" is Ctrl, or ⌘ on a Mac. */
export function shortcut(combo: string): string {
  const parts = combo === "+" ? ["+"] : combo.split(/\+(?!$)/);
  const key = parts.pop() ?? "";
  if (MAC) return parts.map((m) => MAC_MOD[m.toLowerCase()] ?? keyName(m)).join("") + keyName(key);
  return [...parts, key].map(keyName).join("+");
}

/** The Ctrl key's prefix in a shortcut written out in text: "Ctrl+" ("Strg+"), or "⌘" on a Mac. */
export const modPrefix = () => (MAC ? "⌘" : `${keyName("Ctrl")}+`);

/** A list of shortcuts or key names written as text ("Shift+Mod+Z / Ctrl+Y", "Esc"): the
 *  modifier and named keys in it said the app's way. Words that aren't key names stay. */
export function keysText(text: string): string {
  return text.replace(/(?:\b(?:Mod|Ctrl|Cmd|Shift|Alt)\+)+(?:[^\s/+,]+|\+)|\b(?:Esc|Delete|Backspace|Enter|Space|Tab|Home|End|Page Up|Page Down)\b/g, (m) => (m.includes("+") ? shortcut(m) : keyName(m)));
}

/** 1.2: the shortcuts a sentence names, for {{mod}}, {{save}} and the like in it: Ctrl and Alt
 *  ("Strg" in German), or ⌘ and ⌥ on a Mac. */
export const keyVars = () => ({
  mod: MAC ? "⌘" : keyName("Ctrl"),
  alt: MAC ? "⌥" : keyName("Alt"),
  save: shortcut("Mod+S"),
  compile: shortcut("Mod+Enter"),
  undo: shortcut("Mod+Z"),
  redo: shortcut("Mod+Shift+Z"),
  copy: shortcut("Mod+C"),
  paste: shortcut("Mod+V"),
});
