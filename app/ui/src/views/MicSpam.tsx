// Mic spammers: a few bots play music or spam sound clips on the voice chat, the way 1.6 pub players did with
// HLDJ or HLSS. Their own page under Bots (Bots › Mic spammers, and a server's Mic spammers tab): how it works,
// what the settings come to in a line, the game's settings (on or off, how many bots, how often they play,
// music, sound spam) and the soundboard they play from (botvoice/micspam.rs): your own files and sound packs
// (Add files…, Add a folder…, or dropped here), tracks from the Sounds page, and a few clips made by Loner-Strike.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, targetKey, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Switch, useAskText, useConfirm, useToast } from "../ui";
import { fmtFixed, serverText, tr } from "../i18n";
import { crossGo } from "../hubs";
import type { Online } from "../types";
import { SettingsList, type Saved } from "./Settings";

/** The game settings on the page (gamemodes.sma's rows), in this order */
export const MICSPAM = ["gm_micspam", "gm_micspam_bots", "gm_micspam_rate", "gm_micspam_music", "gm_micspam_sounds"];

type Clip = { id: string; name: string; kind: "music" | "sound"; secs: number; on: boolean; source: "yours" | "sounds" | "made"; from: string };
type Track = { path: string; name: string; group: "music" | "quake" };
type Board = {
  clips: Clip[]; sounds: Track[]; max: number; musicSecs: number; soundSecs: number; maxMb: number; error?: string; cancelled?: boolean;
  /** what an add did: the clips, how many songs and sounds, what wasn't taken */
  added?: Clip[]; musicAdded?: number; soundsAdded?: number; problems?: string[]; leftOut?: number; notSounds?: number;
};

const KEY = ["micspam"];
const ACCEPT = ".mp3,.wav,.ogg,.oga,.flac,.zip,.rar,.7z,audio/mpeg,audio/wav,audio/ogg,audio/flac,application/zip";
const SOUND_FILE = /\.(mp3|wav|ogg|oga|flac)$/i;
const PACK_FILE = /\.(zip|rar|7z)$/i;
/** gm_botvoice's SPAM_BASE: about 1 bot in this many is a mic spammer (an average one; the chatty, young ones more) */
const ONE_IN: Record<string, number> = { "1": 25, "2": 11, "3": 5 };

/** The one sample playing, whichever soundboard started it (STAB UI-02): a second Play stops the
 *  first, even from a page opened again, and leaving the page stops it */
let nowPlaying: HTMLAudioElement | null = null;
function stopSample() {
  nowPlaying?.pause();
  nowPlaying = null;
}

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

/** Every file dropped, a dropped folder's too (the browser's own entries: no paths), at most 500 */
async function droppedFiles(dt: DataTransfer): Promise<File[]> {
  type Entry = { isFile: boolean; isDirectory: boolean; file?: (ok: (f: File) => void, no: (e: unknown) => void) => void; createReader?: () => { readEntries: (ok: (e: Entry[]) => void, no: (e: unknown) => void) => void } };
  const entries = [...dt.items].map((i) => (i as DataTransferItem & { webkitGetAsEntry?: () => Entry | null }).webkitGetAsEntry?.() ?? null);
  if (!entries.some((e) => e?.isDirectory)) return [...(dt.files ?? [])];
  const out: File[] = [];
  const walk = async (e: Entry, depth: number): Promise<void> => {
    if (out.length >= 500) return;
    if (e.isFile && e.file) out.push(await new Promise<File>((ok, no) => e.file!(ok, no)));
    else if (e.isDirectory && e.createReader && depth < 6) {
      const r = e.createReader();
      for (;;) {
        const batch = await new Promise<Entry[]>((ok, no) => r.readEntries(ok, no));
        if (!batch.length) break;
        for (const x of batch) await walk(x, depth + 1);
      }
    }
  };
  for (const e of entries) if (e) await walk(e, 0);
  return out;
}

