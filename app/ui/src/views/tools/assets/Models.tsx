// The model browser: the game's models in a list (player models, weapons in hand, carried
// and on the ground, hostages, props) with search, and the picked one in 3D with its skins,
// body parts and animations.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { useNav } from "../../../store";
import { BusyButton, LoadError, Skeleton, Switch, useConfirm, useToast } from "../../../ui";
import { exportPng, getAnimation, getModel, modelTextureUrl, removeModel, useModelInfo, useModels, type ModelItem, type ModelKind } from "./assetsApi";
import { Row, Rows } from "../common";
import { ModelView } from "./ModelView";
import { matches, searchWords } from "../common/search";
import { fmtNumber, serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "assets");

const KINDS = (): [ModelKind | "all", string][] => ([
  ["all", tx("all")],
  ["player", tx("playerModels")],
  ["view", tx("weaponsHand")],
  ["carried", tx("weaponsCarried")],
  ["world", tx("weaponsGround")],
  ["hostage", tx("hostages")],
  ["prop", tx("props")],
]);
const PAGE = 200;

function canDraw3d(): boolean {
  try {
    const c = document.createElement("canvas");
    const gl = c.getContext("webgl2") ?? c.getContext("webgl");
    (gl as WebGL2RenderingContext | null)?.getExtension("WEBGL_lose_context")?.loseContext();
    return !!gl;
  } catch {
    return false;
  }
}

export function Models() {
  const models = useModels();
  const [kind, setKind] = useState<ModelKind | "all">("all");
  const [q, setQ] = useState("");
  const [shown, setShown] = useState(PAGE);
  const [picked, setPicked] = useState<ModelItem | null>(null);

  const needle = q.trim().toLowerCase();
  const list = useMemo(
    () => (models.data ?? []).filter((m) => (kind === "all" || m.kind === kind) && matches(searchWords(needle), m.path, m.name)),
    [models.data, kind, needle],
  );
  useEffect(() => setShown(PAGE), [kind, needle]);
  // start on a player model, like a model viewer would
  useEffect(() => {
    if (!picked && models.data?.length) setPicked(models.data.find((m) => m.kind === "player") ?? models.data[0]);
  }, [models.data, picked]);

  // the model in the 3D view is the one lit up in the list, and in sight (QA4-T2 UX-L1)
  const at = picked ? list.findIndex((m) => m.folder === picked.folder && m.path === picked.path) : -1;
  useEffect(() => {
    if (at >= shown) setShown(Math.ceil((at + 1) / PAGE) * PAGE);
  }, [at, shown]);
  useEffect(() => {
    if (at >= 0) requestAnimationFrame(() => document.querySelector(".assets-list .assets-list-item[aria-pressed='true']")?.scrollIntoView({ block: "nearest" }));
  }, [at]);

  if (models.isLoading) return <Skeleton rows={6} />;
  if (models.error) return <LoadError text={(models.error as Error).message} onRetry={() => models.refetch()} />;

  return (
    <div className="assets-models">
      <div className="panel assets-model-list">
        <input className="search assets-search" type="search" placeholder={tx("searchModels")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tx("searchModels")} />
        <select value={kind} onChange={(e) => setKind(e.target.value as ModelKind | "all")} aria-label={tx("kindModel")}>
          {KINDS().map(([k, label]) => <option key={k} value={k}>{label}</option>)}
        </select>
        <p className="muted assets-count">{tx("modelCount", { count: list.length })}</p>
        <ul className="assets-list" aria-label={tx("models")}>
          {list.slice(0, shown).map((m) => (
            <li key={`${m.folder}/${m.path}`}>
              <button className="assets-list-item" aria-pressed={picked?.folder === m.folder && picked.path === m.path} onClick={() => setPicked(m)} title={`${m.folder}/${m.path}`}>
                <span className="assets-list-name">{m.name}</span>
                <span className="muted assets-list-where">{m.folder}{m.imported ? tx("yours") : ""}</span>
              </button>
            </li>
          ))}
          {list.length > shown && (
            <li><button className="btn assets-more" onClick={() => setShown((n) => n + PAGE)}><Trans t={tx} k="showMoreLeft" vars={{ left: list.length - shown }} /></button></li>
          )}
        </ul>
      </div>
      {picked ? <ModelPanel key={`${picked.folder}/${picked.path}`} item={picked} onRemoved={() => setPicked(null)} /> : (
        <div className="panel"><p className="muted">{tx("noModelsFound")}</p></div>
      )}
    </div>
  );
}

