// The Career additions' one route: POST /api/career/:id/more {do, ...} (career/more.rs act).
// Every action answers with the whole view (and "did": the action's short result).
import { useCallback } from "react";
import { postJson, useActions } from "../../../api";
import { useT } from "../../../i18n";
import { useToast } from "../../../ui";
import { failed, type Fail, type View } from "../types";

export type MoreReply = View & { did?: Record<string, unknown> };

/** `act({do: "rest"}, "more:rest", t("...busy"))`: posts, sets the view, toasts an error.
 *  `busy(key)` is true while that action runs (a spinner + label on its button). */
export function useMoreAct(view: View, setView: (v: View) => void) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const act = useCallback(
    (body: { do: string } & Record<string, unknown>, key: string, label = "", after?: (r: MoreReply) => void) =>
      run(
        key,
        async () => {
          const r = await postJson<MoreReply | Fail>(`/api/career/${encodeURIComponent(view.career.id)}/more`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
          if (failed(r)) return toast(r.error);
          setView(r);
          after?.(r);
        },
        label,
      ),
    [run, setView, t, toast, view.career.id],
  );
  return { act, busy };
}

// (an upload keeps its fixed name, banner.png or music.mp3: a new picture of the same type has the
// same address, so the page would keep showing the old one. Each upload or removal this session
// counts up its kind, and the address carries the count)
const fileRevs = new Map<string, number>();
const revKey = (careerId: string, name: string) => `${careerId}/${name.startsWith("music") ? "music" : "image"}`;
/** a new site file of this kind was uploaded or removed: its address changes */
export function bumpSiteFile(careerId: string, kind: "image" | "music") {
  const k = revKey(careerId, kind);
  fileRevs.set(k, (fileRevs.get(k) ?? 0) + 1);
}

/** A site file's address (the MP3, the banner picture): byte ranges work, so audio can seek */
export function siteFileUrl(careerId: string, name: string) {
  const rev = fileRevs.get(revKey(careerId, name)) ?? 0;
  return `/api/career/${encodeURIComponent(careerId)}/site-file/${encodeURIComponent(name)}${rev ? `?r=${rev}` : ""}`;
}
