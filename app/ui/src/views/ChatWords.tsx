import { Fragment, useEffect, useMemo, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJsonAt, postJson, targetKey, useActions } from "../api";
import { useTarget } from "../queries";
import { BusyButton, LoadError, SectionHead, Skeleton, useConfirm, useToast } from "../ui";
import { serverText, tr } from "../i18n";
import { modeName } from "../gameText";

type Data = {
  /** other: one the page doesn't know (a mod's, added to the file by hand) */
  commands: { id: string; words: string[]; other?: boolean }[];
  /** commands that are always there: refused */
  taken: string[];
  /** commands a mode has: allowed, and that mode's own runs there */
  modes: { id: string; name: string; words: string[] }[];
  max: number;
  max_bytes: number;
  max_words: number;
  plugin: boolean;
  error?: string;
};

/** What was typed, as it's saved: no / or ! before a word, lowercase (chatwords.rs tidy). */
const split = (text: string) => text.split(/[\s,;]+/).map((w) => w.replace(/^[/!]+/, "").toLowerCase()).filter(Boolean);
// letters the game can draw (chatwords.rs letters): Latin, Greek, Cyrillic, Chinese, Japanese, Korean
const LETTERS = /^(?:(?=[\u0000-ԯḀ-῿぀-鿿가-힣])[\p{Alphabetic}\p{N}_])+$/u;

