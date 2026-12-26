// 2.0 (editor parity): the Compile panel's quality picker with saved profiles, like Hammer's and
// J.A.C.K.'s expert compile settings. Fast, Normal and Final stay one click away; your own
// profiles add each stage's switches for the bundled SDHLT (RAD -bounce, -smooth, -texchop,
// -extra; VIS -full; CSG -cliptype ...) and can leave VIS or RAD out. Every switch is checked
// by the app against the compiler's own list as you type (a typo is refused with the closest
// real switch), and the profile picked is used by Compile and by Playtest. Server side:
// tools/compileprofiles.rs.

import { useEffect, useMemo, useState } from "react";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { DialogSection, EditorDialog, Field } from "./EditorDialog";
import { checkSwitches, deleteProfile, getProfiles, saveProfile, type Profile, type Profiles, type StageId, type SwitchInfo } from "./parityApi";
import type { Preset } from "./compileApi";
import "./parity.css";
import { serverList, serverText, tr, type Vars } from "../../../i18n";

const STAGES: StageId[] = ["csg", "bsp", "vis", "rad"];
const PROGRAM: Record<StageId, string> = { csg: "sdHLCSG", bsp: "sdHLBSP", vis: "sdHLVIS", rad: "sdHLRAD" };
const T = (k: string, v?: Vars) => tr(`editorParity:profiles.${k}`, v);

/** What a switch takes, in words. */
function takes(s: SwitchInfo) {
  const a = s.arg;
  if (a.kind === "flag") return "";
  if (a.kind === "choice") return (a.choices ?? []).join(" | ");
  if (a.kind === "rgb") return T("takesRgb", { min: a.min, max: a.max });
  return T("takesRange", { min: a.min, max: a.max });
}

/** The quality buttons and the profile list. `profile` "" means the preset; else a saved profile's name. */
export function ProfilePicker({ presets, preset, profile, onPreset, onProfile, disabled }: {
  presets: { id: Preset; label: string; hint: string }[];
  preset: Preset;
  profile: string;
  onPreset: (p: Preset) => void;
  onProfile: (name: string) => void;
  disabled?: boolean;
}) {
  const [list, setList] = useState<Profiles | null>(null);
  const [open, setOpen] = useState(false);
  const reload = () =>
    getProfiles().then((r) => {
      if (!r.error) setList(r);
    });
  useEffect(() => void reload(), []);
  const own = (list?.profiles ?? []).filter((p) => !p.builtin);
  const cur = own.find((p) => p.name === profile) ?? null;
  // a saved profile that was deleted elsewhere: back to the preset
  useEffect(() => {
    if (list && profile && !cur) onProfile("");
  }, [list, profile, cur]); // eslint-disable-line react-hooks/exhaustive-deps
  const hint = cur ? cur.note || cur.lines.map((l) => l.line).join("\n") : presets.find((p) => p.id === preset)?.hint;
  return (
    <>
      <div className="seg compile-presets" role="group" aria-label={tr("editor:compilePanel.quality")}>
        {presets.map((p) => (
          <button key={p.id} type="button" aria-pressed={!cur && preset === p.id} title={p.hint} disabled={disabled} onClick={() => (onPreset(p.id), onProfile(""))}>
            {p.label}
          </button>
        ))}
      </div>
      <div className="editor-row compile-profile-row">
        <select value={cur ? cur.name : ""} disabled={disabled} aria-label={T("yourProfiles")} title={T("yourProfilesHint")} onChange={(e) => onProfile(e.target.value)}>
          <option value="">{own.length ? T("pickAProfile") : T("noProfilesYet")}</option>
          {own.map((p) => (
            <option key={p.name} value={p.name}>
              {p.name}
            </option>
          ))}
        </select>
        <button type="button" className="btn small" disabled={disabled} onClick={() => setOpen(true)} title={T("editHint")}>
          {T("edit")}
        </button>
      </div>
      <p className="small-note muted compile-profile-hint">{hint}</p>
      {open && (
        <ProfilesDialog
          list={list}
          start={cur?.name ?? null}
          onClose={() => setOpen(false)}
          // (picked once the list has it: picked first, the list without it would drop it again)
          onSaved={(name) => void reload().then(() => name && onProfile(name))}
          onDeleted={(name) => {
            if (name === profile) onProfile("");
            void reload();
          }}
        />
      )}
    </>
  );
}

