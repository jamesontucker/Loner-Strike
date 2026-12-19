// Co-op Career, the host's side (v8 mockups 1, 4, 5, 8, 10): Career > Settings > Co-op (friends,
// invites, how friends reach this computer, the night's rules, balance, votes and suggestions)
// and the ready check on tonight's card. Everything goes to /api/career/:id/coop (coop/mod.rs).
import { useCallback, useEffect, useState } from "react";
import { copyText, getJson, isSignedOut, postJson, SIGNED_OUT, useActions, ON_THIS_COMPUTER } from "../../../api";
import { useT, type T } from "../../../i18n";
import { BusyButton, Info, useConfirm, useToast } from "../../../ui";
import type { Night, View } from "../types";
import type { TabProps } from "../tabProps";
import type { HostView, Friend } from "./types";
import "./coop.css";

const api = (id: string) => `/api/career/${encodeURIComponent(id)}/coop`;
type Res = { ok?: boolean; error?: string; [k: string]: unknown };

/** The host's co-op panel, polled while it's open (friends coming online, answering). `err`:
 *  why the last ask got no panel (the route's own error, signed out, or no answer); U-065 */
export function useHost(id: string, every = 5000) {
  const { t } = useT("coop");
  const [v, setV] = useState<HostView | null>(null);
  const [err, setErr] = useState("");
  const load = useCallback(
    () =>
      getJson<unknown>(api(id))
        .then((r) => {
          const a = (r && typeof r === "object" ? r : {}) as Partial<HostView> & { error?: unknown };
          if ("on" in a) {
            setV(a as HostView);
            setErr("");
          } else setErr(typeof a.error === "string" && a.error ? a.error : t("unreachable"));
        })
        .catch((e) => setErr(isSignedOut(e) ? SIGNED_OUT : t("unreachable"))),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [id],
  );
  useEffect(() => {
    load();
    const t = window.setInterval(load, every);
    return () => window.clearInterval(t);
  }, [load, every]);
  return { v, err, load };
}

function useDo(id: string, load: () => void) {
  const { run, busy } = useActions();
  const toast = useToast();
  const ask = useConfirm();
  const { t } = useT("coop");
  const act = (key: string, body: Record<string, unknown>, label: string, done?: (r: Res) => void) =>
    run(`coop:${id}:${key}`, async () => {
      const r = await postJson<Res>(api(id), body).catch(() => ({ ok: false, error: t("unreachable") }));
      if (r.error) return toast(String(r.error), true);
      done?.(r);
      load();
    }, label);
  // the host's game into tonight's night again (after a crash, or a first start too slow for it to
  // join by itself); a game open outside Steam is closed and started again once he says so
  const rejoin = () =>
    run(`coop:${id}:rejoin`, async () => {
      const go = (restart: boolean) => postJson<Res & { need_restart_game?: boolean }>(api(id), { do: "rejoin", restart }).catch((): Res & { need_restart_game?: boolean } => ({ ok: false, error: t("unreachable") }));
      let r = await go(false);
      if (r.error) return toast(String(r.error), true);
      if (r.need_restart_game) {
        if (!(await ask(t("play.restartAsk"), { ok: t("play.restart") }))) return;
        r = await go(true);
        if (r.error) return toast(String(r.error), true);
      }
      toast(t("play.joining"));
    }, t("play.joining"));
  return { act, rejoin, busy: (key: string) => busy(`coop:${id}:${key}`) };
}

const ago = (s: number | null | undefined, t: T) => {
  if (!s) return t("never");
  const m = Math.round((Date.now() / 1000 - s) / 60);
  return m < 2 ? t("justNow") : m < 60 ? t("minutesAgo", { count: m }) : t("hoursAgo", { count: Math.round(m / 60) });
};

