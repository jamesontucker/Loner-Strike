// Text the game's config files hold in English (modes.ini's mode descriptions, addons.ini's
// add-on names and descriptions), shown in the app's language. The translations are the
// in-game dictionary's (GM_MODE_DESC_*, GM_ADDON_NAME_* / GM_ADDON_DESC_*), copied into
// locales/<lang>/gameText.json by scripts/i18n-game-to-app.py, so the game and the app say
// the same. A translation shows only while the config still has the dictionary's English:
// a host's own wording (or a mode the dictionary doesn't know) shows as written.
import { englishText, tr } from "./i18n";

function shown(key: string, english: string | undefined): string {
  if (!english) return english ?? "";
  const full = `gameText:${key}`;
  return englishText(full) === english.trim() ? tr(full) : english;
}

/** A mode's description (Play's mode cards, the mode in play). */
export const modeDesc = (m: { id: string; desc?: string }) => shown(`modes.${m.id}`, m.desc);
/** An add-on's name and description (Add-ons). */
export const addonName = (a: { id: string; name: string }) => shown(`addons.${a.id}.name`, a.name);
export const addonDesc = (a: { id: string; desc?: string }) => shown(`addons.${a.id}.desc`, a.desc);
