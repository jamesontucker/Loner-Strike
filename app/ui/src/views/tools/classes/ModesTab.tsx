// Which classes each mode offers, how players get one (a pick menu, by team, at random or set by
// the mode), when (each spawn or once a round) and when a new pick applies: <mode>.classes.ini
// beside the mode's other files. Classes are opt-in: a mode without a list offers none.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { BusyButton, Segmented, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { keepInGraph } from "../common/modeGraph";
import { modesStatus, saveModeClasses, type ModeClasses } from "./classesApi";
import { modeName } from "../../../gameText";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

type Draft = Pick<ModeClasses, "pick" | "when" | "change" | "classes">;
const draftOf = (m: ModeClasses): Draft => JSON.parse(JSON.stringify({ pick: m.pick, when: m.when, change: m.change, classes: m.classes }));

export function ModesTab() {
  const toast = useToast();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const q = useQuery({ queryKey: ["tools", "classes", "modes"], queryFn: ({ signal }) => modesStatus(signal) });
  const [mode, setMode] = useState("");
  const [d, setD] = useState<Draft | null>(null);
  const m = q.data?.modes.find((x) => x.id === mode) ?? q.data?.modes[0];
  useEffect(() => {
    if (m) setD(draftOf(m));
  }, [m?.id, q.data]); // eslint-disable-line react-hooks/exhaustive-deps

  if (q.isPending) return <Loading text={tx("modes.reading")} />;
  if (q.isError) return <p className="cs-error">{errorText(q.error, tx("couldntRead"))}</p>;
  const data = q.data;
  if (!m || !d) return <p className="muted">{tx("modes.none")}</p>;
  const dirty = JSON.stringify(d) !== JSON.stringify(draftOf(m));
  const lineOf = (name: string) => d.classes.find((x) => x.class === name);
  const setLine = (name: string, team: string | null) =>
    setD({ ...d, classes: team === null ? d.classes.filter((x) => x.class !== name) : lineOf(name) ? d.classes.map((x) => (x.class === name ? { ...x, team } : x)) : [...d.classes, { class: name, team }] });
  const save = (reset = false) =>
    run(reset ? tx("modes.resetting") : tx("busy.saving"), async () => {
      const r = await saveModeClasses({ mode: m.id, ...d }, reset);
      if (r.error) return toast(serverText(r), true);
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { classes: reset || !d.classes.length ? null : d });
      if (kept) toast(kept, true);
      else toast(r.message ? serverText(r, "message") : tx("saved"));
      if (r.status) qc.setQueryData(["tools", "classes", "modes"], r.status);
      else void qc.invalidateQueries({ queryKey: ["tools", "classes", "modes"] });
    });
  // what would be saved, said in one line
  const offered = data.classes.filter((c) => lineOf(c.name)).map((c) => c.display || c.name);
  const teamWord = d.pick === "team" || d.pick === "forced" ? "modes.whoGets" : "modes.whoMay";

  return (
    <div className="ws-modes">
      <aside className="panel cs-list" aria-label={tx("modes.list")}>
        <ul role="listbox" aria-label={tx("modes.list")}>
          {data.modes.map((x) => (
            <li key={x.id}>
              <button type="button" role="option" aria-selected={x.id === m.id} className={`cs-item${x.id === m.id ? " on" : ""}`} onClick={() => setMode(x.id)}>
                <span className="cs-item-name">
                  <strong>{modeName({ id: x.id, name: x.name })}</strong>
                  <span className="muted">{x.classes.length ? tx("modes.offers", { count: x.classes.length }) : tx("modes.offersNone")}</span>
                </span>
                {x.own && <span className="cs-tag own">{tx("modes.ownList")}</span>}
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="panel ws-modes-main" aria-label={modeName({ id: m.id, name: m.name })}>
        <h3>{modeName({ id: m.id, name: m.name })}</h3>
        <p className="cs-note">{tx("modes.intro")}</p>
        {data.classes.length === 0 ? (
          <p className="muted">{tx("modes.noClasses")}</p>
        ) : (
          <div className="ws-offers-wrap">
            <table className="ws-offers">
              <thead>
                <tr>
                  <th>{tx("modes.class")}</th>
                  <th>{tx("modes.offered")}</th>
                  <th>{tx(teamWord)}</th>
                </tr>
              </thead>
              <tbody>
                {data.classes.map((c) => {
                  const l = lineOf(c.name);
                  return (
                    <tr key={c.name}>
                      <td>
                        <strong>{c.display || c.name}</strong> <span className="muted mono">{c.name}</span>
                      </td>
                      <td>
                        <input type="checkbox" aria-label={tx("modes.offerFor", { name: c.display || c.name })} checked={!!l} onChange={(e) => setLine(c.name, e.target.checked ? (c.team || "any") : null)} />
                      </td>
                      <td>
                        <select value={l?.team ?? c.team ?? "any"} disabled={!l} aria-label={tx("modes.teamFor", { name: c.display || c.name })} onChange={(e) => setLine(c.name, e.target.value)}>
                          {["any", "t", "ct"].map((t) => (
                            <option key={t} value={t}>
                              {tx(`team.${t}`)}
                            </option>
                          ))}
                        </select>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
        {offered.length > 0 && (
        <div className="cs-fields">
          <div className="cs-field">
            <div className="cs-label">
              <span className="cs-label-name">{tx("modes.pick")}</span>
              <span className="cs-label-note">{tx(`modes.pickNote.${d.pick}`)}</span>
            </div>
            <div className="cs-ctl">
              <Segmented label={tx("modes.pick")} values={data.picks.join(" ")} labels={data.picks.map((x) => tx(`modes.pickWord.${x}`)).join("|")} current={d.pick} onPick={(v) => setD({ ...d, pick: v })} />
            </div>
          </div>
          <div className="cs-field">
            <div className="cs-label">
              <span className="cs-label-name">{tx("modes.when")}</span>
              <span className="cs-label-note">{tx(`modes.whenNote.${d.when}`)}</span>
            </div>
            <div className="cs-ctl">
              <Segmented label={tx("modes.when")} values={data.whens.join(" ")} labels={data.whens.map((x) => tx(`modes.whenWord.${x}`)).join("|")} current={d.when} onPick={(v) => setD({ ...d, when: v })} />
            </div>
          </div>
          <div className="cs-field">
            <div className="cs-label">
              <span className="cs-label-name">{tx("modes.change")}</span>
              <span className="cs-label-note">{tx(`modes.changeNote.${d.change}`)}</span>
            </div>
            <div className="cs-ctl">
              <Segmented label={tx("modes.change")} values={data.changes.join(" ")} labels={data.changes.map((x) => tx(`modes.changeWord.${x}`)).join("|")} current={d.change} onPick={(v) => setD({ ...d, change: v })} />
            </div>
          </div>
        </div>
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={working === tx("busy.saving")} disabled={!!working || !dirty} label={tx("save")} busyLabel={tx("busy.saving")} onClick={() => void save()} />
          {m.own && <BusyButton className="btn" busy={working === tx("modes.resetting")} disabled={!!working} label={tx("modes.reset")} busyLabel={tx("modes.resetting")} onClick={() => void save(true)} />}
          {dirty && (
            <button type="button" className="btn" onClick={() => setD(draftOf(m))}>
              {tx("undo")}
            </button>
          )}
        </div>
      </section>
    </div>
  );
}
