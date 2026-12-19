// New career, Custom world on: which league the career plays. The pre-made one (the Dial Tone
// League and its ladder), or a league of your own: started from the pre-made one or a small
// made-up league, imported from a .lsleague file, and changed in the editor (LeagueEditor.tsx, a
// page of its own). The server checks it (custom.rs) before it's used.
import { useState } from "react";
import { getJson } from "../../../api";
import { useT } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import { FilePick, saveFile } from "../parts";
import { failed, type Fail } from "../types";
import LeagueEditor, { checkLeague, fileName } from "./LeagueEditor";
import { DEFAULT_CHOICES, type LeagueChoices, type LeagueFile, type LeagueOption } from "./types";

export type LeagueState = { league: LeagueFile; options: LeagueOption[]; choices: LeagueChoices } | null;

type Template = { league: LeagueFile; choices: LeagueChoices; options: LeagueOption[] };

/** Loads a template league (custom.rs template_dialtone / template_small) */
export async function loadTemplate(kind: "dialtone" | "small"): Promise<Template | Fail> {
  return getJson<Template | Fail>(`/api/career/league-template?kind=${kind}`).catch((): Fail => ({ ok: false, error: "" }));
}

/** The pick in the Custom world box: pre-made or your own, and your own's summary and buttons */
/** `startTier`: the tier you start in when it isn't the file's start (a clan of the league taken over: its own; K-23) */
export function LeaguePick({ value, set, open, busy, startTier }: { value: LeagueState; set: (v: LeagueState) => void; open: () => void; busy?: boolean; startTier?: string }) {
  const { t } = useT("career");
  const toast = useToast();
  const [working, setWorking] = useState("");
  const use = async (what: string, get: () => Promise<Template | Fail>) => {
    setWorking(what);
    const r = await get();
    setWorking("");
    if (failed(r)) return toast(r.error || t("errors.unreachable"), true);
    set({ league: r.league, options: r.options, choices: r.choices ?? value?.choices ?? DEFAULT_CHOICES });
  };
  const own = !!value;
  const f = value?.league;
  return (
    <div className="lgp" data-league-pick>
      <h3>{t("leagueEditor.pickTitle")}</h3>
      <div className="rooms-seg" role="radiogroup" aria-label={t("leagueEditor.pickTitle")}>
        <button type="button" role="radio" aria-checked={!own} disabled={busy} onClick={() => set(null)}>
          {t("leagueEditor.premade")}
          <small>{t("leagueEditor.premadeSub")}</small>
        </button>
        <button type="button" role="radio" aria-checked={own} disabled={busy || !!working} onClick={() => !own && void use("own", () => loadTemplate("dialtone"))} data-league-own>
          {working === "own" ? t("leagueEditor.working") : t("leagueEditor.own")}
          <small>{t("leagueEditor.ownSub")}</small>
        </button>
      </div>
      {f && (
        <div className="lgp-sum">
          <p className="rooms-small">
            <b>{f.name}</b> · {t("leagueEditor.summary", { tiers: f.tiers.length, clans: f.clans.length, players: f.clans.reduce((n, c) => n + c.players.length, 0), maps: f.maps.length || t("leagueEditor.eraShort") })}
          </p>
          <p className="rooms-small rooms-dim">{t("leagueEditor.startsIn", { tier: startTier ?? f.tiers[f.start]?.name ?? "" })}</p>
          <div className="rooms-row">
            <button type="button" className="btn primary" onClick={open} disabled={busy} data-league-edit>{t("leagueEditor.edit")}</button>
            <BusyButton className="btn" busy={working === "small"} busyLabel={t("leagueEditor.working")} label={t("leagueEditor.small")} disabled={busy || !!working} onClick={() => void use("small", () => loadTemplate("small"))} />
            <FilePick label={t("leagueEditor.import")} accept=".lsleague,.json" disabled={busy || !!working} onText={(text) => void use("import", () => checkLeague(text).then((r) => (failed(r) ? r : { ...r, choices: value?.choices ?? DEFAULT_CHOICES })))} />
            <button type="button" className="btn" onClick={() => saveFile(fileName(f), f)}>{t("leagueEditor.export")}</button>
          </div>
        </div>
      )}
    </div>
  );
}

/** The editor as a page of the new-career form: a draft, used (checked) or dropped */
export function LeaguePage({ value, done, cancel }: { value: NonNullable<LeagueState>; done: (v: NonNullable<LeagueState>) => void; cancel: () => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const [draft, setDraft] = useState<LeagueFile>(value.league);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const useIt = async () => {
    setBusy(true);
    setError("");
    const r = await checkLeague(draft);
    setBusy(false);
    if (failed(r)) {
      setError(r.error || t("errors.unreachable"));
      return toast(r.error || t("errors.unreachable"), true);
    }
    done({ league: r.league, options: r.options, choices: value.choices });
  };
  return (
    <div className="career rooms-new lge-page" data-league-page>
      <header className="rooms-hdr">
        <div>
          <button type="button" className="rooms-back" onClick={cancel}>‹ {t("leagueEditor.back")}</button>
          <h1>{t("leagueEditor.title")}</h1>
          <p className="rooms-dim">{t("leagueEditor.sub")} <span className="mp-badge">{t("morePeople.nc.badge")}</span></p>
        </div>
        <div className="rooms-row">
          <button type="button" className="btn" onClick={cancel}>{t("leagueEditor.cancel")}</button>
          <BusyButton className="btn primary rooms-go" busy={busy} busyLabel={t("leagueEditor.checking")} label={t("leagueEditor.use")} onClick={() => void useIt()} />
        </div>
      </header>
      {error && <p className="career-warn rooms-small" role="alert" data-league-error>{error}</p>}
      <LeagueEditor value={draft} onChange={setDraft} choices={value.choices} />
    </div>
  );
}
