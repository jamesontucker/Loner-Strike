// Real life (mockup v6 15, inside Team): who's away, why and when (life.rs view), and the
// "lifeAway" Locker room question (take the time, or can he still make the matches).
import { useT } from "../../../i18n";
import type { TabProps } from "../tabProps";
import { Hdr, openQuestion, P, playerName, Question } from "./peopleKit";

type Away = { id: string; why: string; inWeeks: number; weeks: number; now: boolean; all: boolean };

export default function Life({ view, setView }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const m = view.more;
  if (!m) return <section className="mp mp-box mp-off" data-more="Life">{t(P("notHere"))}</section>;
  const away = m.life.away as Away[];
  const on = m.world.features.find((f) => f.id === "life")?.on ?? false;
  const q = openQuestion(c, "lifeAway");
  const when = (a: Away) => {
    const from = c.week + a.inWeeks;
    const to = from + a.weeks - 1;
    if (a.now) return to > c.week ? t(P("life.nowUntil"), { week: to }) : t(P("life.thisWeek"));
    return a.weeks > 1 ? t(P("life.weeks"), { from, to }) : t(P("life.week"), { week: from });
  };
  const qWhy = q ? String((q.e.args as Record<string, unknown>).why ?? "") : "";
  const qName = q ? playerName(c, q.e.who) : "";
  return (
    <div className="mp mp-life" data-more="Life">
      <Hdr title={t(P("life.title"))} sub={t(P("life.sub"))} />
      <div className="mp-g2">
        <section className="mp-box">
          <h2>{t(P("life.coming"))}</h2>
          {away.length ? (
            <table className="mp-tbl" data-away>
              <thead><tr><th>{t(P("life.cols.who"))}</th><th>{t(P("life.cols.what"))}</th><th>{t(P("life.cols.when"))}</th><th>{t(P("life.cols.misses"))}</th></tr></thead>
              <tbody>
                {away.map((a) => (
                  <tr key={a.id} data-away-player={a.id}>
                    <td>{playerName(c, a.id)}</td>
                    <td>{t(P(`life.whys.${a.why}`))}</td>
                    <td>{when(a)}</td>
                    <td className={a.all ? "mp-bad" : ""}>{t(P(a.all ? "life.missAll" : "life.missScrims"))}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          ) : (
            // (careerux: nobody away, no line; the note below says how it works)
            !on && <p className="mp-dim" data-away-none>{t(P("life.off"))}</p>
          )}
          <p className="mp-note mp-mt8">{t(P("life.note"))}</p>
        </section>
        {q ? (
          <Question
            view={view}
            setView={setView}
            id="lifeAway"
            lead={qWhy ? [t(`more.irc.life.${qWhy}`)] : []}
            hints={[t(P("life.hints.0"), { name: qName }), t(P("life.hints.1"))]}
          />
        ) : (
          <section className="mp-box" style={{ alignSelf: "start" }}>
            <h2>{t(P("life.how"))}</h2>
            <ul className="mp-lst">
              <li>{t(P("life.how1"))}</li>
              <li>{t(P("life.how2"))}</li>
              <li>{t(P("life.how3"))}</li>
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
