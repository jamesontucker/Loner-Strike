// The Plugin Studio: write AMX Mod X plugins in the app. Files on the left (My
// plugins, the game's plugins, the include files), Monaco in the middle with Pawn colours,
// completions and docs from the game's include files, and compile / try it in my game with
// the problems in plain words and the plugin's live log underneath.

import { StudioPlayAction } from "../../../stores/studioPlay";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { usePoll } from "../../../api";
import { useDirty, useSaveOnQuit } from "../../../store";
import { gameTitle } from "../../../games";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts"; // 1.2
import { useToolArg } from "../../../stores/tools";
import { useReportAddress } from "../common/address";
import { useToolCrumbs } from "../common/shell";
import { BusyButton, LoadError, Sheet, Skeleton, useAskText, useConfirm, useToast } from "../../../ui";
import { ActionBar, type BarAction } from "../common/ActionBar";
import { HistoryPanel } from "../common/History";
import type { ToolProps } from "../registry";
import { HelpPanel } from "./Help";
import type { EditorHandle } from "./monaco";
import { RESERVED_NAME, windowsReserved } from "../common/fileNames";
import { compile, deleteFile, exportFile, importFiles, importPick, overview, revealFile, pluginLog, readFile, renameFile, resetFile, saveFile, stopTrying, tryIt, words, type CompileResult, type Diag, type FolderId, type LogLine, type OpenedFile, type SourceFile } from "./pluginsApi";
import { TEMPLATES } from "./templates";
import "./plugins.css";
import { fmtNumber, hasText, serverText, tr, Trans, type Vars } from "../../../i18n";
import { keyVars } from "../../../i18n/keys";
const tx = (k: string, v?: Vars) => tr(k, v, "plugins");

type Open = Pick<OpenedFile, "folder" | "name" | "encoding" | "readOnly" | "reset" | "resetHint" | "history">;
type Busy = "open" | "save" | "compile" | "try" | "stop" | "reset" | "rename" | null;
type Tab = "problems" | "log" | "output" | "help";
/** what the action bar says while each runs */
const WORKING = (): Record<Exclude<Busy, null>, string> => ({ open: tx("busy.opening"), save: tx("busy.saving"), compile: tx("busy.compiling"), try: tx("compilingLoading"), stop: tx("taking"), reset: tx("busy.resetting"), rename: tx("busy.renaming") });

const keyOf = (folder: FolderId, name: string) => `${folder}/${name}`;
const stemOf = (name: string) => name.replace(/\.[^.]+$/, "");
const SAFE_STEM = /^[A-Za-z0-9_][A-Za-z0-9_-]{0,59}$/;
/** Why a plugin name (without .sma) can't be used, or null. */
const stemProblem = (stem: string) => (!stem ? tx("typeName") : !SAFE_STEM.test(stem) ? tx("useLettersNumbersName") : windowsReserved(stem) ? RESERVED_NAME() : null);

// what was last saved, per file (kept while the app runs, like the editor's models)
const savedText = new Map<string, string>();
const lastResult = new Map<string, CompileResult>();
// each opened file's encoding (saving a file that isn't open on the way out keeps it)
const encodingOf = new Map<string, string>();
type DraftFile = { folder: FolderId; name: string; encoding: string; text: string };

