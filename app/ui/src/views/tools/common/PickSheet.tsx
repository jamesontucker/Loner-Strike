// Several picked from a list in one go: the modes something is on in (both studios), the weapons a mode
// has. Searchable when it's long; what's picked can be fine-tuned in its row. Nothing changes until Save.

import { useMemo, useState, type ReactNode } from "react";
import { BusyButton, Sheet } from "../../../ui";
import { matches, searchWords } from "./search";
import "./picksheet.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type Pickable = { id: string; name: string; /** beside the name */ note?: string; /** a heading to be under (the first ones come first) */ group?: string };

export function PickSheet({ className = "", title, intro, items, start, row, busyLabel, saveLabel, empty, onSave, onClose }: {
  className?: string;
  title: string;
  intro?: ReactNode;
  items: Pickable[];
  /** picked to begin with */
  start: string[];
  /** a picked row's own settings */
  row?: (id: string) => ReactNode;
  saveLabel?: string;
  busyLabel: string;
  /** said when there's nothing to pick from */
  empty: string;
  /** true: saved, it closes */
  onSave: (picked: string[]) => Promise<boolean>;
  onClose: () => void;
}) {
  const [picked, setPicked] = useState(start);
  const [q, setQ] = useState("");
  const [busy, setBusy] = useState(false);
  const shown = useMemo(() => {
    const w = searchWords(q);
    return items.filter((x) => matches(w, x.name, x.id));
  }, [items, q]);
  const groups = [...new Set(items.map((x) => x.group ?? ""))];
  const save = async () => {
    setBusy(true);
    try {
      if (await onSave(picked)) onClose();
    } finally {
      setBusy(false);
    }
  };
  return (
    <Sheet label={title} className={`sheet ps-sheet ${className}`} onClose={busy ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{title}</h2>
        {intro && <p className="muted">{intro}</p>}
        {items.length > 8 && <input className="search" type="search" autoFocus placeholder={tx("kit.find")} aria-label={tx("kit.find")} value={q} onChange={(e) => setQ(e.target.value)} />}
        <div className="ps-list">
          {items.length === 0 && <p className="muted">{empty}</p>}
          {items.length > 0 && shown.length === 0 && <p className="muted">{tx("kit.noneFound")}</p>}
          {groups.map((g) => {
            const list = shown.filter((x) => (x.group ?? "") === g);
            if (!list.length) return null;
            return (
              <section key={g} aria-label={g || title}>
                {g && groups.length > 1 && <h4>{g}</h4>}
                {list.map((x) => {
                  const on = picked.includes(x.id);
                  return (
                    <div key={x.id} className="ps-row">
                      <label>
                        <input type="checkbox" checked={on} disabled={busy} onChange={() => setPicked(on ? picked.filter((p) => p !== x.id) : [...picked, x.id])} />
                        <span>{x.name}</span>
                        {x.note && <small>{x.note}</small>}
                      </label>
                      {on && row?.(x.id)}
                    </div>
                  );
                })}
              </section>
            );
          })}
        </div>
        <div className="row">
          <BusyButton className="btn primary" busy={busy} disabled={busy} label={saveLabel ?? tx("save")} busyLabel={busyLabel} onClick={() => void save()} />
          <button type="button" className="btn" disabled={busy} onClick={onClose}>
            {tx("kit.cancel")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}