/** The host's own words for chat commands ("/guns" for "/weapons"), for the game or server being managed. */
export function ChatWords({ onDirty }: { onDirty: (v: boolean) => void }) {
  const target = useTarget();
  const qc = useQueryClient();
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const queryKey = ["chatwords", target];
  const q = useQuery({ queryKey, queryFn: ({ signal }) => getJsonAt<Data>("/api/chatwords", target, signal), staleTime: 30000 });
  // what's typed, per command (only the ones touched)
  const [draft, setDraft] = useState<Record<string, string>>({});
  const d = q.data && !q.data.error ? q.data : null;

  const rows = useMemo(() => (d?.commands ?? []).map((c) => {
    const text = draft[c.id] ?? c.words.join(", ");
    return { ...c, text, now: split(text) };
  }), [d, draft]);
  const dirty = !!d && rows.some((r) => r.now.join() !== r.words.join());
  useEffect(() => onDirty(dirty), [dirty, onDirty]);
  useEffect(() => () => onDirty(false), [onDirty]);

  const head = <SectionHead title={tr("serverExtras:chatWords.title")} note={tr("serverExtras:chatWords.note")} />;
  if (q.isError || q.data?.error)
    return (
      <section>
        {head}
        <LoadError text={q.data?.error ? serverText(q.data) : tr("serverExtras:serverExtras.couldntReachTheApp")} onRetry={() => q.refetch()} />
      </section>
    );
  if (!d)
    return (
      <section>
        {head}
        <Skeleton rows={6} />
      </section>
    );

  const count = new Map<string, number>();
  for (const r of rows) for (const w of r.now) count.set(w, (count.get(w) ?? 0) + 1);
  const bytes = (w: string) => new TextEncoder().encode(w).length;
  const problem = (id: string, words: string[]) => {
    for (const word of words) {
      if (!LETTERS.test(word)) return tr("serverExtras:chatWords.lettersOnly", { word });
      if ([...word].length > d.max || bytes(word) > d.max_bytes) return tr("serverExtras:chatWords.tooLong", { word });
      if (word === id || d.taken.includes(word)) return tr("serverExtras:chatWords.taken", { word });
      if ((count.get(word) ?? 0) > 1) return tr("serverExtras:chatWords.twice", { word });
    }
    return words.length > d.max_words ? tr("serverExtras:chatWords.tooMany", { count: d.max_words }) : "";
  };
  /** A mode that has the word as its own command: its own runs there. */
  const notes = (id: string, words: string[]) =>
    words.flatMap((word) => {
      // (the mode this command is from has nothing to mix it up with elsewhere, but its own words still win)
      const modes = d.modes.filter((m) => m.words.includes(word)).map((m) => modeName(m));
      return modes.length ? [tr("serverExtras:chatWords.modeHasIt", { word, modes: modes.join(", "), command: id })] : [];
    });
  const bad = rows.some((r) => problem(r.id, r.now));
  const any = d.commands.some((c) => c.words.length);

  const key = `chatwords:${targetKey()}`;
  const send = (what: string, body: unknown, done: string, saving: string) =>
    run(`${key}:${what}`, async () => {
      const r = await postJson<Data>("/api/chatwords", body).catch(() => ({ error: tr("serverExtras:serverExtras.couldntReachTheApp") }) as Data);
      if (r.error) return toast(serverText(r), true);
      qc.setQueryData(queryKey, r);
      setDraft({});
      toast(done);
    }, saving);
  const save = () => send("save", { words: Object.fromEntries(rows.filter((r) => r.now.length).map((r) => [r.id, r.now])) }, tr("serverExtras:chatWords.saved"), tr("serverExtras:chatWords.saving"));
  const reset = async () => {
    if (!(await ask(tr("serverExtras:chatWords.resetAsk"), { ok: tr("serverExtras:chatWords.reset"), danger: true }))) return;
    await send("reset", { reset: true }, tr("serverExtras:chatWords.resetDone"), tr("serverExtras:chatWords.resetting"));
  };
  const working = busy(`${key}:save`) || busy(`${key}:reset`);

  return (
    <section>
      {head}
      <div className="panel stack-tight">
        {!d.plugin && <p className="muted small-note">{tr("serverExtras:chatWords.needsUpdate")}</p>}
        <div className="chat-words">
          <span className="cw-head" aria-hidden="true">{tr("serverExtras:chatWords.command")}</span>
          <span className="cw-head" aria-hidden="true">{tr("serverExtras:chatWords.does")}</span>
          <span className="cw-head" aria-hidden="true">{tr("serverExtras:chatWords.yours")}</span>
          {rows.map((r) => {
            const err = problem(r.id, r.now);
            const says = err ? [] : notes(r.id, r.now);
            return (
              <Fragment key={r.id}>
                <code className="cw-cmd" dir="ltr">/{r.id}</code>
                <span className="cw-what">{r.other ? tr("serverExtras:chatWords.other") : tr(`serverExtras:chatWords.what.${r.id}`)}</span>
                <div className="cw-yours">
                  <input
                    className="search"
                    aria-label={tr("serverExtras:chatWords.yoursFor", { command: `/${r.id}` })}
                    aria-invalid={!!err}
                    placeholder={r.id === "weapons" ? tr("serverExtras:chatWords.example") : ""}
                    value={r.text}
                    maxLength={120}
                    spellCheck={false}
                    autoCapitalize="none"
                    autoCorrect="off"
                    disabled={working}
                    onChange={(e) => setDraft((cur) => ({ ...cur, [r.id]: e.target.value }))}
                  />
                  {err && <small className="err-text" role="alert">{err}</small>}
                  {says.map((s) => <small key={s} className="muted">{s}</small>)}
                </div>
              </Fragment>
            );
          })}
        </div>
        <div className="row cw-save">
          <BusyButton className="btn primary" busy={busy(`${key}:save`)} disabled={!dirty || bad || working} label={tr("serverExtras:chatWords.save")} busyLabel={tr("serverExtras:chatWords.savingShort")} onClick={save} />
          {any && <BusyButton className="btn" busy={busy(`${key}:reset`)} disabled={working} label={tr("serverExtras:chatWords.reset")} busyLabel={tr("serverExtras:chatWords.savingShort")} onClick={reset} />}
          {dirty && <span className="muted">{tr("serverExtras:chatWords.notSaved")}</span>}
        </div>
      </div>
    </section>
  );
}
