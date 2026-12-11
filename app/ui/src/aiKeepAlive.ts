// AI Conversation outside a game (the Try it sheet, Career's Locker room): the model runs while the
// page is open and ends when it's left. It's kept up by a start now and a keep-alive every 20 s (the app
// ends it 60 s after the last one); leaving the page stops it at once. A window that's minimized or
// hidden keeps it for HIDDEN_MS (a quick look elsewhere doesn't reload the model), then it's stopped
// until the window shows again. The app has the same limit on its side, for a window the page can't
// tell is hidden (smartchat::TRIAL_HIDDEN_LIMIT).
import { useEffect, useRef } from "react";
import { postJson } from "./api";

export const KEEP_MS = 20_000;
export const HIDDEN_MS = 120_000;

type Answer = { error?: string };

export function useAiKeepAlive(on: boolean, model?: string, onAnswer?: (r: Answer) => void, onStopped?: () => void) {
  const answer = useRef(onAnswer);
  answer.current = onAnswer;
  const stopped = useRef(onStopped);
  stopped.current = onStopped;
  useEffect(() => {
    if (!on) return;
    let live = true;
    // stopped for being hidden too long (started again when the window shows)
    let paused = false;
    let hiddenTimer: number | undefined;
    const body = (keep: boolean) => ({ ...(model ? { model } : {}), ...(keep ? { keep: true } : {}) });
    const start = (keep: boolean) =>
      postJson<Answer>("/api/smartchat/try/start", body(keep))
        .then((r) => {
          if (live) answer.current?.(r);
        })
        .catch(() => null);
    start(false);
    const timer = window.setInterval(() => {
      if (!paused) void start(true);
    }, KEEP_MS);
    const seen = () => {
      if (document.visibilityState === "hidden") {
        window.clearTimeout(hiddenTimer);
        hiddenTimer = window.setTimeout(() => {
          paused = true;
          void postJson("/api/smartchat/try/stop", {}).catch(() => null);
        }, HIDDEN_MS);
      } else {
        window.clearTimeout(hiddenTimer);
        if (paused) {
          paused = false;
          void start(false);
        }
      }
    };
    document.addEventListener("visibilitychange", seen);
    if (document.visibilityState === "hidden") seen();
    return () => {
      live = false;
      window.clearInterval(timer);
      window.clearTimeout(hiddenTimer);
      document.removeEventListener("visibilitychange", seen);
    };
  }, [on, model]);
  // leaving the page (or turning it off) stops it at once; a change of model only switches it
  useEffect(() => {
    if (!on) return;
    return () => {
      void postJson("/api/smartchat/try/stop", {})
        .catch(() => null)
        .then(() => stopped.current?.());
    };
  }, [on]);
}