type Draft = { name: string; note: string; vis: boolean; rad: boolean; switches: Record<StageId, string> };
const blank = (): Draft => ({ name: "", note: "", vis: true, rad: true, switches: { csg: "", bsp: "", vis: "", rad: "" } });
const draftOf = (p: Profile): Draft => ({ name: p.name, note: p.note, vis: p.stages.vis, rad: p.stages.rad, switches: { ...p.switches } });

/** Make, change and delete profiles; each stage's switches checked as you type. */
export function ProfilesDialog({ list, start, onClose, onSaved, onDeleted }: { list: Profiles | null; start: string | null; onClose: () => void; onSaved: (name: string) => void; onDeleted: (name: string) => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const own = (list?.profiles ?? []).filter((p) => !p.builtin);
  const [editing, setEditing] = useState<string | null>(start); // a saved profile's name, or null: a new one
  const [d, setD] = useState<Draft>(() => {
    const p = own.find((x) => x.name === start);
    return p ? draftOf(p) : blank();
  });
  const [errors, setErrors] = useState<Partial<Record<StageId, string[]>>>({});
  const [busy, setBusy] = useState<"save" | "delete" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [help, setHelp] = useState<StageId>("rad");
  // each stage checked by the app a moment after typing stops
  useEffect(() => {
    const id = setTimeout(() => {
      for (const s of STAGES) {
        void checkSwitches(s, d.switches[s]).then((r) => setErrors((e) => ({ ...e, [s]: r.error ? [serverText(r)] : serverList(r, "errors") })));
      }
    }, 250);
    return () => clearTimeout(id);
  }, [d.switches]);
  const bad = STAGES.some((s) => (errors[s] ?? []).length > 0);
  const startFrom = (p: Profile | null) => {
    setEditing(p && !p.builtin ? p.name : null);
    setD(p ? { ...draftOf(p), name: p.builtin ? T("copyOf", { name: p.name }) : p.name } : blank());
    setError(null);
  };
  const save = async () => {
    setBusy("save");
    const replace = editing != null && editing.toLowerCase() === d.name.trim().toLowerCase();
    const r = await saveProfile({ name: d.name, note: d.note, stages: { vis: d.vis, rad: d.rad }, switches: d.switches, replace });
    setBusy(null);
    if (r.error) return setError(serverText(r));
    // a rename: the old one goes once the new one is saved
    if (editing && !replace) await deleteProfile(editing);
    toast(T("saved", { name: d.name.trim() }));
    onSaved(d.name.trim());
    onClose();
  };
  const remove = async () => {
    if (!editing) return;
    if (!(await ask(T("deleteAsk", { name: editing }), { ok: T("delete"), danger: true }))) return;
    setBusy("delete");
    const r = await deleteProfile(editing);
    setBusy(null);
    if (r.error) return setError(serverText(r));
    onDeleted(editing);
    startFrom(null);
  };
  const preview = useMemo(
    () =>
      STAGES.filter((s) => (s === "vis" ? d.vis : s === "rad" ? d.rad : true)).map((s) => ({
        s,
        line: `${PROGRAM[s]} -low -threads N ${d.switches[s].trim().split(/\s+/).filter(Boolean).join(" ")}${d.switches[s].trim() ? " " : ""}<map>`,
      })),
    [d],
  );
  const insert = (s: StageId, sw: SwitchInfo) => {
    const cur = d.switches[s].trim();
    if (cur.split(/\s+/).includes(sw.name)) return;
    const val = sw.arg.kind === "flag" ? "" : sw.arg.kind === "choice" ? ` ${sw.arg.choices?.[0] ?? ""}` : sw.arg.kind === "rgb" ? ` ${sw.arg.min ?? 0} ${sw.arg.min ?? 0} ${sw.arg.min ?? 0}` : ` ${sw.arg.min ?? 0}`;
    setD({ ...d, switches: { ...d.switches, [s]: `${cur}${cur ? " " : ""}${sw.name}${val}` } });
  };
  return (
    <EditorDialog
      title={T("title")}
      subtitle={T("subtitle", { compiler: list?.compiler ?? "SDHLT" })}
      size="lg"
      onClose={onClose}
      error={error}
      primary={{ label: editing ? T("saveChanges") : T("saveNew"), onClick: () => void save(), busy: busy === "save", busyLabel: T("saving"), disabled: bad || !d.name.trim() }}
      secondary={
        <>
          {editing && <BusyButton className="btn small danger" busy={busy === "delete"} label={T("delete")} busyLabel={T("deleting")} onClick={() => void remove()} />}
          <button type="button" className="btn small" onClick={() => startFrom(null)}>
            {T("newProfile")}
          </button>
        </>
      }
      footerNote={bad ? T("fixRed") : T("footer")}
    >
      <DialogSection title={T("startFrom")}>
        <div className="editor-row wrap compile-profile-list">
          {(list?.profiles ?? []).map((p) => (
            <button key={p.name} type="button" className="btn small" aria-pressed={!p.builtin && editing === p.name} title={p.note || p.lines.map((l) => l.line).join("\n")} onClick={() => startFrom(p)}>
              {p.builtin ? T("builtinName", { name: p.name }) : p.name}
            </button>
          ))}
        </div>
      </DialogSection>
      <DialogSection title={T("profile")} cols={2}>
        <Field label={T("name")} hint={T("nameHint")}>{(id) => <input id={id} value={d.name} maxLength={40} onChange={(e) => setD({ ...d, name: e.target.value })} placeholder={T("namePlaceholder")} />}</Field>
        <Field label={T("note")}>{(id) => <input id={id} value={d.note} maxLength={300} onChange={(e) => setD({ ...d, note: e.target.value })} placeholder={T("notePlaceholder")} />}</Field>
        <div className="compile-profile-stages">
          <label className="editor-check">
            <input type="checkbox" checked={d.vis} onChange={(e) => setD({ ...d, vis: e.target.checked })} /> {T("runVis")}
          </label>
          <label className="editor-check">
            <input type="checkbox" checked={d.rad} onChange={(e) => setD({ ...d, rad: e.target.checked })} /> {T("runRad")}
          </label>
        </div>
      </DialogSection>
      <DialogSection title={T("switches")} cols={2}>
        {STAGES.map((s) => (
          <Field key={s} label={T(`stage.${s}`)} hint={T(`stageHint.${s}`)} error={(errors[s] ?? []).join(" ") || null}>
            {(id) => (
              <input
                id={id}
                className="mono"
                value={d.switches[s]}
                spellCheck={false}
                disabled={(s === "vis" && !d.vis) || (s === "rad" && !d.rad)}
                placeholder={T(`example.${s}`)}
                onFocus={() => setHelp(s)}
                onChange={(e) => setD({ ...d, switches: { ...d.switches, [s]: e.target.value } })}
              />
            )}
          </Field>
        ))}
      </DialogSection>
      <DialogSection title={T("commandLines")}>
        <pre className="compile-profile-lines">{preview.map((p) => p.line).join("\n")}</pre>
      </DialogSection>
      <DialogSection
        title={T("switchList", { stage: T(`stage.${help}`) })}
        aside={
          <div className="seg" role="group" aria-label={T("whichStage")}>
            {STAGES.map((s) => (
              <button key={s} type="button" aria-pressed={help === s} onClick={() => setHelp(s)}>
                {s.toUpperCase()}
              </button>
            ))}
          </div>
        }
      >
        <ul className="compile-switch-list">
          {(list?.switches?.[help] ?? []).map((sw) => (
            <li key={sw.name}>
              <button type="button" className="btn small mono" title={T("addIt")} onClick={() => insert(help, sw)}>
                {sw.name}
              </button>
              <span className="mono muted">{takes(sw)}</span>
              <span>{serverText(sw, "help")}</span>
            </li>
          ))}
        </ul>
        <p className="small-note muted">{T("notAllowedNote", { list: (list?.notAllowed ?? []).map((n) => n.name).join(", ") })}</p>
      </DialogSection>
    </EditorDialog>
  );
}
