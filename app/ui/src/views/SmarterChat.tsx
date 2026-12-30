// AI Conversation: a small model on this computer writes bots' replies.
// One block, the same everywhere it's switched on: your own game (the Bots page's AI & voice
// tab, here) and each server's (ServerChatty.tsx). The block holds the switch, the Light/Full choice (with
// the one recommended for this PC, in the Model row so a new player sees there are two), the model (with
// its download and progress right there), the status, and Try it. Nothing sends you to another page.

import { AiSpecs } from "./AiSpecs";
import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Info, OptionsInfo, Sheet, Switch, useConfirm, useToast } from "../ui";
import { serverText, tr, fmtFixed, fmtLanguage, fmtList, gameDraws, LANGUAGES, useLang } from "../i18n";
import { useAiKeepAlive } from "../aiKeepAlive";
import { DocsLink } from "./DocsLink";
import { OrderFiles } from "./OrderFiles";

export type Model = { id: string; name: string; size: number; speed: string; good_at: string; credit: string; page: string; mode: string; downloaded: boolean; tier?: string; local?: boolean; langs?: string[] };
export type Download = { id: string; percent: number; got?: number; total?: number; done: boolean; error: string | null; turn_on?: string[]; choose?: string[] } | null;
export type Status = { state: "off" | "waiting" | "starting" | "ready" | "failed" | "missing"; reason: string | null; running: string | null; trial: boolean; model_name?: string; why?: string; retry?: { text: string | null } };

/** Why the model isn't working, translated: "{model}: {why}" and when it starts again (status_for) */
export function failReason(s: Pick<Status, "reason" | "model_name" | "why" | "retry">): string {
  if (s.why === undefined) return s.reason ?? "";
  const when = s.retry?.text ? ` ${serverText(s.retry, "text")}` : "";
  return `${s.model_name ?? ""}: ${serverText(s, "why")}${when}`;
}
/** One of the two models to pick from: Light or Full. */
export type TierOption = { tier: "light" | "full"; model: string; name: string; size: number; downloaded: boolean; local?: boolean; recommended: boolean; slow: boolean; older?: boolean };
/** The Light/Full choice for one place (your game, a server): only shown with both there. */
export type Choice = { current: string; tiers: TierOption[]; cores?: number; ram?: number };
/** The tier's older model this computer runs until the tier's newest (`model`) is downloaded (2.0.0's Full v6). */
export type Older = { id: string; name: string; size: number; langs?: string[] } | null;
export type ScInfo = { enabled: boolean; replaced?: boolean; model: string | null; older?: Older; models: Model[]; servers?: string[]; supported: boolean; unsupported_on?: string | null; download: Download; status: Status; choice?: Choice; error?: string };
type Reply = { bot: string; persona: string; mood: string; text?: string | null; rejected?: string | null; ms?: number; error?: string };
export type Line = { text: string; tone: "" | "ok" | "err"; spin?: boolean };

const KEY = ["smartchat"];
const reload = () => queryClient.invalidateQueries({ queryKey: KEY });
const downloading = (d: ScInfo | undefined) => !!d?.download && !d.download.done;

/** This computer's AI Conversation: the model, its download and the shared llama-server.
 *  Faster while a download runs, so its progress moves. */
export function useSmartChat(fast = false, enabled = true) {
  return useQuery({
    queryKey: KEY,
    enabled,
    queryFn: ({ signal }) => getJsonAt<ScInfo>("/api/smartchat", null, signal),
    refetchInterval: (q) => (fast || downloading(q.state.data) ? 800 : 4000),
  });
}

export const size = (b: number) => (b >= 1e9 ? tr("common:units.gb", { n: fmtFixed(b / 1e9, 1) }) : tr("common:units.mb", { n: Math.round(b / 1e6) }));

/** The model your game uses, or the one with this id (a server's pick). */
export const modelInUse = (d: ScInfo, id?: string | null) => d.models.find((m) => m.id === (id ?? d.model)) ?? d.models.find((m) => m.id === d.model) ?? d.models[0];

