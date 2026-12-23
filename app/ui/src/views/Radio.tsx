import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { create } from "zustand";
import { tr } from "../i18n";

/** Internet radio, the site's little Winamp in the corner. Never autoplays: the stream is only
 *  requested on play, and stop drops the connection. Station, volume and whether it's open are
 *  remembered in localStorage when it's there. */
type Station = {
  name: string;
  /** its description's key in misc:radio.desc, kept for good: a new station takes the next free
   *  number wherever it goes in the list, so no other station's text moves */
  key: number;
  desc: string;
  stream: string;
  site: string;
  credit: string;
  /** SomaFM: its track list, and a Support SomaFM link */
  soma?: boolean;
  /** Rainwave: its own API */
  rainwave?: boolean;
  /** an Airtime station: its live-info API */
  airtime?: boolean;
  /** an AzuraCast station: its now-playing API */
  azuracast?: boolean;
  /** what's on now: SomaFM's or Rainwave's JSON, or an Icecast status-json.xsl */
  now?: string;
  /** the stream's mount in an Icecast status with several (the one ending in /stream if not given) */
  mount?: string;
  /** Nightride FM: the station's key in its /meta event stream */
  nightride?: string;
  /** laut.fm: its current_song API */
  lautfm?: boolean;
  /** a calm one, tagged Chill in the list */
  chill?: boolean;
  /** one the player added (kept on this computer, tagged Yours, with a remove button) */
  mine?: boolean;
};

