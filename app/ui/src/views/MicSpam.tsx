// Mic spammers: a few bots play music or spam sound clips on the voice chat, the way 1.6 pub players did with
// HLDJ or HLSS. One block on the Bots page's AI & voice tab: the game's settings (how many mic spammers,
// music on the mic, sound spam) and the soundboard they play from (botvoice/micspam.rs): your own files
// (Add files… or dropped here), tracks from the Sounds page, and a few clips made by Loner-Strike.

import { useQuery } from "@tanstack/react-query";
import { useRef, useState, type ReactNode } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, targetKey, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Switch, useAskText, useConfirm, useToast } from "../ui";
import { fmtFixed, serverText, tr } from "../i18n";
import type { Online } from "../types";
import { SettingsList, type Saved } from "./Settings";

/** The game settings in this block (gamemodes.sma's rows) */
export const MICSPAM = ["gm_micspam", "gm_micspam_music", "gm_micspam_sounds"];

type Clip = { id: string; name: string; kind: "music" | "sound"; secs: number; on: boolean; source: "yours" | "sounds" | "made"; from: string };
type Track = { path: string; name: string; group: "music" | "quake" };
type Board = { clips: Clip[]; sounds: Track[]; max: number; musicSecs: number; soundSecs: number; maxMb: number; error?: string; clip?: Clip; added?: Clip[]; problems?: string[]; cancelled?: boolean };

const KEY = ["micspam"];
const ACCEPT = ".mp3,.wav,.ogg,.oga,.flac,audio/mpeg,audio/wav,audio/ogg,audio/flac";
const SOUND_FILE = /\.(mp3|wav|ogg|oga|flac)$/i;

/** The soundboard (one for the app); its Sounds page tracks are the game's or server's being looked at */
export function useBoard() {
  const t = targetKey();
  return useQuery({ queryKey: [...KEY, t], queryFn: ({ signal }) => getJsonAt<Board>("/api/micspam", t === "local" ? null : t, signal) });
}

/** A file as base64, for /api/micspam/add */
function base64Of(f: File): Promise<string> {
  return new Promise((ok, no) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => no(r.error);
    r.readAsDataURL(f);
  });
}

/** The settings and the soundboard, for your own game (or its next game) */
export function MicSpam({ data, refresh, saved }: { data: Online; refresh: () => void; saved?: Saved }) {
  const only = { ...data, settings: data.settings.filter((s) => MICSPAM.includes(s.cvar)) };
  return (
    <SettingsList
      data={only}
      cat={1}
      refresh={refresh}
      saved={saved}
      groups={[{ id: "micspam", title: tr("bots:micspam.title"), note: tr("bots:micspam.note"), cvars: MICSPAM, extra: <Soundboard /> }]}
    />
  );
}

/** The soundboard: what mic spammers play, for every game hosted on this computer and your Linux servers.
 *  `server`: on one of your servers' Bots page (it plays the same soundboard) */
