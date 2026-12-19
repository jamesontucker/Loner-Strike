// Bot friends (botfriends.rs, docs/notes/BotFriends.md): the saved list, who was in your last
// game, and what changes it. Not the Friends page (sharing your game with people).
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJson, postJson } from "../../api";
import { fmtDate, tr } from "../../i18n";

export type Stats = { aim: number; reflexes: number; nerve: number; teamwork: number; aggression: number; utility: number };
export type Card = { format: string; version: number; name: string; country: string; age: number; pos: string; gun: string; traits: string; bio: string; pitch: number; stats: Stats; gender: string; arch?: string; /** the mic habit set on the card ("" or missing: automatic) */ mic?: string; /** a voice pack id picked for them ("" automatic) */ voice?: string };
export type MicHabit = "loves" | "sometimes" | "rarely" | "never";
export type Kind = "bot" | "made" | "real";
export type Team = "with" | "against" | "random";
export type BotFriend = { id: string; card: Card; kind: Kind; invited: boolean; always: boolean; team: Team; added: number; history: { games: number; last: number; affinity: number; kills: number; deaths: number }; /** how much he talks on the voice chat: set on the card, or worked out from it */ micHabit?: MicHabit };
export type LastPlayer = { name: string; arch: string; traits: string; kills: number; deaths: number; rel: number; fam: number; bot: boolean; friend: boolean };
export type LastGame = { map: string; mode: string; when: number; players: LastPlayer[] };
export type Unfriend = { name: string; reason: "tk" | "insult"; at: number };
export type FriendsView = { friends: BotFriend[]; max: number; maxInvited: number; invited: number; last: LastGame | null; notes: Unfriend[]; game: boolean };
type Fail = { ok: false; error: string };
export type Reply = (FriendsView & { done?: unknown }) | Fail;

export const failed = (r: unknown): r is Fail => !!r && typeof r === "object" && (r as Fail).ok === false;
export const KEY = ["botfriends"];
export const BUDGET = 340;
export const SKILLS = ["aim", "reflexes", "nerve", "teamwork", "utility"] as const;
export const POSITIONS = ["entry", "awp", "support", "lurk", "anchor"] as const;
export const GUNS = ["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"] as const;

const unreachable = (): Fail => ({ ok: false, error: tr("botfriends:errors.unreachable") });

/** The list (gm_people's events and the last game applied on the way) */
export function useBotFriends(enabled = true) {
  return useQuery({ queryKey: KEY, queryFn: () => getJson<FriendsView>("/api/botfriends"), staleTime: 5000, enabled });
}

/** A change to the list; the answer is the new list, put in the cache */
export function useFriendsPost() {
  const qc = useQueryClient();
  return async (path: string, body: unknown): Promise<Reply> => {
    const r = await postJson<Reply>(`/api/botfriends/${path}`, body).catch(unreachable);
    if (!failed(r)) qc.setQueryData(KEY, r);
    return r;
  };
}

export async function exportCard(id: string): Promise<{ ok?: boolean; file?: Card; error?: string }> {
  return getJson<{ ok?: boolean; file?: Card; error?: string }>(`/api/botfriends/${encodeURIComponent(id)}/export`).catch(unreachable);
}

/** A file saved from the page (a download) */
export function saveFile(name: string, data: unknown) {
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

export const fileName = (name: string) => `${name.trim().replace(/[^A-Za-z0-9_-]/g, "") || "friend"}.lsplayer`;
export const when = (at: number) => (at ? fmtDate(at * 1000, { month: "short", day: "numeric" }) : "");
