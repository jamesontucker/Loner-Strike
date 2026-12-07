// 1.2: unsaved work in Game Mode Studio, Plugin Studio and Creature Studio is kept every few
// seconds in a recovery copy (app: tools/drafts.rs), like the Map editor's autosave. When the
// tool opens and a copy is there (the app crashed or was closed without saving), a line at
// the top offers Recover / Discard, and the copy stays until one is picked. A failed write says so once (not every few seconds).

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { fmtDate, serverText, tr, type Vars } from "../../../i18n";
import { useDirtyStore } from "../../../store";
import { BusyButton, useToast } from "../../../ui";
import { post, tryGet } from "./api";

const tx = (k: string, v?: Vars) => tr(`drafts.${k}`, v, "toolsCommon");

export type DraftTool = "studio" | "plugins" | "creatures" | "waves" | "weapons" | "weapon-modes" | "classes" | "class-modes";
/** The words of this part, for the pages' own drafts. */
export const draftText = tx;
export type Draft<T> = { found: boolean; id?: string; name?: string; time?: number; data?: T };

/** How often unsaved work is written to its recovery copy. */
const DRAFT_MS = 15_000;

/** A page that's editing: its own copy's id, whether it has unsaved edits, and the copies recovered
 *  into it, which go once its own copy has what was in them (or it's saved). A copy that hasn't been
 *  answered is nobody's: only Recover or Discard ends it. */
type Live = { id: string; dirty: boolean; recovered: string[] };
const live: Partial<Record<DraftTool, Live>> = {};
const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(16).padStart(2, "0")).join("");

// one request at a time for each tool, in order: a copy on its way out mustn't land after the
// save that forgets it
const last: Partial<Record<DraftTool, Promise<unknown>>> = {};
function inOrder<T>(tool: DraftTool, f: () => Promise<T>): Promise<T> {
  const p = (last[tool] ?? Promise.resolve()).then(f, f);
  last[tool] = p.catch(() => null);
  return p;
}

const base = (tool: DraftTool) => `/api/tools/drafts/${tool}`;
const readDraft = <T,>(tool: DraftTool) => inOrder(tool, () => tryGet<Draft<T>>(`${base(tool)}?by=${live[tool]?.id ?? ""}`));
const keepDraft = (tool: DraftTool, by: string, name: string, data: unknown) => inOrder(tool, () => post(base(tool), { by, name, data }));
const forgetDraft = (tool: DraftTool, id: string) => inOrder(tool, () => post(`${base(tool)}/discard`, { id }));

/** Forgets the page's own copy, and those recovered into it (saved, or left behind on purpose). */
export function discardDraft(tool: DraftTool) {
  const me = live[tool];
  if (!me) return;
  for (const id of [me.id, ...me.recovered.splice(0)]) void forgetDraft(tool, id);
}

/** Keeps a recovery copy while `dirty`: `snapshot` gives its name and data. Saved (dirty goes
 *  back to false), or the edits left behind on purpose: the copy goes. */
export function useDraft(tool: DraftTool, dirty: boolean, snapshot: () => { name: string; data: unknown } | null) {
  const toast = useToast();
  const [me] = useState<Live>(() => ({ id: newId(), dirty: false, recovered: [] }));
  const snap = useRef(snapshot);
  snap.current = snapshot;
  const kept = useRef("");
  const failed = useRef(false);
  const wasDirty = useRef(false);

  // (before the banner's own effect, which asks for the copies that aren't this page's)
  useLayoutEffect(() => {
    live[tool] = me;
    return () => {
      if (live[tool] === me) delete live[tool];
    };
  }, [tool, me]);
  useLayoutEffect(() => {
    me.dirty = dirty;
  }, [me, dirty]);

  useEffect(() => {
    if (!dirty) {
      if (wasDirty.current) {
        kept.current = "";
        discardDraft(tool);
      }
      wasDirty.current = false;
      return;
    }
    wasDirty.current = true;
    let on = true;
    const write = async () => {
      const s = snap.current();
      if (!s) return;
      const text = JSON.stringify(s);
      if (text === kept.current) return;
      const had = [...me.recovered];
      const r = await keepDraft(tool, me.id, s.name, s.data);
      if (!on) return;
      if (r.error) {
        // said once, until a write works again
        if (!failed.current) toast(tx("writeFailed", { reason: serverText(r) }), true);
        failed.current = true;
        return;
      }
      failed.current = false;
      kept.current = text;
      // (what was recovered is in this copy now)
      me.recovered = me.recovered.filter((id) => !had.includes(id));
      for (const id of had) void forgetDraft(tool, id);
    };
    const id = setInterval(() => void write(), DRAFT_MS);
    return () => {
      on = false;
      clearInterval(id);
    };
  }, [dirty, tool, me, toast]);

  // "Leave without saving" (store.ts forgetUnsavedEdits): what was left goes
  useEffect(() => {
    const forget = () => {
      if (!wasDirty.current) return;
      wasDirty.current = false;
      kept.current = "";
      discardDraft(tool);
    };
    window.addEventListener("ls-edits-forgotten", forget);
    return () => window.removeEventListener("ls-edits-forgotten", forget);
  }, [tool]);
}

/** Whether the page has the recovered edits: unsaved, a moment after it was given them. */
async function tookIt(tool: DraftTool): Promise<boolean> {
  for (let i = 0; i < 30; i++) {
    if (live[tool]?.dirty) return true;
    await new Promise((r) => setTimeout(r, 50));
  }
  return false;
}

/** Before a part of a page with unsaved edits (its useDirty key and draft, the same word) goes away:
 *  asks, and forgets that part's recovery copy on a yes (the rest of the page's stay). */
export async function mayLeave(tool: DraftTool, ask: (q: string, o: { ok: string; danger?: boolean }) => Promise<boolean>): Promise<boolean> {
  if (!useDirtyStore.getState().dirty[tool]) return true;
  if (!(await ask(tr("common:shared.leaveAsk"), { ok: tr("common:shared.leave"), danger: true }))) return false;
  discardDraft(tool);
  return true;
}

/** "Unsaved changes to X from 10:42 were kept. Recover / Discard", when a copy is there. It comes
 *  back until it's answered: a Recover the page couldn't use (another game's: `onRecover` says
 *  false, or leaves the page with nothing unsaved) isn't an answer. */
export function DraftBanner<T>({ tool, hidden, onRecover }: { tool: DraftTool; hidden?: boolean; onRecover: (data: T, name: string) => unknown }) {
  const [d, setD] = useState<Draft<T> | null>(null);
  const [busy, setBusy] = useState(false);
  // (one discarded: an older one may be there)
  const [again, setAgain] = useState(0);
  useEffect(() => {
    let on = true;
    void readDraft<T>(tool).then((r) => on && !r.error && r.found && setD(r));
    return () => {
      on = false;
    };
  }, [tool, again]);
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
              const r = d.data === undefined ? false : await onRecover(d.data, name);
              if (typeof r === "boolean" ? r : await tookIt(tool)) {
                live[tool]?.recovered.push(d.id ?? "");
                setD(null);
              }
            } finally {
              setBusy(false);
            }
          }}
        />
        <button
          type="button"
          className="btn small"
          disabled={busy}
          onClick={() => {
            void forgetDraft(tool, d.id ?? "");
            setD(null);
            setAgain((n) => n + 1);
          }}
        >
          {tx("discard")}
        </button>
      </span>
    </div>
  );
}