export const tierName = (t: string) => (t === "full" ? tr("bots:smartChat.tierFull") : tr("bots:smartChat.tierLight"));
const tierNote = (t: string) => (t === "full" ? tr("bots:smartChat.tierFullInfo") : tr("bots:smartChat.tierLightInfo"));

/** Light or Full for one place (`target`: "play" or a server's id), the one recommended for this
 *  PC tagged, with an (i) that says what each is. Picking one that isn't downloaded downloads it
 *  (its progress here) and switches when that's done; `busy` while a pick is being saved.
 *  Nothing when only one model is offered. `machine`: a Linux server's tag says "this server".
 *  `flat`: no rule above it (it heads a row that has its own). */
export function ModelChoice({ choice, target, download, busy, disabled, machine, flat, onPick }: { choice?: Choice; target: string; download?: Download; busy?: boolean; disabled?: boolean; machine?: boolean; flat?: boolean; onPick: (tier: string) => void }) {
  if (!choice || choice.tiers.length < 2) return null;
  const dl = download && !download.done && download.choose?.includes(target) ? download : null;
  const waiting = dl ? choice.tiers.find((t) => t.model === dl.id) : undefined;
  const selected = waiting?.tier ?? choice.current;
  const cur = choice.tiers.find((t) => t.tier === selected);
  const label = tr("bots:smartChat.modelChoice");
  const head = `sc-choice-${target}`;
  return (
    <div className="sc-choice" style={flat ? { borderTop: 0, paddingTop: 0 } : undefined}>
      <div className="sc-choice-head">
        <b id={head}>{label}</b>
        <OptionsInfo name={label} options={choice.tiers.map((t) => ({ value: t.tier, label: tierName(t.tier), note: tierNote(t.tier) }))} current={selected} />
      </div>
      <div className="sc-choice-list" role="radiogroup" aria-labelledby={head}>
        {choice.tiers.map((t) => (
          <label key={t.tier} className={`sc-choice-opt${t.tier === selected ? " on" : ""}`}>
            <input type="radio" name={head} value={t.tier} checked={t.tier === selected} disabled={disabled || busy || !!dl} onChange={() => onPick(t.tier)} />
            <span className="sc-choice-body">
              <span className="sc-choice-title">
                <b>{tierName(t.tier)}</b> <span className="muted">{size(t.size)}</span>
              </span>
              <small>{tierNote(t.tier)}</small>
              {t.recommended && <span className="tag ok">{machine ? tr("bots:smartChat.recommendedServer") : tr("bots:smartChat.recommended")}</span>}
              <small className="muted">{t.local ? tr("bots:smartChat.localFile") : t.downloaded ? tr("bots:smartChat.downloadedTag") : t.older ? tr("bots:smartChat.olderTag") : tr("bots:smartChat.notDownloaded")}</small>
            </span>
          </label>
        ))}
      </div>
      {busy && (
        <p className="sc-status" aria-live="polite">
          <span className="spinner" aria-hidden="true" />
          {tr("bots:smartChat.switching")}
        </p>
      )}
      {dl && waiting && <Progress percent={dl.percent} text={tr("bots:smartChat.switchesAfter", { name: tierName(waiting.tier), pct: dl.percent, size: size(waiting.size) })} />}
      {!busy && cur?.tier === "full" && cur.slow && <p className="sc-status warn">{machine ? tr("bots:smartChat.fullSlowServer") : tr("bots:smartChat.fullSlow")}</p>}
      {/* (a server hosted here: what the pick needs on this computer; your own game shows it by its switch) */}
      {!machine && target !== "play" && <AiSpecs k={selected === "full" ? "ai_full" : "ai_light"} />}
    </div>
  );
}

