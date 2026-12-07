// 1.2: quitting, closing the window or restarting for an update with unsaved work asks
// Save / Don't save / Cancel first. The app (quitguard.rs) sends "ls-quit-ask" and waits for
// the answer at /api/app/quit-answer; the page's own Install and Restart buttons ask through
// askBeforeQuit. Each page with unsaved edits says how it saves (store.ts useSaveOnQuit).

import { useEffect, useRef, useState } from "react";
import { postJson } from "./api";
import { fmtList, tr, useT } from "./i18n";
import { saveHandlerFor, unsavedKeys } from "./store";
import { Sheet } from "./ui";

type Why = "quit" | "close" | "update" | "restart";
type Question = { why: Why; done: (ok: boolean) => void };

/** The tool each unsaved-edits key belongs to (the rest are pages of the app). */
const TOOL_OF: Record<string, string> = {
  editor: "editor",
  "editor-hints": "editor",
  studio: "studio",
  plugins: "plugins",
  creatures: "creatures",
  "creatures-waves": "creatures",
  weapons: "weapons",
  "weapon-modes": "weapons",
  classes: "classes",
  "class-modes": "classes",
};

let openQuestion: ((why: Why) => Promise<boolean>) | null = null;

/** Asks about unsaved work before the app goes away (Install update, Restart): true when it's
 *  fine to go on. Nothing unsaved: true at once. */
export function askBeforeQuit(why: Why): Promise<boolean> {
  if (!unsavedKeys().length || !openQuestion) return Promise.resolve(true);
  return openQuestion(why);
}

const answer = (id: number, what: "asking" | "yes" | "no") => postJson("/api/app/quit-answer", { id, answer: what }).catch(() => null);

export function QuitGuard() {
  useT(); // (re-renders on a language change)
  const [q, setQ] = useState<Question | null>(null);
  const [saving, setSaving] = useState(false);
  const [failed, setFailed] = useState(false);
  const qRef = useRef(q);
  qRef.current = q;

  useEffect(() => {
    openQuestion = (why) =>
      new Promise<boolean>((resolve) => {
        setSaving(false);
        setFailed(false);
        setQ((old) => {
          old?.done(false);
          return { why, done: resolve };
        });
      });
    // the app's question: the window's close button, Quit, the update at start. The same one
    // again (Quit clicked twice) is only asking whether it's still here.
    let last: { id: number; said: "asking" | "yes" | "no" } | null = null;
    const onAsk = (e: Event) => {
      const d = (e as CustomEvent<{ id: number; why: Why }>).detail;
      if (!d || typeof d.id !== "number") return;
      if (last?.id === d.id) return void answer(d.id, last.said);
      const say = (said: "asking" | "yes" | "no") => {
        last = { id: d.id, said };
        void answer(d.id, said);
      };
      if (!unsavedKeys().length) return say("yes");
      say("asking");
      void openQuestion!(d.why).then((ok) => say(ok ? "yes" : "no"));
    };
    window.addEventListener("ls-quit-ask", onAsk);
    return () => {
      openQuestion = null;
      window.removeEventListener("ls-quit-ask", onAsk);
    };
  }, []);

  if (!q) return null;
  const keys = unsavedKeys();
  const tools = [...new Set(keys.map((k) => TOOL_OF[k] ?? "other"))];
  const what = fmtList(tools.map((t) => tr(`common:quitGuard.where.${t}`)));
  const canSave = keys.length > 0 && keys.every((k) => !!saveHandlerFor(k));
  const finish = (ok: boolean) => {
    q.done(ok);
    setQ(null);
  };
  const dontSave = () => {
    for (const k of keys) saveHandlerFor(k)?.discard?.();
    finish(true);
  };
  const saveAll = async () => {
    setSaving(true);
    setFailed(false);
    let ok = true;
    for (const k of unsavedKeys()) {
      const h = saveHandlerFor(k);
      try {
        if (!h || !(await h.save())) ok = false;
      } catch {
        ok = false;
      }
    }
    // (a page says it's clean once it has drawn what was saved)
    for (let i = 0; ok && unsavedKeys().length && i < 20; i++) await new Promise((r) => setTimeout(r, 50));
    // (a page can still have edits after saving: a map saved under no name, Save As cancelled)
    ok = ok && unsavedKeys().length === 0;
    setSaving(false);
    if (!qRef.current) return;
    if (ok) finish(true);
    else setFailed(true);
  };
  const leaving = q.why === "update" ? "update" : q.why === "restart" ? "restart" : "quit";
  return (
    <Sheet className="sheet ask quit-guard" role="alertdialog" label={tr("common:quitGuard.title")} describedBy="quit-guard-text" onClose={saving ? undefined : () => finish(false)}>
      <div>
        <p id="quit-guard-text">
          {tr("common:quitGuard.text", { what })} {tr(canSave ? `common:quitGuard.ask.${leaving}` : `common:quitGuard.cantSave.${leaving}`)}
        </p>
        {failed && (
          <p className="ask-error" role="alert">
            {tr("common:quitGuard.saveFailed")}
          </p>
        )}
        <div className="row ask-buttons">
          <button type="button" className="btn" disabled={saving} onClick={() => finish(false)}>
            {tr("common:actions.cancel")}
          </button>
          <button type="button" className="btn danger" disabled={saving} autoFocus={!canSave} onClick={dontSave}>
            {tr(canSave ? "common:quitGuard.dontSave" : `common:quitGuard.leaveAnyway.${leaving}`)}
          </button>
          {canSave && (
            <button type="button" className="btn primary" autoFocus disabled={saving} aria-busy={saving || undefined} onClick={() => void saveAll()}>
              {saving ? (
                <>
                  <span className="spinner" aria-hidden="true" /> {tr("common:actions.saving")}
                </>
              ) : (
                tr("common:actions.save")
              )}
            </button>
          )}
        </div>
      </div>
    </Sheet>
  );
}
