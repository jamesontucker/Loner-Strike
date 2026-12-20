// The mode a stopped server is set to start in ("Start in" on its page), so its Rules, Bots and
// the rest show that mode's settings for the next start (Settings.tsx useSaved), as Play's pages
// follow the mode on Play's form. Kept for this run of the app.
import { create } from "zustand";

export const useServerStartMode = create<{ mode: Record<string, string>; set: (id: string, mode: string) => void }>((set) => ({
  mode: {},
  set: (id, mode) => set((s) => ({ mode: { ...s.mode, [id]: mode } })),
}));
