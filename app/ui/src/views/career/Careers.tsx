// Careers, the start page (mockup v5 01-careers, 02-careers-first-time): Continue the last
// career, your other careers, New career, import a career file, the Hall of Fame and graveyard.
import { useT } from "../../i18n";
import { BusyButton, SectionHead } from "../../ui";
import { FilePick, HallOfFame } from "./parts";
import type { Summary, View } from "./types";

export default function Careers({ list, current, open, create, importCareer, importing }: { list: Summary[]; current: string; view: View | null; open: (id: string) => void; create: () => void; importCareer: (text: string) => void; importing: boolean; reload: () => void; onDeleted: (id: string) => void; setView: (v: View) => void }) {
  const { t } = useT("career");
  return (
    <div className="stack career career-start">
      <SectionHead title={t("title")} note={t("subtitle")}>
        <FilePick label={t("first.import")} accept=".lscareer,.json" disabled={importing} onText={importCareer} />
        <BusyButton className="btn primary" busy={importing} label={t("header.newCareer")} busyLabel={t("first.starting")} onClick={create} />
      </SectionHead>
      {list.map((s) => (
        <article key={s.id} className={`panel career-card${s.id === current ? " current" : ""}`}>
          <h2>{s.clan}</h2>
          <p>{t("header.when", { season: t(`seasons.${s.season || "spring"}`), year: s.year, week: s.week })}</p>
          <button type="button" className={s.id === current ? "btn primary" : "btn"} onClick={() => open(s.id)}>{s.id === current ? t("careers.continue") : t("careers.open")}</button>
        </article>
      ))}
      <HallOfFame />
    </div>
  );
}
