// Talking to your own game's bots, for pages that only say how it's set: whether voice and AI
// Conversation are on, each a link to where they're changed (the Bots page's AI & voice tab).

import { useQuery } from "@tanstack/react-query";
import { create } from "zustand";
import { getJsonAt, ON_THIS_COMPUTER, targetKey } from "../api";
import { tr } from "../i18n";
import { useNav } from "../store";
import type { Status as VoiceStatus } from "./PlayVoice";
import { tierName, useSmartChat, waitsForDownload, type ScInfo } from "./SmarterChat";
import { keyLabel } from "./tools/playercfg/catalog";

// ---- the Bots page's tabs ------------------------------------------------------------

export type BotsTab = "bots" | "ai";
/** The Bots page's open tab, per target, kept while the app runs (as a server's page keeps its tab). */
const useTabs = create<{ open: Record<string, BotsTab> }>(() => ({ open: {} }));
export const useBotsTab = (): BotsTab => useTabs((s) => s.open[targetKey()] ?? "bots");
export function setBotsTab(tab: BotsTab, target = targetKey()) {
  useTabs.setState((s) => ({ open: { ...s.open, [target]: tab } }));
  document.querySelector(".content")?.scrollTo({ top: 0 });
}
/** Opens your own game's Bots page on one of its tabs. */
export function openBots(tab: BotsTab) {
  setBotsTab(tab, "local");
  useNav.getState().go("bots");
}

// ---- how they're set -----------------------------------------------------------------

export const VOICE_KEY = ["playvoice"];
/** Your own game's voice (playvoice.rs): only on the computer, whose microphone it is. `every`:
 *  how often to ask, in ms. */
export function usePlayVoice(every: number | ((s: VoiceStatus | undefined) => number) = 4000) {
  return useQuery({
    queryKey: VOICE_KEY,
    enabled: ON_THIS_COMPUTER,
    queryFn: async ({ signal }) => {
      const r = await getJsonAt<VoiceStatus>("/api/playvoice", null, signal);
      if (!r.mode) throw new Error("no voice status");
      return r;
    },
    refetchInterval: (q) => (typeof every === "number" ? every : every(q.state.data)),
  });
}

export type TalkStatus = { text: string; tone: "" | "ok" | "err" };
const tt = (k: string, v?: Record<string, string | number>) => tr(`bots:talkStatus.${k}`, v);

export function voiceTalk(st: VoiceStatus): TalkStatus | null {
  if (!st.supported || !st.program) return null;
  if (st.installing) return { text: tt("voiceDownloading", { pct: Math.round(st.progress * 100) }), tone: "" };
  if (st.mode === "off") return { text: tt("voiceOff"), tone: "" };
  if (st.silent) return { text: tt("voiceNoSound"), tone: "err" };
  if (!st.installed || st.error) return { text: tt("voiceProblem"), tone: "err" };
  return { text: st.mode === "ptt" ? tt("voiceKey", { key: keyLabel(st.key) }) : tt("voiceOn"), tone: "ok" };
}

export function aiTalk(d: ScInfo): TalkStatus | null {
  if (!d.supported || !d.status) return null;
  if (waitsForDownload(d, "play")) return { text: tt("aiDownloading", { pct: d.download!.percent }), tone: "" };
  if (!d.enabled) return { text: tt("aiOff"), tone: "" };
  if (d.status.state === "failed") return { text: tt("aiProblem"), tone: "err" };
  return { text: d.choice ? tt("aiModel", { model: tierName(d.choice.current) }) : tt("aiOn"), tone: "ok" };
}

/** "Voice: on, hold C" and "AI Conversation: Full", for your own game. Null: still loading, or
 *  it can't be used here. */
export function useBotTalk(): { voice: TalkStatus | null; ai: TalkStatus | null } {
  const voice = usePlayVoice().data;
  const ai = useSmartChat().data;
  return { voice: voice ? voiceTalk(voice) : null, ai: ai ? aiTalk(ai) : null };
}

/** Both on one line, each opening the AI & voice tab. Keeps its line's height while loading. */
export function BotTalkStatus({ lead = false }: { lead?: boolean }) {
  const { voice, ai } = useBotTalk();
  const list: TalkStatus[] = [...(lead ? [{ text: tr("servers:tabs.aiVoice"), tone: "" as const }] : []), ...[voice, ai].filter((s) => s !== null)];
  return (
    <p className="bot-talk small-note">
      {list.map((s, i) => (
        <button key={i} type="button" className={`link inline ${s.tone}`} onClick={() => openBots("ai")}>
          {s.text}
        </button>
      ))}
    </p>
  );
}
