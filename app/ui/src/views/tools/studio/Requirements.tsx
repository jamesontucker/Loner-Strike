// MCP: a mode's requirements (My mode › Details › Requirements): the default and recommended maps,
// the models, sounds and sprites the graph uses with the community or GameBanana item that
// provides each, and what's known already (components, creature types, the bot brain).
// Server: app/src-tauri/src/tools/requirements.rs (kept beside the graph, not in it). X mounts
// <Requirements id={...} /> in the Details panel (docs/notes/X.md "Requirements").

import { useEffect, useState } from "react";
import { get, post } from "../common/api";
import { BusyButton } from "../../../ui";
import { serverList, serverText, tr } from "../../../i18n";

type Link = { model: "Mod" | "Spray"; id: number; name: string };
type MapReq = { name: string; source: "base" | "loner" | "community" | "local"; key?: string; have: boolean; warning?: string };
type ContentReq = { path: string; kind: "model" | "sound" | "sprite"; have: boolean; link: Link | null; suggest: Link | null };
export type Report = {
  id: string;
  defaultMap: MapReq | null;
  maps: MapReq[];
  content: ContentReq[];
  known: { components: { classname: string }[] | null; creatures: string[]; brain: boolean };
  warnings: string[];
  missing: string[];
  installedMaps: MapReq[];
  error?: string;
};

// ("loner": a map Loner-Strike ships, as every player has it: QA4-B)
const SOURCE: Record<MapReq["source"], string> = { get base() { return tr("studio:requirements.baseGame"); }, get loner() { return tr("studio:requirements.comesWithLonerStrike"); }, get community() { return tr("studio:requirements.community"); }, get local() { return tr("studio:requirements.onlyOnThisComputer"); } };

/** "https://gamebanana.com/mods/12345" or "12345" as a page link. */
export function parseLink(text: string): Link | null {
  const t = text.trim();
  const m = /gamebanana\.com\/(mods|sprays)\/(\d+)/i.exec(t) ?? (/^(\d+)$/.exec(t) ? [t, "mods", t] : null);
  if (!m) return null;
  const id = Number(m[2]);
  return id > 0 && id < 1e8 ? { model: m[1].toLowerCase() === "sprays" ? "Spray" : "Mod", id, name: "" } : null;
}

/** Base-game maps first, then Loner-Strike's own, community ones, then the rest; by name inside each. */
const ORDER: MapReq["source"][] = ["base", "loner", "community", "local"];
const sortMaps = (l: MapReq[]) => [...l].sort((a, b) => ORDER.indexOf(a.source) - ORDER.indexOf(b.source) || a.name.localeCompare(b.name));

