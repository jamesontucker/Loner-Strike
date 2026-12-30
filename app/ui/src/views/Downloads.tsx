// The model downloads (2.0 onboarding, downloads.rs / features.rs): the download icon in the top bar
// with its small panel (each download, how far, Pause / Resume, and why one waits), and Settings ›
// Downloads & features (every model's size, Download and Remove in one place).
//
// - The icon shows only while something downloads or waits to: a ring fills as they go, a badge
//   counts what's left. Unfinished downloads carry on by themselves while the app is open.
// - Low on space pauses a download with the reason shown; it carries on once there's room.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { useNav } from "../store";
import { BusyButton, LoadError, SectionHead, Switch, useConfirm, useToast } from "../ui";
import { placeText, serverText, tr, Trans } from "../i18n";
import { size } from "./SmarterChat";
import { setBotsTab } from "./BotTalk";
import { AiSpecs, type Specs } from "./AiSpecs";

export type Wait = { kind: "paused" } | { kind: "retrying" } | { kind: "space"; need: number; free: number; place: string };
/** `key`: the feature a download is one file of ("live": the live lines voice model's two files show
 *  as one, by that id); `cancel`: the panel can cancel it */
export type DlItem = { id: string; label: string; got: number; total: number; percent: number | null; wait: Wait | null; key?: string | null; cancel?: boolean };
export type DlStatus = { items: DlItem[]; percent: number | null; all_paused: boolean; wanted?: string[] };

const KEY = ["downloads"];
const td = (k: string, v?: Record<string, string | number>) => tr(`downloads:${k}`, v);

/** The downloads going now: often while one goes, now and then otherwise. */
export function useDownloads() {
  return useQuery({
    queryKey: KEY,
    enabled: ON_THIS_COMPUTER,
    queryFn: ({ signal }) => getJsonAt<DlStatus>("/api/downloads", null, signal),
    refetchInterval: (q) => ((q.state.data?.items?.length ?? 0) > 0 ? 1000 : 6000),
  });
}

/** Why a download waits, for people. */
export function waitText(w: Wait | null): string {
  if (!w) return "";
  if (w.kind === "paused") return td("paused");
  if (w.kind === "retrying") return td("retrying");
  return td("lowSpace", { need: size(w.need), free: size(w.free), place: placeText(w.place) });
}

/** A feature's one name, the same on every page (Settings › Downloads & features' row) */
const FEATURE_NAME: Record<string, string> = { live: "page.live" };
/** A download's name for people: its feature's name, else what the app called it */
export const dlName = (i: Pick<DlItem, "key" | "label">) => (i.key && FEATURE_NAME[i.key] ? td(FEATURE_NAME[i.key]) : i.label.replace(/^the /, "").replace(/^./, (c) => c.toUpperCase()));

/** Pauses, resumes or cancels a download (its id from /api/downloads: "live" for the live lines
 *  voice model), and brings every page that shows it up to date. Err text, or null. */
export async function downloadAct(what: "pause" | "resume" | "cancel", id?: string): Promise<string | null> {
  const r = await postJson<DlStatus & { error?: string }>(`/api/downloads/${what}`, id ? { id } : {}).catch(() => ({ error: td("failed") }) as DlStatus & { error?: string });
  if (r.items) queryClient.setQueryData(KEY, (old: DlStatus | undefined) => ({ ...r, wanted: what === "cancel" ? r.wanted : (old?.wanted ?? r.wanted) }));
  void queryClient.invalidateQueries({ queryKey: ["botvoice"] });
  void reloadFeatures();
  return r.error ? serverText(r) : null;
}

/** Opens Settings › Downloads & features. */
export const openDownloadsPage = () => useNav.getState().go("settings", "downloads");

