// Waves & spawn groups: which creatures each wave of a mode brings (waves.ini), with a bar per
// line showing the mix, and "Place in map" to put wave spawners down in the map editor.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { useNav, useDirty } from "../../../store";
import { Banner, Info, LoadError, useConfirm, useToast } from "../../../ui";
import { Loading, Row, Rows } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, useBusy } from "../common/api";
import { resetWaves, saveWaves, wavesStatus, type WaveRow, type WaveSet } from "./creaturesApi";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "creatures");

const COLOURS = ["#c9b458", "#8c9a6a", "#d9774b", "#7aa6c2", "#b07cc6", "#6fbf8e", "#e0a85a", "#a0a0a0", "#c46a6a", "#5f8fd6", "#9fbf4a", "#d68fb8", "#4fb3b3", "#b89a6a", "#8a7ad6", "#d6c24f"];
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

function rowLabel(r: WaveRow) {
  return r.to == null ? tx("waveAndAfter", { from: r.from }) : r.to === r.from ? tx("wave", { from: r.from }) : tx("wavesTo", { from: r.from, to: r.to });
}

/** Problems a person can fix here (the server checks again on save). */
function localProblems(w: WaveSet, types: string[]): string[] {
  const out: string[] = [];
  const rows = [...w.rows].sort((a, b) => a.from - b.from);
  rows.forEach((r, i) => {
    if (r.from < 1 || (r.to != null && r.to < r.from)) out.push(tx("wavesStartAt1And", { rowLabel: rowLabel(r) }));
    const next = rows[i + 1];
    if (next && (r.to == null || r.to >= next.from)) out.push(tx("overlapsTheLineForWave", { rowLabel: rowLabel(r), from: next.from }));
    if (!r.mix.some(([, n]) => n > 0)) out.push(tx("giveAtLeastOneType", { rowLabel: rowLabel(r) }));
    for (const [t, n] of r.mix) if (n > 0 && !types.includes(t)) out.push(tx("thereSNoTypeCalled", { rowLabel: rowLabel(r), t }));
  });
  if (!w.rows.length) out.push(tx("addAtLeastOneWave"));
  if (w.boss && !types.includes(w.boss)) out.push(tx("thereSNoTypeCalled2", { boss: w.boss }));
  return out;
}