/** What the settings come to, in a line: "About 1 bot in 25 plays songs or spams sound clips now and then." */
export function spamSummary(data: Online): string {
  const v = (c: string, d: string) => data.settings.find((s) => s.cvar === c)?.value ?? d;
  if (v("gm_micspam", "0") === "0") return tr("bots:micspam.summaryOff");
  const music = v("gm_micspam_music", "1") !== "0", sounds = v("gm_micspam_sounds", "1") !== "0";
  if (!music && !sounds) return tr("bots:micspam.summaryNothing");
  return tr("bots:micspam.summary", {
    n: ONE_IN[v("gm_micspam_bots", "1")] ?? 25,
    what: tr(music && sounds ? "bots:micspam.whatBoth" : music ? "bots:micspam.whatMusic" : "bots:micspam.whatSounds"),
    when: tr(`bots:micspam.when${["", "Rare", "Often", "Always"][Number(v("gm_micspam_rate", "1"))] || "Rare"}`),
  });
}

/** The Mic spammers page: your own game's (or its next game's) under Bots, or a server's own tab.
 *  `server`: "own" (one of your servers: the same soundboard), "shared" (a friend's: the soundboard is theirs) */
export function MicSpamPage({ data, refresh, saved, server }: { data: Online; refresh: () => void; saved?: Saved; server?: "own" | "shared" }) {
  const only = { ...data, settings: data.settings.filter((s) => MICSPAM.includes(s.cvar)) };
  const ask = useConfirm();
  return (
    <section className="ms-page" aria-label={tr("bots:micspam.title")} data-micspam="page">
      <h3 className="ms-title">{tr("bots:micspam.title")}</h3>
      <p className="ms-how">
        {tr("bots:micspam.how")}{" "}
        {server !== "shared" && (
          <button type="button" className="link inline" onClick={() => void crossGo("tools:people", ask)}>
            {tr("bots:micspam.howPeople")} →
          </button>
        )}
      </p>
      <p className="ms-summary" aria-live="polite" data-micspam="summary">{spamSummary(data)}</p>
      <SettingsList data={only} cat={1} refresh={refresh} saved={saved} groups={[{ id: "micspam", title: tr("bots:micspam.settings"), cvars: MICSPAM }]} />
      {server === "shared" ? <p className="muted small-note">{tr("bots:micspam.sharedNote")}</p> : <Soundboard server={server === "own"} />}
    </section>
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
  const folderPicker = useRef<HTMLInputElement | null>(null);

  const took = (r: Board) => {
    if (r.error) toast(serverText(r), true);
    else if (r.clips) queryClient.setQueryData([...KEY, targetKey()], r);
    return !r.error;
  };
  const post = (path: string, body: Record<string, unknown>) => postJson<Board>(path, body);

  const stop = () => {
    if (audio.current && nowPlaying === audio.current) stopSample();
    audio.current?.pause();
    audio.current = null;
    setPlaying("");
  };
  // leaving the page (another part of Bots, another page): what it plays stops with it
  useEffect(() => () => {
    if (audio.current && nowPlaying === audio.current) stopSample();
    audio.current?.pause();
    audio.current = null;
  }, []);
  const play = (c: Clip) => {
    if (playing === c.id) return stop();
    // (one at a time: whatever another soundboard, or this one, was playing)
    stopSample();
    audio.current?.pause();
    const a = new Audio(`/api/micspam/sample/${encodeURIComponent(c.id)}?s=${c.secs}`);
    const done = () => {
      if (audio.current === a) setPlaying("");
    };
    a.onended = done;
    a.onpause = done;
    a.onerror = () => {
      done();
      toast(tr("bots:micspam.sampleFailed"), true);
    };
    audio.current = a;
    nowPlaying = a;
    setPlaying(c.id);
    a.play().catch(() => done());
  };

  /** What adds came to, in one toast: "Added 34: 30 sounds, 4 songs. 2 weren't sound files. 5 left out: the
   *  soundboard is full." (and each file that wasn't taken, with why) */
  type Tally = { music: number; sounds: number; notSounds: number; leftOut: number; problems: string[] };
  const tally = (): Tally => ({ music: 0, sounds: 0, notSounds: 0, leftOut: 0, problems: [] });
  const count = (t: Tally, r: Board) => {
    t.music += r.musicAdded ?? 0;
    t.sounds += r.soundsAdded ?? 0;
    t.notSounds += r.notSounds ?? 0;
    t.leftOut += r.leftOut ?? 0;
    t.problems.push(...(r.problems ?? []));
  };
  const report = (t: Tally) => {
    for (const p of t.problems.slice(0, 4)) toast(p, true);
    if (t.problems.length > 4) toast(tr("bots:micspam.moreProblems", { count: t.problems.length - 4 }), true);
    const n = t.music + t.sounds;
    const parts = [n ? tr("bots:micspam.addedReport", { count: n, sounds: t.sounds, music: t.music }) : tr("bots:micspam.addedNone")];
    if (t.notSounds) parts.push(tr("bots:micspam.notSounds", { count: t.notSounds }));
    if (t.leftOut) parts.push(tr("bots:micspam.leftOut", { count: t.leftOut }));
    if (n || t.notSounds || t.leftOut) toast(parts.join(" "), !n);
  };

  /** Files from the page (dropped, a dropped folder's, or the browser's own picker on a phone): sounds and
   *  sound packs (zip, rar, 7z), one at a time */
  const addFiles = (files: File[]) =>
    act("micspam:add", async () => {
      const t = tally();
      for (const f of files) {
        const pack = PACK_FILE.test(f.name);
        if (!pack && !SOUND_FILE.test(f.name)) {
          t.notSounds++;
          continue;
        }
        const mb = pack ? 160 : d?.maxMb ?? 48;
        if (f.size > mb * 1024 * 1024) {
          t.problems.push(tr("bots:micspam.tooBig", { name: f.name, mb }));
          continue;
        }
        // (one that can't be read, an iCloud or OneDrive placeholder or one deleted meanwhile, or an
        // answer that didn't come: said with its name, and the rest still go: STAB UI-03)
        let r: Board;
        try {
          r = await post("/api/micspam/add", { name: f.name, data: await base64Of(f) });
        } catch {
          t.problems.push(tr("bots:micspam.cantRead", { name: f.name }));
          continue;
        }
        if (r.error) t.problems.push(serverText(r));
        else {
          took(r);
          count(t, r);
        }
      }
      // (a single file that isn't a sound: said plainly)
      if (files.length === 1 && t.notSounds === 1) return void toast(tr("bots:micspam.notSound", { name: files[0].name }), true);
      report(t);
    }, tr("bots:micspam.adding"));

  /** The app window: the system's file picker (several files, sound packs too) or folder picker */
  const pick = (folder: boolean) =>
    act("micspam:add", async () => {
      const r = await post(folder ? "/api/micspam/pick-folder" : "/api/micspam/pick", {});
      if (r.cancelled) return;
      if (r.error) return void toast(serverText(r), true);
      took(r);
      const t = tally();
      count(t, r);
      report(t);
    }, tr("bots:micspam.adding"));

  const addTrack = (t: Track) =>
    act(`micspam:track:${t.path}`, async () => {
      const r = await post("/api/micspam/add-sound", { path: t.path });
      if (took(r)) toast(tr("bots:micspam.added", { count: 1 }));
    }, tr("bots:micspam.adding"));

  /** Every Sounds page track at once (the GameBanana packs installed there, round-end music, the Quake sounds) */
  const addAllTracks = () =>
    act("micspam:tracks", async () => {
      const r = await post("/api/micspam/add-sounds", {});
      if (r.error) return void toast(serverText(r), true);
      took(r);
      const t = tally();
      count(t, r);
      report(t);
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
        if (!e.dataTransfer.files?.length) return;
        e.preventDefault();
        // (read now: a dropped folder's files are walked after the drop)
        void droppedFiles(e.dataTransfer).then((files) => {
          if (files.length) addFiles(files);
        });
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
          onClick={() => (ON_THIS_COMPUTER ? pick(false) : picker.current?.click())}
        />
        <button type="button" className="btn small" disabled={full || adding} onClick={() => (ON_THIS_COMPUTER ? pick(true) : folderPicker.current?.click())}>
          {tr("bots:micspam.addFolder")}
        </button>
        <input
          ref={(el) => {
            folderPicker.current = el;
            // (a folder: the browser's own attribute, not in React's types)
            el?.setAttribute("webkitdirectory", "");
          }}
          type="file"
          multiple
          hidden
          onChange={(e) => {
            const files = [...(e.target.files ?? [])];
            e.target.value = "";
            if (files.length) addFiles(files);
          }}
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
        {d.sounds.length > 0 && <BusyButton className="btn small" busy={busy("micspam:tracks")} disabled={full || adding} label={tr("bots:micspam.addAll", { count: d.sounds.length })} busyLabel={tr("bots:micspam.adding")} onClick={addAllTracks} />}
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
