// Game modes in groups (the UX audit's P8, owner-approved): every list of modes shows them under
// small headings, the same list (no tabs, no extra click): Classic first, then by kind of play,
// More modes last.
//
// Where a mode is listed comes from the app (prefs.rs, GET /api/app/mode-groups for your game or
// the open server): its modes.ini line's sixth field (a Game Mode Studio mode's Category, a
// Community mode's with it), else the built-in modes' own group by id, else More modes; and over
// that this computer's "Move to…" (the app's settings, so the overlay and the phone agree).
// The in-game Game Mode Menu (F3) and votes read the same field (gamemodes.sma).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJsonAt, postJson, targetKey } from "./api";
import { serverText, tr } from "./i18n";
import { modeName } from "./gameText";
import { useToast } from "./ui";

/** The groups, in their order: More modes ("more") last */
export const MODE_GROUP_IDS = ["classic", "dm", "weapon", "zombies", "survival", "movement", "party", "rpg", "more"] as const;
/** A mode's own category can be any but More modes (that's "none") */
export const CATEGORY_IDS = MODE_GROUP_IDS.filter((g) => g !== "more");
export const MORE = "more";
export const groupLabel = (id: string) => tr(`common:modeGroups.${MODE_GROUP_IDS.includes(id as never) ? id : MORE}`);

type Reply = { groups?: string[]; modes?: Record<string, string>; rank?: Record<string, number>; moved?: Record<string, string>; error?: string };
const KEY = ["modeGroups"];

export type ModeGroup<T> = { id: string; label: string; items: T[] };
export type Grouping = {
  /** the app has answered: until then lists stay as one list, A to Z */
  ready: boolean;
  /** a mode's group, whether this computer moved it there, and its own group (where Put back puts it) */
  groupOf: (id: string) => { group: string; moved: boolean; own: string };
  /** a list in its groups (each group's built-in modes in their order, the others by name), empty groups left out */
  group: <T>(list: T[], mode: (x: T) => { id: string; name: string }) => ModeGroup<T>[];
};

/** Where your game's (or the open server's) modes are listed. `target`: another than the page's own. */
export function useModeGroups(target?: string): Grouping {
  const t = target ?? targetKey();
  const q = useQuery({
    queryKey: [...KEY, t],
    queryFn: ({ signal }) => getJsonAt<Reply>("/api/app/mode-groups", t === "local" ? null : t, signal),
    staleTime: 30_000,
  });
  // (an answer without the groups: an app from before, one list A to Z)
  return grouping(q.data && Array.isArray(q.data.groups) ? q.data : null);
}

export function grouping(d: Reply | null): Grouping {
  const groupOf = (id: string) => {
    const o = d?.modes?.[id];
    const own = o && MODE_GROUP_IDS.includes(o as never) ? o : MORE;
    const mv = d?.moved?.[id];
    return mv && MODE_GROUP_IDS.includes(mv as never) && mv !== own ? { group: mv, moved: true, own } : { group: own, moved: false, own };
  };
  return {
    ready: !!d,
    groupOf,
    group: <T,>(list: T[], mode: (x: T) => { id: string; name: string }) => {
      const byName = (a: T, b: T) => modeName(mode(a)).localeCompare(modeName(mode(b)));
      if (!d) return [{ id: "", label: "", items: [...list].sort(byName) }];
      const rank = (x: T) => d.rank?.[mode(x).id] ?? 1000;
      return MODE_GROUP_IDS.map((g) => ({ id: g as string, label: groupLabel(g), items: list.filter((x) => groupOf(mode(x).id).group === g).sort((a, b) => rank(a) - rank(b) || byName(a, b)) })).filter((g) => g.items.length > 0);
    },
  };
}

/** "Move to…": this computer lists a mode in another group (null: back in its own) */
export function useMoveMode() {
  const qc = useQueryClient();
  const toast = useToast();
  return async (mode: { id: string; name: string }, group: string | null) => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/app/mode-groups", { mode: mode.id, group }).catch((): { error: string } => ({ error: tr("common:errors.unreachable") }));
    if (r.error) return toast(serverText(r), true);
    toast(group ? tr("common:modeGroups.movedTo", { mode: modeName(mode), group: groupLabel(group) }) : tr("common:modeGroups.putBackDone", { mode: modeName(mode) }));
    // (every target's lists: the move is this computer's, whatever game or server)
    await qc.invalidateQueries({ queryKey: KEY });
  };
}
