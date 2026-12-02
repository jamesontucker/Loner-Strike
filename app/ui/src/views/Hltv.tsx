import { useEffect, useRef, useState, type ReactNode } from "react";
import { copyText, getJson, ON_COMPUTER_ONLY, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { restartPending, type ServerInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { useDirty } from "../store";
import { TabLink } from "./goto";
import { tr, Trans, serverText } from "../i18n";

type Settings = { enabled: boolean; port: number; delay: number; max_spectators: number; name: string; password: string; record: boolean };
type Demo = { name: string; size: number; modified: number };
type Status = {
  available: boolean;
  settings: Settings;
  default_name: string;
  default_port: number;
  state: "running" | "starting" | "stopped";
  error: string | null;
  uptime: number;
  connected: boolean;
  spectators: number | null;
  slots: number | null;
  recording: string | null;
  server_running: boolean;
  /** on a Linux server: the address to watch from is the machine's */
  remote?: boolean;
  /** internet: the server's public address with HLTV's port (on a VPS, its IP when none is set) */
  addresses: { computer: string | null; network: string | null; internet?: string | null };
  visibility: "lan" | "unlisted" | "listed";
  demos: Demo[];
  console: string[];
};
type Reply = { ok?: boolean; error?: string; restart?: boolean };

const post = (path: string, body: unknown = {}) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("hltv:post.couldntReachTheApp") }));
const DELAYS = [0, 10, 30, 60, 90, 120];