export function Soundboard({ server = false }: { server?: boolean } = {}) {
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const { run: act, busy } = useActions();
  const q = useBoard();
  const d = q.data;
  const [hot, setHot] = useState(false);
  const [playing, setPlaying] = useState("");
  const audio = useRef<HTMLAudioElement | null>(null);
  const picker = useRef<HTMLInputElement | null>(null);

  const took = (r: Board) => {
    if (r.error) toast(serverText(r), true);
    else if (r.clips) queryClient.setQueryData([...KEY, targetKey()], r);
    return !r.error;
  };
  const post = (path: string, body: Record<string, unknown>) => postJson<Board>(path, body);

  const stop = () => {
    audio.current?.pause();
    setPlaying("");
  };
  const play = (c: Clip) => {
    if (playing === c.id) return stop();
    audio.current?.pause();
    const a = new Audio(`/api/micspam/sample/${encodeURIComponent(c.id)}?s=${c.secs}`);
    a.onended = () => setPlaying("");
    a.onerror = () => {
      setPlaying("");
      toast(tr("bots:micspam.sampleFailed"), true);
    };
    audio.current = a;
    setPlaying(c.id);
    a.play().catch(() => setPlaying(""));
  };

  /** Files from the page (dropped, or the browser's own picker on a phone): one at a time */
  const addFiles = (files: File[]) =>
    act("micspam:add", async () => {
      const bad = files.filter((f) => !SOUND_FILE.test(f.name));
      for (const f of bad) toast(tr("bots:micspam.notSound", { name: f.name }), true);
      let n = 0;
      for (const f of files.filter((f) => SOUND_FILE.test(f.name))) {
        if (d && f.size > d.maxMb * 1024 * 1024) {
          toast(tr("bots:micspam.tooBig", { name: f.name, mb: d.maxMb }), true);
          continue;
        }
        const r = await post("/api/micspam/add", { name: f.name, data: await base64Of(f) });
        if (took(r)) n++;
      }
      if (n) toast(tr("bots:micspam.added", { count: n }));
    }, tr("bots:micspam.adding"));

  /** The app window: the system's file picker (several files at once) */
  const pick = () =>
    act("micspam:add", async () => {
      const r = await post("/api/micspam/pick", {});
      if (r.cancelled) return;
      took(r);
      for (const p of r.problems ?? []) toast(p, true);
      if (r.added?.length) toast(tr("bots:micspam.added", { count: r.added.length }));
    }, tr("bots:micspam.adding"));

  const addTrack = (t: Track) =>
    act(`micspam:track:${t.path}`, async () => {
      const r = await post("/api/micspam/add-sound", { path: t.path });
      if (took(r)) toast(tr("bots:micspam.added", { count: 1 }));
    }, tr("bots:micspam.adding"));

  const set = (c: Clip, body: Record<string, unknown>) => act(`micspam:set:${c.id}`, async () => void took(await post("/api/micspam/set", { id: c.id, ...body })), tr("bots:micspam.saving"));

  const rename = async (c: Clip) => {
    const name = await askText(tr("bots:micspam.renameAsk"), { label: tr("bots:micspam.name"), value: c.name, max: 40 }, { ok: tr("bots:micspam.rename"), check: (v) => (v.trim() ? null : tr("bots:micspam.nameEmpty")) });
    if (name === null || name.trim() === c.name) return;
    set(c, { name: name.trim() });
  };

  const remove = async (c: Clip) => {
    if (!(await ask(tr("bots:micspam.removeAsk", { name: c.name }), { ok: tr("bots:micspam.remove"), danger: true }))) return;
    if (playing === c.id) stop();
    act(`micspam:rm:${c.id}`, async () => {
      if (took(await post("/api/micspam/remove", { id: c.id }))) toast(tr("bots:micspam.removed", { name: c.name }));
    }, tr("bots:micspam.removing"));
  };

  const frame = (body: ReactNode) => (
    <div
      className={`panel stack-tight ms-board${hot ? " hot" : ""}`}
      data-micspam="board"
      onDragOver={(e) => {
        if (!e.dataTransfer.types.includes("Files")) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = "copy";
        if (!hot) setHot(true);
      }}
      onDragLeave={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget as Node)) setHot(false);
      }}
      onDrop={(e) => {
        setHot(false);
        const files = [...(e.dataTransfer.files ?? [])];
        if (!files.length) return;
        e.preventDefault();
        addFiles(files);
      }}
    >
      <div className="row between ms-head">
        <b>{tr("bots:micspam.board")}</b>
        {Array.isArray(d?.clips) && <span className="muted small">{tr("bots:micspam.count", { n: d!.clips.length, max: d!.max })}</span>}
      </div>
      {server && <p className="muted small-note">{tr("bots:micspam.serverNote")}</p>}
      <p className="muted small-note">{tr("bots:micspam.boardNote", { secs: d ? Math.round(d.musicSecs) : 57 })}</p>
      {body}
    </div>
  );

  // (an app without the soundboard answers nothing it knows: shown as not loaded)
  if (!d || !Array.isArray(d.clips)) return frame(<p className="muted" aria-live="polite">{q.isError || (d && !Array.isArray(d.clips)) ? tr("bots:micspam.loadFailed") : <><span className="spinner" aria-hidden="true" />{tr("bots:micspam.loading")}</>}</p>);

  const adding = busy("micspam:add");
  const full = d.clips.length >= d.max;
  const source = (c: Clip) => (c.source === "made" ? tr("bots:micspam.made") : c.source === "sounds" ? tr("bots:micspam.fromSounds") : tr("bots:micspam.yours"));
  return frame(
    <>
      <div className="row ms-add">
        <BusyButton
          className="btn primary small"
          busy={adding}
          disabled={full}
          label={tr("bots:micspam.addFiles")}
          busyLabel={tr("bots:micspam.adding")}
          onClick={() => (ON_THIS_COMPUTER ? pick() : picker.current?.click())}
        />
        <input
          ref={picker}
          type="file"
          accept={ACCEPT}
          multiple
          hidden
          onChange={(e) => {
            const files = [...(e.target.files ?? [])];
            e.target.value = "";
            if (files.length) addFiles(files);
          }}
        />
        <span className="muted small">{full ? tr("bots:micspam.full", { max: d.max }) : tr("bots:micspam.dropHint")}</span>
      </div>
      {hot && <p className="ms-drop" aria-live="polite">{tr("bots:micspam.dropHere")}</p>}
      {d.clips.length === 0 ? (
        <p className="muted">{tr("bots:micspam.empty")}</p>
      ) : (
        <ul className="ms-list" aria-label={tr("bots:micspam.board")}>
          {d.clips.map((c) => {
            const saving = busy(`micspam:set:${c.id}`);
            return (
              <li key={c.id} className={`ms-clip${c.on ? "" : " off"}`} data-clip={c.id}>
                <button type="button" className="btn small ms-play" aria-pressed={playing === c.id} aria-label={playing === c.id ? tr("bots:micspam.stopName", { name: c.name }) : tr("bots:micspam.playName", { name: c.name })} onClick={() => play(c)}>
                  {playing === c.id ? tr("bots:micspam.stop") : tr("bots:micspam.play")}
                </button>
                <div className="ms-what">
                  <b className="ms-name" title={c.name}>{c.name}</b>
                  <span className="muted small">
                    {source(c)} · {tr("bots:micspam.secs", { secs: fmtFixed(c.secs, c.secs < 10 ? 1 : 0) })}
                    {saving && (
                      <>
                        {" · "}
                        <span className="spinner" aria-hidden="true" />
                        {tr("bots:micspam.saving")}
                      </>
                    )}
                  </span>
                </div>
                <div className="ms-acts">
                  <select className="ms-kind" aria-label={tr("bots:micspam.kindOf", { name: c.name })} value={c.kind} disabled={saving} onChange={(e) => set(c, { kind: e.target.value })}>
                    <option value="music">{tr("bots:micspam.music")}</option>
                    <option value="sound">{tr("bots:micspam.sound")}</option>
                  </select>
                  <button type="button" className="btn small" disabled={saving} onClick={() => rename(c)}>
                    {tr("bots:micspam.rename")}
                  </button>
                  <BusyButton className="btn small danger" busy={busy(`micspam:rm:${c.id}`)} label={tr("bots:micspam.remove")} busyLabel={tr("bots:micspam.removing")} onClick={() => remove(c)} />
                  <Switch on={c.on} label={tr("bots:micspam.useName", { name: c.name })} disabled={saving} onChange={(v) => set(c, { on: v })} />
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {d.sounds.length > 0 && (
        <details className="ms-sounds">
          <summary>{tr("bots:micspam.fromSoundsPage", { count: d.sounds.length })}</summary>
          <p className="muted small-note">{tr("bots:micspam.fromSoundsNote")}</p>
          <ul className="ms-list">
            {d.sounds.map((t) => (
              <li key={t.path} className="ms-clip ms-track">
                <div className="ms-what">
                  <b className="ms-name" title={t.path}>{t.name}</b>
                  <span className="muted small">{t.group === "quake" ? tr("bots:micspam.quake") : tr("bots:micspam.roundMusic")}</span>
                </div>
                <BusyButton className="btn small" busy={busy(`micspam:track:${t.path}`)} disabled={full} label={tr("bots:micspam.add")} busyLabel={tr("bots:micspam.adding")} onClick={() => addTrack(t)} />
              </li>
            ))}
          </ul>
        </details>
      )}
    </>
  );
}
