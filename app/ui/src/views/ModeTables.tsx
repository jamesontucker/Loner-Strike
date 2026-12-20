// The Rules page's tables (modetables.rs): a mode's list-like settings in its mod's own files -
// Zombie Plague's classes and extra item costs, SuperHero's heroes, Battle Royale's loot - so a host
// never edits an ini by hand. They count from the next map. New classes and weapons are Class
// Studio's and Weapon Studio's: these tune what's there.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { getJson, postJson, targetKey } from "../api";
import { crossGo, pageOf } from "../hubs";
import { hasText, serverText, tr } from "../i18n";
import { BusyButton, LoadError, useConfirm, useToast } from "../ui";

type Col = { key: string; kind: "int" | "float" | "bool"; min: number; max: number };
type Row = { id: string; label: string; values: Record<string, string>; defaults: Record<string, string> };
type Table = { id: string; cols: Col[]; rows: Row[] };
type LootItem = { item: string; weight: number; tier: number };
type Loot = { name: string; items: LootItem[]; changed: boolean; shipped: LootItem[] | null };
type Reply = { mode?: string; tables?: Table[]; loot?: Loot[]; error?: string };
type Saved = { ok?: boolean; error?: string };

/** Modes with tables (modetables.rs files_for, loot_mode) */
const HAS_TABLES = ["zp5", "ze", "zombie", "shero", "br", "br_duo", "br_squads", "csdm", "csdm_ffa", "laststand", "war3"];
/** The studio that makes new ones of a table's rows */
const STUDIO: Record<string, [string, string]> = {
  zp5_zombies: ["tools:classes", "newClasses"],
  zp5_humans: ["tools:classes", "newClasses"],
  zp4_zombies: ["tools:classes", "newClasses"],
  zp5_items: ["tools:weapons", "newWeapons"],
  zp4_items: ["tools:weapons", "newWeapons"],
};
const TIER_COLORS = ["#d8d8d8", "#5fbf5f", "#5f8fdf", "#a46fdf", "#e0b040"];

/** What's wrong with a cell's value, as the app checks it (modetables.rs tidy): a number in the
 *  column's range, a whole one in a whole-number column. Null: fine. (STAB UI-05: marked here, never
 *  rounded or refused by the app with nothing to show where) */
export function cellProblem(c: Col, v: string): null | "number" | "range" | "whole" {
  if (c.kind === "bool") return null;
  const x = Number(v);
  if (v.trim() === "" || !Number.isFinite(x)) return "number";
  if (x < c.min || x > c.max) return "range";
  if (c.kind === "int" && !Number.isInteger(x)) return "whole";
  return null;
}

export function ModeTables({ mode }: { mode: string }) {
  const q = useQuery({
    queryKey: ["modeTables", targetKey(), mode],
    queryFn: () => getJson<Reply>(`/api/app/mode-tables?mode=${encodeURIComponent(mode)}`),
    enabled: HAS_TABLES.includes(mode),
  });
  if (!HAS_TABLES.includes(mode)) return null;
  // (the app or the server's machine didn't answer: said, with Try again, never an empty page: STAB UI-05)
  if (q.isError && !q.data) return <LoadError text={tr("rules:tables.loadFailed")} onRetry={() => void q.refetch()} />;
  if (!q.data) return null;
  if (q.data.error) return <p className="muted">{serverText(q.data)}</p>;
  return (
    <div className="mode-tables stack">
      {(q.data.tables ?? []).filter((t) => t.rows.length).map((t) => (
        <GridTable key={t.id} mode={mode} table={t} />
      ))}
      {q.data.loot && q.data.loot.length > 0 && <LootTables mode={mode} loot={q.data.loot} />}
    </div>
  );
}

function useSave(mode: string) {
  const qc = useQueryClient();
  const toast = useToast();
  return async (body: Record<string, unknown>) => {
    const r = await postJson<Saved>("/api/app/mode-tables", { mode, ...body }).catch(() => ({ error: tr("rules:unreachable") }) as Saved);
    if (r.error) toast(serverText(r), true);
    else toast(tr("rules:tables.saved"));
    await qc.invalidateQueries({ queryKey: ["modeTables", targetKey(), mode] });
    return !r.error;
  };
}