/** Whether `target` ("play" or a server's id) is waiting for the download to switch it on. */
export const waitsForDownload = (d: ScInfo | undefined, target: string) => downloading(d) && !!d?.download?.turn_on?.includes(target);

function statusLine(s: Status, enabled: boolean): Line {
  if (s.state === "failed") return { text: tr("bots:smartChat.notWorking", { reason: failReason(s) }), tone: "err" };
  if (s.state === "ready") return { text: s.trial && !enabled ? tr("bots:smartChat.readyTrial") : tr("bots:smartChat.ready"), tone: "ok" };
  if (s.state === "starting") return { text: tr("bots:smartChat.starting"), tone: "", spin: true };
  if (s.state === "waiting") return { text: tr("bots:smartChat.waiting"), tone: "" };
  if (s.state === "missing") return { text: tr("bots:smartChat.missing"), tone: "err" };
  return { text: tr("bots:smartChat.off"), tone: "" };
}

/** The block's frame: the switch with its status, the model, and what goes under it. `percent`:
 *  a download's bar along the switch's row (it takes no room of its own). */
export function AiConvPanel(p: { label: string; on: boolean; switchDisabled: boolean; onSwitch: (v: boolean) => void; status: Line; percent?: number; extra?: ReactNode; model: ReactNode; footer?: ReactNode }) {
  return (
    <div className="panel stack-tight ai-conv">
      <div className="row between setting-line toggle talk-head">
        <div>
          <b>{p.label}</b>
          <p className={`sc-status ${p.status.tone}`} aria-live="polite">
            {p.status.spin && <span className="spinner" aria-hidden="true" />}
            {p.status.text}
          </p>
          {p.extra}
        </div>
        <Switch on={p.on} label={p.label} disabled={p.switchDisabled} onChange={p.onSwitch} />
        {p.percent != null && <progress className="talk-bar" max={100} value={p.percent} aria-label={p.status.text} />}
      </div>
      {p.model}
      {p.footer}
    </div>
  );
}

/** One model: name, size and what it needs; `side` holds its button or tag, `children` the
 *  progress and notes under it. */
export function ModelLine({ name, bytes, needs, credit, page, side, children }: { name: string; bytes: number; needs?: string; credit?: string; page?: string; side?: ReactNode; children?: ReactNode }) {
  return (
    <div className="sc-model-block">
      <div className="sc-model">
        <div className="sc-model-info">
          <span>
            <b>{name}</b> <span className="muted">{size(bytes)}</span>
          </span>
          <span className="sc-good">{needs ?? tr("bots:smartChat.needsShort")}</span>
          {credit && (
            <small className="sc-credit">
              {credit}{" "}
              {page && (
                <a href={page} target="_blank" rel="noreferrer">
                  {tr("bots:smartChat.modelPage")}
                </a>
              )}
            </small>
          )}
        </div>
        {side && <div className="row sc-actions">{side}</div>}
      </div>
      {children}
    </div>
  );
}

/** A progress bar with its words under it. */
export function Progress({ percent, text }: { percent: number | null; text: string }) {
  return (
    <div className="sc-progress" aria-live="polite">
      {percent != null ? <progress max={100} value={percent} aria-label={text} /> : null}
      <span className="sc-status">
        {percent == null && <span className="spinner" aria-hidden="true" />}
        {text}
      </span>
    </div>
  );
}

/** The model on this computer, for your game and local servers alike (`id`: a server's pick):
 *  Download with its progress when it isn't here yet, Remove (at the computer) when it is.
 *  `choice` (Light or Full) goes above it. */