export default function PluginStudio(_: ToolProps) {
  const qc = useQueryClient();
  const toast = useToast();
  const confirm = useConfirm();
  const askText = useAskText();
  const [io, setIo] = useState<"export" | "import" | null>(null);
  const arg = useToolArg();
  const ov = useQuery({ queryKey: ["tools", "plugins"], queryFn: overview, retry: false });
  const wq = useQuery({ queryKey: ["tools", "plugins", "words"], queryFn: words, retry: false, staleTime: Infinity });

  const host = useRef<HTMLDivElement>(null);
  const ed = useRef<EditorHandle | null>(null);
  const mod = useRef<typeof import("./monaco") | null>(null);
  const [editorReady, setEditorReady] = useState(false);
  const [editorFailed, setEditorFailed] = useState(false);
  const [open, setOpen] = useState<Open | null>(null);
  const [dirty, setDirty] = useState<Set<string>>(new Set());
  // the open file is in the address ("plugins:mine/foo.sma") and the crumbs; unsaved files are
  // asked about before leaving
  useReportAddress("plugins", open ? `plugins:${open.folder}/${open.name}` : null);
  useToolCrumbs("plugins", open ? [{ label: open.name }] : null);
  useDirty("plugins", dirty.size > 0);
  const [busy, setBusy] = useState<Busy>(null);
  const [result, setResult] = useState<CompileResult | null>(null);
  const [tab, setTab] = useState<Tab>("problems");
  const [creating, setCreating] = useState(false);
  // narrow windows: the file list is a drawer over the editor, so the editor comes first
  const [filesOpen, setFilesOpen] = useState(false);
  const [helpQuery, setHelpQuery] = useState("");
  const [history, setHistory] = useState<string | null>(null);
  const openRef = useRef<Open | null>(null);
  openRef.current = open;

  const key = open ? keyOf(open.folder, open.name) : null;
  const trying = ov.data?.trying ?? [];
  const isTrying = !!open && trying.includes(stemOf(open.name));
  const isSource = !!open && open.name.toLowerCase().endsWith(".sma");

  // Monaco loads on first open, in its own chunk
  const actions = useRef<{ save: () => void; compile: () => void; open: (f: FolderId, n: string, line?: number) => Promise<void> }>({ save: () => {}, compile: () => {}, open: async () => {} });
  const haveData = !!ov.data;
  useEffect(() => {
    if (!haveData) return;
    let gone = false;
    import("./monaco")
      .then((m) => {
        if (gone || !host.current) return;
        mod.current = m;
        ed.current = m.createEditor(host.current, {
          change: () => {
            const o = openRef.current;
            if (!o || !ed.current) return;
            const k = keyOf(o.folder, o.name);
            const changed = ed.current.value() !== savedText.get(k);
            setDirty((d) => {
              if (changed === d.has(k)) return d;
              const n = new Set(d);
              if (changed) n.add(k);
              else n.delete(k);
              return n;
            });
          },
          save: () => actions.current.save(),
          compile: () => actions.current.compile(),
          hooks: {
            openInclude: (file, line) => void actions.current.open("include", file, line),
            readInclude: async (file) => {
              try {
                return (await readFile("include", file)).text;
              } catch {
                return null;
              }
            },
            newPlugin: () => setCreating(true),
            docs: (q) => {
              setHelpQuery(q);
              setTab("help");
            },
          },
        });
        setEditorReady(true);
      })
      .catch(() => !gone && setEditorFailed(true));
    return () => {
      gone = true;
      ed.current?.dispose();
      ed.current = null;
      setEditorReady(false);
    };
  }, [haveData]);

  useEffect(() => {
    if (editorReady && wq.data) mod.current?.setWords(wq.data);
  }, [editorReady, wq.data]);

  const markers = useCallback((r: CompileResult | null) => {
    ed.current?.markers((r?.diagnostics ?? []).filter((d) => d.inSource));
  }, []);

  const openFile = useCallback(
    async (folder: FolderId, name: string, line?: number) => {
      if (!ed.current) return;
      const k = keyOf(folder, name);
      setBusy("open");
      try {
        const f = await readFile(folder, name);
        // a file with unsaved changes keeps them
        const keep = dirty.has(k);
        if (!keep) savedText.set(k, f.text);
        encodingOf.set(k, f.encoding);
        ed.current.show(k, keep ? null : f.text, !!f.readOnly);
        // (why it's read only and how to put it back, in the current language)
        setOpen({ folder, name, encoding: f.encoding, readOnly: f.readOnly ? serverText(f, "readOnly") : f.readOnly, reset: f.reset, resetHint: f.resetHint ? serverText(f, "resetHint") : f.resetHint, history: f.history });
        const r = lastResult.get(k) ?? null;
        setResult(r);
        markers(r);
        if (line) ed.current.reveal(line);
        else ed.current.focus();
      } catch (e) {
        toast((e as Error).message, true);
      } finally {
        setBusy(null);
      }
    },
    [dirty, markers, toast],
  );

  // "plugins:mine/foo.sma" opens that file
  useEffect(() => {
    if (!editorReady || !arg) return;
    const m = arg.match(/^(mine|game|include)\/(.+)$/);
    if (m) openFile(m[1] as FolderId, m[2]);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [editorReady, arg]);

  const refresh = () => qc.invalidateQueries({ queryKey: ["tools", "plugins"], exact: true });
  // Export / Import: Community doesn't take plugins, so they're shared by hand
  const exportNow = async () => {
    if (!open) return;
    setIo("export");
    try {
      const r = await exportFile(open.folder, open.name);
      if (r.error) toast(serverText(r), true);
      else if (!r.cancelled) toast(serverText(r, "message") || tx("exported"));
    } finally {
      setIo(null);
    }
  };
  const importNow = async () => {
    setIo("import");
    try {
      const p = await importPick();
      if (p.error) return toast(serverText(p), true);
      if (p.cancelled || !p.id || !p.files) return;
      const ok = p.files.filter((f) => !f.problem);
      const refused = p.files.filter((f) => f.problem).map((f) => serverText(f, "problem"));
      if (!ok.length) return toast(refused.join(" ") || tx("nothingImport"), true);
      const taken = new Set(ok.map((f) => f.name.toLowerCase()));
      const have = new Set((ov.data?.folders.find((f) => f.id === "mine")?.files ?? []).map((f) => f.name.toLowerCase()));
      const renames: Record<string, string> = {};
      for (const f of ok.filter((x) => x.taken)) {
        const ext = f.name.slice(-4);
        const typed = await askText(
          tx("theresAlreadyMyPlugins", { name: f.name }),
          { label: tx("newName"), value: f.name.slice(0, -4) + "_2" + ext, max: 64 },
          {
            ok: tx("importAlt"),
            check: (v) => {
              const n = v.trim().toLowerCase().endsWith(ext.toLowerCase()) ? v.trim() : v.trim() + ext;
              if (windowsReserved(n)) return RESERVED_NAME();
              if (!/^[A-Za-z0-9_][A-Za-z0-9_.-]*$/.test(n) || n.includes("..") || n.length > 64) return tx("useLettersNumbers");
              if (have.has(n.toLowerCase()) || (taken.has(n.toLowerCase()) && n.toLowerCase() !== f.name.toLowerCase())) return tx("theresAlreadyFileCalled", { n });
              return null;
            },
          },
        );
        if (typed === null) return;
        const n = typed.trim().toLowerCase().endsWith(ext.toLowerCase()) ? typed.trim() : typed.trim() + ext;
        renames[f.name] = n;
        have.add(n.toLowerCase());
      }
      const r = await importFiles(p.id, renames);
      if (r.error) return toast(serverText(r), true);
      toast(serverText(r, "message") || tx("imported"), !r.ok);
      await refresh();
      if (r.first) await openFile("mine", r.first);
    } finally {
      setIo(null);
    }
  };

  // History restored a file (or Undo put one back): read the open one again, unless it has
  // unsaved changes
  useEffect(() => {
    const again = () => {
      const o = openRef.current;
      refresh();
      if (o && !dirty.has(keyOf(o.folder, o.name))) void openFile(o.folder, o.name);
    };
    window.addEventListener("ls-files-restored", again);
    return () => window.removeEventListener("ls-files-restored", again);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dirty, openFile]);

  /** Saves the open file if it has changes. False if it couldn't. */
  const saveNow = async (quiet = false): Promise<boolean> => {
    const o = openRef.current;
    if (!o || !ed.current) return false;
    const k = keyOf(o.folder, o.name);
    if (o.readOnly) {
      if (!quiet) await saveCopy();
      return false;
    }
    if (!dirty.has(k)) return true;
    const text = ed.current.value();
    const r = await saveFile(o.folder, o.name, text, o.encoding);
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    savedText.set(k, text);
    setDirty((d) => {
      const n = new Set(d);
      n.delete(k);
      return n;
    });
    if (!quiet) toast(tx("saved"));
    refresh();
    return true;
  };

  const saveCopy = async () => {
    const o = openRef.current;
    if (!o || !ed.current) return;
    const ext = o.name.split(".").pop()?.toLowerCase() ?? "sma";
    const text = ed.current.value();
    let file = "";
    const name = await askText(
      tx("saveCopyMyPlugins"),
      { label: tx("fileName"), placeholder: stemOf(o.name) + "_copy", max: 60 },
      {
        ok: tx("saveCopy"),
        busy: tx("saving"),
        check: async (typed) => {
          const stem = stemOf(typed);
          const why = stemProblem(stem);
          if (why) return why;
          file = `${stem}.${ext}`;
          const r = await saveFile("mine", file, text, "utf8", true);
          return r.error ? serverText(r) : null;
        },
      },
    );
    if (name === null || !file) return;
    toast(tx("savedMyPlugins", { file }));
    await refresh();
    openFile("mine", file);
  };

  const run = async (kind: "compile" | "try") => {
    const o = openRef.current;
    if (!o || busy) return;
    if (!o.name.toLowerCase().endsWith(".sma")) return toast(tx("openPluginSmaCompile"), true);
    setBusy(kind);
    try {
      if (!o.readOnly && !(await saveNow(true))) return;
      const r = kind === "try" ? await tryIt(o.folder, o.name) : await compile(o.folder, o.name);
      if (r.error) return toast(serverText(r), true);
      const k = keyOf(o.folder, o.name);
      lastResult.set(k, r);
      if (openRef.current && keyOf(openRef.current.folder, openRef.current.name) === k) {
        setResult(r);
        markers(r);
      }
      if (r.diagnostics.length) setTab("problems");
      if (r.tried) {
        toast(serverText(r, "message"));
        setTab("log");
        refresh();
      } else if (r.ok) toast(serverText(r, "message"));
      else toast(serverText(r, "message"), true);
    } finally {
      setBusy(null);
    }
  };

  actions.current = { save: () => void saveNow(), compile: () => void run("compile"), open: openFile };

  // 1.2: every file with unsaved changes, as kept in the editor
  const dirtyRef = useRef(dirty);
  dirtyRef.current = dirty;
  const unsavedFiles = (): DraftFile[] =>
    [...dirtyRef.current].flatMap((k) => {
      const at = k.indexOf("/");
      const text = mod.current?.modelText(k);
      return text == null ? [] : [{ folder: k.slice(0, at) as FolderId, name: k.slice(at + 1), encoding: encodingOf.get(k) ?? "utf8", text }];
    });
  // Save on the way out (QuitGuard): every changed file, not only the open one
  useSaveOnQuit(
    "plugins",
    async () => {
      for (const f of unsavedFiles()) {
        const r = await saveFile(f.folder, f.name, f.text, f.encoding);
        if (r.error) {
          toast(serverText(r), true);
          return false;
        }
        const k = keyOf(f.folder, f.name);
        savedText.set(k, f.text);
        dirtyRef.current = new Set([...dirtyRef.current].filter((x) => x !== k));
        setDirty(dirtyRef.current);
      }
      return true;
    },
    () => void discardDraft("plugins"),
  );
  // and a recovery copy while any is unsaved
  // (for the game it was begun in: another game has its own plugins under the same names)
  const draftGame = useRef("");
  if (!dirty.size && ov.data) draftGame.current = ov.data.game;
  useDraft("plugins", dirty.size > 0, () => {
    const files = unsavedFiles();
    return files.length ? { name: files.length === 1 ? files[0].name : tx("draftFiles", { count: files.length }), data: { game: draftGame.current, files } } : null;
  });
  /** The recovery copy's files back in the editor, unsaved; the first one opened. */
  const recover = async (d: { game?: string; files?: DraftFile[] }) => {
    const files = (d.files ?? []).filter((f) => ["mine", "game", "include"].includes(f.folder) && typeof f.text === "string");
    if (!files.length || !mod.current) return false;
    // (My plugins are the same in every game; the rest belong to the one they were opened in)
    if (d.game !== ov.data?.game && files.some((f) => f.folder !== "mine")) {
      toast(draftText("otherGame", { game: d.game ? gameTitle(d.game) : "" }), true);
      return false;
    }
    for (const f of files) {
      const k = keyOf(f.folder, f.name);
      // (what's on disk is the saved text, so going back to it reads as unchanged)
      try {
        const disk = await readFile(f.folder, f.name);
        savedText.set(k, disk.text);
      } catch {
        /* gone since: Save makes it again */
      }
      encodingOf.set(k, f.encoding || "utf8");
      mod.current.modelFor(k, f.text);
    }
    const keys = files.map((f) => keyOf(f.folder, f.name));
    const next = new Set([...dirtyRef.current, ...keys]);
    dirtyRef.current = next;
    setDirty(next);
    setOpenAfter(files[0]);
    return true;
  };
  // (opened once the page knows it's unsaved, so opening keeps the recovered text)
  const [openAfter, setOpenAfter] = useState<DraftFile | null>(null);
  useEffect(() => {
    if (!openAfter || !dirty.has(keyOf(openAfter.folder, openAfter.name))) return;
    setOpenAfter(null);
    void openFile(openAfter.folder, openAfter.name);
  }, [openAfter, dirty, openFile]);

  const reset = async () => {
    const o = openRef.current;
    if (!o?.reset) return;
    const plugin = o.folder === "game";
    const ok = await confirm(
      tx("putBackLonerStrikes", { name: o.name, part: plugin ? tx("amxxGameRebuiltToo", { stemOf: stemOf(o.name) }) : "" }),
      { ok: tx("resetAlt"), danger: true },
    );
    if (!ok) return;
    setBusy("reset");
    const r = await resetFile(o.folder, o.name);
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    toast(serverText(r, "message") || tx("reset"));
    const k = keyOf(o.folder, o.name);
    setDirty((d) => {
      const n = new Set(d);
      n.delete(k);
      return n;
    });
    refresh();
    await openFile(o.folder, o.name);
  };

  const renameNow = async () => {
    const o = openRef.current;
    if (!o || o.folder !== "mine") return;
    if (!(await saveNow(true))) return;
    const ext = o.name.split(".").pop()?.toLowerCase() ?? "sma";
    let stem = "";
    const to = await askText(
      tx("renameAlt", { name: o.name }),
      { label: tx("newName"), placeholder: stemOf(o.name), max: 60, value: stemOf(o.name) },
      {
        ok: tx("renameNote"),
        busy: tx("renaming"),
        check: async (typed) => {
          const s = stemOf(typed);
          const why = stemProblem(s);
          if (why) return why;
          if (`${s}.${ext}` === o.name) return null;
          setBusy("rename");
          try {
            const r = await renameFile("mine", o.name, `${s}.${ext}`);
            if (r.error) return r.error;
          } finally {
            setBusy(null);
          }
          stem = s;
          return null;
        },
      },
    );
    if (to === null || !stem) return;
    mod.current?.dropModel(keyOf("mine", o.name));
    savedText.delete(keyOf("mine", o.name));
    await refresh();
    await openFile("mine", `${stem}.${ext}`);
  };

  const stop = async () => {
    if (!open) return;
    setBusy("stop");
    const r = await stopTrying(stemOf(open.name), true);
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    toast(serverText(r, "message") || tx("taken"));
    refresh();
  };

  /** null when made; else why not (shown under the name) */
  const create = async (stem: string, template: string): Promise<string | null> => {
    const why = stemProblem(stem);
    if (why) return why;
    const t = TEMPLATES().find((x) => x.id === template) ?? TEMPLATES()[0];
    const file = `${stem}.sma`;
    const r = await saveFile("mine", file, t.text(stem), "utf8", true);
    if (r.error) return r.error;
    setCreating(false);
    setFilesOpen(false);
    await refresh();
    openFile("mine", file);
    return null;
  };

  const remove = async (name: string) => {
    if (!(await confirm(tx("deleteMyPluginsCant", { name }), { ok: tx("deleteNote"), danger: true }))) return;
    const r = await deleteFile("mine", name);
    if (r.error) return toast(serverText(r), true);
    const k = keyOf("mine", name);
    mod.current?.dropModel(k);
    savedText.delete(k);
    lastResult.delete(k);
    if (open?.folder === "mine" && open.name === name) setOpen(null);
    refresh();
  };

  if (ov.isLoading) return <Skeleton rows={4} />;
  if (ov.error) return <LoadError text={(ov.error as Error).message} onRetry={() => ov.refetch()} />;
  const data = ov.data!;
  const diags = result?.diagnostics ?? [];
  const errors = diags.filter((d) => d.severity !== "warning").length;

  return (
    <div className="ps">
      <DraftBanner<{ game?: string; files?: DraftFile[] }> tool="plugins" hidden={!editorReady || dirty.size > 0} onRecover={recover} />
      {!data.compiler && data.compilerProblem && <p className="ps-note warn"><Trans t={tx} k="youCanStillWriteAnd" vars={{ compilerProblem: serverText(data, "compilerProblem") }} /></p>}
      <div className="ps-main">
        <aside id="ps-files" className={`ps-files panel${filesOpen ? " open" : ""}`} aria-label={tx("pluginFiles")}>
          <div className="ps-files-head">
            <button className="btn small primary" onClick={() => setCreating((c) => !c)} aria-expanded={creating}>
              {tx("newPluginAlt")}
            </button>
            <button className="btn small" onClick={() => refresh()} title={tx("lookNewFiles")}>
              {tx("refresh")}
            </button>
          </div>
          {creating && <NewPlugin onCreate={create} onCancel={() => setCreating(false)} />}
          {data.folders.map((f) => (
            <FolderList
              key={f.id}
              label={hasText(`plugins:folder.${f.id}`) ? tx(`folder.${f.id}`) : f.label}
              path={f.path}
              start={f.id !== "include"}
              files={f.files}
              hidden={f.hidden ?? 0}
              current={open?.folder === f.id ? open.name : null}
              dirty={(n) => dirty.has(keyOf(f.id, n))}
              tried={(n) => trying.includes(stemOf(n)) && f.id !== "include"}
              onOpen={(n) => {
                setFilesOpen(false);
                void openFile(f.id, n);
              }}
              onDelete={f.id === "mine" ? remove : undefined}
              empty={f.id === "mine" ? tx("nothingYetMakeOne") : tx("noFiles")}
            />
          ))}
        </aside>

        <section className="ps-editor-col">
          <div className="ps-bar">
            <button type="button" className="btn small ps-files-toggle" aria-controls="ps-files" aria-expanded={filesOpen} onClick={() => setFilesOpen((o) => !o)}>
              {tx("files")}
            </button>
            <span className="ps-title" title={open ? tx("fileIn", { folder: open.folder === "mine" ? tx("folder.mine") : open.folder === "game" ? tx("folder.game") : tx("folder.include"), name: open.name }) : undefined}>
              {open ? open.name : tx("noFileOpen")}
              {key && dirty.has(key) && <span className="ps-dirty" role="img" aria-label={tx("notSaved")} title={tx("notSaved")} />}
              {open?.readOnly && <span className="tag">{tx("read")}</span>}
              {isTrying && <span className="tag ps-trying">{tx("game")}</span>}
            </span>
            <span className="ps-actions">
              <button className="btn small" disabled={!open || !!open.readOnly || !editorReady} onClick={() => ed.current?.palette()} title={tx("snippetsTemplatesDocsType")}>
                <Trans t={tx} k="insert" components={{ kbd: <kbd /> }} />
              </button>
              <button className="btn small" aria-pressed={tab === "help"} onClick={() => setTab(tab === "help" ? "problems" : "help")} title={tx("searchFunctionGuidesWriting")}>
                {tx("helpDocs")}
              </button>
            </span>
          </div>
          {open?.readOnly && (
            <div className="ps-readonly" role="note">
              <span className="ps-lock" aria-hidden="true">🔒</span>
              <span className="ps-readonly-text">
                {open.readOnly}
                {open.reset?.differs && tx("copyGameChangedLoner")}
                {open.resetHint && ` ${open.resetHint}`}
              </span>
              <span className="ps-readonly-actions">
                {open.folder !== "include" || open.name.endsWith(".inc") ? (
                  <button className="btn small" onClick={saveCopy} disabled={!!busy}>
                    {tx("saveCopyMyPluginsAlt")}
                  </button>
                ) : null}
                {open.reset?.differs && <BusyButton className="btn small" busy={busy === "reset"} label={tx("resetLonerStrikesVersion")} busyLabel={tx("resetting")} disabled={!!busy} onClick={reset} />}
              </span>
            </div>
          )}
          <div className="ps-editor-wrap">
            <div ref={host} className="ps-editor" />
            {!open && editorReady && (
              <div className="ps-empty">
                <p>{tx("openFileListMake")}</p>
                <p className="muted">{tx("ctrlSSavesCtrl", keyVars())}</p>
              </div>
            )}
            {!editorReady && !editorFailed && (
              <div className="ps-empty">
                <p className="muted">
                  <span className="spinner" aria-hidden="true" /> {tx("openingEditor")}
                </p>
              </div>
            )}
            {editorFailed && (
              <div className="ps-empty">
                <LoadError text={tx("editorCouldntLoadReload")} />
              </div>
            )}
            {busy === "open" && <span className="ps-opening spinner" aria-label={tx("openingFile")} />}
          </div>
          <div className="ps-bottom panel">
            <div className="ps-tabs" role="tablist">
              <button role="tab" className="chip" aria-selected={tab === "problems"} onClick={() => setTab("problems")}>
                <Trans t={tx} k="problems" vars={{ count: diags.length ? ` (${diags.length})` : "" }} />
              </button>
              <button role="tab" className="chip" aria-selected={tab === "log"} onClick={() => setTab("log")}>
                {tx("gameLog")}
              </button>
              <button role="tab" className="chip" aria-selected={tab === "output"} onClick={() => setTab("output")}>
                {tx("compilerOutput")}
              </button>
              <button role="tab" className="chip" aria-selected={tab === "help"} onClick={() => setTab("help")}>
                {tx("helpDocs")}
              </button>
              {result && (
                <span className={`ps-result ${result.ok ? (result.warnings ? "warn" : "ok") : "bad"}`}>
                  {result.message}
                  {result.ok && result.size ? tx("kb", { n: fmtNumber(result.size / 1024, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) }) : ""}
                </span>
              )}
            </div>
            <div className="ps-tab-body">
              {tab === "problems" && <Problems diags={diags} errors={errors} compiled={!!result} onGo={(d) => ed.current?.reveal(d.line)} />}
              {tab === "output" && (result ? <pre className="ps-output">{result.output.trim()}</pre> : <p className="muted">{tx("compileSeeCompilerSaid")}</p>)}
              {tab === "log" && <GameLog name={open && isSource ? stemOf(open.name) : null} trying={isTrying} running={data.running} />}
              {tab === "help" && (
                <HelpPanel
                  words={wq.data}
                  query={helpQuery}
                  setQuery={setHelpQuery}
                  onOpen={(w) => void openFile("include", w.file, w.line)}
                  onInsert={(w) => {
                    if (!open || open.readOnly) return toast(tx("openOneOwnPlugins"), true);
                    ed.current?.insertWord(w);
                  }}
                />
              )}
            </div>
          </div>
        </section>
      </div>
      {!wq.isLoading && wq.error && <p className="ps-note"><Trans t={tx} k="suggestionsAndDocsArenT" vars={{ message: (wq.error as Error).message }} /></p>}
      {/* Playtest (the header's button, this studio's one way to play): compiles the open plugin,
          puts it in your game and restarts the map ("Try it in my game") */}
      <StudioPlayAction
        tool="plugins"
        play={{
          run: () => void run("try"),
          reason: !open ? tr("nav:crossLink.testInPlayNoPlugin") : !isSource ? tx("openPluginSmaCompile") : open.readOnly ? tx("fileReadSaveCopy") : !data.compiler ? (data.compilerProblem ? serverText(data, "compilerProblem") : undefined) : undefined,
          busy: busy === "try",
          busyLabel: WORKING().try,
          info: tx("compilePutGameRestart"),
        }}
      />
      <ActionBar
        saveKey
        dirty={!!key && dirty.has(key)}
        working={busy ? WORKING()[busy] : io === "export" ? tx("exporting") : io === "import" ? tx("importing") : null}
        where={open ? tx("fileIn", { folder: open.folder === "mine" ? tx("folder.mine") : open.folder === "game" ? tx("folder.game") : tx("folder.include"), name: open.name }) : undefined}
        info={tx("barInfo", keyVars())}
        status={open?.readOnly ? <span className="tl-ab-state">{tx("read")}</span> : !open ? <span className="tl-ab-state">{tx("noFileOpen")}</span> : undefined}
        save={open && !open.readOnly ? { onClick: () => saveNow(), busyLabel: WORKING().save } : null}
        actions={[
          { label: tx("compile"), busyLabel: WORKING().compile, onClick: () => run("compile"), disabled: !isSource || !data.compiler, title: data.compiler ? tx("checkCompilerCtrlEnter", keyVars()) : data.compilerProblem ? serverText(data, "compilerProblem") : undefined },
          { label: tx("take"), busyLabel: WORKING().stop, onClick: stop, hidden: !isTrying },
        ]}
        publish={{ disabled: true, title: tx("publishNo"), onClick: () => undefined }}
        send={{ disabled: true, title: tx("sendNo"), onClick: () => undefined }}
        more={moreActions({
          open,
          busy: !!busy,
          saveCopy,
          rename: renameNow,
          remove: () => open && remove(open.name),
          history: () => open && setHistory(open.history),
          reset,
          reveal: () => {
            if (!open) return;
            void revealFile(open.folder, open.name).then((r) => r.error && toast(serverText(r), true));
          },
          // (2.0: Export… and Import… in More, where every studio has them)
          exportNow: () => void exportNow(),
          importNow: () => void importNow(),
          io: !!io,
        })}
        reset={false}
      />
      {history && (
        <Sheet className="sheet wide hist-sheet" label={tx("historyRestore")} onClose={() => setHistory(null)}>
          <div className="sheet-body">
            <h2>{tx("historyRestore")}</h2>
            <p className="muted"><Trans t={tx} k="everyTimeIsSavedThe" vars={{ file: open?.name ?? tx("file") }} /></p>
            <HistoryPanel match={[history]} none={tx("noHistory")} />
            <div className="row">
              <button className="btn" onClick={() => setHistory(null)}>{tx("close")}</button>
            </div>
          </div>
        </Sheet>
      )}
    </div>
  );
}

/** The action bar's More menu for the open file. */
const SHOW_IN = () => (navigator.userAgent.includes("Windows") ? tx("showExplorer") : navigator.userAgent.includes("Mac") ? tx("showFinder") : tx("showFolder"));

function moreActions(p: { open: Open | null; busy: boolean; saveCopy: () => void; rename: () => void; remove: () => void; history: () => void; reset: () => void; reveal: () => void; exportNow: () => void; importNow: () => void; io: boolean }): BarAction[] {
  const o = p.open;
  const files: BarAction[] = [
    { label: tx("export"), onClick: p.exportNow, disabled: !o || p.io, note: tx("exportMenuNote") },
    { label: tx("import"), onClick: p.importNow, disabled: p.io },
  ];
  if (!o) return files;
  const mine = o.folder === "mine";
  return [
    ...files,
    { label: tx("saveCopyMyPluginsAlt"), onClick: p.saveCopy, note: tx("ownVersionChangeTry") },
    { label: SHOW_IN(), onClick: p.reveal, note: tx("smaFilePostYourself") },
    { label: tx("rename"), onClick: p.rename, hidden: !mine },
    { label: tx("restorePreviousVersion"), onClick: p.history, note: tx("earlierSavesFileCompare"), hidden: o.folder === "include" && !o.reset },
    { label: tx("resetLonerStrikesVersion"), onClick: p.reset, danger: true, hidden: !o.reset?.differs, note: o.folder === "game" ? tx("sourcePluginGame") : tx("copyGamesIncludeFolder") },
    { label: tx("deleteAlt"), onClick: p.remove, danger: true, hidden: !mine },
  ];
}

function FolderList(p: {
  label: string;
  path: string;
  start: boolean;
  files: SourceFile[];
  hidden: number;
  current: string | null;
  dirty: (n: string) => boolean;
  tried: (n: string) => boolean;
  onOpen: (n: string) => void;
  onDelete?: (n: string) => void;
  empty: string;
}) {
  const [shown, setShown] = useState(p.start);
  const [filter, setFilter] = useState("");
  const list = useMemo(() => (filter ? p.files.filter((f) => f.name.toLowerCase().includes(filter.toLowerCase())) : p.files), [p.files, filter]);
  return (
    <div className="ps-folder">
      <button className="ps-folder-head" aria-expanded={shown} onClick={() => setShown((s) => !s)} title={p.path}>
        <span className="ps-caret" aria-hidden="true">
          {shown ? "▾" : "▸"}
        </span>
        {p.label}
        <span className="muted"> {p.files.length}</span>
      </button>
      {shown && (
        <>
          {p.files.length > 12 && <input className="search ps-filter" placeholder={tx("filter")} value={filter} onChange={(e) => setFilter(e.target.value)} aria-label={tx("filterAlt", { label: p.label })} />}
          {p.files.length === 0 && <p className="muted ps-folder-empty">{p.empty}</p>}
          {p.hidden > 0 && (
            <p className="muted ps-folder-empty" title={p.path}>
              <Trans t={tx} k="renameToUseLettersNumbers" vars={{ count: p.hidden }} />
            </p>
          )}
          <ul className="ps-file-list">
            {list.map(({ name: n, readOnly, changed }) => (
              <li key={n} className={n === p.current ? "on" : undefined}>
                <button className="ps-file" onClick={() => p.onOpen(n)} aria-current={n === p.current ? "true" : undefined} title={readOnly ? tx("readOnly", { n, changed: changed ? tx("changedLonerStrikesVersion") : "" }) : n}>
                  <span className="ps-file-name">{n}</span>
                  {p.dirty(n) && <span className="ps-dirty" role="img" aria-label={tx("notSaved")} />}
                  {changed && <span className="ps-changed" role="img" aria-label={tx("changedLonerStrikesVersionAlt")} title={tx("changedLonerStrikesVersionAlt")}>●</span>}
                  {readOnly && <span className="ps-ro" role="img" aria-label={tx("read")}>🔒</span>}
                  {p.tried(n) && <span className="ps-live" title={tx("game")} aria-label={tx("game")} />}
                </button>
                {p.onDelete && (
                  <button className="ps-file-del" title={tx("delete", { n })} aria-label={tx("delete", { n })} onClick={() => p.onDelete!(n)}>
                    ✕
                  </button>
                )}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

function NewPlugin({ onCreate, onCancel }: { onCreate: (stem: string, template: string) => Promise<string | null>; onCancel: () => void }) {
  const [name, setName] = useState("my_plugin");
  const [template, setTemplate] = useState("mode");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const t = TEMPLATES().find((x) => x.id === template);
  return (
    <form
      className="ps-new"
      onSubmit={async (e) => {
        e.preventDefault();
        if (busy) return;
        setBusy(true);
        setError(await onCreate(name.trim(), template));
        setBusy(false);
      }}
    >
      <label className="field">
        <span>{tx("name")}</span>
        <input
          value={name}
          onChange={(e) => {
            setName(e.target.value);
            setError(null);
          }}
          maxLength={60}
          spellCheck={false}
          autoFocus
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? "ps-new-error" : undefined}
        />
        {error ? (
          <small id="ps-new-error" className="ps-new-error" role="alert">
            {error}
          </small>
        ) : (
          <small><Trans t={tx} k="lettersNumbersAndItBecomes" vars={{ file: name.trim() || tx("nameWord") }} /></small>
        )}
      </label>
      <label className="field">
        <span>{tx("start")}</span>
        <select value={template} onChange={(e) => setTemplate(e.target.value)}>
          {TEMPLATES().map((x) => (
            <option key={x.id} value={x.id}>
              {x.label}
            </option>
          ))}
        </select>
        {t && <small>{t.blurb}</small>}
      </label>
      <div className="row">
        <BusyButton type="submit" className="btn small primary" busy={busy} label={tx("make")} busyLabel={tx("making")} />
        <button type="button" className="btn small" onClick={onCancel}>
          {tx("cancel")}
        </button>
      </div>
    </form>
  );
}

function Problems({ diags, errors, compiled, onGo }: { diags: Diag[]; errors: number; compiled: boolean; onGo: (d: Diag) => void }) {
  if (!compiled) return <p className="muted">{tx("compileCheckPluginProblems")}</p>;
  if (!diags.length) return <p className="ps-good">{tx("noProblems")}</p>;
  return (
    <ul className="ps-problems">
      {diags.map((d, i) => (
        <li key={i} className={d.severity === "warning" ? "warn" : "bad"}>
          <button className="ps-problem" onClick={() => d.inSource && onGo(d)} disabled={!d.inSource}>
            <span className="ps-problem-where">{d.inSource ? tx("line", { line: d.line }) : tx("lineAlt", { file: d.file, line: d.line })}</span>
            <span className="ps-problem-kind">{d.severity === "warning" ? tx("warning") : tx("error")}</span>
            <span className="ps-problem-text">
              {d.plain ? serverText(d, "plain") : d.message}
              <span className="muted ps-problem-raw">
                {" "}
                ({d.severity} {d.code}: {d.message})
              </span>
            </span>
          </button>
        </li>
      ))}
      {errors === 0 && <li className="muted ps-problem-foot">{tx("warningsPluginWorksBut")}</li>}
    </ul>
  );
}

function GameLog({ name, trying, running }: { name: string | null; trying: boolean; running: boolean }) {
  const [lines, setLines] = useState<LogLine[]>([]);
  const cursor = useRef<string | null>(null);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    setLines([]);
    cursor.current = null;
  }, [name]);
  usePoll(
    async () => {
      if (!name) return;
      const r = await pluginLog(name, cursor.current);
      if ("error" in r && r.error) return;
      cursor.current = r.cursor;
      if (r.lines.length) setLines((l) => [...l, ...r.lines].slice(-500));
    },
    1500,
    [name],
    !!name,
  );
  useEffect(() => {
    const b = box.current;
    if (b) b.scrollTop = b.scrollHeight;
  }, [lines]);
  if (!name) return <p className="muted">{tx("openPluginSeeWrites")}</p>;
  const slow = lines.filter((l) => l.slow).length;
  const shown = lines.filter((l) => !l.slow);
  return (
    <div className="ps-log-wrap">
      <p className="muted ps-log-note">
        {trying ? (running ? tx("showingSLinesAmx", { name }) : tx("gameStartMapPlay", { name })) : tx("tryGameSeeRun", { name })}
        {lines.length > 0 && (
          <button className="btn small" onClick={() => setLines([])}>
            {tx("clear")}
          </button>
        )}
      </p>
      <div className="ps-log" ref={box} role="log" aria-live="polite">
        {slow > 0 && (
          <p className="muted ps-log-slow">
            <Trans t={tx} k="thatAFunctionTookOver" vars={{ count: slow }} />
          </p>
        )}
        {shown.length === 0 ? (
          <p className="muted">{tx("nothingYet")}</p>
        ) : (
          shown.map((l, i) => (
            <div key={i} className={l.error ? "bad" : undefined}>
              <span className="ps-log-at">{l.at}</span> {l.text}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
