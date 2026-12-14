// What bots remember about you (botmemory.rs): the list per bot, the switches (your game's and each
// hosted server's), and forgetting (one moment, one bot, everything; a server's).
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJsonAt, postJsonAt } from "../../api";
import { tr } from "../../i18n";

export type Kind = "clutch" | "trade" | "knife" | "kept" | "tk" | "knifed" | "rude" | "broke";
export type Moment = { kind: Kind; good: boolean; map: string; first: number; last: number; strength: number; detail: number; until: number; text: string };
export type Numbers = { feeling: number; days: number; killed_you: number; you_killed: number; last_seen: number; text: string };
export type BotMemory = { bot: string; nickname: string; numbers: Numbers | null; moments: Moment[] };
export type ServerMemory = { id: string; name: string; remote: boolean; on: boolean | null };
export type View = { ok: boolean; game: boolean; on: boolean; you: string; bots: BotMemory[]; servers: ServerMemory[]; error?: string };
type Done = { ok?: boolean; error?: string; how?: "live" | "saved" };

export const KEY = ["botmemory"];

/** The kinds, grouped as the page shows them (good and bad of the same thing together) */
export const GROUPS: { id: string; kinds: Kind[] }[] = [
  { id: "clutch", kinds: ["clutch"] },
  { id: "trade", kinds: ["trade"] },
  { id: "promise", kinds: ["kept", "broke"] },
  { id: "knife", kinds: ["knife", "knifed"] },
  { id: "tk", kinds: ["tk"] },
  { id: "rude", kinds: ["rude"] },
];

/** Always your own game's (never the open server's): requests name a server themselves */
export function useBotMemory() {
  return useQuery({ queryKey: KEY, queryFn: ({ signal }) => getJsonAt<View>("/api/botmemory", null, signal), staleTime: 5000 });
}

const unreachable = (): Done => ({ ok: false, error: tr("botmemory:unreachable") });

/** A change; the list is read again after */
export function useMemoryPost() {
  const qc = useQueryClient();
  return async (path: "forget" | "clear" | "switch", body: unknown): Promise<Done> => {
    const r = await postJsonAt<Done>(`/api/botmemory/${path}`, body, null).catch(unreachable);
    await qc.invalidateQueries({ queryKey: KEY });
    return r;
  };
}

/** "inferno" for de_inferno */
export const shortMap = (map: string) => (map.includes("_") ? map.slice(map.indexOf("_") + 1) : map);
