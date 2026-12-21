// The league's history (past.rs): its champions season by season, from spring 2003 (the seasons
// before your career's start year too) and on through yours. On the League page, and as a
// clan's titles on its site.
import { useT, type T } from "../../i18n";
import { SectionHead } from "../../ui";
import { Blk } from "./more/siteKit";
import type { PastView, View } from "./types";

type Season = PastView["seasons"][number];

/** "Fall 2005: Rampage Gaming beat No-Scope Nation 16-12 in the final" */
function line(t: T, s: Season) {
  const vars = { season: t(`seasons.${s.season}`), year: s.year, w: s.championName, l: s.runnerUpName, ws: s.final?.[0], ls: s.final?.[1], league: s.league ?? "" };
  return t(s.league && s.division !== "open" ? "league2.past.lineLeague" : "league2.past.line", vars);
}

const SHOWN = 6;

/** The League page's history: the newest champions, the rest folded away */
export function PastChampions({ view }: { view: View }) {
  const { t } = useT("career");
  const past = view.past;
  if (!past?.seasons?.length) return null;
  const top = past.seasons.slice(0, SHOWN);
  const rest = past.seasons.slice(SHOWN);
  return (
    <section className="career-past" data-past={past.seasons.length}>
      <SectionHead title={t("league2.past.title")} />
      <div className="panel">
        <p className="muted">
          {t("league2.past.founded", { year: past.founded, league: past.league || view.career.league?.name || "" })}
          {past.rivalry && <> {t("league2.past.rivalry", { a: past.rivalry.aName, b: past.rivalry.bName, finals: past.rivalry.finals })}</>}
        </p>
        <ul className="career-history">
          {top.map((s, i) => (
            <li key={i} className={s.champion === view.career.clan.id ? "you" : undefined}>
              {line(t, s)}
              {s.before && <span className="muted"> · {t("league2.past.before")}</span>}
            </li>
          ))}
        </ul>
        {rest.length > 0 && (
          <details>
            <summary>{t("league2.past.older", { count: rest.length })}</summary>
            <ul className="career-history">
              {rest.map((s, i) => (
                <li key={i}>
                  {line(t, s)}
                  {s.before && <span className="muted"> · {t("league2.past.before")}</span>}
                </li>
              ))}
            </ul>
          </details>
        )}
      </div>
    </section>
  );
}

/** A clan's league titles, for its site (none: nothing shown) */
export function TitlesBlock({ view, clan }: { view: View; clan: string }) {
  const { t } = useT("career");
  const won = (view.past?.seasons ?? []).filter((s) => s.champion === clan);
  if (!won.length) return null;
  return (
    <Blk id="titles" title={t("moreSite.titles.title")}>
      <ul className="ms-titles">
        {won.map((s, i) => (
          <li key={i}>{t("moreSite.titles.line", { season: t(`seasons.${s.season}`), year: s.year, l: s.runnerUpName, ws: s.final?.[0], ls: s.final?.[1] })}</li>
        ))}
      </ul>
    </Blk>
  );
}
