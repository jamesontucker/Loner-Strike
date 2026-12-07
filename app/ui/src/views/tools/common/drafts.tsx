// 1.2: unsaved work in Game Mode Studio, Plugin Studio and Creature Studio is kept every few
// seconds in a recovery copy (app: tools/drafts.rs), like the Map editor's autosave. When the
// tool opens and a copy is there (the app crashed or was closed without saving), a line at
// the top offers Recover / Discard. A failed write says so once (not every few seconds).

import { useEffect, useRef, useState } from "react";
import { fmtDate, serverText, tr, type Vars } from "../../../i18n";
import { useDirtyStore } from "../../../store";
import { BusyButton, useToast } from "../../../ui";
import { post, tryGet } from "./api";

const tx = (k: string, v?: Vars) => tr(`drafts.${k}`, v, "toolsCommon");

export type DraftTool = "studio" | "plugins" | "creatures" | "waves" | "weapons" | "weapon-modes" | "classes" | "class-modes";
/** The words of this part, for the pages' own drafts. */
export const draftText = tx;
export type Draft<T> = { found: boolean; name?: string; time?: number; data?: T };

/** How often unsaved work is written to its recovery copy. */
const DRAFT_MS = 15_000;

export const readDraft = <T,>(tool: DraftTool) => tryGet<Draft<T>>(`/api/tools/drafts/${tool}`);
export const discardDraft = (tool: DraftTool) => post(`/api/tools/drafts/${tool}/discard`, {});
const keepDraft = (tool: DraftTool, name: string, data: unknown) => post(`/api/tools/drafts/${tool}`, { name, data });

/** Keeps a recovery copy while `dirty`: `snapshot` gives its name and data. Saved (dirty goes
 *  back to false), or the edits left behind on purpose: the copy goes. */
export function useDraft(tool: DraftTool, dirty: boolean, snapshot: () => { name: string; data: unknown } | null) {
  const toast = useToast();
  const snap = useRef(snapshot);
  snap.current = snapshot;
  const last = useRef("");
  const failed = useRef(false);
  const wasDirty = useRef(false);

  useEffect(() => {
    if (!dirty) {
      if (wasDirty.current) {
        last.current = "";
        void discardDraft(tool);
      }
      wasDirty.current = false;
      return;
    }
    wasDirty.current = true;
    let live = true;
    const write = async () => {
      const s = snap.current();
      if (!s) return;
      const text = JSON.stringify(s);
      if (text === last.current) return;
      const r = await keepDraft(tool, s.name, s.data);
      if (!live) return;
      if (r.error) {
        // said once, until a write works again
        if (!failed.current) toast(tx("writeFailed", { reason: serverText(r) }), true);
        failed.current = true;
        return;
      }
      failed.current = false;
      last.current = text;
    };
    const id = setInterval(() => void write(), DRAFT_MS);
    return () => {
      live = false;
      clearInterval(id);
    };
  }, [dirty, tool, toast]);

  // "Leave without saving" (store.ts forgetUnsavedEdits): what was left goes
  useEffect(() => {
    const forget = () => {
      if (!wasDirty.current) return;
      wasDirty.current = false;
      last.current = "";
      void discardDraft(tool);
    };
    window.addEventListener("ls-edits-forgotten", forget);
    return () => window.removeEventListener("ls-edits-forgotten", forget);
  }, [tool]);
}

/** Before a part of a page with unsaved edits (its useDirty key and draft, the same word) goes away:
 *  asks, and forgets that part's recovery copy on a yes (the rest of the page's stay). */
export async function mayLeave(tool: DraftTool, ask: (q: string, o: { ok: string; danger?: boolean }) => Promise<boolean>): Promise<boolean> {
  if (!useDirtyStore.getState().dirty[tool]) return true;
  if (!(await ask(tr("common:shared.leaveAsk"), { ok: tr("common:shared.leave"), danger: true }))) return false;
  void discardDraft(tool);
  return true;
}

/** "Unsaved changes to X from 10:42 were kept. Recover / Discard", when a copy is there. */
export function DraftBanner<T>({ tool, hidden, onRecover }: { tool: DraftTool; hidden?: boolean; onRecover: (data: T, name: string) => void | Promise<void> }) {
  const [d, setD] = useState<Draft<T> | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let live = true;
    void readDraft<T>(tool).then((r) => live && !r.error && r.found && setD(r));
    return () => {
      live = false;
    };
  }, [tool]);
  if (!d?.found || hidden) return null;
  const when = d.time ? fmtDate(d.time * 1000, { dateStyle: "short", timeStyle: "short" }) : "";
  const name = d.name || tx("untitled");
  return (
    <div className="banner tools-draft" role="status">
      <span>{when ? tx("keptWhen", { name, when }) : tx("kept", { name })}</span>
      <span className="tools-draft-actions">
        <BusyButton
          className="btn small primary"
          busy={busy}
          label={tx("recover")}
          busyLabel={tx("recovering")}
          onClick={async () => {
            setBusy(true);
            try {
              if (d.data !== undefined) await onRecover(d.data, name);
            } finally {
              setBusy(false);
              setD(null);
            }
          }}
        />
        <button
          type="button"
          className="btn small"
          disabled={busy}
          onClick={() => {
            void discardDraft(tool);
            setD(null);
          }}
        >
          {tx("discard")}
        </button>
      </span>
    </div>
  );
}