function size(b: number) {
  if (b < 1024 * 1024) return tr("common:units.kb", { n: Math.max(1, Math.round(b / 1024)) });
  return tr("common:units.mb", { n: (b / 1024 / 1024).toFixed(b < 100 * 1024 * 1024 ? 1 : 0) });
}
function when(s: number) {
  return s ? new Date(s * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" }) : "";
}
/** Servers whose HLTV settings were saved while it ran: its uptime then. Kept across tab
 *  switches; cleared once HLTV restarts or stops. */
const restartAfter = new Map<string, number>();

/** Why a number is out of its range, or "" when it's fine. */
const numberProblem = (text: string, min: number, max: number, what: string) => {
  const v = text.trim() === "" ? NaN : Number(text);
  return !Number.isInteger(v) || v < min || v > max ? tr("hltv:wholeNumber", { what, min, max }) : "";
};

/** Pulls a typed number into its range when the field is left (an empty one waits for Save). */
const clampText = (text: string, min: number, max: number) => {
  const v = Math.round(Number(text));
  return text.trim() === "" || isNaN(v) ? text : String(Math.min(max, Math.max(min, v)));
};

function delayText(s: number) {
  return s === 0 ? tr("hltv:delayText.none") : s < 60 ? tr("hltv:delayText.sec", { n: s }) : s % 60 ? tr("hltv:delayText.minSec", { min: Math.floor(s / 60), sec: s % 60 }) : tr("common:units.min", { n: s / 60 });
}

/** HLTV for a dedicated server: a delayed spectator relay that can record demos. */
export function Hltv({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const [st, setSt] = useState<Status | null>(null);
  const [form, setForm] = useState<Settings | null>(null);
  const { run, busy } = useActions();
  const key = (what: string) => `hltv:${server.id}:${what}`;
  const saving = busy(key("save"));
  // edits not saved yet: polls don't overwrite them, and leaving the tab asks first
  const dirty = useRef(false);
  const [isDirty, setIsDirty] = useState(false);
  const markDirty = (v: boolean) => {
    dirty.current = v;
    setIsDirty(v);
  };
  useDirty("hltv", isDirty);
  const [failed, setFailed] = useState("");
  // the number fields as typed, checked on Save
  const [nums, setNums] = useState<{ spectators: string; port: string } | null>(null);
  const [problem, setProblem] = useState("");
  const [restartAt, setRestartAt] = useState<number | undefined>(() => restartAfter.get(server.id));

  const load = async () => {
    const r = await getJson<Status & { error?: string }>(`/api/servers/${server.id}/hltv`).catch(() => null);
    if (!r || !r.settings) return setFailed(r?.error || tr("hltv:post.couldntReachTheApp"));
    setFailed("");
    setSt(r);
    if (!dirty.current) {
      setForm(r.settings);
      setNums({ spectators: String(r.settings.max_spectators), port: String(r.settings.port) });
    }
  };
  useEffect(() => {
    markDirty(false);
    setSt(null);
    setForm(null);
    // the next check only after the last one answered (a slow server doesn't pile them up)
    let t = 0;
    let live = true;
    const tick = async () => {
      if (!document.hidden) await load();
      if (live) t = window.setTimeout(tick, 4000);
    };
    tick();
    return () => {
      live = false;
      clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);

  const set = (patch: Partial<Settings>) => {
    markDirty(true);
    setForm((f) => (f ? { ...f, ...patch } : f));
  };
  const setNum = (patch: Partial<{ spectators: string; port: string }>) => {
    markDirty(true);
    setProblem("");
    setNums((n) => (n ? { ...n, ...patch } : n));
  };

  const needRestart = (r: Reply) => {
    if (!r.restart || !st) return;
    restartAfter.set(server.id, st.uptime);
    setRestartAt(st.uptime);
  };
  const clearRestart = () => {
    restartAfter.delete(server.id);
    setRestartAt(undefined);
  };
  // HLTV restarted (its uptime started again) or stopped: the new settings are in use
  useEffect(() => {
    if (restartAt !== undefined && st && (st.state !== "running" || st.uptime < restartAt)) clearRestart();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [st, restartAt]);

  const save = () => {
    if (!form || !nums || !st) return;
    const portMin = st.remote ? 27015 : 1024;
    const portMax = st.remote ? 27020 : 65000;
    const bad = numberProblem(nums.spectators, 0, 255, tr("hltv:hltv.spectators")) || numberProblem(nums.port, portMin, portMax, tr("hltv:hltv.port"));
    setProblem(bad);
    if (bad) return;
    const next = { ...form, max_spectators: Number(nums.spectators), port: Number(nums.port) };
    run(key("save"), async () => {
      const r = await post(`/api/servers/${server.id}/hltv`, next);
      if (r.error) return toast(serverText({ ...r }), true);
      markDirty(false);
      needRestart(r);
      toast(r.restart ? tr("hltv:hltv.savedRestartHltvToUse") : tr("hltv:hltv.saved"));
      load();
    }, tr("hltv:hltv.savingHltvSettingsFor", { name: server.name }));
  };
  // the on/off switch saves just that: other edits wait for Save
  const setEnabled = (v: boolean) => run(key("save"), async () => {
    if (!st) return;
    const r = await post(`/api/servers/${server.id}/hltv`, { ...st.settings, enabled: v });
    if (r.error) return toast(serverText({ ...r }), true);
    setForm((f) => (f ? { ...f, enabled: v } : f));
    toast(v ? tr("hltv:hltv.hltvIsOnItStarts") : tr("hltv:hltv.hltvIsOff"));
    load();
  }, (v ? tr("hltv:hltv.turningOnHltv", { name: server.name }) : tr("hltv:hltv.turningOffHltv", { name: server.name })));

  // one start, stop or restart at a time
  const acting = busy(key("act:start")) || busy(key("act:stop")) || busy(key("act:restart"));
  const act = (action: "start" | "stop" | "restart") => {
    if (acting) return;
    run(key(`act:${action}`), async () => {
      const r = await post(`/api/servers/${server.id}/hltv/${action}`);
      if (r.error) return toast(serverText({ ...r }), true);
      if (action !== "stop") clearRestart();
      toast(action === "stop" ? tr("hltv:hltv.hltvStopped") : tr("hltv:hltv.startingHltv"));
      setTimeout(load, 1200);
    }, (action === "stop" ? tr("hltv:hltv.stoppingHltv", { name: server.name }) : action === "restart" ? tr("hltv:hltv.restartingHltv", { name: server.name }) : tr("hltv:hltv.startingHltvOn", { name: server.name })));
  };

  if (!st || !form || !nums) {
    return (
      <div className="stack">
        <SectionHead docs="hltv" title={tr("hltv:hltv.spectatorsDemos")} />
        {failed ? <LoadError text={failed} onRetry={load} /> : <Skeleton rows={4} />}
      </div>
    );
  }

  const running = st.state === "running";
  const saved = st.settings;
  // waiting for a restart: what the app keeps (survives reloads), or a save seen here
  const restartWaits = restartAt !== undefined || restartPending(server).hltv;
  return (
    <div className="stack hltv">
      <SectionHead
        docs="hltv"
        title={tr("hltv:hltv.spectatorsDemos")}
        note={tr("hltv:hltv.hltvLetsPeopleWatchThis")}
      />
      {failed && <p className="muted small-note" role="status">{tr("hltv:hltv.cantReachTheServerShowing")}</p>}
      {restartWaits && running && (
        <div className="files-bar" role="status">
          <span>{tr("hltv:hltv.newHltvSettingsAreSaved")}</span>
          <span className="files-bar-actions">
            <BusyButton className="btn small primary" busy={busy(key("act:restart"))} disabled={acting} label={tr("hltv:hltv.restartNow")} busyLabel={tr("hltv:hltv.restarting")} onClick={() => act("restart")} />
          </span>
        </div>
      )}

      {!st.available && (
        <div className="banner">
          <div>{server.imported ? tr("hltv:hltv.thisServersFolderDoesntHave") : <><Trans t={tr} k="hltv:hltv.thisServersFolderDoesntHave2" components={{ TabLink: <TabLink tab="health">{""}</TabLink> }} /></>}</div>
        </div>
      )}

      <div className="hltv-grid">
        <div className="panel">
          <div className="row between">
            <h3>{tr("hltv:hltv.broadcast")}</h3>
            <span className={`live${running ? " on" : ""}`}>{running ? tr("hltv:hltv.running") : st.state === "starting" ? tr("hltv:hltv.starting") : saved.enabled ? tr("hltv:hltv.stopped") : tr("hltv:hltv.off")}</span>
          </div>
          {/* saves by itself, unlike the settings beside it */}
          <div className="setting">
            <span className="name">
              {tr("hltv:hltv.hltv")}
              <Info text={tr("hltv:hltv.letsPeopleWatchWithoutJoining")} />
              <span className="note">{tr("hltv:hltv.savesStraightAwayItStarts")}</span>
            </span>
            <Switch on={form.enabled} disabled={saving} onChange={setEnabled} label={tr("hltv:hltv.hltv")} />
          </div>
          {st.error && <p className="err-text">{st.error}</p>}
          {!saved.enabled ? (
            <p className="muted">{tr("hltv:hltv.hltvIsOffTurnIt")}</p>
          ) : running ? (
            <>
              <dl className="hltv-facts">
                <Fact label={tr("hltv:hltv.watching")}>{st.spectators === null ? tr("hltv:hltv.notKnownYet") : tr("hltv:hltv.of", { spectators: st.spectators, slots: st.slots ?? saved.max_spectators })}</Fact>
                <Fact label={tr("hltv:hltv.game")}>{st.connected ? (saved.delay ? tr("hltv:hltv.followingTheMatchBehind", { delay: delayText(saved.delay) }) : tr("hltv:hltv.followingNoDelay")) : tr("hltv:hltv.connectingToTheServer")}</Fact>
                <Fact label={tr("hltv:hltv.recording")}>{st.recording ?? (saved.record ? tr("hltv:hltv.startsWithTheNextMap") : tr("hltv:hltv.off"))}</Fact>
              </dl>
              <Addresses st={st} />
            </>
          ) : st.state === "starting" ? (
            <p className="muted">{tr("hltv:hltv.waitingForTheServerTo")}</p>
          ) : st.server_running ? (
            <p className="muted">{tr("hltv:hltv.theServerIsRunningBut")}</p>
          ) : (
            <p className="muted">{tr("hltv:hltv.itStartsWithTheServer")}</p>
          )}
          {saved.enabled && st.server_running && (
            <div className="row">
              {running ? (
                <>
                  <BusyButton busy={busy(key("act:restart"))} disabled={acting} label={tr("hltv:hltv.restartHltv")} busyLabel={tr("hltv:hltv.restarting")} onClick={() => act("restart")} />
                  <BusyButton className="btn danger" busy={busy(key("act:stop"))} disabled={acting} label={tr("hltv:hltv.stopHltv")} busyLabel={tr("hltv:hltv.stopping")} onClick={() => act("stop")} />
                </>
              ) : (
                st.state !== "starting" && <BusyButton className="btn primary" busy={busy(key("act:start"))} disabled={acting || !st.available} label={tr("hltv:hltv.startHltv")} busyLabel={tr("hltv:hltv.startingBusy")} onClick={() => act("start")} />
              )}
            </div>
          )}
        </div>

        <div className="panel">
          <h3>{tr("hltv:hltv.settings")}</h3>
          <fieldset className="plain">
          <label className="field">
            <span>{tr("hltv:hltv.name")}</span>
            <input className="search" maxLength={32} placeholder={st.default_name} value={form.name} onChange={(e) => set({ name: e.target.value })} />
            <small>{tr("hltv:hltv.shownOnTheScoreboardAnd")}</small>
          </label>
          <div className="field">
            <span>{tr("hltv:hltv.delay")}<Info text={tr("hltv:hltv.howFarBehindTheLive")} /></span>
            <div className="seg" role="group" aria-label={tr("hltv:hltv.delay")}>
              {(DELAYS.includes(form.delay) ? DELAYS : [...DELAYS, form.delay].sort((a, b) => a - b)).map((d) => (
                <button key={d} type="button" aria-pressed={form.delay === d} onClick={() => set({ delay: d })}>{delayText(d)}</button>
              ))}
            </div>
            <small>{tr("hltv:hltv.howFarBehindTheGame")}</small>
          </div>
          <div className="row hltv-numbers">
            <label className="field">
              <span>{tr("hltv:hltv.spectators")}<Info text={tr("hltv:hltv.theMostPeopleWhoCan")} /></span>
              <input className="search narrow" type="number" min={0} max={255} value={nums.spectators} onChange={(e) => setNum({ spectators: e.target.value })} onBlur={() => setNums({ ...nums, spectators: clampText(nums.spectators, 0, 255) })} />
            </label>
            <label className="field">
              <span>{tr("hltv:hltv.port")}<Info text={tr("hltv:hltv.hltvListensOnItsOwn")} /></span>
              <input className="search narrow" type="number" min={st.remote ? 27015 : 1024} max={st.remote ? 27020 : 65000} value={nums.port} onChange={(e) => setNum({ port: e.target.value })} onBlur={() => setNums({ ...nums, port: clampText(nums.port, st.remote ? 27015 : 1024, st.remote ? 27020 : 65000) })} />
            </label>
          </div>
          {problem && <p className="err-text small-note">{problem}</p>}
          <p className="muted small-note">{tr("hltv:hltv.eachSpectatorUsesAbout3", { default_port: st.default_port })}</p>
          <label className="field">
            <span>{tr("hltv:hltv.spectatorPassword")}<Info text={tr("hltv:hltv.watchersTypeThisToConnect")} /></span>
            <input className="search" maxLength={32} placeholder={tr("hltv:hltv.noneAnyoneWithTheAddress")} value={form.password} onChange={(e) => set({ password: e.target.value })} spellCheck={false} autoComplete="off" />
          </label>
          <div className="setting">
            <span className="name"><Trans t={tr} k="hltv:hltv.recordDemosSavesEveryMap" components={{ span: <span className="note" /> }} /></span>
            <Switch on={form.record} onChange={(v) => set({ record: v })} label={tr("hltv:hltv.recordDemos")} />
          </div>
          </fieldset>
          <div className="row">
            <BusyButton className="btn primary" busy={saving} disabled={!isDirty} label={tr("hltv:hltv.saveChanges")} busyLabel={tr("hltv:hltv.saving")} onClick={save} />
            {isDirty && !saving && <span className="muted small-note">{tr("hltv:hltv.unsavedChanges")}</span>}
          </div>
        </div>
      </div>

      <Demos server={server} st={st} reload={load} ask={ask} />

      {saved.enabled && (
        <div className="panel">
          <h3>{tr("hltv:hltv.hltvConsole")}</h3>
          <pre className="console hltv-console">{st.console.length ? st.console.join("\n") : tr("hltv:hltv.nothingYetItFillsIn")}</pre>
        </div>
      )}
    </div>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{children}</dd>
    </div>
  );
}

function Addresses({ st }: { st: Status }) {
  const toast = useToast();
  const copy = async (text: string) => {
    if (await copyText(`connect ${text}`)) toast(tr("hltv:addresses.copied"));
    else toast(tr("hltv:addresses.couldntCopySelectTheText"), true);
  };
  const port = st.settings.port;
  if (st.remote && st.addresses.internet) {
    const at = st.addresses.internet;
    return (
      <div className="hltv-addresses">
        <p className="muted">{tr("hltv:addresses.toWatchOpenTheGames")}</p>
        {st.settings.password && <code className="hltv-cmd">password {st.settings.password}</code>}
        <div className="hltv-address">
          <code className="hltv-cmd">connect {at}</code>
          <button className="btn small" onClick={() => copy(at)}>{tr("hltv:addresses.copy")}</button>
        </div>
        <p className="muted small-note">{tr("hltv:addresses.setupOpenedUdp27015To", { port })}</p>
      </div>
    );
  }
  return (
    <div className="hltv-addresses">
      <p className="muted">{tr("hltv:addresses.toWatchOpenTheGames")}</p>
      {st.settings.password && <code className="hltv-cmd">password {st.settings.password}</code>}
      {st.addresses.internet && (
        <div className="hltv-address">
          <code className="hltv-cmd">connect {st.addresses.internet}</code>
          <button className="btn small" onClick={() => copy(st.addresses.internet!)}>{tr("hltv:addresses.copy")}</button>
          <span className="muted">{tr("hltv:addresses.fromTheInternet")}</span>
        </div>
      )}
      {st.addresses.network && (
        <div className="hltv-address">
          <code className="hltv-cmd">connect {st.addresses.network}</code>
          <button className="btn small" onClick={() => copy(st.addresses.network!)}>{tr("hltv:addresses.copy")}</button>
          <span className="muted">{tr("hltv:addresses.fromThisNetwork")}</span>
        </div>
      )}
      {st.addresses.computer && (
        <div className="hltv-address">
          <code className="hltv-cmd">connect {st.addresses.computer}</code>
          <button className="btn small" onClick={() => copy(st.addresses.computer!)}>{tr("hltv:addresses.copy")}</button>
          <span className="muted">{tr("hltv:addresses.fromThisComputer")}</span>
        </div>
      )}
      {!st.addresses.network && !st.addresses.computer && <p className="muted small-note">{tr("hltv:addresses.theAddressIsntKnownYet")}</p>}
      {st.visibility !== "lan" && (
        <p className="muted small-note">{tr("hltv:addresses.peopleOutsideYourNetworkUse")} {st.addresses.internet ? tr("hltv:addresses.theInternetAddressAbove") : tr("hltv:addresses.yourInternetAddressWithPort", { port })}{tr("hltv:addresses.openUdpPortOnYour", { port })}</p>
      )}
    </div>
  );
}

function Demos({ server, st, reload, ask }: { server: ServerInfo; st: Status; reload: () => void; ask: ReturnType<typeof useConfirm> }) {
  const toast = useToast();
  const { run, busy } = useActions();
  const key = (d: Demo) => `hltv:${server.id}:delete:${d.name}`;
  const remove = async (d: Demo) => {
    if (!(await ask(tr("hltv:demos.deleteItCantBeBrought", { name: d.name }), { ok: tr("hltv:demos.deleteTheDemo"), danger: true }))) return;
    await run(key(d), async () => {
      const r = await post(`/api/servers/${server.id}/hltv/delete-demo`, { name: d.name });
      if (r.error) return toast(serverText({ ...r }), true);
      toast(tr("hltv:demos.deleted"));
      reload();
    }, tr("hltv:demos.deleting", { name: d.name }));
  };
  const fetchKey = (d: Demo) => `hltv:${server.id}:fetch:${d.name}`;
  const fetchDemo = (d: Demo) => run(fetchKey(d), async () => {
    const r = await post(`/api/servers/${server.id}/hltv/fetch-demo`, { name: d.name });
    if (r.error) return toast(serverText({ ...r }), true);
    const cmd = `viewdemo ${d.name.replace(/\.dem$/i, "")}`;
    toast(tr("hltv:demos.isInYourGamesFolder", { name: d.name, game: server.game, cmd }), false, { label: tr("hltv:demos.copy"), run: () => void copyText(cmd) });
  }, tr("hltv:demos.copyingToYourGame", { name: d.name }));
  const show = async (name = "") => {
    const r = await post(`/api/servers/${server.id}/hltv-folder`, { name });
    if (r.error) toast(r.error.includes("forbidden") ? ON_COMPUTER_ONLY : r.error, true);
  };
  return (
    <div className="panel">
      <div className="row between">
        <h3>{tr("hltv:demos.demos")}</h3>
        {ON_THIS_COMPUTER && !st.remote && st.demos.length > 0 && <button className="btn" onClick={() => show()}>{tr("hltv:demos.openFolder")}</button>}
      </div>
      {st.demos.length === 0 ? (
        <p className="muted">
          {tr("hltv:demos.noDemosYet")} {st.settings.record ? tr("hltv:demos.theyAppearHereAsEach") : tr("hltv:demos.turnOnRecordDemosAnd")}
        </p>
      ) : (
        <>
          <ul className="hltv-demos">
            {st.demos.map((d) => {
              const live = st.recording === d.name;
              return (
                <li key={d.name}>
                  <div className="hltv-demo-name">
                    <b>{d.name}</b>
                    <span className="muted">{size(d.size)} · {when(d.modified)}{live ? tr("hltv:demos.recordingNow") : ""}</span>
                  </div>
                  <div className="row">
                    {ON_THIS_COMPUTER ? (
                      <>
                        <BusyButton className="btn" busy={busy(fetchKey(d))} disabled={live} label={tr("hltv:demos.copyToMyGame")} busyLabel={tr("hltv:demos.copying")} onClick={() => fetchDemo(d)} />
                        {!st.remote && <button className="btn" onClick={() => show(d.name)}>{tr("hltv:demos.show")}</button>}
                      </>
                    ) : (
                      <a className="btn" href={`/api/servers/${encodeURIComponent(server.id)}/hltv/demos/${encodeURIComponent(d.name)}`} download={d.name}>{tr("hltv:demos.download")}</a>
                    )}
                    {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(key(d))} disabled={live} label={tr("hltv:demos.delete")} busyLabel={tr("hltv:demos.deletingBusy")} onClick={() => remove(d)} />}
                  </div>
                </li>
              );
            })}
          </ul>
          <p className="muted small-note">{ON_THIS_COMPUTER ? tr("hltv:demos.copyToMyGamePuts") : tr("hltv:demos.toWatchOnePutIt", { game: server.game })}</p>
        </>
      )}
    </div>
  );
}
