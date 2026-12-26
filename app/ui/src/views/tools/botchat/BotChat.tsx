// Bot chat: the lines bots say, by section (what happened), with a search; the person's own lines
// added, edited and removed with pickers instead of the ini syntax; Loner-Strike's lines turned off
// (never edited: an update replaces them; "Edit a copy" turns one off and starts one of their own).
// Per language, like the translated bot chat files. Saved into botchat-user.ini (tools/botchat.rs).
// Unsaved work stays: the file is read once (not again when the window comes back), fresh data
// that arrives while there are edits waits behind a "changed since" note, and leaving asks first
// (useDirty, with Save and leave).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { Banner, Info, LoadError, Segmented, useConfirm, useToast } from "../../../ui";
import { ActionBar } from "../common/ActionBar";
import { Empty, Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { fmtLanguage, serverText, Trans, useLang } from "../../../i18n";
import { useDirty, useSaveOnQuit } from "../../../store";
import { useLeaveFor } from "../common/shell";
import { chatStatus, checkChat, restoreChat, saveChat, tokens, type Mine, type MyLine, type Problem, type Section, type Status } from "./botchatApi";
import { explainAll, sectionGroup, sectionLabel, splitReply, tc, type Ctx } from "./chatWords";
import { LineEditor } from "./LineEditor";
import "./botchat.css";
import "../people/people.css";

const EMPTY: Mine = { lines: [], off: [], words: [] };
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
const SHOW = 150;
type Filter = "all" | "mine" | "off";

function ProblemList({ list }: { list: Problem[] }) {
  if (!list.length) return null;
  return (
    <ul className="pp-problems">
      {list.map((p, i) => (
        <li key={i} className={p.error ? "pp-error" : "pp-warning"}>
          {tc(p.error ? "problemFix" : "problemNote", { text: serverText(p, "text") })}
        </li>
      ))}
    </ul>
  );
}

/** A line as bots type it; a trailing ">tag" said as the reply it asks for, in plain words */
function LineText({ text }: { text: string }) {
  const r = splitReply(text);
  return (
    <span className="bc-line-text">
      {r.text}
      {r.reply && <span className="muted bc-reply"> ({tc("asksReply")}: {r.reply})</span>}
    </span>
  );
}

export default function BotChat() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const appLang = useLang((s) => s.lang);
  const [lang, setLang] = useState<string | null>(null);
  const want = lang ?? appLang;
  // (read once: a window coming back to the front doesn't read it again; saves here and in Bot
  // people refresh it)
  const status = useQuery({ queryKey: ["tools", "botchat", want], queryFn: ({ signal }) => chatStatus(want, signal), retry: (n, e) => n < 1 && !String(e).includes("Bots don't type"), staleTime: Infinity, refetchOnWindowFocus: false });
  // (the app's language when bots type in it; else English)
  const english = useQuery({ queryKey: ["tools", "botchat", "en"], queryFn: ({ signal }) => chatStatus("en", signal), enabled: status.isError && lang === null, staleTime: Infinity, refetchOnWindowFocus: false });
  const st: Status | undefined = status.data ?? (lang === null ? english.data : undefined);
  const [mine, setMine] = useState<Mine>(EMPTY);
  const [saved, setSaved] = useState<Mine>(EMPTY);
  const [problems, setProblems] = useState<Problem[]>([]);
  const [sel, setSel] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  // (the line being edited is found by itself, not by where it was: other lines can't move under it)
  const [editing, setEditing] = useState<{ index: number | null; line: MyLine; copyOf?: string } | null>(null);
  const [more, setMore] = useState(false);
  const { working, run } = useBusy();
  /** the file the page's edits started from (its language and game) */
  const base = useRef<{ lang: string; game: string } | null>(null);
  /** the next answer is this page's own save or put back (or Reset to default): taken as it is */
  const take = useRef(false);
  /** the file changed while there were edits here: shown, not loaded over them */
  const [onDisk, setOnDisk] = useState<Status | null>(null);

  const reset = (s: Status) => {
    base.current = { lang: s.lang, game: s.game };
    setMine(clone(s.mine));
    setSaved(clone(s.mine));
    setProblems(s.problems);
    setEditing(null);
    setOnDisk(null);
  };
  const dirty = JSON.stringify(mine) !== JSON.stringify(saved);
  // a fresh start when the language or the game changes, or nothing here is unsaved; otherwise
  // the edits stay and a note offers the new file
  useEffect(() => {
    if (!st) return;
    const b = base.current;
    if (take.current || !b || b.lang !== st.lang || b.game !== st.game || (!dirty && !editing)) {
      take.current = false;
      reset(st);
    } else if (JSON.stringify(st.mine) !== JSON.stringify(saved)) setOnDisk(st);
  }, [st?.lang, status.dataUpdatedAt, english.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const restored = () => (take.current = true);
    window.addEventListener("ls-files-restored", restored);
    return () => window.removeEventListener("ls-files-restored", restored);
  }, []);
  // (an open line editor counts: what's typed in it isn't one of your lines until Done)
  useDirty("botchat", dirty || !!editing);
  const saveRef = useRef<() => Promise<boolean>>(async () => false);
  useSaveOnQuit("botchat", () => saveRef.current());
  const leaveFor = useLeaveFor();
  // the whole file's problems, a moment after a change
  useEffect(() => {
    if (!st || !dirty) {
      if (st) setProblems(st.problems);
      return;
    }
    let live = true;
    const t = setTimeout(async () => {
      const r = await checkChat(st.lang, mine);
      if (live && !r.error) setProblems(r.problems ?? []);
    }, 300);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [mine, st, dirty]);

  const lower = q.trim().toLowerCase();
  const offAll = (name: string) => mine.off.some((o) => o.section === name && !o.line);
  const isOff = (name: string, cond: string, text: string) => offAll(name) || mine.off.some((o) => o.section === name && o.line === `${cond}|${text}`);
  const sections = useMemo(() => {
    if (!st) return [] as (Section & { mine: number; off: number; label: string; groupLabel: string; hit: boolean })[];
    const names = new Set(st.sections.map((s) => s.name));
    const extra: Section[] = [...new Set(mine.lines.map((l) => l.section))].filter((n) => !names.has(n)).map((name) => ({ name, group: "", note: "", lines: [], english: 0 }));
    return [...st.sections, ...extra]
      .map((s) => {
        const label = sectionLabel(s.name);
        const hit = !lower || label.toLowerCase().includes(lower) || s.name.includes(lower) || s.note.toLowerCase().includes(lower) || s.lines.some((l) => l.text.toLowerCase().includes(lower)) || mine.lines.some((l) => l.section === s.name && l.text.toLowerCase().includes(lower));
        return { ...s, label, groupLabel: sectionGroup(s.name, s.group), mine: mine.lines.filter((l) => l.section === s.name).length, off: s.lines.filter((l) => isOff(s.name, l.cond, l.text)).length, hit };
      })
      .filter((s) => s.hit && (filter === "all" || (filter === "mine" && s.mine > 0) || (filter === "off" && s.off > 0)))
      .sort((a, b) => a.groupLabel.localeCompare(b.groupLabel) || a.label.localeCompare(b.label));
  }, [st, mine, lower, filter]); // eslint-disable-line react-hooks/exhaustive-deps

  if (status.isPending && !english.data) return <Loading text={tc("loading")} />;
  if (!st) return <LoadError text={errorText(status.error ?? english.error, tc("couldntRead"))} onRetry={() => status.refetch()} />;
  if (!st.sections.length) return <Empty title={tc("noLines")} text={tc("noLinesText")} />;

  const ctx: Ctx = { letters: st.letters, hobbyWords: st.hobbyWords, modes: st.modes };
  const cur = sections.find((s) => s.name === sel) ?? st.sections.find((s) => s.name === sel) ?? null;
  const myLines = mine.lines.map((l, i) => ({ l, i })).filter(({ l }) => l.section === sel);
  const errors = problems.filter((p) => p.error);
  const lineProblems = (i: number) => problems.filter((p) => p.where === `line:${i}`);
  const staleOff = problems.filter((p) => p.where.startsWith("off:") && !p.error);
  const langs = st.langs.filter((l) => l.shipped || l.mine);
  const bad = lang === null && status.isError;

  const setOff = (section: string, line: string, off: boolean) =>
    setMine((m) => ({ ...m, off: off ? [...m.off.filter((o) => !(o.section === section && o.line === line)), { section, line }] : m.off.filter((o) => !(o.section === section && o.line === line)) }));
  const done = (l: MyLine) => {
    if (!editing) return;
    setMine((m) => {
      const at = editing.index === null ? -1 : m.lines.indexOf(editing.line);
      const lines = at < 0 ? [...m.lines, l] : m.lines.map((x, j) => (j === at ? l : x));
      const off = editing.copyOf && !m.off.some((o) => o.section === l.section && o.line === editing.copyOf) ? [...m.off, { section: l.section, line: editing.copyOf }] : m.off;
      return { ...m, lines, off };
    });
    setEditing(null);
  };
  const after = (r: { error?: string; message?: string; status?: Status }, fallback: string) => {
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    toast(r.message ? serverText(r, "message") : fallback);
    take.current = true;
    const now = r.status?.lang ?? st.lang;
    if (r.status) qc.setQueryData(["tools", "botchat", r.status.lang], r.status);
    // (taken at once, not a render later from the answer's effect: until then the page still counted the
    // saved lines as unsaved, so picking another language right after "Saved." asked to throw them away;
    // r64 WebKit gate, botchat.spec "another language has its own lines")
    if (r.status && r.status.lang === st.lang && r.status.game === st.game) reset(r.status);
    // the other languages' copies (they show this file's hobby words) and Bot people's hobby words
    // (Hobbies reads them from these files) are read again when next shown
    void qc.invalidateQueries({ queryKey: ["tools", "botchat"], predicate: (q) => !r.status || q.queryKey[2] !== now });
    void qc.invalidateQueries({ queryKey: ["tools", "people", "hobby-words"] });
    return true;
  };
  const save = async () => (await run(tc("save.saving"), async () => after(await saveChat(st.lang, mine), tc("save.saved")))) === true;
  // (Save and leave: a line still open in the editor isn't in the file yet, so that waits for Done)
  saveRef.current = async () => {
    if (editing) {
      toast(tc("save.finishLine"), true);
      return false;
    }
    return save();
  };
  const putBack = async () => {
    if (!(await ask(tc("save.putBackAsk"), { ok: tc("save.putBack") }))) return;
    await run(tc("save.puttingBack"), async () => after(await restoreChat(st.lang), tc("save.saved")));
  };
  const pickLang = async (l: string) => {
    if ((dirty || editing) && !(await ask(tc("switchAsk", { lang: fmtLanguage(l) }), { ok: tc("switch") }))) return;
    setLang(l);
    setSel(null);
  };

  // (a search that finds lines here shows only those; one that found the section shows them all)
  const all = cur?.lines ?? [];
  const lineHit = all.some((l) => lower && l.text.toLowerCase().includes(lower));
  const shownLines = lineHit ? all.filter((l) => l.text.toLowerCase().includes(lower)) : all;
  let lastGroup = "";

  return (
    <div className="bc tl-page">
      <div className="tl-head bc-head">
        <label className="bc-lang">
          <span>{tc("langLabel")}</span>
          <select value={st.lang} aria-label={tc("langLabel")} onChange={(e) => pickLang(e.target.value)}>
            {langs.map((l) => (
              <option key={l.code} value={l.code}>
                {fmtLanguage(l.code)}
              </option>
            ))}
          </select>
          <Info text={tc("langInfo")} />
        </label>
        <span className="muted">
          <Trans t={tc} k="for" vars={{ game: serverText(st, "game") }} />
        </span>
      </div>
      {bad && <p className="muted bc-note">{tc("langNoBots", { lang: fmtLanguage(appLang) })}</p>}
      <p className="muted pp-hint">
        {tc("intro")}{" "}
        <button type="button" className="pp-link" onClick={() => void leaveFor("people")}>
          {tc("openPeople")}
        </button>
      </p>
      {onDisk && (
        <Banner
          action={
            <span className="row bc-ondisk">
              <button type="button" className="btn" onClick={() => reset(onDisk)}>
                {tc("onDisk.reload")}
              </button>
              <button type="button" className="btn" onClick={() => {
                setSaved(clone(onDisk.mine));
                setOnDisk(null);
              }}>
                {tc("onDisk.keep")}
              </button>
            </span>
          }
        >
          {tc("onDisk.text")}
        </Banner>
      )}
      {staleOff.length > 0 && (
        <p className="pp-warning bc-note">
          {tc("staleOff", { count: staleOff.length })}{" "}
          <button type="button" className="pp-link" onClick={() => setMine((m) => ({ ...m, off: m.off.filter((_, i) => !staleOff.some((p) => p.where === `off:${i}`)) }))}>
            {tc("forget")}
          </button>
        </p>
      )}
      <div className="bc-grid">
        <div className="panel pp-list bc-list">
          <input className="search" type="search" placeholder={tc("search")} aria-label={tc("searchLabel")} value={q} onChange={(e) => setQ(e.target.value)} />
          <Segmented label={tc("filter")} values="all mine off" labels={[tc("filterAll"), tc("filterMine"), tc("filterOff")]} current={filter} onPick={(v) => setFilter(v as Filter)} />
          <ul role="listbox" aria-label={tc("sections")}>
            {sections.map((s) => {
              const head = s.groupLabel !== lastGroup;
              lastGroup = s.groupLabel;
              const errs = mine.lines.some((l, i) => l.section === s.name && lineProblems(i).some((p) => p.error));
              return (
                <li key={s.name}>
                  {head && <span className="pp-group">{s.groupLabel}</span>}
                  <button type="button" role="option" aria-selected={s.name === sel} className={`pp-item${s.name === sel ? " on" : ""}`} onClick={() => {
                    setSel(s.name);
                    setEditing(null);
                    setMore(false);
                  }}>
                    <span className="bc-item-name">{s.label}</span>
                    {errs ? <span className="pp-dot err" title={tc("problemFix", { text: "" })} /> : <span className="muted pp-w">{s.mine ? tc("counts", { shipped: s.lines.length - s.off, mine: s.mine }) : tc("countShipped", { shipped: s.lines.length - s.off })}</span>}
                  </button>
                </li>
              );
            })}
            {sections.length === 0 && <li className="muted pp-none">{tc("noMatch")}</li>}
          </ul>
        </div>
        <div className="bc-detail">
          {!cur ? (
            <div className="panel">
              <Empty plain title={tc("pickSection")} text={tc("pickSectionText")} />
            </div>
          ) : (
            <>
              <div className="panel">
                <h3>{sectionLabel(cur.name)}</h3>
                <details className="bc-advanced">
                  <summary>{tc("sectionAdvanced")}</summary>
                  <p className="muted bc-code">
                    {tc("sectionCode", { name: cur.name })}
                    {cur.note ? ` · ${cur.note}` : ""}
                  </p>
                </details>
                <h4 className="pp-sub">{tc("yourLines")}</h4>
                {myLines.length === 0 && !editing && <p className="muted">{tc("noYourLines")}</p>}
                <ul className="bc-lines">
                  {myLines.map(({ l, i }) =>
                    editing?.index !== null && editing?.line === l ? null : (
                      <li key={i} className="bc-line mine">
                        <LineText text={l.text} />
                        <span className="muted bc-line-when">{explainAll(tokens(l.cond), ctx).join("; ")}</span>
                        <ProblemList list={lineProblems(i)} />
                        <span className="bc-line-actions">
                          <button type="button" className="btn small" disabled={!!editing} title={editing ? tc("finishFirst") : undefined} onClick={() => setEditing({ index: i, line: l })}>
                            {tc("edit")}
                          </button>
                          <button type="button" className="btn small" disabled={!!editing} title={editing ? tc("finishFirst") : undefined} onClick={() => setMine((m) => ({ ...m, lines: m.lines.filter((x) => x !== l) }))}>
                            {tc("remove")}
                          </button>
                        </span>
                      </li>
                    ),
                  )}
                </ul>
                {editing ? (
                  <LineEditor key={`${editing.index}-${editing.copyOf ?? ""}`} st={st} lang={st.lang} line={editing.line} mine={mine} isNew={editing.index === null} onDone={done} onCancel={() => setEditing(null)} />
                ) : (
                  <button type="button" className="btn" onClick={() => setEditing({ index: null, line: { section: cur.name, cond: "*", text: "" } })}>
                    {tc("addLine")}
                  </button>
                )}
              </div>
              <div className="panel">
                <div className="row bc-shipped-head">
                  <h4 className="pp-sub">{tc("shippedLines")}</h4>
                  {cur.lines.length > 0 && (
                    <button type="button" className="btn small" onClick={() => setOff(cur.name, "", !offAll(cur.name))}>
                      {offAll(cur.name) ? tc("turnAllOn") : tc("turnAllOff")}
                    </button>
                  )}
                </div>
                {cur.lines.length === 0 && <p className="muted">{cur.english ? tc("englishFallback", { count: cur.english }) : tc("noShipped")}</p>}
                {offAll(cur.name) && <p className="pp-warning">{tc("allOff")}</p>}
                <ul className="bc-lines">
                  {shownLines.slice(0, more ? undefined : SHOW).map((l) => {
                    const key = `${l.cond}|${l.text}`;
                    const off = isOff(cur.name, l.cond, l.text);
                    return (
                      <li key={`${l.file}:${l.n}`} className={`bc-line${off ? " off" : ""}`}>
                        <LineText text={l.text} />
                        <span className="muted bc-line-when">
                          {explainAll(tokens(l.cond), ctx).join("; ")}
                          {off && <strong className="bc-off"> · {tc("off")}</strong>}
                        </span>
                        <span className="bc-line-actions">
                          {!offAll(cur.name) && (
                            <button type="button" className="btn small" aria-pressed={off} onClick={() => setOff(cur.name, key, !off)}>
                              {off ? tc("turnOn") : tc("turnOff")}
                            </button>
                          )}
                          <button type="button" className="btn small" title={tc("editCopyInfo")} onClick={() => setEditing({ index: null, line: { section: cur.name, cond: l.cond, text: l.text }, copyOf: key })}>
                            {tc("editCopy")}
                          </button>
                        </span>
                      </li>
                    );
                  })}
                </ul>
                {shownLines.length > SHOW && !more && (
                  <p className="muted">
                    {tc("shownOf", { shown: SHOW, count: shownLines.length })}{" "}
                    <button type="button" className="pp-link" onClick={() => setMore(true)}>
                      {tc("showAll", { count: shownLines.length })}
                    </button>
                  </p>
                )}
              </div>
            </>
          )}
        </div>
      </div>
      <ActionBar
        dirty={dirty}
        errors={errors.length}
        working={working}
        where={tc("save.where", { lang: fmtLanguage(st.lang), game: serverText(st, "game") })}
        info={tc("save.info")}
        save={{ onClick: save, busyLabel: tc("save.saving") }}
        undo={() => reset(st)}
        more={[{ label: tc("save.putBack"), busyLabel: tc("save.puttingBack"), onClick: putBack, hidden: !st.canRestore }]}
      >
        {errors.length > 0 && <ProblemList list={errors.slice(0, 5)} />}
      </ActionBar>
    </div>
  );
}
