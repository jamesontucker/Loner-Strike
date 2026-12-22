// Bot voices: bots say chat lines on the game's voice chat, in invented voices of their own. One block
// on the Bots page's AI & voice tab: the switch with the voice pack's state (it downloads by itself),
// and live lines (opt in): the voice model on this computer for lines the pack doesn't have, its
// download and Remove, where it runs (graphics card or processor) and how fast a line is here.

import { AiSpecs } from "./AiSpecs";
import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Info, Switch, useConfirm, useToast } from "../ui";
import { fmtFixed, fmtLanguage, fmtList, serverText, tr } from "../i18n";
import { AiConvPanel, ModelLine, Progress, size, type Line } from "./SmarterChat";
import { LiveDownloadActs, liveWait, type Wait } from "./Downloads";
import { DocsLink } from "./DocsLink";

type LiveState = "off" | "downloading" | "waiting-pack" | "waiting" | "testing" | "starting" | "measuring" | "ready" | "slow" | "paused" | "card-stopped" | "failed";
export type BvInfo = {
  on: boolean;
  pack: { here: boolean; offered: boolean; voices: number; bytes: number; percent: number | null; /** downloaded, being unpacked */ unpacking?: boolean; error: string | null };
  live: { on: boolean; downloaded: boolean; local: boolean; bytes: number; percent: number | null; wait?: Wait | null; error: string | null; device: "auto" | "cpu"; runsOn: string | null; state: LiveState; reason: string | null; ms: number | null; usableMs?: number; pausedMs?: number | null; page: string };
  built: boolean;
  /** the languages bots speak aloud (ISO codes); bot chat in others is typed */
  spoken?: string[];
  error?: string;
};

const KEY = ["botvoice"];
const reload = () => queryClient.invalidateQueries({ queryKey: KEY });
// (a reply without the parts, {error} or an older app's, is "couldn't load" in the block below,
// not a crash of the whole Bots page from here: the poll reads it before the block does)
const downloading = (d?: BvInfo) => d?.pack?.percent != null || d?.live?.percent != null;

/** This computer's bot voices; faster while something downloads, so its progress moves. */
export function useBotVoices() {
  return useQuery({
    queryKey: KEY,
    queryFn: ({ signal }) => getJsonAt<BvInfo>("/api/botvoice", null, signal),
    refetchInterval: (q) => (downloading(q.state.data) || ["starting", "measuring", "testing"].includes(q.state.data?.live?.state ?? "") ? 1000 : 4000),
  });
}

export const secs = (ms: number) => fmtFixed(ms / 1000, 1);

/** "Bots speak English, Chinese, … aloud": the voice model's languages, named in the app's language and sorted */
export function spokenNote(codes: string[]): string {
  const names = codes.map(fmtLanguage).sort((a, b) => a.localeCompare(b));
  return tr("bots:botVoices.spokenLanguages", { list: fmtList(names) });
}
/** A limit in whole seconds ("3"), else like secs */
export const needSecs = (ms: number) => (ms % 1000 === 0 ? fmtFixed(ms / 1000, 0) : secs(ms));

/** "NVIDIA GeForce RTX 2080 Ti" from ls-tts's "gpu: NVIDIA GeForce RTX 2080 Ti, 9000 MB free" */
const cardName = (runsOn: string | null) => (runsOn?.startsWith("gpu: ") ? runsOn.slice(5).split(",")[0] : null);

function packLine(d: BvInfo): Line {
  const p = d.pack;
  if (!d.on) return { text: tr("bots:botVoices.off"), tone: "" };
  if (p.here) return { text: tr("bots:botVoices.ready", { count: p.voices }), tone: "ok" };
  // (B-W5: the download is in; the ~12,000 files take a while to unpack)
  if (p.unpacking) return { text: tr("bots:botVoices.packUnpacking"), tone: "", spin: true };
  if (p.percent != null) return { text: tr("bots:botVoices.packDownloading", { pct: p.percent, size: size(p.bytes) }), tone: "", spin: true };
  if (p.error) return { text: tr("bots:botVoices.packFailed", { reason: p.error }), tone: "err" };
  if (!p.offered) return { text: tr("bots:botVoices.packNotYet"), tone: "" };
  return { text: tr("bots:botVoices.packWaiting", { size: size(p.bytes) }), tone: "" };
}

/** The live lines' status (a slow computer's is a warning, not an error) */
export type LiveLine = { text: string; tone: "" | "ok" | "warn" | "err"; spin?: boolean };