function GridTable({ mode, table }: { mode: string; table: Table }) {
  const [edits, setEdits] = useState<Record<string, Record<string, string>>>({});
  const [busy, setBusy] = useState<"save" | "reset" | null>(null);
  const save = useSave(mode);
  const ask = useConfirm();
  const value = (r: Row, c: Col) => edits[r.id]?.[c.key] ?? r.values[c.key];
  const changed = Object.entries(edits).filter(([id, v]) => {
    const r = table.rows.find((x) => x.id === id);
    return r && Object.entries(v).some(([k, val]) => val !== r.values[k]);
  });
  const problemOf = (r: Row, c: Col) => {
    const v = edits[r.id]?.[c.key];
    return v === undefined || v === r.values[c.key] ? null : cellProblem(c, v);
  };
  const firstBad = table.rows.flatMap((r) => table.cols.filter((c) => r.values[c.key] !== undefined && problemOf(r, c)).map((c) => ({ r, c })))[0];
  const bad = !!firstBad;
  const num = (c: Col, x: number) => (c.kind === "int" ? String(Math.round(x)) : String(x));
  const offDefault = table.rows.filter((r) => Object.entries(r.defaults).some(([k, d]) => Number(r.values[k]) !== Number(d)));
  const studio = STUDIO[table.id];
  const send = async (rows: { id: string; values: Record<string, string> }[], what: "save" | "reset") => {
    setBusy(what);
    const ok = await save({ table: table.id, rows });
    setBusy(null);
    if (ok) setEdits({});
  };
  return (
    <section className="mode-table">
      <h3>{tr(`rules:tables.${table.id}.title`)}</h3>
      <p className="muted">{tr(`rules:tables.${table.id}.note`)} {tr("rules:tables.nextMap")}</p>
      <div className="mode-table-scroll">
        <table>
          <thead>
            <tr>
              <th scope="col">{tr(`rules:tables.${table.id}.row`)}</th>
              {table.cols.map((c) => (
                <th key={c.key} scope="col">{tr(`rules:tables.cols.${c.key.toLowerCase()}`)}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {table.rows.map((r) => (
              <tr key={r.id}>
                <th scope="row">{r.label}</th>
                {table.cols.map((c) =>
                  r.values[c.key] === undefined ? (
                    <td key={c.key} className="muted">-</td>
                  ) : (
                    <td key={c.key}>
                      {c.kind === "bool" ? (
                        <input
                          type="checkbox"
                          aria-label={`${r.label}: ${tr(`rules:tables.cols.${c.key.toLowerCase()}`)}`}
                          checked={value(r, c) === "1"}
                          className={edits[r.id]?.[c.key] !== undefined && edits[r.id][c.key] !== r.values[c.key] ? "edited" : undefined}
                          onChange={(e) => setEdits((x) => ({ ...x, [r.id]: { ...x[r.id], [c.key]: e.target.checked ? "1" : "0" } }))}
                        />
                      ) : (
                      <input
                        type="number"
                        inputMode="decimal"
                        min={c.min}
                        max={c.max}
                        step={c.kind === "int" ? 1 : 0.05}
                        aria-label={`${r.label}: ${tr(`rules:tables.cols.${c.key.toLowerCase()}`)}`}
                        value={value(r, c)}
                        title={r.defaults[c.key] !== undefined ? tr("rules:tables.default", { value: r.defaults[c.key] }) : undefined}
                        aria-invalid={problemOf(r, c) ? true : undefined}
                        className={[edits[r.id]?.[c.key] !== undefined && edits[r.id][c.key] !== r.values[c.key] ? "edited" : "", problemOf(r, c) ? "bad" : ""].filter(Boolean).join(" ") || undefined}
                        onChange={(e) => setEdits((x) => ({ ...x, [r.id]: { ...x[r.id], [c.key]: e.target.value } }))}
                      />
                      )}
                    </td>
                  ),
                )}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="row-actions">
        <BusyButton
          className="btn primary"
          busy={busy === "save"}
          disabled={!changed.length || bad || !!busy}
          label={tr("rules:tables.save")}
          busyLabel={tr("rules:tables.saving")}
          onClick={() => void send(changed.map(([id, values]) => ({ id, values })), "save")}
        />
        {changed.length > 0 && !busy && <button type="button" className="btn" onClick={() => setEdits({})}>{tr("rules:tables.undo")}</button>}
        {offDefault.length > 0 && (
          <BusyButton
            busy={busy === "reset"}
            disabled={!!busy}
            label={tr("rules:tables.defaults")}
            busyLabel={tr("rules:tables.saving")}
            onClick={async () => {
              if (!(await ask(tr("rules:tables.defaultsAsk", { table: tr(`rules:tables.${table.id}.title`) }), { ok: tr("rules:tables.defaults") }))) return;
              void send(offDefault.map((r) => ({ id: r.id, values: r.defaults })), "reset");
            }}
          />
        )}
        {studio && pageOf(studio[0]) && (
          <button type="button" className="link inline" onClick={() => void crossGo(studio[0], ask)}>
            {tr(`rules:tables.${studio[1]}`)} →
          </button>
        )}
      </div>
      {firstBad && (
        <p className="err-text" role="alert" data-testid="table-bad">
          {tr(problemOf(firstBad.r, firstBad.c) === "whole" ? "rules:tables.badWhole" : "rules:tables.badCell", { row: firstBad.r.label, col: tr(`rules:tables.cols.${firstBad.c.key.toLowerCase()}`), min: num(firstBad.c, firstBad.c.min), max: num(firstBad.c, firstBad.c.max) })}
        </p>
      )}
    </section>
  );
}

function LootTables({ mode, loot }: { mode: string; loot: Loot[] }) {
  const [pick, setPick] = useState(loot.find((l) => l.name === "default")?.name ?? loot[0].name);
  const [draft, setDraft] = useState<Record<string, LootItem[]>>({});
  const [busy, setBusy] = useState<"save" | "reset" | null>(null);
  const save = useSave(mode);
  const ask = useConfirm();
  const table = loot.find((l) => l.name === pick) ?? loot[0];
  const items = draft[table.name] ?? table.items;
  const edited = !!draft[table.name] && JSON.stringify(draft[table.name]) !== JSON.stringify(table.items);
  const total = items.reduce((n, i) => n + (Number(i.weight) || 0), 0);
  // (as the app takes them: a weight from 1 to 1000, a tier from 1 to 5)
  const bad = items.length === 0 || items.some((i) => !/^[A-Za-z0-9_:.-]{1,23}$/.test(i.item) || !(i.weight >= 1 && i.weight <= 1000) || !(i.tier >= 1 && i.tier <= 5));
  const put = (next: LootItem[]) => setDraft((d) => ({ ...d, [table.name]: next }));
  const change = (n: number, v: Partial<LootItem>) => put(items.map((x, i) => (i === n ? { ...x, ...v } : x)));
  const send = async (body: Record<string, unknown>, what: "save" | "reset") => {
    setBusy(what);
    const ok = await save({ table: "loot", name: table.name, ...body });
    setBusy(null);
    if (ok) setDraft((d) => Object.fromEntries(Object.entries(d).filter(([k]) => k !== table.name)));
  };
  return (
    <section className="mode-table">
      <h3>{tr("rules:tables.loot.title")}</h3>
      <p className="muted">{tr("rules:tables.loot.note")} {tr("rules:tables.nextMap")}</p>
      <label className="sort">
        <span>{tr("rules:tables.loot.table")}</span>
        <select value={table.name} onChange={(e) => setPick(e.target.value)}>
          {loot.map((l) => (
            <option key={l.name} value={l.name}>{hasText(`rules:tables.loot.names.${l.name}`) ? tr(`rules:tables.loot.names.${l.name}`) : l.name}{l.changed ? ` (${tr("rules:tables.loot.yours")})` : ""}</option>
          ))}
        </select>
      </label>
      <div className="mode-table-scroll">
        <table>
          <thead>
            <tr>
              <th scope="col">{tr("rules:tables.loot.item")}</th>
              <th scope="col">{tr("rules:tables.loot.weight")}</th>
              <th scope="col">{tr("rules:tables.loot.chance")}</th>
              <th scope="col">{tr("rules:tables.loot.tier")}</th>
              <th scope="col"><span className="sr-only">{tr("rules:tables.loot.remove")}</span></th>
            </tr>
          </thead>
          <tbody>
            {items.map((it, n) => (
              <tr key={n}>
                <td>
                  <input type="text" list="loot-items" maxLength={23} aria-label={tr("rules:tables.loot.item")} value={it.item} onChange={(e) => change(n, { item: e.target.value.trim() })} />
                </td>
                <td>
                  <input type="number" min={1} max={1000} step={1} aria-label={`${it.item}: ${tr("rules:tables.loot.weight")}`} value={it.weight} onChange={(e) => change(n, { weight: Math.max(0, Math.round(Number(e.target.value))) })} />
                </td>
                <td className="muted">{total ? `${Math.round((100 * (Number(it.weight) || 0)) / total)}%` : "-"}</td>
                <td>
                  <select aria-label={`${it.item}: ${tr("rules:tables.loot.tier")}`} value={it.tier} onChange={(e) => change(n, { tier: Number(e.target.value) })} style={{ borderLeft: `4px solid ${TIER_COLORS[it.tier - 1] ?? "transparent"}` }}>
                    {[1, 2, 3, 4, 5].map((t) => (
                      <option key={t} value={t}>{tr(`rules:tables.loot.tiers.${t}`)}</option>
                    ))}
                  </select>
                </td>
                <td>
                  <button type="button" className="btn small" aria-label={tr("rules:tables.loot.removeOne", { item: it.item })} onClick={() => put(items.filter((_, i) => i !== n))}>✕</button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <datalist id="loot-items">
        {LOOT_WORDS.map((w) => (
          <option key={w} value={w} />
        ))}
      </datalist>
      <div className="row-actions">
        <button type="button" className="btn" disabled={items.length >= 64 || !!busy} onClick={() => put([...items, { item: "", weight: 5, tier: 1 }])}>{tr("rules:tables.loot.add")}</button>
        <BusyButton className="btn primary" busy={busy === "save"} disabled={!edited || bad || !!busy} label={tr("rules:tables.save")} busyLabel={tr("rules:tables.saving")} onClick={() => void send({ items }, "save")} />
        {edited && !busy && <button type="button" className="btn" onClick={() => setDraft((d) => Object.fromEntries(Object.entries(d).filter(([k]) => k !== table.name)))}>{tr("rules:tables.undo")}</button>}
        {table.changed && (
          <BusyButton
            busy={busy === "reset"}
            disabled={!!busy}
            label={tr("rules:tables.loot.shipped")}
            busyLabel={tr("rules:tables.saving")}
            onClick={async () => {
              if (!(await ask(tr("rules:tables.loot.shippedAsk", { table: table.name }), { ok: tr("rules:tables.loot.shipped") }))) return;
              void send({ items: null }, "reset");
            }}
          />
        )}
        {pageOf("tools:weapons") && (
          <button type="button" className="link inline" onClick={() => void crossGo("tools:weapons", ask)}>
            {tr("rules:tables.newWeapons")} →
          </button>
        )}
      </div>
      {bad && items.length > 0 && <p className="muted">{tr("rules:tables.loot.badItem")}</p>}
    </section>
  );
}

/** What a loot table can give (gm_components; docs/COMPONENTS.md): suggestions for the item box */
const LOOT_WORDS = [
  "glock18", "usp", "p228", "deagle", "fiveseven", "elite", "m3", "xm1014", "tmp", "mac10", "mp5navy", "ump45", "p90", "galil", "famas", "ak47", "m4a1",
  "sg552", "aug", "scout", "awp", "sg550", "g3sg1", "m249", "vest", "vesthelm", "he", "flash", "smoke", "nvg", "defuse", "ammo", "hp:50", "armor:50", "money:500",
  "vest1", "vest2", "vest3", "helmet1", "helmet2", "helmet3", "bandage", "bandage:2", "medkit", "drink", "ammo:9mm", "ammo:556", "ammo:762", "ammo:338", "ammo:buckshot",
];