const STATIONS: Station[] = [
  { name: "Bassdrive", key: 0, desc: "Worldwide drum and bass", stream: "https://ice.bassdrive.net/stream", site: "https://www.bassdrive.com/", credit: "Bassdrive", now: "https://ice.bassdrive.net/status-json.xsl" },
  { name: "Kniteforce Radio", key: 1, desc: "Old-school hardcore, jungle and breakbeat", stream: "https://kniteforce.out.airtime.pro/kniteforce_a", site: "https://kniteforce-radio.com/", credit: "Kniteforce Radio", airtime: true, now: "https://kniteforce.airtime.pro/api/live-info" },
  { name: "SomaFM The Trip", key: 2, desc: "Progressive house and trance", stream: "https://ice1.somafm.com/thetrip-128-mp3", site: "https://somafm.com/thetrip/", credit: "SomaFM: The Trip", soma: true, now: "https://somafm.com/songs/thetrip.json" },
  { name: "PsyStream", key: 3, desc: "Psytrance, from Goa to forest, by PsyMusic UK", stream: "https://radio.psymusic.co.uk/listen/psystream/lofi.mp3", site: "https://www.psymusic.co.uk/", credit: "PsyMusic UK: PsyStream", azuracast: true, now: "https://radio.psymusic.co.uk/api/nowplaying/psystream" },
  { name: "TechnoBase.FM", key: 4, desc: "Hands up, dance and techno, a German webradio classic", stream: "https://listener3.mp3.tb-group.fm/tb.mp3", site: "https://www.technobase.fm/", credit: "TechnoBase.FM" },
  { name: "HardBase.FM", key: 5, desc: "Hardstyle and jumpstyle", stream: "https://listener3.mp3.tb-group.fm/hb.mp3", site: "https://www.hardbase.fm/", credit: "HardBase.FM" },
  { name: "SomaFM DEF CON Radio", key: 6, desc: "Music for hacking, from the DEF CON hacker conference", stream: "https://ice1.somafm.com/defcon-128-mp3", site: "https://somafm.com/defcon/", credit: "SomaFM: DEF CON Radio", soma: true, now: "https://somafm.com/songs/defcon.json" },
  { name: "SceneSat", key: 7, desc: "Demoscene and computer music", stream: "https://streams.scenesat.com/main/hq.mp3", site: "https://scenesat.com/", credit: "SceneSat Radio", now: "https://streams.scenesat.com/status-json.xsl", mount: "/main/hq.mp3" },
  { name: "Rainwave", key: 8, desc: "Video game music, on air since 2003", stream: "https://relay.rainwave.cc/game.mp3", site: "https://rainwave.cc/", credit: "Rainwave", rainwave: true, now: "https://rainwave.cc/api4/info?sid=1" },
  { name: "0N 2000s", key: 9, desc: "Hits from the 2000s", stream: "https://0n-2000s.radionetz.de/0n-2000s.mp3", site: "https://www.0nlineradio.com/", credit: "0nlineradio: 2000s", now: "https://0n-2000s.radionetz.de/status-json.xsl", mount: "/0n-2000s.mp3" },
  { name: "Radio Bob Nu Metal", key: 10, desc: "Nu metal, from Korn to Linkin Park", stream: "https://streams.radiobob.de/numetal/mp3-192/", site: "https://www.radiobob.de/", credit: "Radio Bob" },
  { name: "Generations 2000s", key: 11, desc: "2000s rap and R&B, by Paris hip-hop station Generations", stream: "https://generations-2000.ice.infomaniak.ch/generations-2000.mp3", site: "https://generations.fr/radio/webradio/53/generations-2000-s", credit: "Generations: 2000s" },
  { name: "Generations R&B Classic", key: 12, desc: "Throwback R&B from the 90s and 2000s", stream: "https://generations-rnb-gold.ice.infomaniak.ch/generations-rnb-gold.mp3", site: "https://generations.fr/radio/webradio/20/generations-r-b-classic", credit: "Generations: R&B Classic" },
  { name: "90s90s Eurodance", key: 23, desc: "90s eurodance and Europop, the big dancefloor hits", stream: "https://streams.90s90s.de/eurodance/mp3-192/", site: "https://www.90s90s.de/", credit: "90s90s: Eurodance" },
  { name: "laut.fm Eurobeat", key: 24, desc: "Eurobeat, the Super Eurobeat and Initial D sound", stream: "https://eurobeat.stream.laut.fm/eurobeat", site: "https://laut.fm/eurobeat", credit: "laut.fm: Eurobeat", lautfm: true, now: "https://api.laut.fm/station/eurobeat/current_song" },
  { name: "SomaFM Metal Detector", key: 25, desc: "Metal of every kind, from thrash and doom to black metal", stream: "https://ice1.somafm.com/metal-128-mp3", site: "https://somafm.com/metal/", credit: "SomaFM: Metal Detector", soma: true, now: "https://somafm.com/songs/metal.json" },
  { name: "Radio Bob Metal", key: 26, desc: "Heavy metal, the classics and the new", stream: "https://streams.radiobob.de/bob-metal/mp3-192/", site: "https://www.radiobob.de/", credit: "Radio Bob: Metal" },
  { name: "Radio Bob 2000s Rock", key: 27, desc: "2000s rock, post-grunge and alt rock", stream: "https://streams.radiobob.de/2000er/mp3-192/", site: "https://www.radiobob.de/", credit: "Radio Bob: 2000s Rock" },
  { name: "SomaFM Groove Salad", key: 13, desc: "Ambient and downtempo", stream: "https://ice1.somafm.com/groovesalad-128-mp3", site: "https://somafm.com/groovesalad/", credit: "SomaFM: Groove Salad", soma: true, chill: true, now: "https://somafm.com/songs/groovesalad.json" },
  { name: "SomaFM Drone Zone", key: 14, desc: "Ambient textures with no beat", stream: "https://ice1.somafm.com/dronezone-128-mp3", site: "https://somafm.com/dronezone/", credit: "SomaFM: Drone Zone", soma: true, chill: true, now: "https://somafm.com/songs/dronezone.json" },
  { name: "SomaFM Fluid", key: 15, desc: "Instrumental hip-hop and future soul", stream: "https://ice1.somafm.com/fluid-128-mp3", site: "https://somafm.com/fluid/", credit: "SomaFM: Fluid", soma: true, chill: true, now: "https://somafm.com/songs/fluid.json" },
  { name: "SomaFM Deep Space One", key: 16, desc: "Deep ambient and space music", stream: "https://ice1.somafm.com/deepspaceone-128-mp3", site: "https://somafm.com/deepspaceone/", credit: "SomaFM: Deep Space One", soma: true, chill: true, now: "https://somafm.com/songs/deepspaceone.json" },
  { name: "SomaFM Vaporwaves", key: 17, desc: "Vaporwave, slowed and dreamy", stream: "https://ice1.somafm.com/vaporwaves-128-mp3", site: "https://somafm.com/vaporwaves/", credit: "SomaFM: Vaporwaves", soma: true, chill: true, now: "https://somafm.com/songs/vaporwaves.json" },
  { name: "Nightride FM Chillsynth", key: 18, desc: "Chill synthwave", stream: "https://stream.nightride.fm/chillsynth.mp3", site: "https://nightride.fm/", credit: "Nightride FM: Chillsynth", chill: true, nightride: "chillsynth", now: "https://nightride.fm/meta" },
  { name: "Radio Paradise Mellow Mix", key: 19, desc: "Mellow rock, folk and world music, mixed by hand", stream: "https://stream.radioparadise.com/mellow-192", site: "https://radioparadise.com/", credit: "Radio Paradise: Mellow Mix", chill: true },
  { name: "Rainwave OC ReMix", key: 20, desc: "Fan remixes of video game music", stream: "https://relay.rainwave.cc/ocremix.mp3", site: "https://rainwave.cc/ocremix/", credit: "Rainwave: OC ReMix", rainwave: true, chill: true, now: "https://rainwave.cc/api4/info?sid=2" },
  { name: "Rainwave Chiptune", key: 21, desc: "Chiptunes from old consoles and computers", stream: "https://relay.rainwave.cc/chiptune.mp3", site: "https://rainwave.cc/chiptune/", credit: "Rainwave: Chiptune", rainwave: true, chill: true, now: "https://rainwave.cc/api4/info?sid=4" },
  { name: "Rainwave Chill", key: 22, desc: "Calm video game music", stream: "https://relay.rainwave.cc/chill.mp3", site: "https://rainwave.cc/chill/", credit: "Rainwave: Chill", rainwave: true, chill: true, now: "https://rainwave.cc/api4/info?sid=6" },
];

