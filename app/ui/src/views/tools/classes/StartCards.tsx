// Ready-made classes to start from: what each is like and the powers it has.

import { PowerIcon } from "./powers";
import type { ClassRow } from "./classesApi";
import { hasText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export function StartCards({ templates, onPick }: { templates: ClassRow[]; onPick: (from: ClassRow | null) => void }) {
  return (
    <div className="cl-starts">
      {templates.map((t) => (
        <button key={t.name} type="button" className="cl-start" data-starter={t.name} onClick={() => onPick(t)}>
          <span className="cl-start-icons">
            {t.abilities.filter((a) => a.behaviors.trim()).map((a, i) => (
              <PowerIcon key={i} of={a.behaviors.split(" ")[0]} />
            ))}
          </span>
          <strong>{t.display || t.name}</strong>
          <span>{hasText(`starter.${t.name}`, "classes") ? tx(`starter.${t.name}`) : t.desc}</span>
        </button>
      ))}
      <button type="button" className="cl-start" data-starter="_blank" onClick={() => onPick(null)}>
        <span className="cl-start-icons">
          <svg className="cl-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
            <path d="M12 4v16M4 12h16" />
          </svg>
        </span>
        <strong>{tx("blankClass")}</strong>
        <span>{tx("blankNote")}</span>
      </button>
    </div>
  );
}
