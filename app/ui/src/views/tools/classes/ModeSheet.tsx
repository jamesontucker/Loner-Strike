// One mode's whole class list: which classes it has, who may pick each, how players get one (a
// pick menu, by team, at random or set by the mode), when (each spawn or once a round) and when a
// new pick applies: <mode>.classes.ini beside the mode's other files. Classes are opt-in: a mode
// without a list has none. Opened from a class's "Where it's used".

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useDirty, useSaveOnQuit } from "../../../store";
import { BusyButton, Segmented, Sheet, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, useBusy } from "../common/api";
import { discardDraft, mayLeave, useDraft } from "../common/drafts";
import { keepInGraph } from "../common/modeGraph";
import { modesStatus, saveModeClasses, type ModeClasses } from "./classesApi";
import { modeName } from "../../../gameText";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export type ModeDraft = { mode: string; list: Draft };
type Draft = Pick<ModeClasses, "pick" | "when" | "change" | "classes">;
const draftOf = (m: ModeClasses): Draft => JSON.parse(JSON.stringify({ pick: m.pick, when: m.when, change: m.change, classes: m.classes }));

export function ModeSheet({ game, start, draft, onClose }: { game: string; /** the mode to show first */ start?: string; /** unsaved edits that were kept (drafts.tsx) */ draft?: ModeDraft | null; onClose: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const q = useQuery({ queryKey: ["tools", "classes", "modes"], queryFn: ({ signal }) => modesStatus(signal) });
  const [mode, setMode] = useState(draft?.mode ?? start ?? "");
  const [d, setD] = useState<Draft | null>(null);
  // (the mode the list being edited is of: while another comes up, the old one's list isn't its edit)
  const [at, setAt] = useState("");
  const recovered = useRef<ModeDraft | null>(draft ?? null);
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

  const close = () => void mayLeave("class-modes", ask).then((ok) => ok && onClose());
  if (!q.data || !m || !d)
    return (
      <Sheet label={tx("modes.title")} className="sheet wide cl-mode" onClose={onClose}>
        <div className="sheet-body">
          {q.isPending ? <Loading text={tx("modes.reading")} /> : q.isError ? <p className="cs-error">{errorText(q.error, tx("couldntRead"))}</p> : <p className="muted">{tx("modes.none")}</p>}
          <div className="row">
            <button type="button" className="btn" onClick={onClose}>
              {tx("close")}
            </button>
          </div>
        </div>
      </Sheet>
    );
  const data = q.data;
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
    <Sheet label={tx("modes.title")} className="sheet wide cl-mode" onClose={working ? undefined : close}>
      <div className="sheet-body">
        <h2>{tx("modes.title")}</h2>
        <label className="cl-field">
          <span>{tx("modes.mode")}</span>
          <select
            value={m.id}
            aria-label={tx("modes.mode")}
            disabled={!!working}
            onChange={(e) => {
              const id = e.target.value;
              void mayLeave("class-modes", ask).then((ok) => ok && setMode(id));
            }}
          >
            {data.modes.map((x) => (
              <option key={x.id} value={x.id}>
                {modeName({ id: x.id, name: x.name })} ({x.classes.length ? tx("modes.offers", { count: x.classes.length }) : tx("modes.offersNone")})
              </option>
            ))}
          </select>
        </label>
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
          {d.pick === "menu" && (
            <div className="cs-field">
              <div className="cs-label">
                <span className="cs-label-name">{tx("modes.change")}</span>
                <span className="cs-label-note">{tx(`modes.changeNote.${d.change}`)}</span>
              </div>
              <div className="cs-ctl">
                <Segmented label={tx("modes.change")} values={data.changes.join(" ")} labels={data.changes.map((x) => tx(`modes.changeWord.${x}`)).join("|")} current={d.change} onPick={(v) => setD({ ...d, change: v })} />
              </div>
            </div>
          )}
        </div>
        )}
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
                        <strong>{c.display || c.name}</strong>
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
        <div className="row cl-mode-foot">
          <BusyButton className="btn primary" busy={working === tx("busy.saving")} disabled={!!working || !dirty} label={tx("save")} busyLabel={tx("busy.saving")} onClick={() => void save()} />
          <button type="button" className="btn" disabled={!!working} onClick={close}>
            {tx("close")}
          </button>
          {dirty && (
            <button type="button" className="btn" disabled={!!working} onClick={() => setD(draftOf(m))}>
              {tx("undo")}
            </button>
          )}
          {m.own && <BusyButton className="btn danger cl-end" busy={working === tx("modes.resetting")} disabled={!!working} label={tx("modes.reset")} busyLabel={tx("modes.resetting")} onClick={() => void save(true)} />}
        </div>
      </div>
    </Sheet>
  );
}