export function WavesTab() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const go = useNav((s) => s.go);
  const { working, run } = useBusy();
  const st = useQuery({ queryKey: ["tools", "creatures", "waves"], queryFn: ({ signal }) => wavesStatus(signal) });
  const [mode, setMode] = useState("laststand");
  const [other, setOther] = useState("");
  const [w, setW] = useState<WaveSet | null>(null);
  const [saved, setSaved] = useState<WaveSet | null>(null);

  const modeId = mode === "\u0000other" ? other.trim() : mode;
  useEffect(() => {
    if (!st.data || !modeId) return;
    const have = st.data.sets.find((s) => s.mode === modeId);
    const start = have ?? (st.data.defaults[modeId] ? { ...st.data.defaults[modeId] } : { mode: modeId, boss: "", boss_every: 0, count_scale: 1, hp_scale: 1, type_hp: false, rows: [{ from: 1, to: null, mix: [["zombie", 10]] }] });
    setW(clone(start));
    setSaved(have ? clone(have) : null);
  }, [st.data, modeId]);

  const dirty = !!w && JSON.stringify(w) !== JSON.stringify(saved ?? st.data?.defaults[w.mode] ?? null);
  useDirty("creatures-waves", dirty);
  const types = st.data?.types ?? [];
  const used = useMemo(() => {
    const s = new Set<string>();
    w?.rows.forEach((r) => r.mix.forEach(([t]) => s.add(t)));
    return [...s];
  }, [w]);
  const cols = used.length ? used : types.slice(0, 3);

  if (st.isPending) return <Loading text={tx("readingTheWaves")} />;
  if (st.isError) return <LoadError text={errorText(st.error, tx("couldnTReadTheWaves"))} onRetry={() => st.refetch()} />;
  if (!w) return null;
  const info = st.data.modes.find((m) => m.id === w.mode);
  const problems = localProblems(w, types);

  const setRow = (i: number, r: WaveRow) => setW({ ...w, rows: w.rows.map((x, j) => (j === i ? r : x)) });
  const weight = (r: WaveRow, t: string) => r.mix.find(([x]) => x === t)?.[1] ?? 0;
  const setWeight = (i: number, t: string, n: number) => {
    const r = w.rows[i];
    const mix: [string, number][] = r.mix.some(([x]) => x === t) ? r.mix.map(([x, v]) => [x, x === t ? n : v]) : [...r.mix, [t, n]];
    setRow(i, { ...r, mix });
  };
  const addType = (t: string) => t && setW({ ...w, rows: w.rows.map((r, i) => (i === 0 && !r.mix.some(([x]) => x === t) ? { ...r, mix: [...r.mix, [t, 0]] } : r)) });
  const addRow = () => {
    const sorted = [...w.rows].sort((a, b) => a.from - b.from);
    const last = sorted[sorted.length - 1];
    const from = last ? (last.to ?? last.from) + 1 : 1;
    const rows = w.rows.map((r) => (r === last && r.to == null ? { ...r, to: r.from } : r));
    setW({ ...w, rows: [...rows, { from, to: null, mix: clone(last?.mix ?? [["zombie", 10]]) }] });
  };
  const own = st.data.defaults[w.mode];
  const modeName = info?.name ?? w.mode;
  const reset = () =>
    run("Resetting…", async () => {
      if (!(await ask(`Go back to ${modeName}'s own waves? Your list for it is removed from waves.ini.`, { ok: "Reset" }))) return;
      const r = await resetWaves(w.mode);
      if (r.error) return toast(r.error, true);
      toast(r.message || tx("reset"));
      if (r.status) qc.setQueryData(["tools", "creatures", "waves"], r.status);
    });
  const save = () =>
    run("Saving…", async () => {
      const r = await saveWaves(w);
      if (r.error) return toast(r.error, true);
      toast(r.message || tx("saved"));
      if (r.status) qc.setQueryData(["tools", "creatures", "waves"], r.status);
    });

  return (
    <div className="cs-waves">
      {info && !info.reads && <Banner><Trans t={tx} k="savingNowMeansItS" vars={{ note: info.note }} /></Banner>}
      {info?.reads && (
        <p className="cs-hint muted" role="note">
          {saved
            ? tx("thisGameSUsesYour", { modeName })
            : tx("belowIsSOwnLineup", { modeName, modeName2: modeName })}
        </p>
      )}
      <div className="panel">
        <Rows bare>
          <Row name={tx("mode")} note={info ? info.name : "A mode that reads waves.ini by its id"}>
            <span className="row">
              <select value={mode} aria-label={tx("mode")} onChange={(e) => setMode(e.target.value)}>
                {st.data.modes.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name}
                  </option>
                ))}
                {st.data.sets.filter((s) => !st.data.modes.some((m) => m.id === s.mode)).map((s) => (
                  <option key={s.mode} value={s.mode}>
                    {s.mode}
                  </option>
                ))}
                <option value={"\u0000other"}>{tx("anotherMode")}</option>
              </select>
              {mode === "\u0000other" && <input className="search" placeholder={tx("modeIdEGMy")} value={other} aria-label={tx("modeId")} onChange={(e) => setOther(e.target.value.toLowerCase().replace(/[^a-z0-9_]/g, ""))} />}
            </span>
          </Row>
          <Row
            name={tx("boss")}
            note={
              w.own_rounds
                ? `${modeName}'s own: a baby garg at wave 7, then a boss or gonarch every 5th from 10; hound and snark packs every 6th; heavies from 11`
                : w.boss
                  ? tx("aLeadsEveryThWave", { boss: w.boss, v2: w.boss_every || "—" })
                  : tx("noBossWaves")
            }
          >
            <span className="row">
              <select value={w.own_rounds ? "\u0000own" : w.boss} aria-label={tx("bossType")} onChange={(e) => (e.target.value === "\u0000own" ? setW({ ...w, own_rounds: true }) : setW({ ...w, own_rounds: false, boss: e.target.value }))}>
                {(w.own_rounds || own?.own_rounds) && <option value={"\u0000own"}><Trans t={tx} k="sOwnBossAndPack" vars={{ modeName }} /></option>}
                <option value="">{tx("none")}</option>
                {types.map((t) => (
                  <option key={t} value={t}>
                    {t}
                  </option>
                ))}
              </select>
              {w.boss && !w.own_rounds && (
                <label className="cs-inline">
                  every <input className="search cs-numbox" type="number" min={0} max={100} value={w.boss_every} aria-label={tx("bossEverySoManyWaves")} onChange={(e) => setW({ ...w, boss_every: Math.max(0, Math.round(Number(e.target.value) || 0)) })} /> waves
                </label>
              )}
            </span>
          </Row>
          <Row name={tx("howMany")} note={tx("timesTheModeSOwn")}>
            <input className="search cs-numbox" type="number" min={0.1} max={10} step={0.1} value={w.count_scale} aria-label={tx("enemyCountScale")} onChange={(e) => setW({ ...w, count_scale: Number(e.target.value) })} />
          </Row>
          <Row name={tx("health")} note={w.type_hp ? tx("eachEnemyHasItsType") : tx("timesTheModeSOwn2")} info={tx("lastStandGivesItsEnemies")}>
            <span className="row">
              <input className="search cs-numbox" type="number" min={0.1} max={10} step={0.1} value={w.hp_scale} aria-label={tx("healthScale")} onChange={(e) => setW({ ...w, hp_scale: Number(e.target.value) })} />
              <label className="tl-check">
                <input type="checkbox" checked={w.type_hp} onChange={(e) => setW({ ...w, type_hp: e.target.checked })} /> {tx("useEachTypeSOwn")}
              </label>
            </span>
          </Row>
          <Row name={tx("creaturesHuntPlayers")} note={w.hunt === false ? tx("eachTypeKeepsItsOwn") : tx("theyGoForTheDefenders")}>
            <label className="tl-check">
              <input type="checkbox" checked={w.hunt !== false} onChange={(e) => setW({ ...w, hunt: e.target.checked ? null : false })} /> {tx("hunt")}
            </label>
          </Row>
          <Row name={tx("fleeWhenBadlyHurt")} note={w.flee === "own" ? tx("atEachTypeSOwn") : tx("theyKeepComing")}>
            <select value={w.flee === "own" ? "own" : "never"} aria-label={tx("fleeWhenBadlyHurt")} onChange={(e) => setW({ ...w, flee: e.target.value === "own" ? "own" : null })}>
              <option value="never">{tx("never")}</option>
              <option value="own">{tx("creatureSOwn")}</option>
            </select>
          </Row>
        </Rows>
      </div>

      <div className="panel cs-wave-table-wrap">
        <h4 className="cs-sub">
          {tx("theMix")} <Info text={tx("eachEnemyAWaveBrings")} />
        </h4>
        <div className="cs-wave-table" role="table" aria-label={tx("waveMixes")}>
          <div className="cs-wave-head" role="row" style={{ gridTemplateColumns: `minmax(150px, 1.2fr) repeat(${cols.length}, minmax(64px, 90px)) minmax(120px, 1fr) minmax(200px, auto) 36px` }}>
            <span role="columnheader">{tx("waves")}</span>
            {cols.map((t, i) => (
              <span key={t} role="columnheader" className="cs-col">
                <span className="cs-swatch" style={{ background: COLOURS[i % COLOURS.length] }} />
                {t}
              </span>
            ))}
            <span role="columnheader">{tx("mix")}</span>
            <span role="columnheader">
              {tx("theseWaves")} <Info text="Hunt and flee for just these waves; Default uses the settings above." />
            </span>
            <span />
          </div>
          {w.rows.map((r, i) => {
            const total = cols.reduce((n, t) => n + weight(r, t), 0) || 1;
            return (
              <div key={i} className="cs-wave-row" role="row" style={{ gridTemplateColumns: `minmax(150px, 1.2fr) repeat(${cols.length}, minmax(64px, 90px)) minmax(120px, 1fr) minmax(200px, auto) 36px` }}>
                <span className="cs-wave-range" role="cell">
                  <input className="search cs-numbox" type="number" min={1} value={r.from} aria-label={tx("fromWave")} onChange={(e) => setRow(i, { ...r, from: Math.max(1, Math.round(Number(e.target.value) || 1)) })} />
                  {r.to == null ? (
                    <button type="button" className="btn small" title={tx("makeThisLineEndAt")} onClick={() => setRow(i, { ...r, to: r.from })}>
                      {tx("andAfter")}
                    </button>
                  ) : (
                    <>
                      to <input className="search cs-numbox" type="number" min={r.from} value={r.to} aria-label={tx("toWave")} onChange={(e) => setRow(i, { ...r, to: Math.max(1, Math.round(Number(e.target.value) || 1)) })} />
                      <button type="button" className="btn small" title={tx("thisLineGoesOnFor")} onClick={() => setRow(i, { ...r, to: null })}>
                        +
                      </button>
                    </>
                  )}
                </span>
                {cols.map((t) => (
                  <input key={t} className="search cs-numbox" role="cell" type="number" min={0} max={1000} value={weight(r, t)} aria-label={`${rowLabel(r)}: ${t}`} onChange={(e) => setWeight(i, t, Math.max(0, Math.min(1000, Math.round(Number(e.target.value) || 0))))} />
                ))}
                <span className="cs-mixbar" role="cell" title={cols.map((t) => `${t} ${Math.round((weight(r, t) / total) * 100)}%`).join(", ")}>
                  {cols.map((t, k) => (weight(r, t) > 0 ? <span key={t} style={{ flexGrow: weight(r, t), background: COLOURS[k % COLOURS.length] }} /> : null))}
                </span>
                <span className="row" role="cell">
                  <select value={r.hunt == null ? "" : r.hunt ? "1" : "0"} aria-label={tx("huntPlayers", { rowLabel: rowLabel(r) })} onChange={(e) => setRow(i, { ...r, hunt: e.target.value === "" ? null : e.target.value === "1" })}>
                    <option value="">{tx("huntDefault")}</option>
                    <option value="1">{tx("hunt")}</option>
                    <option value="0">{tx("ownAggression")}</option>
                  </select>
                  <select value={r.flee ?? ""} aria-label={tx("fleeWhenBadlyHurt2", { rowLabel: rowLabel(r) })} onChange={(e) => setRow(i, { ...r, flee: e.target.value || null })}>
                    <option value="">{tx("fleeDefault")}</option>
                    <option value="never">{tx("neverFlee")}</option>
                    <option value="own">{tx("creatureSOwn")}</option>
                  </select>
                </span>
                <button type="button" className="btn small" aria-label={tx("remove3", { rowLabel: rowLabel(r) })} disabled={w.rows.length <= 1} title={w.rows.length <= 1 ? tx("aWaveNeedsAtLeast") : undefined} onClick={() => setW({ ...w, rows: w.rows.filter((_, j) => j !== i) })}>
                  ×
                </button>
              </div>
            );
          })}
        </div>
        <div className="row cs-wave-actions">
          <button type="button" className="btn small" onClick={addRow}>
            {tx("addALine")}
          </button>
          <select value="" aria-label={tx("addATypeToThe")} onChange={(e) => addType(e.target.value)}>
            <option value="">{tx("addAType")}</option>
            {types.filter((t) => !cols.includes(t)).map((t) => (
              <option key={t} value={t}>
                {t}
              </option>
            ))}
          </select>
          {own && (
            <button type="button" className="btn small" onClick={() => setW(clone(own))}>
              {tx("startFromTheModeS")}
            </button>
          )}
          {own && saved && (
            <button type="button" className="btn small" disabled={!!working} onClick={reset}>
              {working === "Resetting…" ? (
                <>
                  <span className="spinner" aria-hidden="true" /> {tx("resetting")}
                </>
              ) : (
                tx("resetToSOwn", { modeName })
              )}
            </button>
          )}
        </div>
        {problems.length > 0 && (
          <ul className="cs-problems">
            {problems.map((p) => (
              <li key={p} className="cs-error">
                {p}
              </li>
            ))}
          </ul>
        )}
      </div>

      <div className="panel">
        <h4 className="cs-sub">{tx("whereTheyComeFrom")}</h4>
        <p className="muted cs-hint">
          Waves come out of wave spawners placed on the map. Last Stand puts its own on the stock maps it knows (and one at the Terrorist spawn on any other); place your own in the map editor to choose
          where, how far apart and how fast they come.
        </p>
        <button type="button" className="btn" onClick={() => go("tools", "editor:components")}>
          {tx("placeInMap")}
        </button>
      </div>

      <ActionBar
        dirty={dirty || (!saved && !!w.mode)}
        errors={problems.length}
        working={working}
        status={!dirty && !saved ? <span className="tl-ab-state"><Trans t={tx} k="notSavedUsesItsOwn" vars={{ modeName }} /></span> : undefined}
        where={problems.length ? problems[0] : st.data.file}
        save={{ label: tx("saveWaves"), onClick: save, disabled: problems.length > 0 || (!dirty && !!saved) || !w.mode }}
        undo={dirty ? () => setW(clone(saved ?? st.data.defaults[w.mode] ?? w)) : null}
        reset={{ tool: "creatures", match: ["addons/amxmodx/configs/gamemodes/waves.ini"] }}
      />
    </div>
  );
}
