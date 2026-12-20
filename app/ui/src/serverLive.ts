// Whether a running server answers: the server list says a process is running, the live
// connection (/api/state) says whether its console answers. Every place that shows a server's
// state (the top bar, its page's header, its Overview) uses the same wait, so they never disagree:
// for the first few seconds after it starts it's still connecting, after that it isn't answering.
import { useEffect, useState } from "react";

/** How long a running server may go without answering before it counts as not answering. */
export const QUIET_AFTER_MS = 6000;

/** "connecting" (running, no answer yet), "quiet" (running, no answer for QUIET_AFTER_MS),
 *  or null (it answers, or it isn't running). */
export function useLiveAnswer(running: boolean, answering: boolean, key = ""): "connecting" | "quiet" | null {
  const [quiet, setQuiet] = useState(false);
  useEffect(() => {
    setQuiet(false);
    if (!running || answering) return;
    const t = setTimeout(() => setQuiet(true), QUIET_AFTER_MS);
    return () => clearTimeout(t);
  }, [running, answering, key]);
  if (!running || answering) return null;
  return quiet ? "quiet" : "connecting";
}
