// Practice > Build a drill: your own drills (start, delete) and a new one from the spots placed in
// the game (F3 > Build a drill here, or .place_bot / .place_spawn / .place_plant).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { serverText, useT } from "../../i18n";
import { card as shareCard, type Pair } from "../../share/cards";
import { ShareButton } from "../../share/ShareButton";
import { useNav } from "../../store";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { blankDrill, clearPlaced, deleteDrill, idFor, KIND_ORDER, loadPlaced, placedToDrill, saveDrill, type DrillCard, type Kind, type Overview } from "./practiceApi";
import { ANY, kindLabel, MapSelect, PQ, useStart } from "./shared";

/** The map's picture for a drill's share card (none for any-map drills or a map without one). */
async function mapPicture(map: string): Promise<string | undefined> {
  if (map === ANY) return undefined;
  try {
    const r = await fetch(`/thumb/${encodeURIComponent(map)}.png`, { credentials: "same-origin", headers: { "X-Panel": "1" } });
    if (!r.ok) return undefined;
    const b = await r.blob();
    const url = await new Promise<string>((ok, bad) => {
      const fr = new FileReader();
      fr.onload = () => ok(String(fr.result));
      fr.onerror = () => bad(fr.error);
      fr.readAsDataURL(b);
    });
    return url.startsWith("data:image/") ? url.slice(url.indexOf(",") + 1) : undefined;
  } catch {
    return undefined;
  }
}