/** Nightride FM: its /meta is a live event stream that opens with what's on every station. Read
 *  until our station shows up, then hang up. */
async function nightride(r: Response, key: string): Promise<string> {
  const reader = r.body?.getReader();
  if (!reader) return "";
  const dec = new TextDecoder();
  let buf = "";
  try {
    for (let n = 0; n < 50; n++) {
      const { value, done } = await reader.read();
      if (done) break;
      buf += dec.decode(value, { stream: true });
      for (const line of buf.split("\n")) {
        if (!line.startsWith("data:")) continue;
        try {
          const hit = [JSON.parse(line.slice(5))].flat().find((x: { station?: string }) => x?.station === key);
          if (hit) return [hit.artist, hit.title].filter(Boolean).join(" - ");
        } catch { /* half a line so far */ }
      }
    }
  } finally {
    reader.cancel().catch(() => {});
  }
  return "";
}

/** What's on now: SomaFM, Rainwave and AzuraCast stations list the track; Bassdrive (mostly live DJ sets) names the show. */
async function nowPlaying(s: Station, signal: AbortSignal): Promise<string> {
  if (!s.now) return "";
  const r = await fetch(s.now, { signal, cache: "no-store" });
  if (s.nightride) return nightride(r, s.nightride);
  const j = await r.json();
  if (s.soma) {
    const song = j?.songs?.[0];
    return song ? [song.artist, song.title].filter(Boolean).join(" - ") : "";
  }
  if (s.rainwave) {
    const song = j?.sched_current?.songs?.[0];
    const game = song?.albums?.[0]?.name;
    return song ? [song.title, game && `(${game})`].filter(Boolean).join(" ") : "";
  }
  if (s.airtime) return String(j?.current?.name ?? "").trim();
  if (s.azuracast) {
    const song = j?.now_playing?.song;
    return song ? [song.artist, song.title].filter(Boolean).join(" - ") : "";
  }
  if (s.lautfm) return j?.type === "song" ? [j?.artist?.name, j?.title].filter(Boolean).join(" - ") : "";
  const sources = [j?.icestats?.source].flat().filter(Boolean);
  const main = sources.find((x: { listenurl?: string }) => x.listenurl?.endsWith(s.mount ?? "/stream")) ?? sources[0];
  return String(main?.title ?? "").trim();
}
/** Why a station didn't play, from the audio element's MediaError code. 4 (no source it can play):
 *  on Linux the WebKitGTK player has no MP3/AAC decoder without GStreamer's plugins; on Windows
 *  WebView2 plays both, so there it's a stream that never arrived (as 2, the network). On
 *  Windows the stream is fetched by the WebView2 process (msedgewebview2.exe), which a firewall
 *  rule for Loner-Strike alone doesn't cover. Anything else: the plain message. */
const failed = (code = 0) => {
  const ua = typeof navigator === "undefined" ? "" : navigator.userAgent;
  const linux = /Linux/.test(ua) && !/Android/.test(ua);
  if (/Windows/.test(ua) && (code === 2 || code === 4)) return tr("misc:radio.failedWindows");
  if (code === 4) return tr(linux ? "misc:radio.failedCodecLinux" : "misc:radio.failedCodec");
  if (code === 2) return tr("misc:radio.failedNetwork");
  return tr("misc:radio.failed");
};
/** A station's description in the current language (by its key); the player's own show where they stream from. */
const desc = (s: Station) => (s.mine ? host(s.stream) : tr(`misc:radio.desc.${s.key}`));
const host = (url: string) => { try { return new URL(url).host; } catch { return url; } };

const keep = {
  get(k: string) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k: string, v: string) { try { localStorage.setItem(k, v); } catch { /* private window */ } },
  drop(k: string) { try { localStorage.removeItem(k); } catch { /* private window */ } },
};
/** The station picked last time, kept by name so new stations don't move anyone's pick. Older
 *  versions kept its place in the list instead, from before the two Generations stations went in
 *  at 11: those places are the keys now, with the two skipped. */
function savedStation(all: Station[]): number {
  const byName = all.findIndex((s) => s.name === keep.get("ls-radio-name"));
  if (byName >= 0) return byName;
  const old = Math.max(0, Number(keep.get("ls-radio-station")) || 0);
  return Math.max(0, all.findIndex((s) => !s.mine && s.key === (old >= 11 ? old + 2 : old)));
}

