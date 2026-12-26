// One piece every asset picker shares (Creature Studio's model and sound pickers, Game Mode
// Studio's model, sprite and sound inputs, the map editor's Choose… for game-level keys):
// Import… and drag-and-drop of a file from the computer, "From your map projects" (files
// imported into a map project, copied into the game when picked), a refresh button and a
// rescan when the window comes back. The server checks every file the same way as the
// Content Browser's import (tools/assets.rs): the real type, sizes, safe names, never over a
// game file or one that's there (a taken name asks for another; when it's a file the player added
// before, it can be replaced instead, keeping whatever names it working: the "fixed-up model" case).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { BusyButton, useAskText, useToast } from "../../../ui";
import { post, tryGet } from "./api";
import { matches, searchWords } from "./search";
import { fileData } from "../editor/contentApi";
import { MakeSpriteButton } from "./SpriteMaker"; // T1fix: the Sprite maker
import { SOUND_ACCEPT, SOUND_EXT, SoundOptions, soundOptions } from "./SoundOptions";
import "./assetImport.css";
import { serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type ImportKind = "model" | "sprite" | "sound";
/** What's known about where a file came from and what it allows. */
export type AssetCredit = { verdict?: "ok" | "ask" | "no" | "stock" | "unknown"; authors?: { name: string }[]; page?: { url: string; name: string } | null; note?: string } | null;
/** `taken.replaceable`: the file there is one the player added (it can be replaced, `usedBy` naming
 *  the weapons that get the new one); `taken.token`: files picked with the dialog, kept for the answer. */
export type Imported = { ok?: boolean; replaced?: boolean; path?: string; files?: string[]; credit?: AssetCredit; converted?: string; cancelled?: boolean; taken?: { name: string; suggestion: string; replaceable?: boolean; usedBy?: { name: string; display: string }[]; files?: string[]; token?: string }; error?: string };
/** How a request is sent again after a taken name: a new name, or replace; `token` the picked files. */
type Again = { rename?: string; replace?: boolean; token?: string };
/** `project` is the project file (sent back as it is to copy one in); `projectName` is for people */
export type ProjectFile = { project: string; projectName?: string; path: string; name: string; size: number; credit?: AssetCredit };

const EXT: Record<ImportKind, string> = { model: ".mdl", sprite: ".spr", sound: ".wav" };
export const ACCEPT: Record<ImportKind, string> = { model: ".mdl", sprite: ".spr", sound: SOUND_ACCEPT };
export const IMPORT_NOTE = () => tx("importNote");

export const importAsset = (body: Record<string, unknown>) => post<Imported>("/api/tools/assets/import", body);
export const adoptAsset = (body: Record<string, unknown>) => post<Imported>("/api/tools/assets/adopt", body);
export const projectFiles = (kind: ImportKind, signal?: AbortSignal) => tryGet<{ files: ProjectFile[] }>(`/api/tools/assets/project-files?kind=${kind}`, signal);

/** Everything a picker needs to bring a file in. `onPicked` gets the game-relative path
 *  (models/…, sprites/…, sound/…) and selects it; `onRescan` refreshes the picker's own list. */
export function useAssetImport(kind: ImportKind, onPicked: (path: string, credit?: AssetCredit) => void, onRescan?: () => void) {
  const toast = useToast();
  const askText = useAskText();
  const qc = useQueryClient();
  const [busy, setBusy] = useState<"import" | "copy" | null>(null);
  const [hot, setHot] = useState(false);

  /** A file in the game: picked, the lists read again, and said. */
  const landed = (r: Imported & { path: string }) => {
    onPicked(r.path, r.credit);
    onRescan?.();
    void qc.invalidateQueries({ queryKey: ["tools", "assets", "project-files", kind] });
    const file = r.path.replace(/^.*\//, "");
    if (r.replaced) {
      // (what names it: Weapon Studio's file checks and model list, read again)
      void qc.invalidateQueries({ queryKey: ["tools", "weapons"] });
      return toast(tx("replacedFile", { file }));
    }
    toast(r.converted ? tx("gameNowConverted", { file, converted: r.converted }) : tx("gameNow", { file }));
  };

  /** Sends a request; on a taken name asks for another and sends it again with that name, or (a
   *  file the player added before) replaces it. */
  const send = async (call: (again: Again) => Promise<Imported>): Promise<void> => {
    let again: Again = {};
    for (let tries = 0; tries < 4; tries++) {
      const r = await call(again);
      if (r.cancelled) return;
      if (r.taken) {
        const ext = EXT[kind];
        const taken = r.taken;
        const users = (taken.usedBy ?? []).map((w) => w.display || w.name);
        // a file the player added: "Replace it" is the third way (done in the dialog, with its spinner)
        const box: { done?: Imported & { path: string }; failed: string } = { failed: "" };
        const save = taken.replaceable
          ? {
              label: tx("replaceIt"),
              busy: tx("replacing"),
              failed: () => box.failed,
              run: async () => {
                const rr = await call({ replace: true, token: taken.token });
                if (rr.ok && rr.path) return (box.done = { ...rr, path: rr.path }), true;
                box.failed = serverText(rr) || tx("couldntReplaceFile");
                return false;
              },
            }
          : undefined;
        // (replacing names every file it writes over or takes away: a model's textures file too)
        const theirs = taken.files?.length ? taken.files.map((f) => f.replace(/^(models|sprites|sound)\//, "")).join(", ") : taken.name;
        const question = !taken.replaceable ? tx("theresAlreadyGameBring", { name: taken.name }) : users.length ? tx("takenYoursUsed", { name: theirs, users: users.join(", "), count: users.length }) : tx("takenYours", { name: theirs });
        const typed = await askText(
          question,
          { label: tx("newName"), value: taken.suggestion, max: 60 },
          {
            ok: tx("useName"),
            save,
            check: (v) => {
              const n = v.trim();
              if (!n) return tx("typeName");
              if (!/^[A-Za-z0-9_][A-Za-z0-9_.-]*$/.test(n.replace(/\.(mdl|spr|wav)$/i, ""))) return tx("useLettersNumbers");
              const full = n.toLowerCase().endsWith(ext) ? n : `${n}${ext}`;
              if (full.toLowerCase() === taken.name.toLowerCase()) return tx("taken", { full });
              return null;
            },
          },
        );
        if (box.done) return landed(box.done);
        if (typed === null) return;
        again = { rename: typed.trim().toLowerCase().endsWith(ext) ? typed.trim() : `${typed.trim()}${ext}`, token: taken.token };
        continue;
      }
      if (r.error || !r.ok || !r.path) return void toast(serverText(r) || tx("couldntBringFile"), true);
      return landed({ ...r, path: r.path });
    }
  };

  const importFile = async (f?: File) => {
    if (busy) return;
    if (f && !(kind === "sound" ? SOUND_EXT.test(f.name) : f.name.toLowerCase().endsWith(EXT[kind]))) return void toast(kind === "sound" ? tx("isntSoundFileWav") : tx("isntFile", { ext: EXT[kind] }), true);
    setBusy("import");
    try {
      const data = f ? await fileData(f) : null;
      const sound = kind === "sound" ? { sound: soundOptions() } : {};
      // (a file picked with the dialog is sent again by its token: the dialog doesn't open twice)
      await send(({ rename, replace, token }) => importAsset(f ? { kind, name: f.name, data, rename, replace, ...sound } : token ? { kind, token, rename, replace } : { kind, pick: true, rename, ...sound }));
    } finally {
      setBusy(null);
    }
  };

  const adopt = async (p: ProjectFile) => {
    if (busy) return;
    setBusy("copy");
    try {
      await send(({ rename, replace }) => adoptAsset({ kind, project: p.project, path: p.path, rename, replace }));
    } finally {
      setBusy(null);
    }
  };

  // a file dragged from the computer onto the picker
  const dropProps = {
    onDragOver: (e: React.DragEvent) => {
      if (!e.dataTransfer.types.includes("Files")) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = "copy";
      if (!hot) setHot(true);
    },
    onDragLeave: () => setHot(false),
    onDrop: (e: React.DragEvent) => {
      setHot(false);
      const f = e.dataTransfer.files?.[0];
      if (!f) return;
      e.preventDefault();
      e.stopPropagation();
      void importFile(f);
    },
  };

  return { busy, hot, importFile, adopt, dropProps };
}

/** Calls `refresh` when the window comes back (a file may have been added meanwhile). */
export function useFocusRefresh(refresh: () => void) {
  useEffect(() => {
    const back = () => !document.hidden && refresh();
    window.addEventListener("focus", back);
    document.addEventListener("visibilitychange", back);
    return () => {
      window.removeEventListener("focus", back);
      document.removeEventListener("visibilitychange", back);
    };
  }, [refresh]);
}

/** The row under a picker's search: Import… and refresh, and the note. */
export function ImportBar({ kind, imp, onRefresh, refreshing, spriteSize }: { /** what a made sprite starts at */ spriteSize?: [number, number]; kind: ImportKind; imp: ReturnType<typeof useAssetImport>; onRefresh: () => void; refreshing?: boolean }) {
  return (
    <div className="ai-bar">
      <BusyButton className="btn small" busy={imp.busy === "import"} disabled={!!imp.busy} label={tx("import")} busyLabel={tx("importing")} onClick={() => void imp.importFile()} title={tx("addFileComputerDrop", { ext: EXT[kind] })} />
      {kind === "sprite" && (
        <MakeSpriteButton
          size={spriteSize}
          onMade={async (f) => {
            await imp.importFile(f);
            return true;
          }}
        />
      )}
      <button type="button" className="btn small icon ai-refresh" aria-label={tx("refreshList")} title={tx("lookAgain")} disabled={refreshing} onClick={onRefresh}>
        {refreshing ? <span className="spinner" aria-hidden="true" /> : "↻"}
      </button>
      {imp.busy === "copy" && (
        <span className="muted ai-busy" role="status">
          <span className="spinner" aria-hidden="true" /> {tx("copyingGame")}
        </span>
      )}
      {kind === "sound" && <SoundOptions />}
    </div>
  );
}

/** "From your map projects": files imported into a map project, listed with the picker's
 *  search; picking one copies it into the game, then selects it. */
export function ProjectFilesGroup({ kind, q, imp }: { kind: ImportKind; q: string; imp: ReturnType<typeof useAssetImport> }) {
  const files = useQuery({ queryKey: ["tools", "assets", "project-files", kind], queryFn: ({ signal }) => projectFiles(kind, signal), staleTime: 15_000 });
  const shown = useMemo(() => {
    const w = searchWords(q);
    return (files.data?.files ?? []).filter((f) => matches(w, f.path, f.projectName ?? f.project)).slice(0, 40);
  }, [files.data, q]);
  if (!shown.length) return null;
  return (
    <div className="ai-projects" role="group" aria-label={tx("mapProjects")}>
      <h5 className="ai-group">{tx("mapProjects")}</h5>
      <ul className="cs-pop-list">
        {shown.map((f) => (
          <li key={`${f.project}/${f.path}`}>
            <button type="button" className="cs-pick" disabled={!!imp.busy} onClick={() => void imp.adopt(f)} title={tx("copiesGame", { path: f.path, projectName: f.projectName ?? f.project })}>
              <span>{f.path.replace(/^(models|sprites|sound)\//, "")}</span>
              <span className="muted">{f.projectName ?? f.project.split(/[\\/]/).pop()}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Nothing matches: offer Import. */
export function EmptyImport({ kind, imp }: { kind: ImportKind; imp: ReturnType<typeof useAssetImport> }) {
  return (
    <p className="muted cs-none ai-empty">
      {tx(`assetKind.${kind}.none`)}{" "}
      <button type="button" className="link inline" disabled={!!imp.busy} onClick={() => void imp.importFile()}>
        <Trans t={tx} k="importAFile" vars={{ ext: EXT[kind] }} />
      </button>
    </p>
  );
}

const VERDICT = (): Record<string, string> => ({ ok: tx("okShare"), ask: tx("verdict.ask"), no: tx("verdict.no"), stock: tx("verdict.stock"), unknown: tx("verdict.unknown") });
/** Where a picked file came from and what it allows, when known. */
export function CreditLine({ credit }: { credit?: AssetCredit }) {
  if (!credit) return null;
  const who = credit.authors?.map((a) => a.name).filter(Boolean).join(", ");
  const parts: ReactNode[] = [];
  if (credit.verdict) parts.push(<strong key="v">{VERDICT()[credit.verdict] ?? credit.verdict}</strong>);
  if (who) parts.push(<span key="w"> {" "}<Trans t={tx} k="by" vars={{ who }} /></span>);
  if (credit.page?.url)
    parts.push(
      <span key="p">
        {" "}
        ·{" "}
        <a href={credit.page.url} target="_blank" rel="noreferrer">
          {credit.page.name || tx("page")} ↗
        </a>
      </span>,
    );
  if (credit.note) parts.push(<span key="n"> · {credit.note}</span>);
  return <p className="cs-note ai-credit">{parts}</p>;
}

/** The drop highlight and the note, around a picker's popover contents. */
export function ImportZone({ imp, children }: { imp: ReturnType<typeof useAssetImport>; children: ReactNode }) {
  return (
    <div className={`ai-zone${imp.hot ? " hot" : ""}`} {...imp.dropProps}>
      {children}
      <p className="muted ai-note">{IMPORT_NOTE()}</p>
    </div>
  );
}