export function LocalModel({ d, id, choice, older }: { d: ScInfo; id?: string | null; choice?: ReactNode; older?: Older }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act, busy } = useActions();
  const m = modelInUse(d, id);
  const dl = d.download && d.download.id === m.id ? d.download : null;
  const going = !!dl && !dl.done;
  const download = () =>
    act("smartchat:dl", async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/smartchat/download", { id: m.id });
      if (r.error) toast(serverText(r), true);
      await reload();
    }, tr("bots:smartChat.downloading", { name: m.name }));
  const remove = async () => {
    if (!(await ask(tr("bots:smartChat.removeAskShared", { name: m.name, size: size(m.size) }), { ok: tr("bots:smartChat.remove"), danger: true }))) return;
    act(`smartchat:rm:${m.id}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/smartchat/remove", { id: m.id });
      if (r.error) toast(serverText(r), true);
      else toast(tr("bots:smartChat.removed", { name: m.name }));
      await reload();
    }, tr("bots:smartChat.removing", { name: m.name }));
  };
  const side = m.downloaded ? (
    // (a test build's own file stays; removing one is done at the computer)
    m.local ? (
      <span className="tag">{tr("bots:smartChat.localFile")}</span>
    ) : ON_THIS_COMPUTER ? (
      <BusyButton className="btn danger small" busy={busy(`smartchat:rm:${m.id}`)} label={tr("bots:smartChat.remove")} busyLabel={tr("bots:smartChat.removingShort")} onClick={remove} />
    ) : (
      <span className="tag ok">{tr("bots:smartChat.downloadedTag")}</span>
    )
  ) : going ? null : (
    <BusyButton className="btn primary small" busy={busy("smartchat:dl")} label={tr("bots:smartChat.downloadSize", { size: size(m.size) })} busyLabel={tr("bots:smartChat.starting")} onClick={download} />
  );
  return (
    <>
    {choice}
    <ModelLine name={m.name} bytes={m.size} needs={m.tier === "full" ? tr("bots:smartChat.needsFull") : undefined} credit={m.credit} page={m.page} side={side}>
      {going && <Progress percent={dl!.percent} text={tr("bots:smartChat.downloadingOf", { pct: dl!.percent, size: size(m.size) })} />}
      {dl?.done && dl.error && !m.downloaded && <p className="sc-status err">{tr("bots:smartChat.downloadFailed", { reason: serverText(dl) })}</p>}
      {older && !m.downloaded && !going && <p className="sc-status">{tr("bots:smartChat.olderModel")}</p>}
      <p className="muted small-note">
        {tr("bots:smartChat.sharedNote")}
        {m.downloaded && !ON_THIS_COMPUTER && <> {tr("bots:smartChat.removeOnComputer")}</>}
      </p>
    </ModelLine>
    </>
  );
}

/** Toasts once when a download this page watched ends. */
export function useDownloadDone(d: ScInfo | undefined) {
  const toast = useToast();
  const was = useRef(false);
  const going = downloading(d);
  useEffect(() => {
    if (was.current && !going && d?.download?.done) {
      const m = d.models.find((x) => x.id === d.download!.id);
      if (d.download.error) toast(serverText(d.download), true);
      else toast(tr("bots:smartChat.downloaded", { name: m?.name ?? "" }));
    }
    was.current = going;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [going]);
}

/** Switching on without the model: asks to download it, then switches `target` on when it's
 *  done (the app does that, even if this page closes). False when it wasn't asked for. */
export function useDownloadThenOn() {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act } = useActions();
  return async (d: ScInfo, target: string, id?: string | null) => {
    const m = modelInUse(d, id);
    // (already downloading: it only adds this one to what turns on after)
    if (!downloading(d) && !(await ask(tr("bots:smartChat.askDownload", { name: m.name, size: size(m.size) }), { ok: tr("bots:smartChat.downloadAndTurnOn") }))) return;
    await act(`smartchat:dl:${target}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/smartchat/download", { id: m.id, turn_on: target });
      if (r.error) toast(serverText(r), true);
      await reload();
    }, tr("bots:smartChat.downloading", { name: m.name }));
  };
}

/** Your own game's AI Conversation, on the Bots page's AI & voice tab: the switch with its
 *  status, Light or Full (what each is good at, its size, the one for this PC) and Try it;
 *  the model's download, Remove and the order model's files are folded. */