/** The top bar's download icon and its panel (the computer only: the downloads are its own). */
export function DownloadsButton() {
  const q = useDownloads();
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const d = q.data;
  const items = d?.items ?? [];
  const wanted = d?.wanted ?? [];
  // (closed by a click outside it or Escape)
  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false);
    const key = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    document.addEventListener("mousedown", down);
    document.addEventListener("keydown", key);
    return () => {
      document.removeEventListener("mousedown", down);
      document.removeEventListener("keydown", key);
    };
  }, [open]);
  if (!ON_THIS_COMPUTER || (!items.length && !wanted.length && !open)) return null;
  const pct = d?.percent ?? 0;
  const low = items.some((i) => i.wait?.kind === "space");
  const label = items.length ? td("buttonLabel", { count: items.length, pct }) : td("buttonWaiting");
  return (
    <div className="dl-wrap" ref={box}>
      <button
        type="button"
        className={`dl-icon${items.length ? "" : " idle"}${low || (items.length > 0 && items.every((i) => i.wait)) ? " warn" : ""}`}
        aria-expanded={open}
        aria-controls="downloads-panel"
        aria-label={label}
        title={label}
        style={{ ["--p" as string]: pct }}
        onClick={() => setOpen((o) => !o)}
      >
        <span className="dl-ring" aria-hidden="true" />
        <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
          <path d="M8 2v8M4.5 6.8 8 10.3l3.5-3.5M3 13.5h10" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
        {items.length > 0 && <span className="dl-badge">{items.length}</span>}
      </button>
      {open && <DownloadsPanel d={d} onClose={() => setOpen(false)} />}
    </div>
  );
}

