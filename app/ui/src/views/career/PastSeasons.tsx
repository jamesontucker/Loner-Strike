// League › Past seasons (UX-d P6): one front door for everything before this season. Your seasons
// (how each ended, its big nights kept for Replay, its Locker room), the league's champions before
// you and the World Cyber Gathering, then where the rest of the past lives: Scoreboards, Trophies, Rivals,
// your stats file and the Hall of Fame (the Careers page).
import { useT } from "../../i18n";
import { SectionHead } from "../../ui";
import type { TabProps } from "./tabProps";
import { PastReplays } from "./LeagueTab";
import { PastChampions } from "./pastKit";
import { WorldHistory } from "./league/Regions";
import { seasonName } from "./earlier";
import { openMore } from "./more/pages";
import { careersFromInside } from "./careerMenu";
import "./week.css";

/** The Locker room opens read back to this season (LockerTab reads it once) */
export const LOCKER_SEASON = "ls.career.locker.season";
/** The Careers page opens at its Hall of Fame (Careers.tsx reads it once) */
export const TO_HALL = "ls.career.toHall";
/** a season in order: the year's four, spring first */
const when = (season: string, year: number) => year * 4 + Math.max(0, ["spring", "summer", "fall", "winter"].indexOf(season.toLowerCase()));
const once = (k: string, v: string) => {
  try {
    sessionStorage.setItem(k, v);
  } catch {
    /* private window: the page opens at its top */
  }
};

export default function PastSeasons({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const history = [...(view.ladder?.history ?? [])].reverse();
  const archive = view.archive ?? [];
  // (a season's Locker room: its own archive entry, or the "and before" one it was folded into)
  const lockerOf = (season: string, year: number) => archive.find((a) => a.season === season && a.year === year) ?? archive.find((a) => a.earlier && when(a.season, a.year) >= when(season, year));
  const links: { id: string; go: () => void }[] = [
    { id: "scoreboards", go: () => openMore(openTab as never, "m-scrapbook") },
    { id: "trophies", go: () => openMore(openTab as never, "m-cabinet") },
    { id: "rivals", go: () => openMore(openTab as never, "m-rivals") },
    { id: "stats", go: () => (openTab("league"), requestAnimationFrame(() => setTimeout(() => document.querySelector("[data-stats-export]")?.scrollIntoView({ block: "center" }), 300))) },
    { id: "hall", go: () => (once(TO_HALL, "1"), careersFromInside()) },
  ];
  return (
    <div className="wk-page career-pastpage" data-past-seasons>
      <section className="wk-hdr">
        <div>
          <h2>{t("pastSeasons.title")}</h2>
          <p className="wk-dim">{t("pastSeasons.sub")}</p>
        </div>
      </section>
      <section>
        <SectionHead title={t("pastSeasons.yours")} />
        {history.length ? (
          <ul className="panel career-history" data-your-seasons>
            {history.map((h, i) => {
              const locker = lockerOf(h.season, h.year);
              return (
                <li key={i}>
                  {t("ladder.line", { season: t(`seasons.${h.season}`), year: h.year, league: h.league, place: h.place, won: h.won, lost: h.lost, ended: t(`ladder.ended.${h.ended || "missed"}`) })}
                  <PastReplays c={c} season={h.season} year={h.year} />
                  {locker && (
                    <button type="button" className="link inline" data-season-locker={locker.key} onClick={() => (once(LOCKER_SEASON, locker.key), openTab("locker"))}>
                      {t("pastSeasons.locker", { season: seasonName(t, locker) })}
                    </button>
                  )}
                </li>
              );
            })}
          </ul>
        ) : (
          <p className="panel wk-dim" data-no-seasons>{t("pastSeasons.none")}</p>
        )}
      </section>
      <PastChampions view={view} />
      <WorldHistory view={view} />
      <section>
        <SectionHead title={t("pastSeasons.more")} />
        <ul className="career-pastlinks" data-past-links>
          {links.map((l) => (
            <li key={l.id}>
              <button type="button" className="panel career-pastlink" onClick={l.go} data-past-link={l.id}>
                <b>{t(`pastSeasons.links.${l.id}.name`)}</b>
                <small className="wk-dim">{t(`pastSeasons.links.${l.id}.what`)}</small>
              </button>
            </li>
          ))}
        </ul>
      </section>
    </div>
  );
}
