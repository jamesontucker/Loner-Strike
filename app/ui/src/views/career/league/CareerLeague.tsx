// A Custom world career's league (career/custom.rs) on the League tab: what it is, the file to share,
// and the editor between seasons (POST /api/career/:id/league-file; clans and players matched by
// key keep their history, your own clan stays as it is).
import { useEffect, useState } from "react";
import { getJson, postJson } from "../../../api";
import { useT } from "../../../i18n";
import { BusyButton, Skeleton, useToast } from "../../../ui";
import { saveFile } from "../parts";
import { failed, type Fail, type View } from "../types";
import LeagueEditor, { fileName } from "./LeagueEditor";
import type { LeagueChoices, LeagueFile } from "./types";

type FileView = { league: LeagueFile; custom: boolean; editable: boolean; why: string | null; myKey: string; choices: LeagueChoices };

const fetchFile = (id: string) => getJson<FileView | Fail>(`/api/career/${encodeURIComponent(id)}/league-file`).catch((): Fail => ({ ok: false, error: "" }));

/** The League tab's box: the league's name and tiers, Export, and Change between seasons */
export function OwnLeague({ view, open }: { view: View; open: () => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const [saving, setSaving] = useState(false);
  const c = view.career;
  const L = c.customLeague;
  const exportIt = async () => {
    setSaving(true);
    const r = await fetchFile(c.id);
    setSaving(false);
    if (failed(r)) return toast(r.error || t("errors.unreachable"), true);
    saveFile(fileName(r.league), r.league);
  };
  return (
    <section className="lg-box lgo" data-own-league>
      <header className="lg-boxhead">
        <b>{L ? L.name : t("leagueEditor.premade")}</b>
        <span className="muted">{L ? t("leagueEditor.tierLine", { tiers: L.tiers.map((x) => x.name).join(" · ") }) : t("leagueEditor.premadeCustom")}</span>
      </header>
      <p className="muted">{view.leagueEdit ? t("leagueEditor.canChange") : t("leagueEditor.between")}</p>
      <div className="rooms-row">
        <button type="button" className="btn" disabled={!view.leagueEdit} onClick={open} data-league-change>{L ? t("leagueEditor.change") : t("leagueEditor.makeOwn")}</button>
        <BusyButton className="btn" busy={saving} busyLabel={t("leagueEditor.working")} label={t("leagueEditor.exportLeague")} onClick={() => void exportIt()} />
      </div>
    </section>
  );
}

/** The editor page for a career's league */
export function CareerLeagueEditor({ view, setView, close }: { view: View; setView: (v: View) => void; close: () => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const c = view.career;
  const [file, setFile] = useState<FileView | null>(null);
  const [draft, setDraft] = useState<LeagueFile | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  useEffect(() => {
    void fetchFile(c.id).then((r) => {
      if (failed(r)) return setError(r.error || t("errors.unreachable"));
      setFile(r);
      setDraft(r.league);
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.id]);
  const save = async () => {
    if (!draft) return;
    setBusy(true);
    setError("");
    const r = await postJson<(View & { notes?: string[] }) | Fail>(`/api/career/${encodeURIComponent(c.id)}/league-file`, { league: draft }).catch((): Fail => ({ ok: false, error: t("errors.unreachable") }));
    setBusy(false);
    if (failed(r)) {
      setError(r.error);
      return toast(r.error, true);
    }
    setView(r);
    toast([t("leagueEditor.saved"), ...(r.notes ?? [])].join(" "));
    close();
  };
  return (
    <div className="rooms-new lge-page" data-league-page>
      <header className="rooms-hdr">
        <div>
          <button type="button" className="rooms-back" onClick={close}>‹ {t("leagueEditor.backLeague")}</button>
          <h1>{t("leagueEditor.titleCareer")}</h1>
          <p className="rooms-dim">{t("leagueEditor.subCareer")}</p>
        </div>
        <div className="rooms-row">
          <button type="button" className="btn" onClick={close}>{t("leagueEditor.cancel")}</button>
          <BusyButton className="btn primary rooms-go" busy={busy} busyLabel={t("leagueEditor.saving")} label={t("leagueEditor.save")} disabled={!draft || !file?.editable} onClick={() => void save()} />
        </div>
      </header>
      {error && <p className="career-warn rooms-small" role="alert" data-league-error>{error}</p>}
      {file && !file.editable && file.why && <p className="career-warn rooms-small">{file.why}</p>}
      {file && draft ? <LeagueEditor value={draft} onChange={setDraft} choices={file.choices} lockedKey={file.myKey} showStart={false} /> : !error && <Skeleton rows={6} />}
    </div>
  );
}
