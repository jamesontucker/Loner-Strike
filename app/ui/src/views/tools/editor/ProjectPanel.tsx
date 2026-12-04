// P5: the project viewer: the map's files (project, files beside it, backups, compile output,
// what's installed in the game, texture files, sounds/models/sprites and sky it uses) with
// open, show in folder, rename and delete (asked first), missing-file warnings, and recent
// projects.

import { useEffect, useState } from "react";
import { useAskText, useConfirm } from "../../../ui";
import * as api from "./editorApi";
import type { RecentFile } from "./editorApi";
import { fileHooks } from "./commands";
import { afterJump, copyAssets, findAssets, getProject, projectAction, type ProjectFile, type ProjectInfo } from "./p5store";
import { useEditor } from "./store";
import { fmtDate, serverText, tr } from "../../../i18n";
import { remixUpdates, type RemixUpdate } from "./compileApi"; // Parity A

function size(n: number | null) {
  if (n == null) return "";
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${Math.round(n / 102.4) / 10} kB`;
  return `${Math.round(n / 104857.6) / 10} MB`;
}
function when(t: number | null) {
  if (!t) return "";
  const d = new Date(t * 1000);
  const today = new Date().toDateString() === d.toDateString();
  return today ? fmtDate(d, { hour: "2-digit", minute: "2-digit" }) : fmtDate(d);
}

const GROUP_NOTE: Record<string, string> = {
  get Project() { return tr("editor:projectPanel.theProjectAndFilesBeside"); },
  get Backups() { return tr("editor:projectPanel.keptEachTimeYouSave"); },
  get Compiled() { return tr("editor:projectPanel.whatTheCompilerMadeLast"); },
  get "In the game"() { return tr("editor:projectPanel.sectionTip.inGame"); },
  get "Texture files"() { return tr("editor:projectPanel.sectionTip.textureFiles"); },
  get "Sounds, models and sky"() { return tr("editor:projectPanel.sectionTip.assets"); },
};

export function ProjectPanel() {
  const docId = useEditor((s) => s.doc?.docId);
  const saved = useEditor((s) => s.doc?.saved);
  const name = useEditor((s) => s.doc?.name);
  const [files, setFiles] = useState<ProjectFile[] | null>(null);
  const [info, setInfo] = useState<ProjectInfo | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [recent, setRecent] = useState<RecentFile[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [onlyMissing, setOnlyMissing] = useState(false);
  const [n, setN] = useState(0);
  // Parity A: this remix's original was updated in Community since (from the list the app has)
  const [upd, setUpd] = useState<RemixUpdate[]>([]);
  const ask = useConfirm();
  const askText = useAskText();
  const notify = useEditor((s) => s.notify);

  useEffect(() => {
    let live = true;
    void getProject().then((r) => {
      if (!live) return;
      if (r.error) setErr(serverText(r));
      else {
        setErr(null);
        setFiles(r.files);
        setInfo(r.project);
      }
    });
    void api.getRecent().then((r) => live && !r.error && setRecent(r.files ?? []));
    void remixUpdates().then((r) => live && setUpd(r.updates ?? []));
    return () => {
      live = false;
    };
  }, [docId, saved, name, n]);

  const act = async (f: ProjectFile, action: "open" | "reveal" | "rename" | "delete") => {
    if (!f.path) return;
    let newName = "";
    if (action === "rename") {
      const v = await askText(tr("editor:projectPanel.label", { label: f.label }), { get label() { return tr("editor:projectPanel.newName"); }, placeholder: f.label.replace(/\.[^.]+$/, ""), max: 64 }, { ok: tr("editor:projectPanel.rename") });
      if (!v?.trim()) return;
      newName = v.trim();
    }
    if (action === "delete" && !(await ask(tr("editor:projectPanel.deleteItsMoved", { label: f.label }), { ok: tr("editor:projectPanel.delete"), danger: true }))) return;
    if (action === "open" && f.openHere) {
      const d = useEditor.getState().doc;
      if (d?.dirty && !(await ask(tr("editor:projectPanel.hasUnsavedChangesLeave", { name: d.name, label: f.label }), { ok: tr("editor:projectPanel.leave"), danger: true }))) return;
    }
    setBusy(f.path + action);
    try {
      const r = await projectAction(action, f.path, newName);
      if (r.error) return notify(serverText(r), true);
      if (r.opened) {
        await useEditor.getState().load();
        return;
      }
      if (r.renamed) {
        notify(tr("editor:projectPanel.renamed", { name: r.renamed }));
        if (r.state) await afterJump(r.state);
      }
      if (r.deleted) notify(tr("editor:projectPanel.deletedName", { name: f.label }));
      setN((x) => x + 1);
    } finally {
      setBusy(null);
    }
  };

  // the models, sprites and sounds: into the game for Playtest, or next to the project to keep together
  const copy = async (to: "game" | "project") => {
    setBusy(`copy-${to}`);
    try {
      const r = await copyAssets(to);
      notify(r.error ? serverText(r) : serverText(r, "message"), !!r.error);
      setN((x) => x + 1);
    } finally {
      setBusy(null);
    }
  };

  if (err) return <section className="tools-panel"><p className="small-note">{err}</p></section>;
  if (!files || !info) {
    return (
      <section className="tools-panel">
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:projectPanel.lookingAtTheMapsFiles")}
        </p>
      </section>
    );
  }
  const missing = files.filter((f) => f.missing);
  const shown = onlyMissing ? missing : files;
  const groups = [...new Set(shown.map((f) => f.group))];
  return (
    <section className="tools-panel ed-project">
      <div className="ed-project-head">
        <strong>{info.name}</strong>
        <span className="muted small-note">
          {info.folder ? info.folder : tr("editor:projectPanel.notSavedYet")} {tr("editor:projectPanel.compiles")}{" "}<span className="mono">{info.map}.bsp</span>
        </span>
      </div>
      {(() => {
        const u = info.project ? upd.find((x) => x.project === info.project) : undefined;
        return u ? (
          <p className="small-note ed-remix-note" data-testid="remix-updated">
            {tr("editor:projectPanel.originalWasUpdated")}{" "}
            <a href={u.url} target="_blank" rel="noreferrer" title={tr("editor:projectPanel.byOnGamebananaYourRemix", { original: u.original, author: u.author })}>
              {tr("editor:projectPanel.seeWhatChanged")}
            </a>
          </p>
        ) : null;
      })()}
      {!info.project && (
        <div className="row wrap">
          <button type="button" className="btn small primary" onClick={() => void useEditor.getState().file("saveAs")}>
            {tr("editor:projectPanel.saveAsAProject")}
          </button>
        </div>
      )}
      {missing.length > 0 && (
        <p className="banner ed-project-missing" role="status">
          {tr("editor:projectPanel.filesMissing", { count: missing.length })}{" "}
          <button type="button" className="linklike" onClick={() => setOnlyMissing(!onlyMissing)}>
            {onlyMissing ? tr("editor:projectPanel.showAllFiles") : tr("editor:projectPanel.which")}
          </button>
        </p>
      )}
      {info.assets && info.assets.assets.some((a) => a.status !== "game" || !a.stock) && (
        <div className="ed-project-assets" role="group" aria-label={tr("editor:projectPanel.theMapsModelsSprites")}>
          <p className="small-note">
            {info.assets.missing > 0
              ? tr("editor:projectPanel.assetsMissing", { count: info.assets.missing })
              : info.assets.toGame > 0
                ? tr("editor:projectPanel.assetsToGame", { count: info.assets.toGame })
                : tr("editor:projectPanel.everyModelSpriteAndSound")}
          </p>
          <div className="row wrap">
            {info.assets.missing > 0 && (
              <button
                type="button"
                className="btn small primary"
                disabled={!!busy}
                title={tr("editor:projectPanel.pickAFolderTheMaps")}
                onClick={async () => {
                  setBusy("find");
                  try {
                    const r = await findAssets();
                    if (r.error) notify(serverText(r), true);
                    else if (!r.cancelled) notify(serverText(r, "message"), r.missing.length > 0);
                    setN((x) => x + 1);
                  } finally {
                    setBusy(null);
                  }
                }}
              >
                {busy === "find" ? <><span className="spinner" aria-hidden="true" /> {tr("editor:projectPanel.looking")}</> : tr("editor:projectPanel.findMissingFiles")}
              </button>
            )}
            {info.assets.toGame > 0 && (
              <button type="button" className="btn small" disabled={!!busy} onClick={() => void copy("game")} title={tr("editor:projectPanel.intoTheGamesDownloadFolder")}>
                {busy === "copy-game" ? <><span className="spinner" aria-hidden="true" /> {tr("editor:projectPanel.copying")}</> : tr("editor:projectPanel.copyIntoTheGame")}
              </button>
            )}
            {info.project && info.assets.assets.some((a) => a.status !== "missing" && !a.stock && !a.inProject) && (
              <button type="button" className="btn small" disabled={!!busy} onClick={() => void copy("project")} title={tr("editor:projectPanel.soTheProjectFolderHolds")}>
                {busy === "copy-project" ? <><span className="spinner" aria-hidden="true" /> {tr("editor:projectPanel.copying")}</> : tr("editor:projectPanel.copyNextToTheProject")}
              </button>
            )}
          </div>
        </div>
      )}
      {!info.game && <p className="small-note muted">{tr("editor:projectPanel.setUpTheGame")}</p>}
      <div className="row wrap">
        <button type="button" className="btn small" onClick={() => setN((x) => x + 1)}>
          {tr("editor:projectPanel.lookAgain")}
        </button>
      </div>
      {groups.map((g) => (
        <div key={g} className="ed-project-group">
          <h4 title={GROUP_NOTE[g]}>
            {g} <span className="muted small-note">{shown.filter((f) => f.group === g).length}</span>
          </h4>
          <ul>
            {shown
              .filter((f) => f.group === g)
              .map((f, i) => (
                <li key={(f.path ?? f.label) + i} className={f.missing ? "missing" : f.exists ? undefined : "absent"}>
                  <div className="ed-project-file">
                    <span className="ed-project-name" title={f.path ?? f.note}>
                      {f.missing && <span className="ed-warn" aria-label={tr("editor:projectPanel.missing")} title={tr("editor:projectPanel.missingOnThisComputer")}>!</span>}
                      {f.label}
                    </span>
                    <span className="muted small-note">
                      {f.missing ? tr("editor:projectPanel.missing") : f.note}
                      {f.exists && (f.note ? " · " : "")}
                      {f.exists && `${size(f.size)} · ${when(f.modified)}`}
                    </span>
                  </div>
                  {f.exists && (
                    <span className="ed-project-actions">
                      {f.openHere ? (
                        <button type="button" className="btn small" disabled={!!busy} title={tr("editor:projectPanel.openItInTheEditor")} onClick={() => void act(f, "open")}>
                          {tr("editor:projectPanel.open")}
                        </button>
                      ) : (
                        !/Texture files|Sounds/.test(g) && (
                          <button type="button" className="btn small" disabled={!!busy} title={tr("editor:projectPanel.openWithThisComputersApp")} onClick={() => void act(f, "open")}>
                            {tr("editor:projectPanel.open")}
                          </button>
                        )
                      )}
                      <button type="button" className="btn small" disabled={!!busy} title={tr("editor:projectPanel.showItInItsFolder")} onClick={() => void act(f, "reveal")}>
                        {tr("editor:projectPanel.show")}
                      </button>
                      {f.canRename && (
                        <button type="button" className="btn small" disabled={!!busy} onClick={() => void act(f, "rename")}>
                          {tr("editor:projectPanel.rename")}
                        </button>
                      )}
                      {f.canDelete && (
                        <button type="button" className="btn small danger" disabled={!!busy} onClick={() => void act(f, "delete")}>
                          {tr("editor:projectPanel.delete")}
                        </button>
                      )}
                    </span>
                  )}
                </li>
              ))}
          </ul>
        </div>
      ))}
      {recent.length > 0 && (
        <div className="ed-project-group">
          <h4>{tr("editor:projectPanel.recentProjects")}</h4>
          <ul>
            {recent.map((f) => (
              <li key={f.index} className={f.found ? undefined : "absent"}>
                <div className="ed-project-file">
                  <button
                    type="button"
                    className="linklike"
                    disabled={!f.found}
                    title={f.found ? undefined : tr("editor:projectPanel.thisFileIsntThereAny")}
                    onClick={async () => {
                      const d = useEditor.getState().doc;
                      if (d?.dirty && !(await ask(tr("editor:projectPanel.nameHasUnsavedChanges", { name: d.name, other: f.name }), { ok: tr("editor:projectPanel.leave"), danger: true }))) return;
                      await useEditor.getState().file(f.index);
                    }}
                  >
                    {f.name}
                  </button>
                  <span className="muted small-note">
                    {f.folder}
                    {f.project ? "" : " · .map"}
                    {f.found ? "" : " · missing"}
                  </span>
                </div>
              </li>
            ))}
          </ul>
          <button type="button" className="btn small" onClick={() => fileHooks.replace("open")}>
            {tr("editor:projectPanel.openAnother")}
          </button>
        </div>
      )}
    </section>
  );
}
