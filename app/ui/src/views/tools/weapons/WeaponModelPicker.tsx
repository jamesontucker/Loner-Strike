// Weapon Studio's model picker (2.0.1, a player's report): every model in the game's folders, weapon
// models (v_, p_, w_) included, the slot's own first; the ones the player added are marked Yours and
// can be removed here (asking first, naming the weapons that use one). Import… and a dropped file
// work as in every picker (common/AssetImport.tsx); a name the player used before can be replaced,
// so a fixed-up model keeps every weapon that names it.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useMemo, useState } from "react";
import { Popover } from "../common/Popover";
import { matches, searchWords } from "../common/search";
import { CreditLine, EmptyImport, ImportBar, ImportZone, ProjectFilesGroup, useAssetImport, useFocusRefresh, type AssetCredit } from "../common/AssetImport";
import { KIND_WORDS } from "../creatures/words";
import { removeModel, weaponModels, type WeaponModel } from "./weaponsApi";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");
const tc = (k: string, v?: Vars) => tr(k, v, "creatures");

/** How many rows the list draws (search finds the rest). */
const SHOWN = 150;
export const MODELS_KEY = ["tools", "weapons", "models"];

/** `slot`: v, p or w (the slot's models first); none for a projectile's model. */
export function WeaponModelPicker({ value, onChange, slot, emptyLabel, clearLabel }: { value: string; onChange: (v: string) => void; slot?: "v" | "p" | "w"; emptyLabel: string; clearLabel: string }) {
  const qc = useQueryClient();
  const toast = useToast();
  const ask = useConfirm();
  const models = useQuery({ queryKey: MODELS_KEY, queryFn: ({ signal }) => weaponModels(signal).then((r) => r.models ?? []), staleTime: 60_000 });
  const [q, setQ] = useState("");
  const [open, setOpen] = useState(false);
  const [removing, setRemoving] = useState<string | null>(null);
  const [credit, setCredit] = useState<AssetCredit | undefined>(undefined);
  const { shown, total } = useMemo(() => {
    const w = searchWords(q);
    const hits = (models.data ?? []).filter((m) => matches(w, m.path, m.yours ? tr("toolsCommon:yours") : ""));
    // (the slot's own models first, then the rest, each in the list's order)
    const sorted = slot ? [...hits.filter((m) => m.slot === slot), ...hits.filter((m) => m.slot !== slot)] : hits;
    return { shown: sorted.slice(0, SHOWN), total: sorted.length };
  }, [models.data, q, slot]);
  const rescan = useCallback(() => void models.refetch(), [models]);
  useFocusRefresh(rescan);
  const imp = useAssetImport(
    "model",
    (path, cr) => {
      onChange(path);
      setCredit(cr ?? undefined);
      setOpen(false);
      setQ("");
    },
    rescan,
  );
  const pick = (m: WeaponModel) => {
    onChange(m.path);
    setOpen(false);
    setQ("");
  };
  const remove = async (m: WeaponModel) => {
    const file = m.path.replace(/^models\//, "");
    // (every file that goes is named: a model's own textures and sequence files go with it)
    const files = (m.files?.length ? m.files : [m.path]).map((f) => f.replace(/^models\//, "")).join(", ");
    const users = m.usedBy.map((w) => w.display || w.name);
    const text = users.length ? tx("modelPick.removeAskUsed", { file: files, users: users.join(", "), count: users.length }) : tx("modelPick.removeAsk", { file: files });
    if (!(await ask(text, { ok: tr("toolsCommon:remove"), danger: true }))) return;
    setRemoving(m.path);
    try {
      const r = await removeModel(m.path);
      if (r.error || !r.ok) return void toast(serverText(r) || tx("modelPick.removeFailed"), true);
      toast(serverText(r, "message") || tx("modelPick.removed", { file }));
      // (the list, every file check and the weapons' notes, read again)
      void qc.invalidateQueries({ queryKey: ["tools", "weapons"] });
    } finally {
      setRemoving(null);
    }
  };
  return (
    <div className="cs-model" {...imp.dropProps}>
      <div className="cs-pop-anchor">
        <button type="button" className="btn cs-model-btn" aria-expanded={open} onClick={() => setOpen(!open)} title={tc("pickAnotherModel")}>
          <code>{value.replace(/^models\//, "") || emptyLabel}</code>
          <span aria-hidden="true">▾</span>
        </button>
        <Popover open={open} onClose={() => setOpen(false)} label={tc("pickModel")}>
          <ImportZone imp={imp}>
            <input className="search" type="search" autoFocus placeholder={tx("modelPick.search")} value={q} aria-label={tc("searchModels")} onChange={(e) => setQ(e.target.value)} />
            <ImportBar kind="model" imp={imp} onRefresh={rescan} refreshing={models.isFetching} />
            {models.isPending && (
              <p className="muted">
                <span className="spinner" aria-hidden="true" /> {tc("findingModels")}
              </p>
            )}
            <ul className="cs-pop-list ws-model-list">
              {shown.map((m) => {
                const users = m.usedBy.map((w) => w.display || w.name);
                return (
                  <li key={m.path} className="ws-model-row">
                    <button type="button" className={`cs-pick${m.path.toLowerCase() === value.toLowerCase() ? " on" : ""}`} onClick={() => pick(m)} title={[serverText(m, "note"), users.length ? tx("modelPick.usedBy", { users: users.join(", ") }) : ""].filter(Boolean).join("\n")}>
                      <span>{m.path.replace(/^models\//, "")}</span>
                      <span className="ws-model-tags">
                        {m.yours && <span className="ws-badge custom">{tr("toolsCommon:yours")}</span>}
                        <span className={`cs-kind ${m.kind}`}>{KIND_WORDS()[m.kind]}</span>
                      </span>
                    </button>
                    {m.yours && <BusyButton className="btn small ws-model-remove" busy={removing === m.path} disabled={!!removing} label={tr("toolsCommon:remove")} busyLabel={tx("modelPick.removing")} title={tx("modelPick.removeTitle", { file: m.path.replace(/^models\//, "") })} onClick={() => void remove(m)} />}
                  </li>
                );
              })}
            </ul>
            {total > shown.length && <p className="muted ws-model-more">{tx("modelPick.more", { shown: shown.length, total })}</p>}
            {models.data && shown.length === 0 && <EmptyImport kind="model" imp={imp} />}
            <ProjectFilesGroup kind="model" q={q} imp={imp} />
          </ImportZone>
        </Popover>
      </div>
      <CreditLine credit={credit} />
      {value && (
        <button type="button" className="link inline" onClick={() => onChange("")}>
          {clearLabel}
        </button>
      )}
    </div>
  );
}