export function SmarterChat() {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act, busy } = useActions();
  const [trying, setTrying] = useState(false);
  const q = useSmartChat(trying);
  const d = q.data;
  useDownloadDone(d);
  const downloadThenOn = useDownloadThenOn();

  const frame = (body: ReactNode) => (
    <section className="settings-group talk-block" aria-label={tr("bots:smartChat.title")}>
      <h3>
        {tr("bots:smartChat.title")} <DocsLink to="ai-conversation" what={tr("bots:smartChat.title")} />
      </h3>
      <p className="muted small-note">
        {tr("bots:smartChat.note")} <Info text={tr("bots:smartChat.info")} />
      </p>
      {body}
    </section>
  );
  if (!d) return frame(q.isError ? <p className="muted">{tr("bots:smartChat.loadFailed")}</p> : <div className="panel talk-loading ai"><p className="muted">{tr("bots:smartChat.loading")}</p></div>);
  // (a fallback: no llama.cpp build for this computer, a Linux ARM one say; the x86_64 Linux app has one)
  if (!d.supported) return frame(<p className="muted">{tr(d.unsupported_on === "linux" ? "bots:smartChat.unsupportedLinux" : "bots:smartChat.unsupported")}</p>);

  const m = modelInUse(d);
  const pending = waitsForDownload(d, "play");
  const dl = d.download && d.download.id === m.id ? d.download : null;
  // (the tier's older model runs until its newest is downloaded: 2.0.0's Full v6 until v8)
  const older = d.older ?? null;
  // (updating from it: the older model's own state, and the Light/Full choice shows the download)
  const status: Line = pending && !older
    ? { text: tr("bots:smartChat.turnsOnAfter"), tone: "", spin: true }
    : dl?.done && dl.error && !m.downloaded
      ? { text: tr("bots:smartChat.downloadFailed", { reason: serverText(dl) }), tone: "err" }
      : d.replaced
        ? { text: tr("bots:smartChat.replaced", { size: size(m.size) }), tone: "" }
        : statusLine(d.status, d.enabled);
  const tier = d.choice?.tiers.find((t) => t.tier === d.choice!.current);
  const hasChoice = (d.choice?.tiers.length ?? 0) > 1;
  const runs = m.downloaded || !!older;
  const going = !!dl && !dl.done;
  // on without the tier's newest model: its download (Settings › Downloads & features' own) right by the status
  const offer = d.enabled && !pending && !m.downloaded && !m.local && !going && (!!older || d.status.state === "missing");
  const getIt = () =>
    act("smartchat:update", async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/features/get", { ai: m.tier ?? d.choice?.current ?? "light" });
      if (r.error) toast(serverText(r), true);
      await Promise.all([reload(), queryClient.invalidateQueries({ queryKey: ["features"] })]);
    }, tr("bots:smartChat.downloading", { name: m.name }));
  const extra = offer ? (
    <div className="row sc-update">
      {older && <span className="muted small-note">{tr("bots:smartChat.olderModel")}</span>}
      <BusyButton className="btn primary small" busy={busy("smartchat:update")} label={older ? tr("bots:smartChat.updateSize", { size: size(m.size) }) : tr("bots:smartChat.downloadSize", { size: size(m.size) })} busyLabel={tr("bots:smartChat.downloadingShort")} onClick={getIt} />
    </div>
  ) : going && older && !hasChoice ? (
    <Progress percent={dl!.percent} text={tr("bots:smartChat.switchesAfter", { name: m.name, pct: dl!.percent, size: size(m.size) })} />
  ) : null;

  const pick = async (tier: string) => {
    // (one that isn't here yet is a download: asked first, so a curious click doesn't start 1.3 GB; one
    // whose older model is here switches at once)
    const t = d.choice?.tiers.find((x) => x.tier === tier);
    if (t && !t.downloaded && !t.local && !t.older && !(await ask(tr("bots:smartChat.pickAsk", { name: tierName(t.tier), size: size(t.size) }), { ok: tr("bots:smartChat.downloadSize", { size: size(t.size) }) }))) return;
    await act("smartchat:pick", async () => {
      const r = await postJson<ScInfo>("/api/smartchat/set", { model: tier });
      if (r.error) toast(serverText(r), true);
      else queryClient.setQueryData(KEY, r);
      await reload();
    }, tr("bots:smartChat.switching"));
  };

  const toggle = (v: boolean) => {
    if (v && !runs) return downloadThenOn(d, "play");
    act("smartchat:on", async () => {
      const r = await postJson<ScInfo>("/api/smartchat/set", { enabled: v });
      if (r.error) toast(serverText(r), true);
      else queryClient.setQueryData(KEY, r);
    }, v ? tr("bots:smartChat.turningOn") : tr("bots:smartChat.turningOff"));
  };

  return frame(
    <>
      <AiConvPanel
        label={tr("bots:smartChat.use")}
        on={d.enabled || pending}
        switchDisabled={pending || busy("smartchat:on") || busy("smartchat:dl:play")}
        onSwitch={toggle}
        status={status}
        percent={pending && !older ? d.download?.percent : undefined}
        extra={extra}
        model={
          <div className="row between setting-line">
            <div style={{ flex: 1 }}>
              {hasChoice ? (
                <ModelChoice choice={d.choice} target="play" download={d.download} busy={busy("smartchat:pick")} flat onPick={pick} />
              ) : (
                <>
                  <b>{tr("bots:smartChat.model")}</b>
                  <p className="muted">
                    {tier ? tierName(tier.tier) : m.name} ({size((tier ?? m).size)}) · {(tier ?? m).local ? tr("bots:smartChat.localFile") : (tier ?? m).downloaded ? tr("bots:smartChat.downloadedTag") : older ? tr("bots:smartChat.olderTag") : tr("bots:smartChat.notDownloaded")}
                  </p>
                </>
              )}
              <AiSpecs k={(tier?.tier ?? m.tier) === "full" ? "ai_full" : "ai_light"} bare />
              <ModelLangs langs={older?.langs ?? m.langs} />
            </div>
            <button className="btn" disabled={!runs} onClick={() => setTrying(true)}>
              {tr("bots:smartChat.tryIt")}
            </button>
          </div>
        }
        footer={
          <>
            <details className="advanced">
              <summary>{tr("bots:smartChat.modelAndDownload")}</summary>
              <LocalModel d={d} older={older} />
              <OrderFiles at="ai" />
            </details>
            <p className="muted small-note">{tr("bots:smartChat.playNote")}</p>
          </>
        }
      />
      {trying && <TryIt info={d} onClose={() => setTrying(false)} />}
    </>,
  );
}

