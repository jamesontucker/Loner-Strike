// A way to the "What bots remember" page from where memory comes up: Bot friends, Settings ›
// Privacy, Career's memories, Bots › AI & voice. (The page itself loads with the section.)
import { useT } from "../../i18n";
import { useNav } from "../../store";
import "./botmemory.css";

export function MemoryLink({ label, note = true }: { /** the link's own words (default: the page's name) */ label?: string; /** the line saying what's there */ note?: boolean }) {
  const { t } = useT("botmemory");
  return (
    <p className="bm-link-line">
      <button type="button" className="link" onClick={() => useNav.getState().go("memory")}>
        {label ?? t("link")}
      </button>
      {note && <span className="muted">{t("linkNote")}</span>}
    </p>
  );
}