/** The player's own stations: a name and a stream link each, kept in this computer's app storage. */
const MINE_KEY = "ls-radio-custom";
const MINE_MAX = 30;
const NAME_MAX = 40;
function loadMine(): Station[] {
  let raw: unknown;
  try { raw = JSON.parse(keep.get(MINE_KEY) ?? "[]"); } catch { return []; }
  if (!Array.isArray(raw)) return [];
  const out: Station[] = [];
  for (const x of raw) {
    const name = typeof x?.name === "string" ? x.name.trim().slice(0, NAME_MAX) : "";
    const stream = typeof x?.stream === "string" ? x.stream : "";
    if (!name || !/^https?:\/\//i.test(stream) || out.length >= MINE_MAX) continue;
    if (STATIONS.some((s) => same(s.name, name)) || out.some((s) => same(s.name, name))) continue;
    out.push(mineStation(name, stream));
  }
  return out;
}
const mineStation = (name: string, stream: string): Station => ({ name, key: -1, desc: "", stream, site: "", credit: name, mine: true });
const saveMine = (mine: Station[]) => keep.set(MINE_KEY, JSON.stringify(mine.map((s) => ({ name: s.name, stream: s.stream }))));
const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Why a link can't be added, said plainly (a misc:radio.add.err key). */
class AddError extends Error {}
const PLAYLIST = /\.(pls|m3u)$/i;
const HLS = /\.m3u8$/i;

/** A .pls or .m3u playlist: the first stream link in it. Only works when the playlist's host lets
 *  web pages read it (SomaFM's do); otherwise the player is asked to paste the link inside. */
async function fromPlaylist(url: URL): Promise<string> {
  let text: string;
  try {
    const ctl = new AbortController();
    const timer = window.setTimeout(() => ctl.abort(), 8000);
    try {
      const r = await fetch(url.href, { cache: "no-store", signal: ctl.signal });
      if (!r.ok) throw new Error(String(r.status));
      text = (await r.text()).slice(0, 64 * 1024);
    } finally {
      clearTimeout(timer);
    }
  } catch {
    throw new AddError("playlistBlocked");
  }
  const pls = /^\s*File\d+\s*=\s*(https?:\/\/\S+)/im.exec(text)?.[1];
  const m3u = text.split(/\r?\n/).map((l) => l.trim()).find((l) => /^https?:\/\//i.test(l));
  const link = pls ?? m3u;
  if (!link) throw new AddError("playlistEmpty");
  return link;
}

/** Plays a link for a moment, muted, to see that it really is audio that answers. */
function tryStream(src: string, ms = 12000): Promise<void> {
  return new Promise((resolve, reject) => {
    const a = new Audio();
    a.muted = true;
    a.preload = "auto";
    let done = false;
    const end = (ok: boolean) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      a.pause();
      a.removeAttribute("src");
      a.load();
      if (ok) resolve(); else reject(new AddError("noPlay"));
    };
    const timer = window.setTimeout(() => end(false), ms);
    a.addEventListener("playing", () => end(true));
    a.addEventListener("error", () => end(false));
    a.src = src;
    a.play().catch((e: DOMException) => { if (e.name !== "AbortError") end(false); });
  });
}

/** A link as typed, made into the stream to keep: checked, a playlist opened, and heard once. */
async function checkLink(raw: string): Promise<string> {
  let url: URL;
  try { url = new URL(raw.trim()); } catch { throw new AddError("badUrl"); }
  if (url.protocol !== "http:" && url.protocol !== "https:") throw new AddError("badUrl");
  if (HLS.test(url.pathname)) throw new AddError("hls");
  let stream = url.href;
  if (PLAYLIST.test(url.pathname)) {
    stream = await fromPlaylist(url);
    if (HLS.test(new URL(stream).pathname)) throw new AddError("hls");
  }
  await tryStream(stream);
  return stream;
}
const reduce = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

type State = "stopped" | "connecting" | "playing" | "error";

/** Whether the radio is open, and what's on, for the button in the top bar. The player itself
 *  stays mounted in App so music keeps going whatever page or game is showing. */
const useRadioStore = create<{ open: boolean; on: boolean; label: string; pinned: boolean; toggle: () => void; close: () => void }>((set) => ({
  open: false,
  on: false,
  label: "",
  // setup keeps it open while its buttons are clicked (see pinRadio)
  pinned: false,
  toggle: () => set((s) => ({ open: !s.open })),
  close: () => set({ open: false }),
}));

/** Setup: the radio stays open while setup's own buttons are clicked. Let go again when
 *  setup closes. */
export function pinRadio(pinned: boolean) {
  useRadioStore.setState({ pinned });
}
/** Whether the player is open, and opening it (setup's "try the radio" pointer). */
export const useRadioOpen = () => useRadioStore((s) => s.open);
/** Whether a station is playing (or connecting). */
export const useRadioOn = () => useRadioStore((s) => s.on);
export const openRadio = () => useRadioStore.setState({ open: true });

/** The top bar's Radio button: opens the player under it; the light is on while it plays. */
export function RadioButton() {
  const { open, on, label, toggle } = useRadioStore();
  return (
    <button type="button" id="radio-button" className={`radio-toggle${on ? " on" : ""}`} aria-expanded={open} aria-controls="radio" onClick={toggle} title={on ? label : tr("misc:radio.title")}>
      <i aria-hidden="true" />{tr("misc:radio.button")}
    </button>
  );
}

export function Radio() {
  const [mine, setMine] = useState(loadMine);
  const all = useMemo(() => [...STATIONS, ...mine], [mine]);
  // (the callbacks below read the list as it is now)
  const allRef = useRef(all);
  allRef.current = all;
  const [at, setAt] = useState(() => savedStation(all));
  const [state, setState] = useState<State>("stopped");
  // (the last failure's MediaError code, for failed())
  const [errCode, setErrCode] = useState(0);
  const [seconds, setSeconds] = useState(0);
  const [vol, setVol] = useState(() => {
    const v = Number(keep.get("ls-radio-volume") ?? "70");
    return v >= 0 && v <= 100 ? v : 70;
  });
  const open = useRadioStore((s) => s.open);
  const pinned = useRadioStore((s) => s.pinned);
  // in setup the button sits on the centred card: the player opens right under it
  const [anchor, setAnchor] = useState<{ top: number; right: number } | null>(null);
  useLayoutEffect(() => {
    if (!open || !pinned) return setAnchor(null);
    const place = () => {
      const b = document.getElementById("radio-button")?.getBoundingClientRect();
      setAnchor(b ? { top: Math.round(b.bottom + 6), right: Math.max(8, Math.round(window.innerWidth - b.right)) } : null);
    };
    place();
    window.addEventListener("resize", place);
    return () => window.removeEventListener("resize", place);
  }, [open, pinned]);
  const [announce, setAnnounce] = useState("");
  const [track, setTrack] = useState("");
  const [list, setList] = useState(false);
  const audio = useRef<HTMLAudioElement | null>(null);
  const tick = useRef<number | null>(null);
  const stateRef = useRef<State>("stopped");
  const canvas = useRef<HTMLCanvasElement>(null);
  const titleRef = useRef<HTMLDivElement>(null);
  const playRef = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLElement>(null);
  const station = all[Math.min(at, all.length - 1)];

  const set = (s: State) => {
    stateRef.current = s;
    setState(s);
  };
  if (!audio.current && typeof Audio !== "undefined") {
    audio.current = new Audio();
    audio.current.preload = "none";
  }

  // Drop the stream completely, so nothing keeps downloading in the background
  const disconnect = useCallback(() => {
    if (tick.current) clearInterval(tick.current);
    tick.current = null;
    const a = audio.current;
    if (!a) return;
    a.pause();
    a.removeAttribute("src");
    a.load();
  }, []);
  const fail = useCallback((code = 0) => {
    // (read before disconnect: dropping the source clears the element's error)
    setErrCode(code);
    disconnect();
    set("error");
  }, [disconnect]);

  const play = useCallback((index = at) => {
    const a = audio.current;
    if (!a || stateRef.current === "playing" || stateRef.current === "connecting") return;
    set("connecting");
    setSeconds(0);
    let last = 0;
    let stuck = 0;
    a.src = allRef.current[index].stream;
    a.play().catch((e: DOMException) => { if (e.name !== "AbortError" && stateRef.current === "connecting") fail(a.error?.code ?? (e.name === "NotSupportedError" ? 4 : 0)); });
    // once a second: the clock, and give up if the stream hasn't moved for 15 s
    tick.current = window.setInterval(() => {
      if (a.currentTime > last) { last = a.currentTime; stuck = 0; } else stuck++;
      if (stateRef.current === "playing" && !stuck) setSeconds((s) => s + 1);
      if (stuck >= 15) fail();
    }, 1000);
  }, [at, fail]);

  const stop = () => {
    disconnect();
    set("stopped");
    setSeconds(0);
  };

  // to a station by its place in the list, playing on if it was playing
  const tuneTo = (next: number) => {
    const wasOn = stateRef.current === "playing" || stateRef.current === "connecting";
    if (wasOn) disconnect();
    setAt(next);
    const s = allRef.current[next];
    keep.set("ls-radio-name", s.name);
    keep.drop("ls-radio-station");
    set("stopped");
    setSeconds(0);
    setAnnounce(`${s.name}, ${desc(s).toLowerCase()}`);
    if (wasOn) play(next);
  };
  // picking one from the list plays it, even when the radio was stopped
  const pick = (next: number) => {
    const wasOn = stateRef.current === "playing" || stateRef.current === "connecting";
    tuneTo(next);
    if (!wasOn) play(next);
  };
  const tune = (step: number) => tuneTo((at + step + all.length) % all.length);
  // any station but this one
  const shuffle = () => tuneTo((at + 1 + Math.floor(Math.random() * (all.length - 1))) % all.length);

  // Adding your own station: a name and a stream link, checked (and heard, muted) before it's kept
  const [adding, setAdding] = useState(false);
  const [newName, setNewName] = useState("");
  const [newLink, setNewLink] = useState("");
  const [addErr, setAddErr] = useState("");
  const [checking, setChecking] = useState(false);
  const nameRef = useRef<HTMLInputElement>(null);
  const addOpenRef = useRef<HTMLButtonElement>(null);
  const closeAdd = () => {
    setAdding(false);
    setAddErr("");
    requestAnimationFrame(() => addOpenRef.current?.focus());
  };
  const add = async (e: React.FormEvent) => {
    e.preventDefault();
    if (checking) return;
    const name = newName.trim();
    const err = (k: string, o?: Record<string, string | number>) => setAddErr(tr(`misc:radio.add.err.${k}`, o));
    if (!name) return err("noName");
    if (allRef.current.some((s) => same(s.name, name))) return err("taken", { name });
    if (mine.length >= MINE_MAX) return err("full", { max: MINE_MAX });
    if (!newLink.trim()) return err("badUrl");
    setAddErr("");
    setChecking(true);
    try {
      const stream = await checkLink(newLink);
      const next = [...allRef.current.filter((s) => s.mine), mineStation(name, stream)];
      saveMine(next);
      setMine(next);
      allRef.current = [...STATIONS, ...next];
      setNewName("");
      setNewLink("");
      setAdding(false);
      pick(allRef.current.length - 1);
    } catch (x) {
      err(x instanceof AddError ? x.message : "noPlay");
    } finally {
      setChecking(false);
    }
  };
  // removing one: the list closes up around it (removing the one that is on stops it)
  const remove = (i: number) => {
    const gone = all[i];
    if (!gone?.mine) return;
    const next = mine.filter((s) => s !== gone);
    saveMine(next);
    if (i === at) {
      disconnect();
      set("stopped");
      setSeconds(0);
      setAt(0);
      keep.set("ls-radio-name", STATIONS[0].name);
    } else if (i < at) setAt(at - 1);
    allRef.current = [...STATIONS, ...next];
    setMine(next);
    setAnnounce(tr("misc:radio.add.removed", { name: gone.name }));
  };

  useEffect(() => {
    const a = audio.current;
    if (!a) return;
    const onPlaying = () => { if (stateRef.current === "connecting") set("playing"); };
    const onWaiting = () => { if (stateRef.current === "playing") set("connecting"); };
    const onError = () => { if (stateRef.current === "playing" || stateRef.current === "connecting") fail(a.error?.code ?? 0); };
    a.addEventListener("playing", onPlaying);
    a.addEventListener("waiting", onWaiting);
    a.addEventListener("error", onError);
    return () => {
      a.removeEventListener("playing", onPlaying);
      a.removeEventListener("waiting", onWaiting);
      a.removeEventListener("error", onError);
    };
  }, [fail]);
  // stop for good when the app closes this view
  useEffect(() => disconnect, [disconnect]);

  useEffect(() => {
    if (audio.current) audio.current.volume = vol / 100;
    keep.set("ls-radio-volume", String(vol));
  }, [vol]);

  // Fake spectrum: bars that bounce while playing, a still picture with reduced motion
  useEffect(() => {
    const ctx = canvas.current?.getContext("2d");
    if (!ctx || !open) return;
    const BARS = 18;
    const levels = Array(BARS).fill(0);
    const peaks = Array(BARS).fill(0);
    const signal = getComputedStyle(document.documentElement).getPropertyValue("--signal").trim() || "#c4b550";
    const draw = () => {
      ctx.clearRect(0, 0, 74, 22);
      ctx.fillStyle = signal;
      for (let i = 0; i < BARS; i++) {
        const h = Math.max(1, Math.round(levels[i] * 20));
        ctx.globalAlpha = 0.85;
        ctx.fillRect(i * 4 + 1, 22 - h, 3, h);
        ctx.globalAlpha = 1;
        if (peaks[i] > 0.05) ctx.fillRect(i * 4 + 1, 21 - Math.round(peaks[i] * 20), 3, 1);
      }
    };
    const on = state === "playing";
    if (!on || reduce) {
      for (let i = 0; i < BARS; i++) levels[i] = on ? 0.25 + 0.55 * Math.abs(Math.sin(i * 0.9)) * (1 - i / (BARS * 1.6)) : 0;
      draw();
      return;
    }
    let alive = true;
    let timer = 0;
    const step = () => {
      if (!alive) return;
      for (let i = 0; i < BARS; i++) {
        // lows a bit louder than highs, like most music
        const target = Math.random() * (1 - i / (BARS * 1.6)) * (Math.random() < 0.2 ? 1 : 0.7);
        levels[i] = target > levels[i] ? target : levels[i] * 0.82;
        peaks[i] = Math.max(levels[i], peaks[i] - 0.03);
      }
      draw();
      timer = window.setTimeout(() => requestAnimationFrame(step), 60);
    };
    step();
    return () => { alive = false; clearTimeout(timer); };
  }, [state, open]);

  // What's on now, asked for only while a station is playing
  useEffect(() => {
    setTrack("");
    if (state !== "playing") return;
    const ctl = new AbortController();
    const ask = () => nowPlaying(station, ctl.signal).then((t) => setTrack(t.slice(0, 120))).catch(() => { /* keep the station name */ });
    ask();
    const id = window.setInterval(ask, 20000);
    return () => { ctl.abort(); clearInterval(id); };
  }, [state, station]);

  // Title marquee: scrolls only when it doesn't fit, and never with reduced motion
  const title = state === "error" ? failed(errCode) : track ? `${at + 1}. ${station.name} · ${track}` : `${at + 1}. ${station.name} · ${desc(station)}`;
  const [scroll, setScroll] = useState(false);
  useEffect(() => {
    const box = titleRef.current;
    const span = box?.firstElementChild as HTMLElement | null;
    if (!box || !span) return;
    setScroll(false);
    requestAnimationFrame(() => setScroll(!reduce && span.offsetWidth > box.clientWidth));
  }, [title, open]);

  const close = () => {
    useRadioStore.getState().close();
    document.getElementById("radio-button")?.focus();
  };
  // the button's light and tooltip follow what's playing
  useEffect(() => {
    useRadioStore.setState({ on: state === "playing" || state === "connecting", label: state === "playing" ? tr("misc:radio.playing", { name: station.name }) : "" });
  }, [state, station]);
  // opening moves focus to Play; Escape or a click elsewhere closes it again
  useEffect(() => {
    if (!open) return;
    requestAnimationFrame(() => playRef.current?.focus());
    // not when a dialog is open over the app, or when focus is somewhere else on the page
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || document.getElementById("root")?.hasAttribute("inert")) return;
      const at = document.activeElement;
      if (at && at !== document.body && !panel.current?.contains(at) && !document.getElementById("radio-button")?.contains(at)) return;
      close();
    };
    const onDown = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!useRadioStore.getState().pinned && !panel.current?.contains(t) && !document.getElementById("radio-button")?.contains(t)) useRadioStore.getState().close();
    };
    document.addEventListener("keydown", onKey);
    document.addEventListener("pointerdown", onDown);
    return () => { document.removeEventListener("keydown", onKey); document.removeEventListener("pointerdown", onDown); };
  }, [open]);

  const clock = `${String(Math.floor(seconds / 60) % 100).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;

  if (!open) return <p className="sr-only" aria-live="polite">{announce}</p>;
  return (
    <section ref={panel} id="radio" className="radio" aria-label={tr("misc:radio.title")} style={anchor ? { top: anchor.top, right: anchor.right } : undefined}>
      <div className="radio-bar">
        <span>{tr("misc:radio.heading")}</span>
        <button type="button" onClick={close} aria-label={tr("misc:radio.close")}>
          <svg width="8" height="8" viewBox="0 0 8 8" aria-hidden="true"><path d="M0 6h8v2H0z" /></svg>
        </button>
      </div>
      <div className="radio-lcd">
        <span className={`radio-time${state === "playing" || state === "connecting" ? "" : " off"}`} aria-hidden="true">{clock}</span>
        <div ref={titleRef} className={`radio-title${scroll ? " scroll" : ""}`}>
          <span data-t={scroll ? title : undefined} style={scroll ? ({ "--marquee-s": `${Math.round(title.length / 4)}s` } as React.CSSProperties) : undefined}>{title}</span>
        </div>
        <canvas ref={canvas} className="radio-vis" width={74} height={22} aria-hidden="true" />
        <div className="radio-info">
          <span>MP3</span>
          <span>{tr(`misc:radio.state.${state}`)}</span>
          <b className={state === "playing" ? "" : "off"}>{tr("misc:radio.live")}</b>
        </div>
      </div>
      <div className="radio-controls">
        <button type="button" onClick={() => tune(-1)} aria-label={tr("misc:radio.prev")}>
          <svg width="12" height="10" viewBox="0 0 12 10" aria-hidden="true"><path d="M0 0h2v10H0zM12 0v10L3 5z" /></svg>
        </button>
        <button ref={playRef} type="button" onClick={() => play()} aria-label={tr("misc:radio.play")}>
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true"><path d="M1 0l9 5-9 5z" /></svg>
        </button>
        <button type="button" onClick={stop} aria-label={tr("misc:radio.stop")}>
          <svg width="9" height="9" viewBox="0 0 9 9" aria-hidden="true"><path d="M0 0h9v9H0z" /></svg>
        </button>
        <button type="button" onClick={() => tune(1)} aria-label={tr("misc:radio.next")}>
          <svg width="12" height="10" viewBox="0 0 12 10" aria-hidden="true"><path d="M10 0h2v10h-2zM0 0v10l9-5z" /></svg>
        </button>
        <button type="button" onClick={shuffle} aria-label={tr("misc:radio.random")} title={tr("misc:radio.random")}>
          <svg width="13" height="10" viewBox="0 0 13 10" aria-hidden="true"><path d="M0 7h2.2L6.4 2H10V0l3 2.5L10 5V3.2H7L2.8 8.2H0zM0 1.8h2.8l1.6 1.9-.8.9L2.2 3H0zM7 6.8h3V5l3 2.5L10 10V8H6.4L5 6.3l.8-.9z" /></svg>
        </button>
        <input type="range" min={0} max={100} value={vol} onChange={(e) => setVol(Number(e.target.value))} aria-label={tr("misc:radio.volume")} style={{ "--fill": `${vol}%` } as React.CSSProperties} />
        <button type="button" onClick={() => setList((l) => !l)} aria-label={tr("misc:radio.stations")} aria-expanded={list} aria-controls="radio-list" title={tr("misc:radio.stations")}>
          <svg width="11" height="10" viewBox="0 0 11 10" aria-hidden="true"><path d="M0 0h2v2H0zM3 0h8v2H3zM0 4h2v2H0zM3 4h8v2H3zM0 8h2v2H0zM3 8h8v2H3z" /></svg>
        </button>
      </div>
      {list && (
        <ol id="radio-list" className="radio-list">
          {all.map((s, i) => (
            <li key={s.name} className={s.mine ? "radio-mine" : undefined}>
              <button type="button" aria-current={i === at ? "true" : undefined} onClick={() => pick(i)}>
                <span>{i + 1}. {s.name}{s.chill && <em className="radio-tag">{tr("misc:radio.chill")}</em>}{s.mine && <em className="radio-tag mine">{tr("misc:radio.mine")}</em>}</span>
                <small>{desc(s)}</small>
              </button>
              {s.mine && (
                <button type="button" className="radio-remove" onClick={() => remove(i)} aria-label={tr("misc:radio.add.remove", { name: s.name })} title={tr("misc:radio.add.remove", { name: s.name })}>
                  <svg width="8" height="8" viewBox="0 0 8 8" aria-hidden="true"><path d="M1 0l3 3 3-3 1 1-3 3 3 3-1 1-3-3-3 3-1-1 3-3-3-3z" /></svg>
                </button>
              )}
            </li>
          ))}
        </ol>
      )}
      {list && !adding && (
        <button ref={addOpenRef} type="button" className="radio-add-open" onClick={() => { setAdding(true); requestAnimationFrame(() => nameRef.current?.focus()); }}>
          + {tr("misc:radio.add.open")}
        </button>
      )}
      {list && adding && (
        <form className="radio-add" onSubmit={add} aria-busy={checking} noValidate>
          <label>
            <span>{tr("misc:radio.add.name")}</span>
            <input ref={nameRef} value={newName} maxLength={NAME_MAX} onChange={(e) => setNewName(e.target.value)} disabled={checking} />
          </label>
          <label>
            <span>{tr("misc:radio.add.link")}</span>
            <input type="url" inputMode="url" spellCheck={false} value={newLink} placeholder="https://" onChange={(e) => setNewLink(e.target.value)} disabled={checking} />
          </label>
          <p className="radio-add-hint">{tr("misc:radio.add.hint")}</p>
          {addErr && <p className="radio-add-err" role="alert">{addErr}</p>}
          <div className="radio-add-row">
            <button type="submit" disabled={checking}>{checking ? <><span className="spinner" aria-hidden="true" />{tr("misc:radio.add.checking")}</> : tr("misc:radio.add.save")}</button>
            <button type="button" onClick={closeAdd} disabled={checking}>{tr("misc:radio.add.cancel")}</button>
          </div>
        </form>
      )}
      <p className="radio-credit">
        {station.mine ? <span>{host(station.stream)}</span> : <a href={station.site} target="_blank" rel="noreferrer">{station.credit}</a>}
        {station.soma && <a href="https://somafm.com/support/" target="_blank" rel="noreferrer">{tr("misc:radio.support")}</a>}
      </p>
      <p className="sr-only" aria-live="polite">{announce}</p>
    </section>
  );
}
