// Text the game's config files hold in English (modes.ini's mode names and descriptions,
// addons.ini's add-on names and descriptions, presets.ini's built-in presets), shown in the
// app's language. The translations are the in-game dictionary's (GM_MODE_NAME_*,
// GM_MODE_DESC_*, GM_ADDON_NAME_* / GM_ADDON_DESC_*, GM_PRESET_NAME_* / GM_PRESET_DESC_*), copied into
// locales/<lang>/gameText.json by scripts/i18n-game-to-app.py, so the game and the app say
// the same. A translation shows only while the config still has the dictionary's English:
// a host's own wording (or a mode the dictionary doesn't know) shows as written. Display
// only: ids go back to the backend, never these texts.
import { englishText, hasText, tr } from "./i18n";

/** A key's text while `english` is still the catalog's English, else `english` as it is. */
export function shownAs(full: string, english: string | undefined): string {
  if (!english) return english ?? "";
  return englishText(full) === english.trim() ? tr(full) : english;
}
const shown = (key: string, english: string | undefined) => shownAs(`gameText:${key}`, english);

/** A mode's name, for showing only: the backend always gets the mode's id. */
export const modeName = (m: { id: string; name?: string }) => shown(`modeNames.${m.id}`, m.name || m.id);
/** A mode's name from its id alone (a creation's "made for" modes): a built-in mode's name, else the id. */
export const modeNameOf = (id: string) => (hasText(`gameText:modeNames.${id}`) ? tr(`gameText:modeNames.${id}`) : id);
/** A mode's description (Play's mode cards, the mode in play). */
export const modeDesc = (m: { id: string; desc?: string }) => shown(`modes.${m.id}`, m.desc);
/** A built-in mode's description from its id alone (lists that only carry ids and names), else "". */
export const modeDescOf = (id: string) => (hasText(`gameText:modes.${id}`) ? tr(`gameText:modes.${id}`) : "");
/** An add-on's name and description (Add-ons). */
export const addonName = (a: { id: string; name: string }) => shown(`addons.${a.id}.name`, a.name);
export const addonDesc = (a: { id: string; desc?: string }) => shown(`addons.${a.id}.desc`, a.desc);
/** A preset's name and description (Play's presets): a built-in preset's translation. */
export const presetName = (p: { id: string; name: string }) => shown(`presets.${p.id}.name`, p.name);
export const presetDesc = (p: { id: string; desc?: string }) => shown(`presets.${p.id}.desc`, p.desc);

/** A catalog mod's name and description (Setup, Mods: catalog/parts/*.json, English): its mode's
 *  or add-on's name as above, the description by its id (mods:catalog.<id>). */
export const catalogName = (c: { id: string; kind: string; name: string }) =>
  c.kind === "mode" ? modeName({ id: c.id.replace(/^mode-/, ""), name: c.name }) : c.kind === "addon" ? addonName({ id: c.id.replace(/^addon-/, ""), name: c.name }) : c.name;
export const catalogDesc = (c: { id: string; description?: string }) => shownAs(`mods:catalog.${c.id}`, c.description);
