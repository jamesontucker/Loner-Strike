// Which classes each mode offers, how players get one (a pick menu, by team, at random or set by
// the mode), when (each spawn or once a round) and when a new pick applies: <mode>.classes.ini
// beside the mode's other files. Classes are opt-in: a mode without a list offers none.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useDirty, useSaveOnQuit } from "../../../store";
import { BusyButton, Segmented, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, mayLeave, useDraft } from "../common/drafts";
import { keepInGraph } from "../common/modeGraph";
import { modesStatus, saveModeClasses, type ModeClasses } from "./classesApi";
import { modeName } from "../../../gameText";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

type Draft = Pick<ModeClasses, "pick" | "when" | "change" | "classes">;
const draftOf = (m: ModeClasses): Draft => JSON.parse(JSON.stringify({ pick: m.pick, when: m.when, change: m.change, classes: m.classes }));

export function ModesTab({ game }: { game: string }) {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const q = useQuery({ queryKey: ["tools", "classes", "modes"], queryFn: ({ signal }) => modesStatus(signal) });
  const [mode, setMode] = useState("");
  const [d, setD] = useState<Draft | null>(null);
  // (the mode the list being edited is of: while another comes up, the old one's list isn't its edit)
  const [at, setAt] = useState("");
  const recovered = useRef<{ mode: string; list: Draft } | null>(null);
  const m = q.data?.modes.find((x) => x.id === mode) ?? q.data?.modes[0];
  useEffect(() => {
    if (!m) return;
    // (a recovered list, once its mode is on show)
    const back = recovered.current?.mode === m.id ? recovered.current.list : null;
    recovered.current = null;
    setAt(m.id);
    setD(back ?? draftOf(m));
  }, [m?.id, q.data]); // eslint-disable-line react-hooks/exhaustive-deps
  // unsaved edits: asked about on the way out (QuitGuard), with a recovery copy (common/drafts.tsx)
  const dirty = !!m && at === m.id && !!d && JSON.stringify(d) !== JSON.stringify(draftOf(m));
  const saveNow = useRef<() => Promise<boolean>>(async () => true);
  useDirty("class-modes", dirty);
  useSaveOnQuit("class-modes", () => saveNow.current(), () => void discardDraft("class-modes"));
  useDraft("class-modes", dirty, () => (m && d ? { name: modeName({ id: m.id, name: m.name }), data: { game, mode: m.id, list: d } } : null));

  if (q.isPending) return <Loading text={tx("modes.reading")} />;
  if (q.isError) return <p className="cs-error">{errorText(q.error, tx("couldntRead"))}</p>;
  const data = q.data;
  if (!m || !d) return <p className="muted">{tx("modes.none")}</p>;
  const lineOf = (name: string) => d.classes.find((x) => x.class === name);
  const setLine = (name: string, team: string | null) =>
    setD({ ...d, classes: team === null ? d.classes.filter((x) => x.class !== name) : lineOf(name) ? d.classes.map((x) => (x.class === name ? { ...x, team } : x)) : [...d.classes, { class: name, team }] });
  const save = (reset = false) =>
    run(reset ? tx("modes.resetting") : tx("busy.saving"), async () => {
      const r = await saveModeClasses({ mode: m.id, ...d }, reset);
      if (r.error) return toast(serverText(r), true), false;
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { classes: reset || !d.classes.length ? null : d });
      if (kept) toast(kept, true);
      else toast(r.message ? serverText(r, "message") : tx("saved"));
      if (r.status) qc.setQueryData(["tools", "classes", "modes"], r.status);
      else void qc.invalidateQueries({ queryKey: ["tools", "classes", "modes"] });
      return true;
    });
  // what would be saved, said in one line
  const offered = data.classes.filter((c) => lineOf(c.name)).map((c) => c.display || c.name);
  const teamWord = d.pick === "team" || d.pick === "forced" ? "modes.whoGets" : "modes.whoMay";

  saveNow.current = async () => !!(await save());

  return (
    <>
    <DraftBanner<{ game?: string; mode?: string; list?: Draft }>
      tool="class-modes"
      hidden={dirty}
      onRecover={(b) => {
        if (b.game !== game) return toast(draftText("otherGame", { game: b.game ?? "" }), true);
        if (!b.list || !data.modes.some((x) => x.id === b.mode)) return;
        if (b.mode === m.id) return setD(b.list);
        recovered.current = { mode: b.mode!, list: b.list };
        setMode(b.mode!);
      }}
    />
    <div className="ws-modes">
      <aside className="panel cs-list" aria-label={tx("modes.list")}>
        <ul role="listbox" aria-label={tx("modes.list")}>
          {data.modes.map((x) => (
            <li key={x.id}>
              <button type="button" role="option" aria-selected={x.id === m.id} className={`cs-item${x.id === m.id ? " on" : ""}`} onClick={() => x.id !== m.id && void mayLeave("class-modes", ask).then((ok) => ok && setMode(x.id))}>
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
    </>
  );
}