/** Career > Settings > Co-op */
export default function CoopHost({ view }: Pick<TabProps, "view" | "setView" | "openTab">) {
  const { t } = useT("coop");
  const id = view.career.id;
  const { v, err, load } = useHost(id);
  const { act, busy } = useDo(id, load);
  const { run, busy: loading } = useActions();
  const ask = useConfirm();
  const toast = useToast();
  const [invite, setInvite] = useState<string | null>(null);
  const [addr, setAddr] = useState<string | null>(null);
  const [checks, setChecks] = useState<{ address: string; ok: boolean }[] | null>(null);
  // (careerux: with co-op on, the app checks first whether friends can reach this computer; the
  // network help shows only when they can't)
  const [checked, setChecked] = useState(false);
  useEffect(() => {
    if (!v?.on || checked || !ON_THIS_COMPUTER) return;
    setChecked(true);
    act("check", { do: "check" }, t("reach.checking"), (r) => setChecks((r.results as { address: string; ok: boolean }[]) ?? []));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [v?.on]);
  if (!v && err)
    return (
      <section className="rooms-box coop-box" data-coop-host>
        <h3>{t("title")}</h3>
        <p className="career-warn" role="alert" data-testid="coop-host-error">{err}</p>
        <BusyButton className="btn" busy={loading(`coop:${id}:load`)} label={t("tryAgain")} busyLabel={t("trying")} onClick={() => run(`coop:${id}:load`, load, t("trying"))} />
      </section>
    );
  if (!v) return <section className="rooms-box coop-box" data-coop-host><h3>{t("title")}</h3><p className="rooms-dim"><span className="spinner" aria-hidden="true" /> {t("loading")}</p></section>;

  const remove = async (f: Friend) => {
    if (!(await ask(t("remove.ask", { name: f.name }), { ok: t("remove.keepBot") }))) {
      if (!(await ask(t("remove.goneAsk", { name: f.name }), { ok: t("remove.gone"), danger: true }))) return;
      return act(`remove:${f.id}`, { do: "remove", friend: f.id, keep: "gone" }, t("saving"));
    }
    act(`remove:${f.id}`, { do: "remove", friend: f.id, keep: "bot" }, t("saving"));
  };
  const turn = async (on: boolean) => {
    if (!on && v.friends.length && !(await ask(t("offAsk", { count: v.friends.length }), { ok: t("turnOff"), danger: true }))) return;
    act("on", { do: "on", on }, t("saving"));
  };
  const message = (code: string) => t("inviteMessage", { clan: view.career.clan.name, code });
  const s = v.settings;
  const seats = v.max_friends - v.friends.length - v.invites.length;
  const reachable = !!checks && checks.length > 0 && checks.every((c) => c.ok);

  return (
    <section className="rooms-box coop-box" data-coop-host>
      <div className="coop-head">
        <div>
          <span className="rooms-kicker">{t("kicker")}</span>
          <h3>{v.on ? t("friendsCount", { count: v.friends.length, seats: Math.max(0, seats) }) : t("title")}</h3>
          <p className="rooms-dim rooms-small">{t("sub")}</p>
        </div>
        {/* (careerux: inviting a friend turns co-op on; Turn co-op off once it's on) */}
        {v.on ? (
          <BusyButton className="btn" busy={busy("on")} label={t("turnOff")} busyLabel={t("saving")} disabled={!ON_THIS_COMPUTER} onClick={() => turn(false)} />
        ) : (
          <BusyButton className="btn primary" busy={busy("invite")} label={t("invite.title")} busyLabel={t("invite.making")} disabled={!ON_THIS_COMPUTER} onClick={() => act("invite", { do: "invite" }, t("invite.making"), (r) => setInvite(String(r.invite ?? "")))} />
        )}
      </div>
      {v.on && (
        <>
          <table className="coop-table" data-coop-friends>
            <thead><tr><th>{t("th.friend")}</th><th>{t("th.playsAs")}</th><th>{t("th.role")}</th><th>{t("th.status")}</th><th /></tr></thead>
            <tbody>
              {v.friends.map((f) => (
                <tr key={f.id} data-friend={f.id}>
                  <td><b>{f.name}</b><small>{t("joinedWhen", { when: f.added })}</small></td>
                  <td>{f.player ? <>{f.player.name}<small>{t(`pos.${f.player.pos}`)}{f.player.bench ? ` · ${t("bench")}` : ""}</small></> : <small>{t("makingPlayer")}</small>}</td>
                  <td>
                    <label className="coop-check"><input type="checkbox" checked={f.officer} onChange={(e) => act(`officer:${f.id}`, { do: "officer", friend: f.id, on: e.target.checked }, t("saving"))} /> {t("officer.kicker")} <Info text={t("officer.hostSub")} /></label>
                  </td>
                  <td>{f.online ? <span className="coop-on">{t("online")}</span> : <span className="rooms-dim">{t("seen", { when: ago(f.seen, t) })}</span>}<small>{f.version ? t("app", { version: f.version }) : ""}{!f.steam ? ` · ${t("noSteam")}` : ""}</small></td>
                  <td><BusyButton busy={busy(`remove:${f.id}`)} label={t("remove.btn")} busyLabel={t("saving")} disabled={!ON_THIS_COMPUTER} onClick={() => remove(f)} /></td>
                </tr>
              ))}
              {v.invites.map((i) => (
                <tr key={i.id} className="coop-invite-row">
                  <td><b>{t("invite.pending")}</b><small>{t("invite.expires", { count: Math.max(1, Math.round((i.expires - Date.now() / 1000) / 3600)) })}</small></td>
                  <td colSpan={3}><small>{t("invite.notUsed")}</small></td>
                  <td><BusyButton busy={busy(`cancel:${i.id}`)} label={t("invite.cancel")} busyLabel={t("saving")} onClick={() => act(`cancel:${i.id}`, { do: "cancel-invite", invite: i.id }, t("saving"))} /></td>
                </tr>
              ))}
              {!v.friends.length && !v.invites.length && <tr><td colSpan={5} className="rooms-dim">{t("noFriends")}</td></tr>}
            </tbody>
          </table>
          <p className="rooms-dim rooms-small">{t("removeNote")}</p>

          <div className="coop-grid">
            <div className="coop-card" data-coop-reach>
              <div className="k">{t("reach.title")}</div>
              {busy("check") && !checks && <p className="rooms-small"><span className="spinner" aria-hidden="true" /> {t("reach.checking")}</p>}
              {reachable && <p className="coop-on rooms-small" data-coop-reachable>✓ {t("reach.allGood", { address: checks!.filter((c) => c.ok).map((c) => c.address).join(", ") })}</p>}
              <details className="coop-reach-help" open={!!checks && !reachable}>
              <summary>{reachable ? t("reach.details") : t("reach.help")}</summary>
              <p className="rooms-small rooms-dim">{t("reach.sub")}</p>
              <label className="coop-field">{t("reach.addresses")}
                <input value={addr ?? v.reach.addresses.join(", ")} placeholder="203.0.113.40, myname.ddns.net" onChange={(e) => setAddr(e.target.value)} />
              </label>
              <div className="rooms-row">
                <BusyButton busy={busy("reach")} label={t("reach.save")} busyLabel={t("saving")} disabled={addr === null || !ON_THIS_COMPUTER} onClick={() => act("reach", { do: "reach", addresses: (addr ?? "").split(/[,\s]+/).filter(Boolean) }, t("saving"), () => setAddr(null))} />
                <BusyButton busy={busy("ports")} label={t("reach.openPorts")} busyLabel={t("reach.opening")} disabled={!ON_THIS_COMPUTER} onClick={() => act("ports", { do: "open-ports" }, t("reach.opening"), (r) => toast(t("reach.opened", { address: String(r.address ?? "") })))} />
                <BusyButton busy={busy("check")} label={t("reach.check")} busyLabel={t("reach.checking")} onClick={() => act("check", { do: "check" }, t("reach.checking"), (r) => setChecks((r.results as { address: string; ok: boolean }[]) ?? []))} />
              </div>
              {checks && (
                <ul className="coop-checks">
                  {checks.map((c) => <li key={c.address} className={c.ok ? "coop-on" : "coop-bad"}>{c.address}: {c.ok ? t("reach.reachable") : t("reach.notReachable")}</li>)}
                  {!checks.length && <li className="coop-bad">{t("reach.none")}</li>}
                </ul>
              )}
              <p className="rooms-small rooms-dim">{t("reach.ports", { link: v.reach.port, game: s.port })}</p>
              </details>
            </div>
            <div className="coop-card" data-coop-invite>
              <div className="k">{t("invite.title")}</div>
              <p className="rooms-small rooms-dim">{t("invite.sub")}</p>
              {invite ? (
                <>
                  <code className="coop-code" data-coop-code>{invite.length > 40 ? `${invite.slice(0, 22)}…${invite.slice(-6)}` : invite}</code>
                  <div className="rooms-row">
                    <button type="button" className="btn primary" onClick={async () => toast((await copyText(message(invite))) ? t("invite.copied") : t("invite.copyFailed"), false)}>{t("invite.copyMessage")}</button>
                    <button type="button" className="btn" onClick={async () => toast((await copyText(invite)) ? t("invite.copied") : t("invite.copyFailed"), false)}>{t("invite.copyCode")}</button>
                    <button type="button" className="btn" onClick={() => setInvite(null)}>{t("invite.done")}</button>
                  </div>
                  <p className="rooms-small rooms-dim">{t("invite.howTheyUse")}</p>
                </>
              ) : (
                <BusyButton className="btn primary" busy={busy("invite")} label={t("invite.make")} busyLabel={t("invite.making")} disabled={seats <= 0 || !ON_THIS_COMPUTER} onClick={() => act("invite", { do: "invite" }, t("invite.making"), (r) => setInvite(String(r.invite ?? "")))} />
              )}
              {seats <= 0 && !invite && <p className="rooms-small rooms-dim">{t("invite.full")}</p>}
            </div>
          </div>

          <div className="coop-card" data-coop-settings>
            <div className="k">{t("set.title")}</div>
            <label className="coop-check"><input type="checkbox" checked={!s.pings} onChange={(e) => act("set", { do: "settings", pings: !e.target.checked }, t("saving"))} /> <span><b>{t("set.botTag")}</b><small className="coop-why">{t("setWhy.botTag")}</small></span></label>
            <label className="coop-check"><input type="checkbox" checked={s.balance} onChange={(e) => act("set", { do: "settings", balance: e.target.checked }, t("saving"))} /> <span><b>{t("set.balance")}</b><small className="coop-why">{t("setWhy.balance")}</small></span></label>
            <label className="coop-check"><input type="checkbox" checked={s.binding} onChange={(e) => act("set", { do: "settings", binding: e.target.checked }, t("saving"))} /> <span><b>{t("set.binding")}</b><small className="coop-why">{t("setWhy.binding")}</small></span></label>
            <label className="coop-check"><input type="checkbox" checked={s.spectators} onChange={(e) => act("set", { do: "settings", spectators: e.target.checked }, t("saving"))} /> <span><b>{t("set.spectators")}</b><small className="coop-why">{t("setWhy.spectators")}</small></span></label>
            <div className="rooms-row">
              <label className="coop-field small">{t("set.wait")}<input type="number" min={1} max={30} defaultValue={s.wait} onBlur={(e) => Number(e.target.value) !== s.wait && act("set", { do: "settings", wait: Number(e.target.value) }, t("saving"))} /></label>
              <label className="coop-field small">{t("set.port")}<input type="number" min={1024} max={65535} defaultValue={s.port} onBlur={(e) => Number(e.target.value) !== s.port && act("set", { do: "settings", port: Number(e.target.value) }, t("saving"))} /></label>
              <label className="coop-field">{t("set.gameAddress")}<input defaultValue={s.game_address} placeholder={t("set.gameAddressHint")} onBlur={(e) => e.target.value.trim() !== s.game_address && act("set", { do: "settings", game_address: e.target.value.trim() }, t("saving"))} /></label>
            </div>
            <p className="rooms-small rooms-dim">{t("set.cap", { count: v.cap })}</p>
          </div>

          <div className="coop-card" data-coop-balance>
            <div className="k">{t("bal.title")}</div>
            <p className="rooms-small">{v.balance.shift > 0 ? t("bal.why", { people: v.people, shift: v.balance.shift }) : t("bal.none", { people: v.people })}
              {v.balance.expected ? ` ${t("bal.measured", { level: v.balance.expected.level, lo: v.balance.expected.level - v.balance.expected.range, hi: v.balance.expected.level + v.balance.expected.range })}` : ""}</p>
            {v.balance.start_up && (
              <BusyButton className="btn" busy={busy("up")} label={t("bal.startUp")} busyLabel={t("saving")} onClick={async () => (await ask(t("bal.startUpAsk"), { ok: t("bal.startUp") })) && act("up", { do: "start-up" }, t("saving"))} />
            )}
            {v.balance.started_up && <p className="rooms-small rooms-dim">{t("bal.startedUp")}</p>}
          </div>

          <Stage2 id={id} v={v} act={act} busy={busy} />
        </>
      )}
    </section>
  );
}

/** Stage 2: votes on plan picks and suggestions from friends, and their off-nights */
function Stage2({ id, v, act, busy }: { id: string; v: HostView; act: ReturnType<typeof useDo>["act"]; busy: (k: string) => boolean }) {
  const { t } = useT("coop");
  const [about, setAbout] = useState("");
  const [opts, setOpts] = useState("");
  const [why, setWhy] = useState<Record<string, string>>({});
  void id;
  return (
    <div className="coop-card" data-coop-stage2>
      <div className="k">{t("s2.title")}</div>
      <div className="rooms-row">
        <label className="coop-field">{t("s2.about")}<input value={about} placeholder={t("s2.aboutHint")} onChange={(e) => setAbout(e.target.value)} /></label>
        <label className="coop-field">{t("s2.options")}<input value={opts} placeholder={t("s2.optionsHint")} onChange={(e) => setOpts(e.target.value)} /></label>
        <BusyButton busy={busy("vote")} label={t("s2.open")} busyLabel={t("saving")} disabled={!about.trim() || opts.split(",").filter((x) => x.trim()).length < 2} onClick={() => act("vote", { do: "vote-open", kind: "plan", night: "", about, options: opts.split(",").map((x) => x.trim()).filter(Boolean) }, t("saving"), () => (setAbout(""), setOpts("")))} />
      </div>
      {v.votes.map((x) => (
        <div key={x.id} className="coop-vote" data-vote={x.id}>
          <b>{x.about}</b>
          <span className="rooms-dim"> {x.options.map((o, i) => `${o} ${x.count[i] ?? 0}`).join(" · ")}</span>
          {x.picked == null ? (
            <span className="rooms-row">{x.options.map((o, i) => <BusyButton key={o} busy={busy(`close:${x.id}:${i}`)} label={t("s2.pick", { option: o })} busyLabel={t("saving")} onClick={() => act(`close:${x.id}:${i}`, { do: "vote-close", vote: x.id, pick: i }, t("saving"))} />)}</span>
          ) : (
            <span className="coop-on"> {t("s2.picked", { option: x.options[x.picked] })}</span>
          )}
        </div>
      ))}
      {v.suggestions.length > 0 && <h4>{t("s2.suggestions")}</h4>}
      {v.suggestions.map((x) => (
        <div key={x.id} className="coop-vote" data-suggestion={x.id}>
          <b>{x.name}:</b> {x.text} <span className="rooms-dim">({t(`s2.kind.${x.kind}`)})</span>
          {x.taken == null ? (
            <span className="rooms-row">
              <input className="coop-why" value={why[x.id] ?? ""} placeholder={t("s2.why")} onChange={(e) => setWhy({ ...why, [x.id]: e.target.value })} />
              <BusyButton busy={busy(`take:${x.id}`)} label={t("s2.take")} busyLabel={t("saving")} onClick={() => act(`take:${x.id}`, { do: "answer-suggestion", suggestion: x.id, take: true, why: why[x.id] ?? "" }, t("saving"))} />
              <BusyButton busy={busy(`not:${x.id}`)} label={t("s2.not")} busyLabel={t("saving")} onClick={() => act(`not:${x.id}`, { do: "answer-suggestion", suggestion: x.id, take: false, why: why[x.id] ?? "" }, t("saving"))} />
            </span>
          ) : (
            <span className="rooms-dim"> {x.taken ? t("s2.taken") : t("s2.notTaken")}{x.why ? `: ${x.why}` : ""}</span>
          )}
        </div>
      ))}
      {v.offnights.length > 0 && <h4>{t("s2.offnights")}</h4>}
      {v.offnights.map((o, i) => <p key={i} className="rooms-small">{t(o.kind === "aim" ? "s2.offAim" : "s2.offPickup", { name: o.name, minutes: o.minutes, week: o.week })}</p>)}
    </div>
  );
}

function RejoinRow({ busy, rejoin }: { busy: boolean; rejoin: () => Promise<void> }) {
  const { t } = useT("coop");
  return (
    <>
      <div className="rooms-row" data-coop-rejoin>
        <BusyButton className="btn" busy={busy} label={t("tonight.rejoin")} busyLabel={t("play.joining")} disabled={!ON_THIS_COMPUTER} onClick={() => void rejoin()} />
      </div>
      <p className="rooms-small rooms-dim">{t("tonight.rejoinNote")}</p>
    </>
  );
}

/** A co-op night on the hidden server now (Week's simulating panel): Join the night, for the host's
 *  game after a crash or a first start too slow for it to join by itself */
export function CoopRejoin({ view, n }: { view: View; n: Night }) {
  // (a solo night, or co-op off: nothing to join, so the co-op panel, a whole career load, isn't
  // polled while the bots play: S-034)
  const on = !!(view.career as { coop?: { on?: boolean } }).coop?.on;
  if (n.how !== "coop" || !on) return null;
  return <CoopRejoinRow id={view.career.id} n={n} />;
}

/** CoopRejoin on a co-op night: the host's panel, polled for the night's server */
function CoopRejoinRow({ id, n }: { id: string; n: Night }) {
  const { v, load } = useHost(id, 4000);
  const { rejoin, busy } = useDo(id, load);
  if (!v?.server || v.server.night !== n.id) return null;
  return <RejoinRow busy={busy("rejoin")} rejoin={rejoin} />;
}

/** Tonight's card on Week: the ready check, the swap prompt, then the co-op night on the hidden server */
export function CoopTonight({ view, n, openTab }: { view: View; n: Night; setView: (v: View) => void; openTab: TabProps["openTab"] }) {
  // (co-op off, or the night played: nothing shows, so the co-op panel isn't polled: S-034. The
  // career's view is loaded again by itself, so co-op turned on shows here then)
  const on = !!(view.career as { coop?: { on?: boolean } }).coop?.on;
  if (!on || n.state === "done") return null;
  return <CoopTonightCard id={view.career.id} n={n} openTab={openTab} />;
}

/** CoopTonight with co-op on: the host's panel, polled for the ready check and the night */
function CoopTonightCard({ id, n, openTab }: { id: string; n: Night; openTab: TabProps["openTab"] }) {
  const { t } = useT("coop");
  const { v, load } = useHost(id, 4000);
  const { act, rejoin, busy } = useDo(id, load);
  if (!v || !v.on) return null;
  const r = v.ready?.night === n.id ? v.ready : null;
  const five = v.friends.filter((f) => f.player && !f.player.bench);
  if (!five.length && !r) return <p className="rooms-small rooms-dim coop-tonight-note">{t("tonight.noneInFive")}</p>;
  const ready = five.filter((f) => f.ready === "ready").length;
  const running = !!v.server && v.server.night === n.id;
  return (
    <div className="coop-tonight" data-coop-tonight>
      <div className="k">{t("tonight.title")}</div>
      {running ? (
        <>
          <p className="coop-on">{t("tonight.running")}</p>
          <RejoinRow busy={busy("rejoin")} rejoin={rejoin} />
        </>
      ) : !r ? (
        <>
          <p className="rooms-small">{t("tonight.startSub", { count: five.length })}</p>
          {five.some((f) => f.avail?.[n.id]) && <p className="rooms-small" data-coop-avail-host>{five.filter((f) => f.avail?.[n.id]).map((f) => t("tonight.said", { name: f.player?.name ?? f.name, answer: t(`avail.${f.avail![n.id]}`) })).join(" · ")}</p>}
          <BusyButton className="btn primary" busy={busy("ready")} label={t("tonight.startReady")} busyLabel={t("saving")} onClick={() => act("ready", { do: "ready-start", night: n.id }, t("saving"))} />
        </>
      ) : (
        <>
          <ul className="coop-ready" data-coop-ready>
            {/* (you, the host: not counted in "N of M ready", which is your friends in the five; K-40) */}
            <li><b>{v.host || t("you")}</b> <span className="rooms-dim">{t("tonight.host")}</span></li>
            {five.map((f) => (
              <li key={f.id}><b>{f.player?.name ?? f.name}</b> <span className={f.ready === "ready" ? "coop-on" : f.ready === "cant" ? "coop-bad" : "rooms-dim"}>{f.ready === "ready" ? t("tonight.ready") : f.ready === "cant" ? t("tonight.cant") : f.online ? t("tonight.noAnswer") : t("tonight.offline", { when: ago(f.seen, t) })}</span></li>
            ))}
          </ul>
          {r.late && r.missing.length > 0 && (
            <div className="coop-prompt" data-coop-prompt>
              <b>{t("tonight.missing", { name: r.missing[0].name, count: r.missing.length })}</b>
              <p className="rooms-small">{t("tonight.missingSub")}</p>
              <div className="rooms-row">
                <button type="button" className="btn primary" onClick={() => openTab("team")}>{t("tonight.swap")}</button>
                <BusyButton busy={busy("wait")} label={t("tonight.wait")} busyLabel={t("saving")} onClick={() => act("wait", { do: "ready-wait" }, t("saving"))} />
                <BusyButton busy={busy("cancel")} label={t("tonight.cancel")} busyLabel={t("saving")} onClick={() => act("cancel", { do: "ready-cancel" }, t("saving"))} />
              </div>
            </div>
          )}
          <div className="rooms-row">
            <BusyButton className="btn primary" busy={busy("start")} label={t("tonight.start", { ready, count: five.length })} busyLabel={t("tonight.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => act("start", { do: "start-night", night: n.id }, t("tonight.starting"))} />
          </div>
          <p className="rooms-small rooms-dim">{t("tonight.startNote")}</p>
        </>
      )}
    </div>
  );
}
