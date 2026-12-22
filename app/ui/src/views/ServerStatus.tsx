// A server's Overview opens on whether it's up and how friends get in (ux-b-120, P1): its state as
// the live connection sees it (serverLive.ts), what it's playing, the address to send and whether
// that works from outside this network (Direct or playit.gg on Who can join), who can find it, and
// Copy invite. Your game's Overview has the same answers in its cards (YourGame.tsx).
import { useEffect, useState } from "react";
import { copyText, getJson, isAbort } from "../api";
import { tr } from "../i18n";
import { serverAddress, type Online, type ServerInfo } from "../types";
import { useToast } from "../ui";
import { inviteText, outsideAddress, useGameName, type Direct, type Share } from "./Friends";
import { whoOn } from "./YourGame";

type Tab = "health" | "join";

export function ServerStatus({ s, data, answer, visibility, onTab }: {
  s: ServerInfo;
  data: Online | null;
  /** serverLive.ts: still connecting, or running without answering */
  answer: "connecting" | "quiet" | null;
  /** "Listed on Steam", "Anyone with the address"... */
  visibility: string;
  onTab: (t: Tab) => void;
}) {
  const toast = useToast();
  const game = useGameName();
  const [direct, setDirect] = useState<Direct | null>(null);
  const [share, setShare] = useState<Share | null>(null);
  useEffect(() => {
    if (s.host) return;
    // (both name the open server: X-Target)
    getJson<Direct>("/api/app/direct").then(setDirect).catch((e) => !isAbort(e) && setDirect(null));
    getJson<Share>("/api/share").then((r) => setShare("phase" in r ? r : null)).catch((e) => !isAbort(e) && setShare(null));
  }, [s.id, s.host]);
  const running = s.state === "running";
  const here = serverAddress(s);
  // a Linux server's address is already the internet one
  const outside = s.host ? { address: here, how: "machine" as const } : outsideAddress(share, direct, s.port, s.public_address ? here : null);
  const lanOnly = s.visibility === "lan";
  const addr = lanOnly ? here : outside?.address ?? here;
  // this computer's LAN address couldn't be told (no network, only a VPN or virtual adapters):
  // said plainly, never 127.0.0.1, which friends can't join (linuxfix2-120)
  const unknown = !!s.lan_unknown && addr === here;
  const lanText = s.lan_unknown ? tr("servers:status.lanUnknownShort") : here;
  const pw = s.password ?? "";
  const st = data?.state;
  const trouble = answer === "quiet" || s.state === "crashed" || s.state === "failed";
  const kind = trouble ? "bad" : running && st ? "on" : "";
  const head =
    answer === "quiet" ? tr("servers:status.headQuiet")
    : running && st ? tr("servers:status.headUp", { map: st.map, who: whoOn(st.humans, st.bots), max: st.maxplayers })
    : running ? tr("servers:status.headConnecting")
    : s.state === "crashed" ? tr("servers:status.headCrashed")
    : tr("servers:status.headStopped");
  const note =
    answer === "quiet" ? tr("servers:status.noteQuiet")
    : running && st ? tr("servers:status.noteUp")
    : running ? tr("servers:status.noteConnecting")
    : s.state === "crashed" ? tr("servers:status.noteCrashed")
    : tr("servers:status.noteStopped");
  const reach = lanOnly ? tr("servers:status.reachLan")
    : s.host ? tr("servers:status.reachMachine")
    : outside ? tr(outside.how === "playit" ? "servers:status.reachPlayit" : "servers:status.reachDirect", { lan: lanText })
    : null;
  const copy = (text: string, done: string) => void copyText(text).then((ok) => toast(ok ? done : tr("servers:status.copyFailed"), !ok));
  return (
    <section className={`panel status-card ${kind}`} aria-labelledby="server-status-head" data-testid="server-status">
      <div className="status-head">
        <span className={`status-dot ${kind}`} aria-hidden="true" />
        <div>
          <h3 id="server-status-head">{head}</h3>
          <p className="muted small-note">
            {note}
            {trouble && <> <button type="button" className="link inline" onClick={() => onTab("health")}>{tr("servers:status.toHealth")}</button></>}
          </p>
        </div>
      </div>
      <div className="status-grid">
        <div>
          <span className="status-label">{tr("servers:status.friendsJoin")}</span>
          {unknown
            ? <p className="err-text" data-testid="server-status-address-unknown">{tr("servers:status.lanUnknown", { port: s.port })}</p>
            : <div className="address small" data-testid="server-status-address">{addr}</div>}
          <p className="small-note muted">
            {reach ?? <>{tr("servers:status.reachLanOnly")} <button type="button" className="link inline" onClick={() => onTab("join")}>{tr("servers:status.letThemIn")}</button></>}
          </p>
          {!unknown && (
            <div className="row">
              <button type="button" className="btn primary" onClick={() => copy(inviteText(game, s.name, pw, addr, [], lanOnly), tr("servers:status.copiedInvite"))}>{tr("servers:status.copyInvite")}</button>
              <button type="button" className="btn" onClick={() => copy(addr, tr("servers:status.copiedAddress"))}>{tr("servers:status.copyAddress")}</button>
            </div>
          )}
        </div>
        <div>
          <span className="status-label">{tr("servers:status.whoFinds")}</span>
          <p className="status-value">{visibility}{pw ? tr("servers:status.withPassword", { pw }) : tr("servers:status.noPassword")}</p>
          <p className="small-note muted">
            {tr(s.visibility === "listed" ? "servers:status.listedNote" : lanOnly ? "servers:status.lanNote" : "servers:status.unlistedNote")}
            {s.ls_listed ? ` ${tr("servers:status.lsListed")}` : ""}{" "}
            <button type="button" className="link inline" onClick={() => onTab("join")}>{tr("servers:status.change")}</button>
          </p>
        </div>
      </div>
    </section>
  );
}
