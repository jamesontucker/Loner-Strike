// The order model's files (orders.rs). It has no switch and no name: it comes with bot voice
// commands or AI Conversation, in the size for this computer. One line in the folded model section
// (its size, Remove; small or big, once there are both), and one question for someone who had either before it came with them.

import { AiSpecs } from "./AiSpecs";
import { useQuery } from "@tanstack/react-query";
import { useEffect } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, OptionsInfo, useConfirm, useToast } from "../ui";
import { serverText, tr } from "../i18n";
import { size } from "./SmarterChat";

type Size = { size: string; bytes: number; downloaded: boolean; recommended: boolean; slow: boolean };
type Status = { current: string; sizes: Size[]; shown: boolean; downloaded: boolean; local: boolean; size: number; percent: number | null; place: "voice" | "ai"; ask: boolean; runsOn?: string | null; error?: string };

const KEY = ["orders"];
const useOrders = () =>
  useQuery({
    queryKey: KEY,
    enabled: ON_THIS_COMPUTER,
    queryFn: ({ signal }) => getJsonAt<Status>("/api/orders", null, signal),
    refetchInterval: (q) => (q.state.data?.percent != null ? 800 : 10000),
  });

function usePost() {
  const toast = useToast();
  const { run, busy } = useActions();
  const post = (path: string, body: unknown, saying: string) =>
    run("orders", async () => {
      const r = await postJson<Status>(path, body);
      if (r.error) toast(serverText(r), true);
      else queryClient.setQueryData(KEY, r);
    }, saying);
  return { post, busy: busy("orders") };
}

/** The line, where it belongs (`at`): in the voice section when that's installed, else in AI Conversation's. */
export function OrderFiles({ at }: { at: "voice" | "ai" }) {
  const ask = useConfirm();
  const { post, busy } = usePost();
  const d = useOrders().data;
  if (!d?.shown || d.place !== at) return null;
  const remove = async () => {
    if (await ask(tr("bots:orderFiles.removeAsk", { size: size(d.size) }), { ok: tr("bots:smartChat.remove"), danger: true })) post("/api/orders/remove", {}, tr("bots:smartChat.removingShort"));
  };
  const name = (k: string) => (k === "big" ? tr("bots:orderFiles.big") : tr("bots:orderFiles.small"));
  const label = tr("bots:orderFiles.choice");
  const cur = d.sizes.find((s) => s.size === d.current);
  const pick = async (s: Size) => {
    if (!s.downloaded && !(await ask(tr("bots:orderFiles.sizeAsk", { name: name(s.size), size: size(s.bytes) }), { ok: tr("bots:smartChat.downloadSize", { size: size(s.bytes) }) }))) return;
    post("/api/orders/size", { size: s.size }, tr("bots:smartChat.switching"));
  };
  return (
    <>
      <div className="row between setting-line">
        <p className="muted small-note">
          {tr(d.local ? "bots:orderFiles.lineLocal" : "bots:orderFiles.line", { size: size(d.size) })} {d.percent != null && tr("bots:orderFiles.downloading", { pct: d.percent })}
          {d.runsOn && " " + (d.runsOn.startsWith("gpu") ? tr("bots:orderFiles.onCard", { card: d.runsOn.replace(/^gpu:\s*/, "").split(",")[0] }) : tr("bots:orderFiles.onCpu"))}
        </p>
        {d.local || d.percent != null ? null : d.downloaded ? (
          <BusyButton className="btn danger small" busy={busy} label={tr("bots:smartChat.remove")} busyLabel={tr("bots:smartChat.removingShort")} onClick={remove} />
        ) : (
          <BusyButton className="btn small" busy={busy} label={tr("bots:smartChat.downloadSize", { size: size(d.size) })} busyLabel={tr("bots:smartChat.starting")} onClick={() => post("/api/orders/get", { yes: true }, tr("bots:smartChat.starting"))} />
        )}
      </div>
      <AiSpecs k={d.current === "big" ? "orders_big" : "orders_small"} />
      {d.sizes.length > 1 && !d.local && (
        <div className="sc-choice">
          <div className="sc-choice-head">
            <b id="order-size">{label}</b>
            <OptionsInfo name={label} current={d.current} options={d.sizes.map((s) => ({ value: s.size, label: name(s.size), note: s.size === "big" ? tr("bots:orderFiles.bigInfo") : tr("bots:orderFiles.smallInfo") }))} />
          </div>
          <div className="sc-choice-list" role="radiogroup" aria-labelledby="order-size">
            {d.sizes.map((s) => (
              <label key={s.size} className={`sc-choice-opt${s.size === d.current ? " on" : ""}`}>
                <input type="radio" name="order-size" value={s.size} checked={s.size === d.current} disabled={busy || d.percent != null} onChange={() => pick(s)} />
                <span className="sc-choice-body">
                  <span className="sc-choice-title">
                    <b>{name(s.size)}</b> <span className="muted">{size(s.bytes)}</span>
                  </span>
                  {s.recommended && <span className="tag ok">{tr("bots:smartChat.recommended")}</span>}
                  <small className="muted">{s.downloaded ? tr("bots:smartChat.downloadedTag") : tr("bots:smartChat.notDownloaded")}</small>
                </span>
              </label>
            ))}
          </div>
          {cur?.slow && <p className="sc-status warn">{tr("bots:orderFiles.slow")}</p>}
        </div>
      )}
    </>
  );
}

let asked = false;
/** Once ever, on the AI & voice tab: voice or AI Conversation is here from before, and this isn't. */
export function OrderAsk() {
  const ask = useConfirm();
  const { post } = usePost();
  const d = useOrders().data;
  useEffect(() => {
    if (!d?.ask || asked) return;
    asked = true;
    void (async () => {
      const yes = !!(await ask(tr("bots:orderFiles.ask", { size: size(d.size) }), { ok: tr("bots:smartChat.downloadSize", { size: size(d.size) }) }));
      post("/api/orders/get", { yes }, tr("bots:smartChat.starting"));
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [d?.ask]);
  return null;
}
