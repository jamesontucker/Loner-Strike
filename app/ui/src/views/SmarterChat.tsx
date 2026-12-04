// AI Conversation (experimental): a small model on this computer writes bots' replies.
// The Bots page's section: models to download, the switch, and a Try it sheet.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Info, SectionHead, Sheet, Switch, useConfirm, useToast } from "../ui";
import { serverText, tr, fmtFixed } from "../i18n";
import { useNav } from "../store";

type Model = { id: string; name: string; size: number; speed: string; good_at: string; credit: string; page: string; mode: string; downloaded: boolean };
type Download = { id: string; percent: number; done: boolean; error: string | null } | null;
type Status = { state: "off" | "waiting" | "starting" | "ready" | "failed"; reason: string | null; running: string | null; trial: boolean };
type ScInfo = { enabled: boolean; model: string | null; models: Model[]; supported: boolean; download: Download; status: Status; error?: string };
type Reply = { bot: string; persona: string; mood: string; text?: string | null; rejected?: string | null; ms?: number; error?: string };

const KEY = ["smartchat"];
const reload = () => queryClient.invalidateQueries({ queryKey: KEY });

function useSmartChat(fast: boolean) {
  return useQuery({
    queryKey: KEY,
    queryFn: ({ signal }) => getJsonAt<ScInfo>("/api/smartchat", null, signal),
    refetchInterval: fast ? 800 : 4000,
  });
}

const size = (b: number) => (b >= 1e9 ? tr("common:units.gb", { n: fmtFixed(b / 1e9, 1) }) : tr("common:units.mb", { n: Math.round(b / 1e6) }));

function statusLine(s: Status, enabled: boolean): { text: string; tone: "" | "ok" | "err" } {
  if (s.state === "failed") return { text: tr("bots:smartChat.notWorking", { reason: s.reason ?? "" }), tone: "err" };
  if (s.state === "ready") return { text: s.trial && !enabled ? tr("bots:smartChat.readyTrial") : tr("bots:smartChat.ready"), tone: "ok" };
  if (s.state === "starting") return { text: tr("bots:smartChat.starting"), tone: "" };
  if (s.state === "waiting") return { text: tr("bots:smartChat.waiting"), tone: "" };
  return { text: tr("bots:smartChat.off"), tone: "" };
}