/** The languages the model writes (bots answer in the one a player wrote in, when it's one of them);
 *  on Linux with the app in Chinese, Japanese or Korean, that the Linux game can't show that chat. */
export function ModelLangs({ langs }: { langs?: string[] }) {
  const lang = useLang((s) => s.lang);
  if (!langs?.length) return null;
  // (Intl names Chinese by its script, as the catalog's zh-CN / zh-TW mean it)
  const name = (c: string) => fmtLanguage(c === "zh-CN" ? "zh-Hans" : c === "zh-TW" ? "zh-Hant" : c);
  const meta = LANGUAGES[lang];
  const noCjk = meta?.gameText === "windows" && !gameDraws(meta);
  return (
    <>
      <p className="muted small-note sc-langs">{langs.length === 1 && langs[0] === "en" ? tr("bots:smartChat.writesEnglishOnly") : tr("bots:smartChat.writesLangs", { list: fmtList(langs.map(name)) })}</p>
      {noCjk && <p className="muted small-note sc-langs">{tr("bots:smartChat.linuxNoCjk")}</p>}
    </>
  );
}

/** Type a message, see what three sample bots would say, without a game running. */
export function TryIt({ info, onClose }: { info: ScInfo; onClose: () => void }) {
  const toast = useToast();
  const have = info.models.filter((m) => m.downloaded);
  const [model, setModel] = useState(have.find((m) => m.id === (info.older?.id ?? info.model))?.id ?? have[0]?.id ?? "");
  const [text, setText] = useState("");
  const [replies, setReplies] = useState<Reply[] | null>(null);
  const [asking, setAsking] = useState(false);
  const field = useRef<HTMLInputElement>(null);

  // the server runs while the sheet is open (said again every 20 s), and stops when it closes (or after
  // two minutes with the window minimized or hidden: aiKeepAlive.ts)
  useAiKeepAlive(
    true,
    model,
    (r) => {
      if (r.error) toast(serverText(r), true);
      reload();
    },
    reload,
  );

  const s = info.status;
  const ready = s.state === "ready" && s.running === model;
  const failed = s.state === "failed";

  const send = async () => {
    const m = text.trim();
    if (!m || asking) return;
    setAsking(true);
    try {
      const r = await postJson<{ replies?: Reply[]; error?: string }>("/api/smartchat/try", { message: m });
      if (r.error) toast(serverText(r), true);
      else setReplies(r.replies ?? []);
    } catch {
      toast(tr("bots:smartChat.unreachable"), true);
    } finally {
      setAsking(false);
      field.current?.focus();
    }
  };

  return (
    <Sheet className="sheet wide" label={tr("bots:smartChat.tryTitle")} onClose={onClose}>
      <div className="sheet-body stack-tight">
        <h2>{tr("bots:smartChat.tryTitle")}</h2>
        <p className="muted">{tr("bots:smartChat.tryNote")}</p>
        {have.length > 1 && (
          <label className="row">
            {tr("bots:smartChat.model")}
            <select value={model} onChange={(e) => setModel(e.target.value)} disabled={asking}>
              {have.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <p className={`sc-status ${failed ? "err" : ready ? "ok" : ""}`} aria-live="polite">
          {failed ? (
            tr("bots:smartChat.notWorkingShort", { reason: failReason(s) })
          ) : ready ? (
            tr("bots:smartChat.readyShort")
          ) : (
            <>
              <span className="spinner" aria-hidden="true" />
              {tr("bots:smartChat.loadingModel")}
            </>
          )}
        </p>
        <form
          className="row"
          onSubmit={(e) => {
            e.preventDefault();
            send();
          }}
        >
          <input
            ref={field}
            className="search full"
            maxLength={120}
            placeholder={tr("bots:smartChat.messagePlaceholder")}
            aria-label={tr("bots:smartChat.yourMessage")}
            value={text}
            onChange={(e) => setText(e.target.value)}
            autoFocus
          />
          <BusyButton type="submit" className="btn primary" busy={asking} disabled={!ready || !text.trim()} label={tr("bots:smartChat.send")} busyLabel={tr("bots:smartChat.asking")} />
        </form>
        {replies && (
          <div className="sc-replies">
            {replies.map((r) => (
              <div key={r.bot} className="sc-reply">
                <div className="sc-who">
                  <b>{r.bot}</b>
                  <small className="muted">
                    {r.persona}, {r.mood}
                  </small>
                </div>
                {r.text ? (
                  <p className="sc-line">{r.text}</p>
                ) : (
                  <p className="muted">
                    {r.error ?? tr("bots:smartChat.nothingUsable")}
                    {r.rejected && <small className="sc-rejected">{tr("bots:smartChat.itWrote", { text: r.rejected })}</small>}
                  </p>
                )}
                {r.ms != null && <small className="muted">{tr("common:units.sec", { n: fmtFixed(r.ms / 1000, 1) })}</small>}
              </div>
            ))}
          </div>
        )}
        <div className="row">
          <button className="btn" onClick={onClose}>
            {tr("bots:smartChat.done")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}