function liveLine(d: BvInfo): LiveLine {
  const l = d.live;
  const card = cardName(l.runsOn);
  switch (l.state) {
    case "ready":
      return { text: card ? tr("bots:botVoices.liveReadyCard", { card, secs: secs(l.ms ?? 0) }) : tr("bots:botVoices.liveReadyCpu", { secs: secs(l.ms ?? 0) }), tone: "ok" };
    case "slow":
      return { text: tr("bots:botVoices.liveSlow", { secs: secs(l.ms ?? 0), need: needSecs(l.usableMs ?? 3000) }), tone: "warn" };
    case "paused":
      return { text: tr("bots:botVoices.livePaused", { ms: fmtFixed(l.pausedMs ?? 0, 1) }), tone: "warn" };
    case "card-stopped":
      // (the card's voice model stopped mid-game: paused until the game ends, never "too slow")
      return { text: tr("bots:botVoices.liveCardStopped"), tone: "warn" };
    case "testing":
    case "measuring":
      return { text: tr("bots:botVoices.liveTesting"), tone: "", spin: true };
    case "starting":
      return { text: tr("bots:botVoices.liveStarting"), tone: "", spin: true };
    case "waiting":
      return { text: tr("bots:botVoices.liveWaiting"), tone: "" };
    case "downloading":
      // (paused on the downloads panel or here: said so, not "Downloading…")
      return l.wait?.kind === "paused" ? { text: tr("bots:botVoices.liveDownloadPaused"), tone: "" } : { text: tr("bots:botVoices.liveDownloading"), tone: "", spin: true };
    case "waiting-pack":
      return { text: tr("bots:botVoices.liveWaitingPack"), tone: "" };
    case "failed":
      return { text: tr("bots:botVoices.liveFailed", { reason: l.reason ?? "" }), tone: "err" };
    default:
      // (off: what turning it on gets you, and the download it takes)
      return { text: l.downloaded ? tr("bots:botVoices.liveOffHere") : tr("bots:botVoices.liveOff", { size: size(l.bytes) }), tone: "" };
  }
}

/** Your own computer's bot voices, on the Bots page's AI & voice tab. `talk`: the Talk vs type slider
 *  (your game's setting, Bots.tsx), under the pack's switch. */
