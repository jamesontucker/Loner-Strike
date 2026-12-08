// The order model (orders.rs): bots follow what you ask however you word it, typed or said. An
// optional download, on the Bots page's AI & voice tab and each server's; it works with AI
// Conversation and voice off. One switch for this computer: your game and the servers here. A
// Linux server gets its own copy when its voice is set up (voice.rs).

import { useQuery } from "@tanstack/react-query";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Info, useConfirm, useToast } from "../ui";
import { serverText, tr } from "../i18n";
import { AiConvPanel, ModelLine, size, type Line } from "./SmarterChat";

type Status = { enabled: boolean; downloaded: boolean; local: boolean; size: number; percent: number | null; download_error: string | null; state: "off" | "waiting" | "starting" | "ready" | "failed"; reason: string | null; error?: string };

const KEY = ["orders"];

function line(d: Status): Line {
  if (d.percent != null) return { text: tr("bots:smartChat.turnsOnAfter"), tone: "", spin: true };
  if (d.state === "failed") return { text: tr("bots:orders.notWorking", { reason: d.reason ?? "" }), tone: "err" };
  if (d.state === "ready") return { text: tr("bots:orders.ready"), tone: "ok" };
  if (d.state === "starting") return { text: tr("bots:smartChat.starting"), tone: "", spin: true };
  return { text: d.state === "waiting" ? tr("bots:smartChat.waiting") : tr("bots:smartChat.off"), tone: "" };
}

export function OrderModel({ linux = false }: { linux?: boolean }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run: act, busy } = useActions();
  const q = useQuery({
    queryKey: KEY,
    queryFn: ({ signal }) => getJsonAt<Status>("/api/orders", null, signal),
    refetchInterval: (s) => (s.state.data?.percent != null ? 800 : 4000),
  });
  const d = q.data;
  if (!d) return null;

  const post = (path: string, body: unknown, key: string, saying: string) =>
    act(key, async () => {
      const r = await postJson<Status>(path, body);
      if (r.error) toast(serverText(r), true);
      else queryClient.setQueryData(KEY, r);
    }, saying);
  const set = (enabled: boolean) => post("/api/orders/set", { enabled }, "orders:on", enabled ? tr("bots:orders.turningOn") : tr("bots:orders.turningOff"));
  const toggle = async (v: boolean) => {
    if (v && !d.downloaded && !(await ask(tr("bots:orders.askDownload", { size: size(d.size) }), { ok: tr("bots:smartChat.downloadAndTurnOn") }))) return;
    await set(v);
  };
  const remove = async () => {
    if (!(await ask(tr("bots:orders.removeAsk", { size: size(d.size) }), { ok: tr("bots:smartChat.remove"), danger: true }))) return;
    await post("/api/orders/remove", {}, "orders:rm", tr("bots:smartChat.removingShort"));
  };

  const going = d.percent != null;
  const side = d.local ? (
    <span className="tag">{tr("bots:smartChat.localFile")}</span>
  ) : d.downloaded ? (
    ON_THIS_COMPUTER ? (
      <BusyButton className="btn danger small" busy={busy("orders:rm")} label={tr("bots:smartChat.remove")} busyLabel={tr("bots:smartChat.removingShort")} onClick={remove} />
    ) : (
      <span className="tag ok">{tr("bots:smartChat.downloadedTag")}</span>
    )
  ) : going ? null : (
    <BusyButton className="btn primary small" busy={busy("orders:on")} label={tr("bots:smartChat.downloadSize", { size: size(d.size) })} busyLabel={tr("bots:smartChat.starting")} onClick={() => set(true)} />
  );
  return (
    <section className="settings-group talk-block" aria-label={tr("bots:orders.title")}>
      <h3>
        {tr("bots:orders.title")} <span className="tag">{tr("bots:smartChat.experimental")}</span>
      </h3>
      <p className="muted small-note">
        {tr("bots:orders.note")} <Info text={tr("bots:orders.info")} />
      </p>
      <AiConvPanel
        label={tr("bots:orders.use")}
        on={d.enabled || going}
        switchDisabled={going || busy("orders:on") || busy("orders:rm")}
        onSwitch={toggle}
        status={line(d)}
        percent={d.percent ?? undefined}
        model={
          <ModelLine name={tr("bots:orders.model")} bytes={d.size} needs={tr("bots:orders.needs")} side={side}>
            {!going && d.download_error && <p className="sc-status err">{tr("bots:smartChat.downloadFailed", { reason: d.download_error })}</p>}
          </ModelLine>
        }
        footer={<p className="muted small-note">{linux ? tr("bots:orders.linuxNote") : tr("bots:smartChat.sharedNote")}</p>}
      />
    </section>
  );
}