function DownloadsPanel({ d, onClose }: { d?: DlStatus; onClose: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const items = d?.items ?? [];
  const space = items.find((i) => i.wait?.kind === "space")?.wait ?? null;
  const allPaused = items.length > 0 && items.every((i) => i.wait?.kind === "paused");
  const act = (what: "pause" | "resume" | "cancel", id?: string) =>
    run(`dl:${what}:${id ?? "all"}`, async () => {
      const err = await downloadAct(what, id);
      if (err) toast(err, true);
    }, what === "pause" ? td("pausing") : what === "resume" ? td("resuming") : td("cancelling"));
  const cancel = async (i: DlItem) => {
    if (await ask(td("cancelAsk", { name: dlName(i), got: size(i.got), size: size(i.total) }), { ok: td("cancel"), danger: true })) act("cancel", i.id);
  };
  return (
    <div className="dl-panel" id="downloads-panel" role="dialog" aria-label={td("title")}>
      <div className="row between">
        <h3>{td("title")}</h3>
        <span className="row dl-panel-acts">
          {items.length > 1 && (
            <BusyButton className="link small" busy={busy("dl:pause:all") || busy("dl:resume:all")} label={allPaused ? td("resumeAll") : td("pauseAll")} busyLabel={allPaused ? td("resuming") : td("pausing")} onClick={() => act(allPaused ? "resume" : "pause")} />
          )}
          <button type="button" className="link small" onClick={onClose}>{td("close")}</button>
        </span>
      </div>
      {space && <p className="dl-reason" role="status">{waitText(space)}</p>}
      {!items.length && (d?.wanted?.length ? <p className="muted small">{td("waitingRetry", { list: d.wanted.map((k) => td(`what.${k.split(":")[0]}`)).join(", ") })}</p> : <p className="muted small">{td("nothing")}</p>)}
      <ul className="dl-list">
        {items.map((i) => {
          const paused = i.wait?.kind === "paused";
          const state = i.wait ? (i.wait.kind === "space" ? td("lowSpaceShort") : waitText(i.wait)) : i.total > 0 ? td("of", { pct: i.percent ?? 0, size: size(i.total) }) : td("starting");
          return (
            <li key={i.id} className="dl-item">
              <div className="row between">
                <b>{dlName(i)}</b>
                {i.total > 0 && <span className="muted small">{size(i.total)}</span>}
              </div>
              <progress max={100} value={i.percent ?? 0} aria-label={i.label} />
              <div className="row between small">
                <span className={i.wait ? "muted" : ""}>
                  {!i.wait && <span className="spinner" aria-hidden="true" />}
                  {state}
                </span>
                <span className="row dl-item-acts">
                  <BusyButton className="link small" busy={busy(`dl:pause:${i.id}`) || busy(`dl:resume:${i.id}`)} disabled={busy(`dl:cancel:${i.id}`)} label={paused ? td("resume") : td("pause")} busyLabel={paused ? td("resuming") : td("pausing")} onClick={() => act(paused ? "resume" : "pause", i.id)} />
                  {i.cancel && <BusyButton className="link small danger" busy={busy(`dl:cancel:${i.id}`)} label={td("cancel")} busyLabel={td("cancelling")} onClick={() => cancel(i)} />}
                </span>
              </div>
            </li>
          );
        })}
      </ul>
      <p className="muted small">{td("note")}</p>
      <button type="button" className="link small" onClick={() => (onClose(), openDownloadsPage())}>{td("manage")}</button>
    </div>
  );
}

/** The live lines voice model's download while it waits: "Paused at 7%", low on space, reconnecting */
export const liveWait = (w: Wait, pct: number) => (w.kind === "paused" ? td("pausedAt", { pct }) : w.kind === "space" ? td("lowSpaceShort") : td("retrying"));

/** Pause or Resume, and Cancel, for the live lines voice model's download (Settings › Downloads &
 *  features, and the Bots page): the same download as the panel's */
export function LiveDownloadActs({ paused, percent, bytes }: { paused: boolean; percent: number; bytes: number }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const act = (what: "pause" | "resume" | "cancel") =>
    run(`dl:${what}:live`, async () => {
      const err = await downloadAct(what, "live");
      if (err) toast(err, true);
    }, what === "pause" ? td("pausing") : what === "resume" ? td("resuming") : td("cancelling"));
  const cancel = async () => {
    if (await ask(td("cancelAsk", { name: td("page.live"), got: `${percent}%`, size: size(bytes) }), { ok: td("cancel"), danger: true })) act("cancel");
  };
  const any = busy("dl:pause:live") || busy("dl:resume:live") || busy("dl:cancel:live");
  return (
    <span className="row dl-live-acts">
      <BusyButton className="btn small" busy={busy("dl:pause:live") || busy("dl:resume:live")} disabled={any} label={paused ? td("resume") : td("pause")} busyLabel={paused ? td("resuming") : td("pausing")} onClick={() => act(paused ? "resume" : "pause")} />
      <BusyButton className="btn danger small" busy={busy("dl:cancel:live")} disabled={any} label={td("cancel")} busyLabel={td("cancelling")} onClick={cancel} />
    </span>
  );
}

// ---- Settings › Downloads & features ------------------------------------------------------

type Fit = "rec" | "ok" | "slow";
type Tier = { tier: "light" | "full"; model: string; name: string; size: number; downloaded: boolean; recommended: boolean; slow: boolean; older?: boolean };
type SizeOpt = { size: string; bytes: number; downloaded: boolean; recommended: boolean; slow: boolean };
export type Features = {
  machine: { cores: number; ram: number; gpu: { name: string; vram: number; apple: boolean } | null };
  auto_on: boolean;
  space: { models: { free: number | null; place: string }; game: { free: number | null; place: string } | null };
  ai: { enabled: boolean; supported: boolean; model: string; choice?: { current: string; tiers: Tier[] }; download: { id: string; percent: number; done: boolean; error: string | null } | null };
  orders: { shown: boolean; current: string; sizes: SizeOpt[]; downloaded: boolean; local: boolean; size: number; percent: number | null };
  speech: { supported: boolean; installed: boolean; installing: boolean; progress: number; error: string | null; on: boolean; choice: { size: string; sizes: SizeOpt[] } };
  voices: {
    on: boolean;
    built: boolean;
    pack: { here: boolean; offered: boolean; bytes: number; percent: number | null; /** downloaded, being unpacked */ unpacking?: boolean; error: string | null };
    live: { on: boolean; downloaded: boolean; local: boolean; bytes: number; percent: number | null; wait?: Wait | null; error: string | null; fit: Fit; fit_why: string };
  };
  downloads: DlStatus;
  /** what each AI feature needs and what this computer gets (aispecs.rs) */
  specs?: Specs;
};

export const FEATURES_KEY = ["features"];
/** An answer with every part the pages read. An error's answer ({error}, a 400 comes through as
 *  JSON) or an empty one hasn't: that counts as a failed load, so Setup, Settings › Downloads and
 *  the specs lines see "no answer" (and keep the last good one) instead of reading a part that
 *  isn't there and taking the whole page down */
export function featuresOk(x: unknown): x is Features {
  const f = x as Partial<Features> | null | undefined;
  return !!f && !!f.machine && !!f.space?.models && !!f.ai && !!f.orders?.sizes && !!f.speech?.choice?.sizes && !!f.voices?.pack && !!f.voices?.live;
}
export function useFeatures(hl?: string) {
  return useQuery({
    queryKey: [...FEATURES_KEY, hl ?? ""],
    enabled: ON_THIS_COMPUTER,
    queryFn: async ({ signal }) => {
      const path = `/api/features${hl ? `?hl=${encodeURIComponent(hl)}` : ""}`;
      const f = await getJsonAt<unknown>(path, null, signal);
      if (!featuresOk(f)) throw new Error(`${path}: an answer without its parts`);
      return f;
    },
    refetchInterval: (q) => ((q.state.data?.downloads?.items?.length ?? 0) > 0 ? 1500 : 8000),
  });
}
const reloadFeatures = () => Promise.all([queryClient.invalidateQueries({ queryKey: FEATURES_KEY }), queryClient.invalidateQueries({ queryKey: KEY })]);

/** This computer's parts, for people: threads, memory, and its graphics card (with its own memory). */
export function machineParts(m: Features["machine"]) {
  const ram = m.ram > 0 ? tr("common:units.gb", { n: Math.round(m.ram / 1073741824) }) : "?";
  // (a chip's own graphics report a little memory of their own: MB, not "0 GB")
  const vram = (b: number) => (b < 1073741824 ? tr("common:units.mb", { n: Math.round(b / 1048576) }) : tr("common:units.gb", { n: Math.round(b / 1073741824) }));
  const gpu = m.gpu ? (m.gpu.apple || !m.gpu.vram ? m.gpu.name : `${m.gpu.name} (${vram(m.gpu.vram)})`) : td("page.noCard");
  return { cores: m.cores, ram, gpu };
}

/** "This computer: 16 threads · 32 GB memory · NVIDIA GeForce RTX 3070 (8 GB)" */
export function machineText(m: Features["machine"]): string {
  return td("page.machineGpu", machineParts(m));
}

export function FitTag({ fit }: { fit: Fit }) {
  return <span className={`tag ${fit === "slow" ? "bad" : "ok"}`}>{td(`fit.${fit}`)}</span>;
}

/** Settings › Downloads & features: every model this computer has or can have. `kept`: the
 *  Storage line it took over (mods and maps kept for reinstalling). */
export function DownloadsFeatures({ kept }: { kept?: ReactNode }) {
  const q = useFeatures();
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const d = q.data;
  type R = { error?: string };
  const post = (key: string, path: string, body: unknown, saying: string) =>
    run(key, async () => {
      const r = await postJson<R>(path, body).catch((): R => ({ error: td("failed") }));
      if (r.error) toast(serverText(r), true);
      await reloadFeatures();
    }, saying);
  const removeAsk = async (key: string, text: string, path: string, body: unknown = {}) => {
    if (await ask(text, { ok: td("page.remove"), danger: true })) post(key, path, body, td("page.removing"));
  };
  if (!ON_THIS_COMPUTER) return null;
  if (q.isError && !d) return <LoadError text={td("page.loadFailed")} onRetry={() => q.refetch()} />;
  if (!d) return <div className="panel"><span className="spinner" aria-hidden="true" /> {tr("common:loading")}</div>;
  // (an answer without the parts, an error's, shows this section's own load error: before, the
  // whole Settings page went blank, "This page didn't load")
  if (!d.ai || !d.speech?.choice || !d.orders?.sizes || !d.voices) return <LoadError text={td("page.loadFailed")} onRetry={() => q.refetch()} />;

  const state = (here: boolean, pct: number | null | undefined, extra?: string) =>
    pct != null ? <span className="tag">{td("page.downloading", { pct })}</span> : here ? <span className="tag ok">{td("page.downloaded")}</span> : <span className="tag dim">{extra ?? td("page.notDownloaded")}</span>;
  const tiers = d.ai.choice?.tiers ?? [];
  const tier = tiers.find((t) => t.tier === d.ai.choice?.current) ?? tiers[0];
  const aiPct = d.ai.download && !d.ai.download.done ? d.ai.download.percent : null;
  const speech = d.speech.choice.sizes.find((s) => s.size === d.speech.choice.size);
  const order = d.orders.sizes.find((s) => s.size === d.orders.current);
  const live = d.voices.live;
  const sel = (key: string, label: string, value: string, opts: { v: string; l: string }[], onPick: (v: string) => void, disabled?: boolean) => (
    <select aria-label={label} value={value} disabled={disabled || busy(key)} onChange={(e) => onPick(e.target.value)}>
      {opts.map((o) => (
        <option key={o.v} value={o.v}>{o.l}</option>
      ))}
    </select>
  );
  return (
    <div className="stack-tight downloads-page">
      <p className="muted">{machineText(d.machine)}</p>
      <div className="panel settings-list">
        {d.ai.supported && tier && (
          <div className="row between setting-line dl-row">
            <div>
              <b>{td("page.ai")}</b> {state(!!tier.downloaded, aiPct, tier.older ? td("page.aiOlder") : undefined)} {tier.recommended ? <FitTag fit="rec" /> : tier.slow ? <FitTag fit="slow" /> : null}
              <p className="muted">{td("page.aiNote")} {size(tier.size)}</p>
              <AiSpecs k={tier.tier === "full" ? "ai_full" : "ai_light"} bare />
            </div>
            <div className="row nowrap">
              {sel("feat:ai", td("page.ai"), tier.tier, tiers.map((t) => ({ v: t.tier, l: td("page.size", { name: td(`page.${t.tier}`), size: size(t.size) }) })), (v) => post("feat:ai", "/api/features/get", { ai: v }, td("page.switching")), aiPct != null)}
              {tier.downloaded ? (
                <BusyButton className="btn danger small" busy={busy("feat:ai:rm")} label={td("page.remove")} busyLabel={td("page.removing")} onClick={() => removeAsk("feat:ai:rm", td("page.aiRemoveAsk", { name: tier.name, size: size(tier.size) }), "/api/smartchat/remove", { id: tier.model })} />
              ) : aiPct == null ? (
                <BusyButton className="btn small" busy={busy("feat:ai")} label={td("page.downloadSize", { size: size(tier.size) })} busyLabel={td("page.starting")} onClick={() => post("feat:ai", "/api/features/get", { ai: tier.tier }, td("page.starting"))} />
              ) : null}
            </div>
          </div>
        )}
        {d.speech.supported && speech && (
          <div className="row between setting-line dl-row">
            <div>
              <b>{td("page.speech")}</b> {state(d.speech.installed, d.speech.installing ? Math.round(d.speech.progress * 100) : null)} {speech.recommended ? <FitTag fit="rec" /> : speech.slow ? <FitTag fit="slow" /> : null}
              <p className="muted">{td("page.speechNote")} {size(speech.bytes)}</p>
              <AiSpecs k={speech.size === "small" ? "speech_small" : "speech_base"} bare />
              {d.speech.error && <p className="err-text">{d.speech.error}</p>}
            </div>
            <div className="row nowrap">
              {sel("feat:speech", td("page.speech"), speech.size, d.speech.choice.sizes.map((s) => ({ v: s.size, l: td("page.size", { name: td(`page.${s.size}`), size: size(s.bytes) }) })), (v) => post("feat:speech", "/api/features/get", { speech: v }, td("page.switching")), d.speech.installing)}
              {d.speech.installed ? (
                <BusyButton className="btn danger small" busy={busy("feat:speech:rm")} label={td("page.remove")} busyLabel={td("page.removing")} onClick={() => removeAsk("feat:speech:rm", td("page.speechRemoveAsk"), "/api/voice/uninstall")} />
              ) : !d.speech.installing ? (
                <BusyButton className="btn small" busy={busy("feat:speech")} label={td("page.downloadSize", { size: size(speech.bytes) })} busyLabel={td("page.starting")} onClick={() => post("feat:speech", "/api/features/get", { speech: speech.size }, td("page.starting"))} />
              ) : null}
            </div>
          </div>
        )}
        {d.orders.shown && order && (
          <div className="row between setting-line dl-row">
            <div>
              <b>{td("page.orders")}</b> {state(d.orders.downloaded, d.orders.percent)} {order.recommended ? <FitTag fit="rec" /> : order.slow ? <FitTag fit="slow" /> : null}
              <p className="muted">{td("page.ordersNote")} {size(d.orders.size)}</p>
              <AiSpecs k={order.size === "big" ? "orders_big" : "orders_small"} bare />
            </div>
            <div className="row nowrap">
              {d.orders.sizes.length > 1 && !d.orders.local && sel("feat:orders", td("page.orders"), order.size, d.orders.sizes.map((s) => ({ v: s.size, l: td("page.size", { name: td(`page.${s.size}`), size: size(s.bytes) }) })), (v) => post("feat:orders", "/api/orders/size", { size: v }, td("page.switching")), d.orders.percent != null)}
              {d.orders.local ? null : d.orders.downloaded ? (
                <BusyButton className="btn danger small" busy={busy("feat:orders:rm")} label={td("page.remove")} busyLabel={td("page.removing")} onClick={() => removeAsk("feat:orders:rm", td("page.ordersRemoveAsk", { size: size(d.orders.size) }), "/api/orders/remove")} />
              ) : d.orders.percent == null ? (
                // (removed or turned down: it never comes back by itself, only from here or the AI & voice tab)
                <BusyButton className="btn small" busy={busy("feat:orders")} label={td("page.downloadSize", { size: size(d.orders.size) })} busyLabel={td("page.starting")} onClick={() => post("feat:orders", "/api/orders/get", { yes: true }, td("page.starting"))} />
              ) : null}
            </div>
          </div>
        )}
        <div className="row between setting-line dl-row">
          <div>
            <b>{td("page.pack")}</b> {d.voices.pack.unpacking ? <span className="tag">{td("page.unpacking")}</span> : state(d.voices.pack.here, d.voices.pack.percent, d.voices.pack.offered ? undefined : td("page.packNotYet"))}
            <p className="muted">{td("page.packNote")}{d.voices.pack.bytes > 0 ? ` ${size(d.voices.pack.bytes)}` : ""}</p>
            <AiSpecs k="voices_pack" bare />
            {d.voices.pack.error && <p className="err-text">{d.voices.pack.error}</p>}
          </div>
          {!d.voices.pack.here && d.voices.pack.offered && d.voices.pack.percent == null && (
            <BusyButton className="btn small" busy={busy("feat:pack")} label={d.voices.pack.bytes > 0 ? td("page.downloadSize", { size: size(d.voices.pack.bytes) }) : td("page.download")} busyLabel={td("page.starting")} onClick={() => post("feat:pack", "/api/features/get", { voices: true }, td("page.starting"))} />
          )}
        </div>
        {d.voices.built && (
          <div className="row between setting-line dl-row">
            <div>
              <b>{td("page.live")}</b> {live.percent != null && live.wait ? <span className="tag">{liveWait(live.wait, live.percent)}</span> : state(live.downloaded, live.percent)} <FitTag fit={live.fit} />
              <p className="muted">{td("page.liveNote")} {size(live.bytes)}</p>
              <AiSpecs k="voices_live" bare />
              {live.error && <p className="err-text">{live.error}</p>}
            </div>
            {live.downloaded && !live.local ? (
              <BusyButton className="btn danger small" busy={busy("feat:live:rm")} label={td("page.remove")} busyLabel={td("page.removing")} onClick={() => removeAsk("feat:live:rm", td("page.liveRemoveAsk", { size: size(live.bytes) }), "/api/botvoice/remove")} />
            ) : !live.downloaded && live.percent == null ? (
              <BusyButton className="btn small" busy={busy("feat:live")} label={td("page.downloadSize", { size: size(live.bytes) })} busyLabel={td("page.starting")} onClick={() => post("feat:live", "/api/features/get", { live: true }, td("page.starting"))} />
            ) : live.percent != null ? (
              <LiveDownloadActs paused={live.wait?.kind === "paused"} percent={live.percent} bytes={live.bytes} />
            ) : null}
          </div>
        )}
        {kept}
      </div>
      <div className="panel settings-list">
        <div className="row between setting-line toggle">
          <div>
            <b>{td("page.autoOn")}</b>
            <p className="muted">{td("page.autoOnNote")}</p>
          </div>
          <Switch on={d.auto_on} label={td("page.autoOn")} disabled={busy("feat:auto")} onChange={(v) => post("feat:auto", "/api/features/prefs", { auto_on: v }, td("page.saving"))} />
        </div>
      </div>
      {/* (U-102: the place once, as the link) */}
      <p className="muted">
        <Trans t={(k, v) => tr(`downloads:${k}`, v)} k="page.switchesIn" components={{ bots: <button type="button" className="link inline" onClick={() => (setBotsTab("ai"), useNav.getState().go("bots"))} /> }} />
      </p>
    </div>
  );
}

/** The section on the Settings page (AppSettings.tsx), with its heading. */
export function DownloadsSection({ kept }: { kept?: ReactNode }) {
  return (
    <>
      <SectionHead docs="specs" title={td("page.title")} note={td("page.note")} />
      <DownloadsFeatures kept={kept} />
    </>
  );
}