function ModelPanel({ item, onRemoved }: { item: ModelItem; onRemoved: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const webgl = useMemo(canDraw3d, []);
  const [lost, setLost] = useState(0);
  const bundle = useQuery({ queryKey: ["tools", "assets", "model", item.folder, item.path, item.size], queryFn: ({ signal }) => getModel(item, signal), staleTime: Infinity, gcTime: 60_000 });
  const info = useModelInfo(item);
  const [skin, setSkin] = useState(0);
  const [body, setBody] = useState<number[]>([]);
  const [seq, setSeq] = useState(0);
  const [playing, setPlaying] = useState(false);
  // null: the sequence's own setting (idle and run loop, a reload or death plays once)
  const [loopPick, setLoop] = useState<boolean | null>(null);
  const [speed, setSpeed] = useState(1);
  const [wire, setWire] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const b = bundle.data;
  // the animation is fetched once it's wanted (another one picked, or Play)
  const wantAnim = !!b && b.sequences.length > 0 && (seq !== 0 || playing);
  const anim = useQuery({ queryKey: ["tools", "assets", "anim", item.folder, item.path, item.size, seq], queryFn: ({ signal }) => getAnimation(item, seq, signal), enabled: wantAnim, staleTime: Infinity, gcTime: 30_000 });
  useEffect(() => {
    if (b) setBody(b.bodyparts.map(() => 0));
  }, [b]);
  const loop = loopPick ?? b?.sequences[seq]?.loop ?? true;

  const skins = Math.max(1, b?.skins.length ?? 1);
  const triangles = b ? b.draws.filter((d) => (body[d.part] ?? 0) === d.model).reduce((n, d) => n + d.count / 3, 0) : 0;

  const saveTexture = async (i: number) => {
    setBusy(`tex${i}`);
    const r = await exportPng({ kind: "model", folder: item.folder, path: item.path, i });
    setBusy(null);
    if (r.cancelled) return;
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntSavePicture"), true);
    toast(serverText(r, "message") || tx("saved"));
  };
  const remove = async () => {
    if (!(await ask(tx("removeAddedBrowserFile", { name: item.name }), { ok: tx("remove"), danger: true }))) return;
    setBusy("remove");
    const r = await removeModel(item);
    setBusy(null);
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntRemove"), true);
    toast(tx("removed", { name: item.name }));
    await qc.invalidateQueries({ queryKey: ["tools", "assets", "models"] });
    onRemoved();
  };

  return (
    <div className="assets-model">
      <div className="panel assets-stage">
        {!webgl ? (
          <p className="muted">{tx("systemCantShow3d")}</p>
        ) : bundle.isLoading ? (
          <div className="assets-stage-wait"><span className="spinner" aria-hidden /> {tx("readingModel")}</div>
        ) : bundle.error ? (
          <LoadError text={(bundle.error as Error).message} onRetry={() => bundle.refetch()} />
        ) : b ? (
          <ModelView key={lost} item={item} bundle={b} skin={skin} body={body} anim={anim.data ?? null} playing={playing && !!anim.data} loop={loop} speed={speed} onEnded={() => setPlaying(false)} wire={wire} onLost={() => setTimeout(() => setLost((n) => n + 1), 500)} />
        ) : null}
        {anim.isFetching && <span className="spinner assets-stage-busy" aria-label={tx("readingAnimation")} />}
      </div>
      <div className="panel assets-model-side">
        <h3 className="assets-detail-name">{item.name}</h3>
        <p className="muted assets-path">{item.folder}/{item.path}</p>
        {b && (
          <Rows bare>
            {b.sequences.length > 0 && (
              <Row name={tx("animation")} note={anim.error ? (anim.error as Error).message : tx("model", { count: b.sequences.length })} stacked>
                  <select value={seq} onChange={(e) => { setSeq(Number(e.target.value)); setLoop(null); }} aria-label={tx("animation")}>
                    {b.sequences.map((s, i) => <option key={i} value={i}>{s.name || `#${i}`}{s.frames > 1 ? ` (${s.frames})` : ""}</option>)}
                  </select>
                  <div className="assets-anim-row">
                    <button className="btn" onClick={() => setPlaying((v) => !v)} aria-pressed={playing}>{playing ? tx("pause") : tx("play")}</button>
                    <label className="assets-anim-loop" title={b.sequences[seq]?.loop ? tx("animationLoopsGame") : tx("animationPlaysOnceGame")}>
                      <input type="checkbox" checked={loop} onChange={(e) => setLoop(e.target.checked)} /> {tx("loop")}
                    </label>
                    <select value={speed} onChange={(e) => setSpeed(Number(e.target.value))} aria-label={tx("speed")} title={tx("speed")}>
                      {[0.25, 0.5, 1, 2].map((v) => <option key={v} value={v}>{v === 1 ? tx("normalSpeed") : `${v}×`}</option>)}
                    </select>
                  </div>
              </Row>
            )}
            {skins > 1 && (
              <Row name={tx("skin")} note={tx("looks", { count: skins })}>
                <select value={skin} onChange={(e) => setSkin(Number(e.target.value))} aria-label={tx("skin")}>
                  {Array.from({ length: skins }, (_, i) => <option key={i} value={i}><Trans t={tx} k="skinAlt" vars={{ number: i + 1 }} /></option>)}
                </select>
              </Row>
            )}
            {b.bodyparts.map((p, pi) => p.models.length > 1 && (
              <Row key={pi} name={p.name || tx("part", { number: pi + 1 })}>
                <select value={body[pi] ?? 0} onChange={(e) => setBody((old) => old.map((v, k) => (k === pi ? Number(e.target.value) : v)))} aria-label={p.name || tx("part", { number: pi + 1 })}>
                  {p.models.map((m, mi) => <option key={mi} value={mi}>{m.triangles ? m.name || tx("choice", { number: mi + 1 }) : (m.name ? tx("empty", { name: m.name }) : tx("nothingEmpty"))}</option>)}
                </select>
              </Row>
            ))}
            <Row name={tx("wireframe")} note={tx("modelsTriangles")}>
              <Switch on={wire} onChange={setWire} label={tx("wireframe")} />
            </Row>
          </Rows>
        )}
        <dl className="assets-facts">
          <dt>{tx("triangles")}</dt><dd>{b ? fmtNumber(Math.round(triangles)) : "…"}</dd>
          <dt>{tx("bones")}</dt><dd>{b ? b.bones.length : "…"}</dd>
          <dt>{tx("file")}</dt><dd>{tr("common:units.kb", { n: fmtNumber(Math.round(item.size / 1024)) })}</dd>
          {info.data && info.data.maps.length > 0 && (<>
            <dt>{tx("placed")}</dt>
            <dd>
              {info.data.maps.slice(0, 12).map((m, i) => (
                <span key={m}>{i > 0 && ", "}<button className="link" onClick={() => useNav.getState().go("tools", `map:${m}`)}>{m}</button></span>
              ))}
              {info.data.maps.length > 12 && tx("andMoreSuffix", { count: info.data.maps.length - 12 })}
            </dd>
          </>)}
        </dl>
        {b && b.textures.length > 0 && (
          <>
            <h4>{tx("textures")}</h4>
            <ul className="assets-model-tex">
              {b.textures.map((t, i) => (
                <li key={i}>
                  <img src={modelTextureUrl(item, i)} alt="" loading="lazy" />
                  <span className="assets-tile-name" title={t.name}>{t.name}</span>
                  <span className="muted">{t.width} × {t.height}</span>
                  <BusyButton className="btn small" busy={busy === `tex${i}`} label={tx("save")} busyLabel={tx("saving")} onClick={() => saveTexture(i)} />
                </li>
              ))}
            </ul>
          </>
        )}
        {item.imported && (
          <div className="row">
            <BusyButton className="btn danger" busy={busy === "remove"} label={tx("removeModel")} busyLabel={tx("removing")} onClick={remove} />
          </div>
        )}
      </div>
    </div>
  );
}