export function Build({ overview, maps, map, setMap }: { overview: Overview; maps: string[]; map: string; setMap: (m: string) => void }) {
  const { t } = useT("practice");
  const ask = useConfirm();
  const toast = useToast();
  const qc = useQueryClient();
  const { busy: starting, run } = useStart();
  const [busy, setBusy] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [kind, setKind] = useState<Kind>("prefire");
  const [anyMap, setAnyMap] = useState(false);
  const [usePlaced, setUsePlaced] = useState(true);
  const placed = useQuery({ queryKey: [...PQ, "placed", map], queryFn: () => loadPlaced(map), enabled: !!map });
  const yours = overview.drills.filter((d) => !d.builtin);
  const p = placed.data && !placed.data.error ? placed.data : null;
  const nPlaced = p ? p.bots.length + p.spawns.length + p.plants.length : 0;

  const reply = async (key: string, call: () => Promise<{ error?: string }>, done: string) => {
    setBusy(key);
    const r = await call().catch(() => ({ error: t("failed") }));
    setBusy(null);
    if (r.error) toast(serverText(r), true);
    else toast(done);
    void qc.invalidateQueries({ queryKey: PQ });
    return !r.error;
  };
  const drillCard = async (d: DrillCard) => {
    const facts: Pair[] = [[t("build.shareSpots"), d.spots], [t("build.shareSpawns"), d.spawns], [t("build.shareKind"), kindLabel(d.kind)]];
    const main = await mapPicture(d.map);
    return shareCard("drill", { name: d.name, kind: `${kindLabel(d.kind)} · ${d.map === ANY ? t("anyMap") : d.map}`, author: d.author || undefined, facts, about: d.description || undefined }, main ? { images: { main } } : {});
  };
  const save = async () => {
    const d = blankDrill(kind, anyMap ? ANY : map);
    d.name = name.trim();
    d.description = description.trim();
    d.id = idFor(d.name, new Set(overview.drills.map((x) => x.id)));
    if (!anyMap && usePlaced && p) Object.assign(d, placedToDrill(p));
    if (await reply("save", () => saveDrill(d), t("build.savedOk", { name: d.name }))) {
      setName("");
      setDescription("");
    }
  };

  return (
    <div className="prac-pane">
      <div className="panel">
        <h3>{t("build.new")}</h3>
        <p className="muted small-note">{t("build.how")}</p>
        <label className="field prac-field">
          <span>{t("build.name")}</span>
          <input className="search" value={name} maxLength={60} placeholder={t("build.namePlaceholder")} onChange={(e) => setName(e.target.value)} />
        </label>
        <label className="field prac-field">
          <span>{t("build.description")}</span>
          <input className="search" value={description} maxLength={200} onChange={(e) => setDescription(e.target.value)} />
        </label>
        <label className="field prac-field">
          <span>{t("build.kind")}</span>
          <select value={kind} onChange={(e) => setKind(e.target.value as Kind)}>
            {KIND_ORDER.map((k) => (
              <option key={k} value={k}>
                {kindLabel(k)}
              </option>
            ))}
          </select>
        </label>
        <MapSelect maps={maps} value={map} onChange={setMap} />
        <label className="check-row">
          <input type="checkbox" checked={anyMap} onChange={(e) => setAnyMap(e.target.checked)} />
          <span>{t("anyMap")}</span>
        </label>
        {anyMap ? (
          <p className="muted small-note">{t("build.anyMapNoSpots")}</p>
        ) : (
          <>
            <p className="small-note">{nPlaced ? t("build.placed", { map, bots: t("build.bots", { count: p?.bots.length ?? 0 }), spawns: t("build.spawns", { count: p?.spawns.length ?? 0 }), plants: t("build.plants", { count: p?.plants.length ?? 0 }) }) : t("build.placedNone", { map })}</p>
            {nPlaced > 0 && (
              <label className="check-row">
                <input type="checkbox" checked={usePlaced} onChange={(e) => setUsePlaced(e.target.checked)} />
                <span>{t("build.usePlaced")}</span>
              </label>
            )}
          </>
        )}
        <div className="row prac-actions">
          <BusyButton className="btn primary" busy={busy === "save"} disabled={busy !== null || !name.trim() || (!anyMap && !map)} label={t("build.save")} busyLabel={t("saving")} onClick={() => void save()} />
          {nPlaced > 0 && (
            <BusyButton
              className="btn small danger"
              busy={busy === "clear"}
              disabled={busy !== null}
              label={t("build.clearPlaced")}
              busyLabel={t("removing")}
              onClick={async () => {
                if (await ask(t("build.clearAsk"), { ok: t("build.clearPlaced"), danger: true })) await reply("clear", clearPlaced, t("build.cleared"));
              }}
            />
          )}
        </div>
      </div>
      <div className="panel">
        <h3>{t("build.yours")}</h3>
        {yours.length === 0 ? (
          <p className="empty">{t("build.noYours")}</p>
        ) : (
          <ul className="prac-drills">
            {yours.map((d) => (
              <li key={d.id} data-testid={d.community ? "prac-community-drill" : undefined}>
                <div className="prac-drill-top">
                  <span>
                    <b>{d.name}</b>
                    {d.community && <span className="tag prac-from-community" title={t("build.fromCommunityTitle")}>{t("build.fromCommunity", { author: d.author || t("build.someone") })}</span>}
                  </span>
                  <span className="tag">{d.map === ANY ? t("anyMap") : d.map}</span>
                </div>
                <small>
                  {kindLabel(d.kind)}
                  {d.spots > 0 && ` · ${t("drills.spots", { count: d.spots })}`}
                  {d.description && ` · ${d.description}`}
                </small>
                <div className="row prac-actions">
                  <BusyButton
                    className="btn small"
                    busy={starting === d.id}
                    disabled={starting !== null || (d.map === ANY && !map)}
                    label={overview.running ? t("switch") : t("start")}
                    busyLabel={overview.running ? t("switching") : t("starting")}
                    onClick={() => void run(d.id, d.id, { map: d.map === ANY ? map : undefined })}
                  />
                  {d.community ? (
                    <button type="button" className="btn small" onClick={() => useNav.getState().go("tools", `community:${d.community!.model === "Spray" ? "spray" : "mod"}:${d.community!.id}`)}>
                      {t("build.communityPage")}
                    </button>
                  ) : (
                    <>
                      <button type="button" className="btn small" data-testid="prac-publish" onClick={() => useNav.getState().go("tools", `community:publish:drill:${d.id}`)}>
                        {d.published ? t("build.publishUpdate") : t("build.publish")}
                      </button>
                      <ShareButton card={() => drillCard(d)} />
                    </>
                  )}
                  <BusyButton
                    className="btn small danger"
                    busy={busy === `rm:${d.id}`}
                    disabled={busy !== null}
                    label={t("remove")}
                    busyLabel={t("removing")}
                    onClick={async () => {
                      const q = d.community ? t("build.removeCommunityAsk", { name: d.name, author: d.author || t("build.someone") }) : t("build.deleteAsk", { name: d.name });
                      if (await ask(q, { ok: t("remove"), danger: true })) await reply(`rm:${d.id}`, () => deleteDrill(d.id), d.community ? t("build.removed") : t("build.deleted"));
                    }}
                  />
                </div>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