/** Recommended maps: the picked ones as chips, and a search to add more (UX review H3). */
export function MapPicker({ maps, picked, disabled, onChange }: { maps: MapReq[]; picked: MapReq[]; disabled: boolean; onChange: (names: string[]) => void }) {
  const [q, setQ] = useState("");
  const names = picked.map((m) => m.name);
  const found = q.trim() ? sortMaps(maps).filter((m) => !names.includes(m.name) && m.name.toLowerCase().includes(q.trim().toLowerCase())).slice(0, 8) : [];
  return (
    <div className="st-req-picker">
      {picked.length > 0 ? (
        <ul className="st-req-chips" aria-label={tr("studio:requirements.recommendedMaps")}>
          {picked.map((m) => (
            <li key={m.name} className="st-req-chip" title={m.warning ? serverText(m, "warning") : SOURCE[m.source]}>
              {m.name}
              {m.warning && <span className="warn"> !</span>}
              <button type="button" aria-label={tr("studio:a11y.removeName", { name: m.name })} disabled={disabled} onClick={() => onChange(names.filter((x) => x !== m.name))}>
                ×
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted small-note">{tr("studio:requirements.noneYet")}</p>
      )}
      <input className="st-field" type="search" placeholder={tr("studio:requirements.addAMap", { count: maps.length })} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("studio:requirements.addARecommendedMap")} disabled={disabled} />
      {found.length > 0 && (
        <ul className="st-req-found" role="listbox" aria-label={tr("studio:requirements.mapsFound")}>
          {found.map((m) => (
            <li key={m.name}>
              <button
                type="button"
                role="option"
                aria-selected={false}
                onClick={() => {
                  onChange([...names, m.name]);
                  setQ("");
                }}
              >
                {m.name} <span className="muted">· {SOURCE[m.source]}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
      {q.trim() && found.length === 0 && <p className="muted small-note">{tr("studio:requirements.noMapMatches")}</p>}
    </div>
  );
}

export function Requirements({ id }: { id: string }) {
  const [r, setR] = useState<Report | null>(null);
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const [typed, setTyped] = useState<Record<string, string>>({});
  useEffect(() => {
    let gone = false;
    get<Report>(`/api/tools/requirements/${encodeURIComponent(id)}`)
      .then((v) => !gone && (v.error ? setError(serverText(v)) : setR(v)))
      .catch(() => !gone && setError(tr("studio:requirements.couldntReadTheRequirementsSave")));
    return () => {
      gone = true;
    };
  }, [id]);
  const save = async (change: { defaultMap?: string; maps?: string[]; links?: Record<string, Link | null> }) => {
    if (!r) return;
    setSaving(true);
    const links: Record<string, Link | null> = {};
    for (const c of r.content) if (c.link) links[c.path] = c.link;
    Object.assign(links, change.links ?? {});
    const body = { defaultMap: change.defaultMap ?? r.defaultMap?.name ?? "", maps: change.maps ?? r.maps.map((m) => m.name), links };
    try {
      const v = await post<Report>(`/api/tools/requirements/${encodeURIComponent(id)}`, body);
      if (v.error) setError(serverText(v));
      else {
        setR(v);
        setError("");
      }
    } finally {
      setSaving(false);
    }
  };
  if (error && !r) return <p className="err-text small-note">{error}</p>;
  if (!r)
    return (
      <p className="muted small-note">
        <span className="spinner" aria-hidden="true" />
        {tr("studio:requirements.readingTheModesRequirements")}
      </p>
    );
  return (
    <section className="st-requirements" aria-label={tr("studio:requirements.requirements")}>
      {saving && (
        <p className="muted small-note" aria-live="polite">
          <span className="spinner" aria-hidden="true" />
          {tr("studio:requirements.saving")}
        </p>
      )}
      {error && <p className="err-text small-note">{error}</p>}
      <h4>{tr("studio:requirements.defaultMap")}</h4>
      <p className="st-side-help">{tr("studio:requirements.theMapAPlaytest")}</p>
      <select className="st-field" value={r.defaultMap?.name ?? ""} onChange={(e) => void save({ defaultMap: e.target.value })} disabled={saving} aria-label={tr("studio:requirements.defaultMap")}>
        <option value="">(none)</option>
        {sortMaps(r.installedMaps).map((m) => (
          <option key={m.name} value={m.name}>
            {m.name} · {SOURCE[m.source]}
          </option>
        ))}
      </select>
      {r.defaultMap?.warning && <p className="small-note warn">{serverText(r.defaultMap, "warning")}</p>}
      <h4>{tr("studio:requirements.recommendedMaps")}</h4>
      <p className="st-side-help">{tr("studio:requirements.mapsThatSuitTheMode")}</p>
      <MapPicker maps={r.installedMaps} picked={r.maps} disabled={saving} onChange={(maps) => void save({ maps })} />
      <h4>{tr("studio:requirements.content")}</h4>
      {r.content.length === 0 ? (
        <p className="muted small-note">{tr("studio:requirements.theModeUsesOnly")}</p>
      ) : (
        <ul className="st-req-content">
          {r.content.map((c) => (
            <li key={c.path}>
              <code>{c.path}</code> <span className="muted">({c.kind}{c.have ? "" : tr("studio:requirements.notOnThisComputer")})</span>
              <div className="row">
                {c.link ? (
                  <>
                    <span>
                      {tr("studio:requirements.fromItem", { name: c.link.name || tr(c.link.model === "Spray" ? "studio:requirements.sprayN" : "studio:requirements.pageN", { id: c.link.id }) })}
                    </span>
                    <button type="button" className="btn small" disabled={saving} onClick={() => void save({ links: { [c.path]: null } })}>
                      {tr("studio:requirements.removeLink")}
                    </button>
                  </>
                ) : (
                  <>
                    <input
                      placeholder={tr("studio:requirements.gamebananaLinkOrPageNumber")}
                      value={typed[c.path] ?? ""}
                      onChange={(e) => setTyped({ ...typed, [c.path]: e.target.value })}
                      aria-label={tr("studio:requirements.theItemThatProvides", { path: c.path })}
                    />
                    <BusyButton
                      className="btn small"
                      busy={saving}
                      busyLabel={tr("studio:requirements.saving")}
                      label={tr("studio:requirements.link")}
                      disabled={!parseLink(typed[c.path] ?? "")}
                      onClick={() => void save({ links: { [c.path]: parseLink(typed[c.path] ?? "") } })}
                    />
                    {c.suggest && (
                      <button type="button" className="btn small" disabled={saving} onClick={() => void save({ links: { [c.path]: c.suggest } })}>
                        {tr("studio:requirements.useItem", { name: c.suggest.name || tr("studio:requirements.installedItem") })}
                      </button>
                    )}
                  </>
                )}
              </div>
            </li>
          ))}
        </ul>
      )}
      <h4>{tr("studio:requirements.alsoNeeds")}</h4>
      <p className="muted small-note">
        {[
          (r.known.components ?? []).length ? `Components: ${(r.known.components ?? []).map((c) => c.classname).join(", ")}` : "",
          r.known.creatures.length ? `Creatures: ${r.known.creatures.join(", ")}` : "",
          r.known.brain ? tr("studio:requirements.lonerStrikesBotBrain") : "",
        ]
          .filter(Boolean)
          .join(" · ") || tr("studio:requirements.nothingElse")}
      </p>
      {serverList(r, "warnings").map((w) => (
        <p key={w} className="small-note warn">
          {w}
        </p>
      ))}
      {r.missing.length > 0 && <p className="err-text small-note">{tr("studio:requirements.publishStopsUntilThese", { missing: r.missing.join(", ") })}</p>}
    </section>
  );
}