export function BotVoices({ talk }: { talk?: ReactNode } = {}) {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act, busy } = useActions();
  const q = useBotVoices();
  const d = q.data;

  const frame = (body: ReactNode) => (
    <section className="settings-group talk-block" aria-label={tr("bots:botVoices.title")}>
      <h3>
        {tr("bots:botVoices.title")} <DocsLink to="bot-voices" what={tr("bots:botVoices.title")} />
      </h3>
      <p className="muted small-note">
        {tr("bots:botVoices.note")} <Info text={tr("bots:botVoices.info")} />
      </p>
      {body}
    </section>
  );
  // (an app without bot voices answers nothing it knows: shown as not loaded)
  if (!d?.pack || !d.live) return frame(q.isError || (d && !d.pack) ? <p className="muted">{tr("bots:botVoices.loadFailed")}</p> : <div className="panel talk-loading ai"><p className="muted">{tr("bots:smartChat.loading")}</p></div>);

  const set = (body: Record<string, unknown>, key: string, label: string) =>
    act(`botvoice:${key}`, async () => {
      const r = await postJson<BvInfo>("/api/botvoice/set", body);
      if (r.error) toast(serverText(r), true);
      else if (r.pack && r.live) queryClient.setQueryData(KEY, r);
      else await reload();
    }, label);
  const l = d.live;
  const going = l.percent != null;

  const turnLive = async (v: boolean) => {
    if (v && !l.downloaded && !going && !(await ask(tr("bots:botVoices.askDownload", { size: size(l.bytes) }), { ok: tr("bots:botVoices.downloadAndTurnOn") }))) return;
    // (off while the model downloads cancels the download: asked first, it deletes what it has)
    if (!v && going && !(await ask(tr("downloads:cancelAsk", { name: tr("bots:botVoices.modelName"), got: `${l.percent}%`, size: size(l.bytes) }), { ok: tr("downloads:cancel"), danger: true }))) return;
    set({ live: v }, "live", v ? tr("bots:botVoices.turningOn") : going ? tr("downloads:cancelling") : tr("bots:botVoices.turningOff"));
  };
  const retryPack = () =>
    act("botvoice:pack", async () => {
      const r = await postJson<BvInfo>("/api/botvoice/download", { what: "pack" });
      if (r.error) toast(serverText(r), true);
      await reload();
    }, tr("bots:botVoices.packRetrying"));
  const remove = async () => {
    if (!(await ask(tr("bots:botVoices.removeAsk", { size: size(l.bytes) }), { ok: tr("bots:botVoices.remove"), danger: true }))) return;
    act("botvoice:rm", async () => {
      const r = await postJson<BvInfo>("/api/botvoice/remove", {});
      if (r.error) toast(serverText(r), true);
      else toast(tr("bots:botVoices.removed"));
      await reload();
    }, tr("bots:botVoices.removing"));
  };

  const side = l.downloaded ? (
    l.local ? (
      <span className="tag">{tr("bots:smartChat.localFile")}</span>
    ) : ON_THIS_COMPUTER ? (
      <BusyButton className="btn danger small" busy={busy("botvoice:rm")} label={tr("bots:botVoices.remove")} busyLabel={tr("bots:botVoices.removingShort")} onClick={remove} />
    ) : (
      <span className="tag ok">{tr("bots:smartChat.downloadedTag")}</span>
    )
  ) : null;

  const live = d.on && (
    <div className="panel stack-tight bv-live">
      <div className="row between setting-line toggle talk-head">
        <div>
          <b>{tr("bots:botVoices.live")}</b>
          <p className={`sc-status ${liveLine(d).tone}`} aria-live="polite">
            {liveLine(d).spin && <span className="spinner" aria-hidden="true" />}
            {liveLine(d).text}
            {l.state === "paused" && <> <Info text={tr("bots:botVoices.pausedWhy")} /></>}
          </p>
          {l.state === "slow" && !l.on && (
            <BusyButton className="btn small" busy={busy("botvoice:live")} label={tr("bots:botVoices.testAgain")} busyLabel={tr("bots:botVoices.testing")} onClick={() => set({ live: true }, "live", tr("bots:botVoices.testing"))} />
          )}
        </div>
        <Switch on={l.on} label={tr("bots:botVoices.live")} disabled={!d.built || busy("botvoice:live") || (going && !ON_THIS_COMPUTER)} onChange={turnLive} />
      </div>
      <p className="muted small-note">{d.built ? tr("bots:botVoices.liveNote") : tr("bots:botVoices.notBuilt")}</p>
      {d.built && <AiSpecs k="voices_live" />}
      {(l.on || l.downloaded || going) && (
        <ModelLine name={tr("bots:botVoices.modelName")} bytes={l.bytes} needs={tr("bots:botVoices.needs")} credit={tr("bots:botVoices.credit")} page={l.page} side={side}>
          {going && (
            <div className="row between bv-model-dl">
              <Progress percent={l.percent} text={l.wait?.kind === "paused" ? tr("bots:botVoices.modelPaused", { pct: l.percent, size: size(l.bytes) }) : l.wait ? liveWait(l.wait, l.percent ?? 0) : tr("bots:botVoices.modelDownloading", { pct: l.percent, size: size(l.bytes) })} />
              {ON_THIS_COMPUTER && <LiveDownloadActs paused={l.wait?.kind === "paused"} percent={l.percent ?? 0} bytes={l.bytes} />}
            </div>
          )}
          {!going && l.error && !l.downloaded && (
            <p className="sc-status err">
              {tr("bots:botVoices.modelFailed", { reason: l.error })}{" "}
              <button className="btn small" onClick={() => turnLive(true)}>
                {tr("bots:botVoices.tryAgain")}
              </button>
            </p>
          )}
        </ModelLine>
      )}
      {l.on && (
        <div className="sc-choice">
          <div className="sc-choice-head">
            <b id="bv-device">{tr("bots:botVoices.runOn")}</b>
          </div>
          <div className="sc-choice-list" role="radiogroup" aria-labelledby="bv-device">
            {(["auto", "cpu"] as const).map((v) => (
              <label key={v} className={`sc-choice-opt${l.device === v ? " on" : ""}`}>
                <input type="radio" name="bv-device" value={v} checked={l.device === v} disabled={busy("botvoice:device")} onChange={() => set({ device: v }, "device", tr("bots:botVoices.switching"))} />
                <span className="sc-choice-body">
                  <span className="sc-choice-title">
                    <b>{v === "auto" ? tr("bots:botVoices.deviceAuto") : tr("bots:botVoices.deviceCpu")}</b>
                  </span>
                  <small className="muted">{v === "auto" ? tr("bots:botVoices.deviceAutoNote") : tr("bots:botVoices.deviceCpuNote")}</small>
                </span>
              </label>
            ))}
          </div>
        </div>
      )}
    </div>
  );

  const packStatus = packLine(d);
  return frame(
    <AiConvPanel
      label={tr("bots:botVoices.use")}
      on={d.on}
      switchDisabled={busy("botvoice:on")}
      onSwitch={(v) => set({ on: v }, "on", v ? tr("bots:botVoices.turningOn") : tr("bots:botVoices.turningOff"))}
      status={packStatus}
      percent={d.pack.unpacking ? undefined : d.pack.percent ?? undefined}
      model={
        d.on && !d.pack.here && d.pack.error && d.pack.percent == null ? (
          <div className="row">
            <BusyButton className="btn small" busy={busy("botvoice:pack")} label={tr("bots:botVoices.tryAgain")} busyLabel={tr("bots:botVoices.packRetrying")} onClick={retryPack} />
          </div>
        ) : null
      }
      footer={
        d.on && (talk || live) ? (
          <>
            {!!d.spoken?.length && <p className="muted small-note bv-spoken">{spokenNote(d.spoken)}</p>}
            {talk && (
              <div className="bv-talk">
                {talk}
                {l.state !== "ready" && <p className="muted small-note">{tr("bots:talk.packOnly")}</p>}
              </div>
            )}
            {live}
          </>
        ) : null
      }
    />
  );
}
