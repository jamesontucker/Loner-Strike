// Game feel in matches (mockup v7 13-settings): every extra of a Career night follows the Living
// world preset (Focused / Standard / Full) and has its own switch; a switch that differs shows
// "Custom". Quake sounds have two switches (pub nights, league matches) and use the announcer
// chosen in Sounds > Quake sounds. Nothing changes mid-match: a night reads them when it starts.
import { postJson, useActions } from "../../../api";
import { hasText, useT } from "../../../i18n";
import { Menu } from "../../../menu";
import { Switch, useToast } from "../../../ui";
import type { TabProps } from "../tabProps";
import { failed, type Fail, type View } from "../types";
import { PRESETS, type FeelRow, type Level } from "./types";
import "./feel.css";

const K = (s: string) => `gameFeel.settings.${s}`;

export default function GameFeel({ view, setView }: Pick<TabProps, "view" | "setView">) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const f = view.feel;
  if (!f) return null;
  const c = view.career;
  const saving = t(K("saving"));
  const save = (key: string, body: Record<string, unknown>) =>
    run(`feel:${key}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/feel`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
    }, saving);
  const anyBusy = f.rows.some((r) => busy(`feel:${r.id}`)) || busy("feel:mute") || busy("feel:quakeLeague");
  const cur = PRESETS.indexOf(f.preset);
  const label = (v: Level) => t(K(`levels.${v === "full" ? "on" : v}`));
  const choices = (r: FeelRow): Level[] => (r.light ? ["off", "light", "on"] : ["off", "on"]);
  const quake = f.quake;
  const announcerName = (id: string) => (hasText(`career:gameFeel.announcers.${id}`) ? t(`gameFeel.announcers.${id}`) : id);
  return (
    <section className="mp-box feel-set" aria-busy={anyBusy || undefined} data-feel-settings>
      <div className="feel-head">
        <h5>{t(K("title"))}</h5>
        {f.custom && <span className="feel-custom" data-feel-custom>{t(K("custom"))}</span>}
        {anyBusy && <span className="feel-busy" role="status"><span className="spinner" aria-hidden="true" /> {saving}</span>}
      </div>
      <table className="feel-table">
        <thead>
          <tr>
            <th>{t(K("feature"))}</th>
            {PRESETS.map((p, i) => <th key={p} className={`c${i === cur ? " cur" : ""}`}>{t(`morePeople.world.presets.${p}.name`)}</th>)}
            <th className="c">{t(K("yours"))}</th>
          </tr>
        </thead>
        <tbody>
          {f.rows.map((r) => {
            const note = hasText(`career:${K(`rows.${r.id}.note`)}`) ? t(K(`rows.${r.id}.note`)) : "";
            const value = r.value;
            return (
              <tr key={r.id} data-feel-row={r.id} className={r.own ? "own" : ""}>
                <td>
                  {t(K(`rows.${r.id}.name`))}
                  {note && <small>{note}</small>}
                  {r.id === "quake" && (
                    <div className="feel-quake">
                      <label data-feel-quake-league>
                        <Switch on={f.quakeLeague} label={t(K("quakeLeague"))} disabled={busy("feel:quakeLeague") || (!!quake && !quake.installed)} onChange={(on) => save("quakeLeague", { quakeLeague: on })} />
                        <span>{t(K("quakeLeague"))}<small>{t(K("quakeLeagueNote"))}</small></span>
                      </label>
                      <small className="feel-ann" data-feel-announcer>
                        {quake && !quake.installed ? t(K("quakeMissing")) : t(K("announcer"), { name: announcerName(quake?.announcer ?? "classic") })}
                      </small>
                    </div>
                  )}
                </td>
                {r.presets.map((v, i) => <td key={i} className={`c lv-${v}${i === cur ? " cur" : ""}`}>{label(v)}</td>)}
                <td className="c">
                  {r.locked ? (
                    <span className="feel-pill on locked" title={t(K("always"))}>{label("on")}</span>
                  ) : (
                    <Menu
                      className={`feel-pill ${value === "full" ? "on" : value}`}
                      caret={false}
                      ariaLabel={t(K("pick"), { name: t(K(`rows.${r.id}.name`)) })}
                      label={busy(`feel:${r.id}`) ? <><span className="spinner" aria-hidden="true" /> {saving}</> : label(value)}
                      items={choices(r).map((v) => ({ label: label(v) + (v === r.presets[cur] ? ` ${t(K("presetMark"))}` : ""), pressed: (value === "full" ? "on" : value) === v, busy: busy(`feel:${r.id}`), busyLabel: saving, on: () => save(r.id, { set: { [r.id]: v === r.presets[cur] ? null : v } }) }))}
                    />
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <p className="feel-foot mp-dim mp-sm">
        {t(K("foot"))}{" "}
        <label className="feel-mute" data-feel-mute>
          {t(K("mute"))}
          <Switch on={f.mute} label={t(K("mute"))} disabled={busy("feel:mute")} onChange={(on) => save("mute", { mute: on })} />
        </label>
      </p>
      <p className="mp-note">{t(K("lightMeans"))} {t(K("when"))}</p>
    </section>
  );
}