export function SmarterChat() {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act, busy } = useActions();
  const [trying, setTrying] = useState(false);
  const anyBusy = busy("smartchat:dl");
  const q = useSmartChat(anyBusy || trying);
  const d = q.data;
  // opened from a server's "Get the model" button: this section comes into view
  const focus = useNav((s) => s.focus);
  const sectionRef = useRef<HTMLElement>(null);
  useEffect(() => {
    if (focus !== "aiConversation" || !sectionRef.current) return;
    useNav.getState().clearFocus();
    sectionRef.current.scrollIntoView({ block: "start", behavior: "smooth" });
  }, [focus, d]);

  const head = (
    <SectionHead
      title={tr("bots:smartChat.title")}
      note={
        <>
          <span className="tag">{tr("bots:smartChat.experimental")}</span> {tr("bots:smartChat.note")}
          <Info text={tr("bots:smartChat.info")} />
        </>
      }
    />
  );
  if (!d) {
    return (
      <section ref={sectionRef}>
        {head}
        <p className="muted">{q.isError ? tr("bots:smartChat.loadFailed") : tr("bots:smartChat.loading")}</p>
      </section>
    );
  }
  if (!d.supported) {
    return (
      <section ref={sectionRef}>
        {head}
        <p className="muted">{tr("bots:smartChat.unsupported")}</p>
      </section>
    );
  }

  const have = d.models.filter((m) => m.downloaded);
  const dl = d.download;
  const status = statusLine(d.status, d.enabled);

  const set = (body: { enabled?: boolean; model?: string }, key: string, label: string) =>
    act(key, async () => {
      const r = await postJson<ScInfo>("/api/smartchat/set", body);
      if (r.error) toast(serverText(r), true);
      else queryClient.setQueryData(KEY, r);
    }, label);

  const download = (m: Model) =>
    act("smartchat:dl", async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/smartchat/download", { id: m.id });
      if (r.error) return toast(serverText(r), true);
      // follow it to the end (the page may close meanwhile; the download carries on)
      let misses = 0;
      for (;;) {
        await new Promise((res) => setTimeout(res, 800));
        let info: ScInfo;
        try {
          info = await getJsonAt<ScInfo>("/api/smartchat", null);
          misses = 0;
        } catch {
          if (++misses >= 10) return toast(tr("bots:smartChat.lostDownload"), true);
          continue;
        }
        queryClient.setQueryData(KEY, info);
        const x = info.download;
        if (!x || x.id !== m.id) return;
        if (x.done) return x.error ? toast(serverText(x), true) : toast(tr("bots:smartChat.downloaded", { name: m.name }));
      }
    }, tr("bots:smartChat.downloading", { name: m.name }));

  const remove = async (m: Model) => {
    if (!(await ask(tr("bots:smartChat.removeAsk", { name: m.name, size: size(m.size) }), { ok: tr("bots:smartChat.remove"), danger: true }))) return;
    act(`smartchat:rm:${m.id}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/smartchat/remove", { id: m.id });
      if (r.error) toast(serverText(r), true);
      else toast(tr("bots:smartChat.removed", { name: m.name }));
      await reload();
    }, tr("bots:smartChat.removing", { name: m.name }));
  };

  return (
    <section ref={sectionRef}>
      {head}
      <div className="panel stack-tight">
        <div className="row between setting-line toggle">
          <div>
            <b>{tr("bots:smartChat.use")}</b>
            <p className="muted">{have.length ? tr("bots:smartChat.useNote") : tr("bots:smartChat.downloadFirst")}</p>
          </div>
          <Switch on={d.enabled} label={tr("bots:smartChat.use")} disabled={!have.length || busy("smartchat:on")} onChange={(v) => set({ enabled: v }, "smartchat:on", v ? tr("bots:smartChat.turningOn") : tr("bots:smartChat.turningOff"))} />
        </div>
        <div className="row between setting-line">
          <p className={`sc-status ${status.tone}`} aria-live="polite">
            {d.status.state === "starting" && <span className="spinner" aria-hidden="true" />}
            {status.text}
          </p>
          <button className="btn" disabled={!have.length} onClick={() => setTrying(true)}>
            {tr("bots:smartChat.tryIt")}
          </button>
        </div>
        <p className="muted small-note">{tr("bots:smartChat.needs")}</p>
        <ul className="sc-models" aria-label={tr("bots:smartChat.models")}>
          {d.models.map((m) => {
            const mine = dl && dl.id === m.id && !dl.done;
            const chosen = d.model === m.id && m.downloaded;
            return (
              <li key={m.id} className={`sc-model${chosen ? " chosen" : ""}`}>
                <label className="sc-pick">
                  <input
                    type="radio"
                    name="smartchat-model"
                    checked={chosen}
                    disabled={!m.downloaded || busy("smartchat:model")}
                    onChange={() => set({ model: m.id }, "smartchat:model", tr("bots:smartChat.switching", { name: m.name }))}
                  />
                  <span>
                    <b>{m.name}</b> <span className="muted">{size(m.size)} · {m.speed}</span>
                    {(m.mode === "trained" || chosen) && (
                      <span className="sc-tags">
                        {m.mode === "trained" && <span className="tag">{tr("bots:smartChat.recommended")}</span>}
                        {chosen && <span className="tag sc-using">{tr("bots:smartChat.inUse")}</span>}
                      </span>
                    )}
                    <span className="sc-good">{m.good_at}</span>
                    <small className="sc-credit">
                      {m.credit}{" "}
                      <a href={m.page} target="_blank" rel="noreferrer">
                        {tr("bots:smartChat.modelPage")}
                      </a>
                    </small>
                  </span>
                </label>
                <div className="row sc-actions">
                  {m.downloaded ? (
                    // (removing a model is done at the computer)
                    ON_THIS_COMPUTER && <BusyButton className="btn danger small" busy={busy(`smartchat:rm:${m.id}`)} label={tr("bots:smartChat.remove")} busyLabel={tr("bots:smartChat.removingShort")} onClick={() => remove(m)} />
                  ) : (
                    <BusyButton
                      className="btn small"
                      busy={!!mine}
                      disabled={anyBusy}
                      label={tr("bots:smartChat.download")}
                      busyLabel={tr("bots:smartChat.downloadingPct", { pct: mine ? dl!.percent : 0 })}
                      onClick={() => download(m)}
                    />
                  )}
                </div>
              </li>
            );
          })}
        </ul>
        {!ON_THIS_COMPUTER && have.length > 0 && <p className="muted small-note">{tr("bots:smartChat.removeOnComputer")}</p>}
      </div>
      {trying && <TryIt info={d} onClose={() => setTrying(false)} />}
    </section>
  );
}

/** Type a message, see what three sample bots would say, without a game running. */
function TryIt({ info, onClose }: { info: ScInfo; onClose: () => void }) {
  const toast = useToast();
  const have = info.models.filter((m) => m.downloaded);
  const [model, setModel] = useState(have.find((m) => m.id === info.model)?.id ?? have[0]?.id ?? "");
  const [text, setText] = useState("");
  const [replies, setReplies] = useState<Reply[] | null>(null);
  const [asking, setAsking] = useState(false);
  const field = useRef<HTMLInputElement>(null);

  // the server runs while the sheet is open (said again every 20 s), and stops when it closes
  useEffect(() => {
    let live = true;
    const start = () =>
      postJson<{ error?: string }>("/api/smartchat/try/start", { model })
        .then((r) => {
          if (r.error && live) toast(serverText(r), true);
          reload();
        })
        .catch(() => null);
    start();
    const t = window.setInterval(start, 20000);
    return () => {
      live = false;
      clearInterval(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [model]);
  useEffect(
    () => () => {
      postJson("/api/smartchat/try/stop", {})
        .catch(() => null)
        .then(reload);
    },
    [],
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
            tr("bots:smartChat.notWorkingShort", { reason: s.reason ?? "" })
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
