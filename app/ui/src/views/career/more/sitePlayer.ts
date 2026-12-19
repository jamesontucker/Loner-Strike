// FRAGAMP, the clan site's Winamp-style player: the person's own MP3 (nothing ships with the app)
// played through a live "Lo-fi (2004 web radio)" effect. Web Audio only, the file is never
// re-encoded: the element -> low-pass (~12.5 kHz) -> a light sample-rate crush (sample and hold in
// an AudioWorklet from a Blob URL; a gentler second low-pass where worklets can't load) -> mono
// -> the volume. Off: the element -> the volume. Toggling it while playing rewires the graph live.
import { useCallback, useEffect, useRef, useState } from "react";

const CRUSH = `class LsCrush extends AudioWorkletProcessor {
  constructor() { super(); this.h = []; this.n = 0; }
  static get parameterDescriptors() { return [{ name: "hold", defaultValue: 2, minValue: 1, maxValue: 8 }]; }
  process(inputs, outputs, p) {
    const i = inputs[0], o = outputs[0];
    const hold = Math.max(1, Math.round(p.hold[0]));
    let end = this.n;
    for (let ch = 0; ch < o.length; ch++) {
      const a = i[ch] || i[0], b = o[ch];
      if (!a) { b.fill(0); continue; }
      let n = this.n, h = this.h[ch] || 0;
      for (let k = 0; k < b.length; k++) { if (n % hold === 0) h = a[k]; b[k] = h; n++; }
      this.h[ch] = h; end = n % hold;
    }
    this.n = end;
    return true;
  }
}
registerProcessor("ls-crush", LsCrush);`;

/** the slider's 0-100 as a gain: low numbers stay low (30 is quiet) */
export const gainOf = (volume: number) => Math.pow(Math.max(0, Math.min(100, volume)) / 100, 2);
const FADE_S = 2.5;

/** "blocked": the webview wants a click first; "error": this engine can't play the file (no decoder,
 *  a broken file: WebKitGTK without its MP3 plugin, say), pressing play again won't help */
export type PlayerState = "stopped" | "playing" | "paused" | "blocked" | "error";

type AC = typeof AudioContext;
const AudioCtx: AC | undefined = typeof window !== "undefined" ? (window.AudioContext ?? (window as unknown as { webkitAudioContext?: AC }).webkitAudioContext) : undefined;

export class SitePlayer {
  readonly el: HTMLAudioElement;
  private ctx: AudioContext | null = null;
  private src: MediaElementAudioSourceNode | null = null;
  private gain: GainNode | null = null;
  private fx: AudioNode[] = [];
  private worklet: Promise<boolean> | null = null;
  private lofi: boolean;
  /** mono after the lo-fi chain (the customizer's Mono switch; only with lo-fi on) */
  private mono: boolean;
  private volume: number;
  private wake: (() => void) | null = null;
  private fadeTimer = 0;
  /** what the graph runs now ("lofi", "lofi-soft": the fallback, "+stereo" with Mono off, "clean", "" before it's built) */
  graph = "";
  onChange: () => void = () => {};

  constructor(url: string, volume: number, lofi: boolean, mono = true) {
    this.el = new Audio();
    this.el.preload = "metadata";
    this.el.loop = true;
    this.el.src = url;
    this.volume = volume;
    this.lofi = lofi;
    this.mono = mono;
    for (const ev of ["play", "pause", "timeupdate", "ended", "loadedmetadata", "error"]) this.el.addEventListener(ev, () => this.onChange());
  }

  /** the AudioContext and the element's source (once: an element feeds one source for good) */
  private async build() {
    if (this.ctx) return;
    if (!AudioCtx) {
      // (no Web Audio here: the element plays as it is, with its own volume)
      this.graph = "clean";
      return;
    }
    try {
      this.ctx = new AudioCtx();
      this.src = this.ctx.createMediaElementSource(this.el);
      this.gain = this.ctx.createGain();
      this.gain.gain.value = gainOf(this.volume);
      this.gain.connect(this.ctx.destination);
      await this.wire();
    } catch {
      // (no Web Audio here: the element plays as it is, with its own volume)
      this.ctx = null;
      this.src = null;
      this.gain = null;
      this.graph = "clean";
    }
  }

  private loadWorklet(): Promise<boolean> {
    if (!this.ctx) return Promise.resolve(false);
    if (!this.worklet) {
      const ctx = this.ctx;
      this.worklet = (async () => {
        if (!ctx.audioWorklet) return false;
        const url = URL.createObjectURL(new Blob([CRUSH], { type: "application/javascript" }));
        try {
          await ctx.audioWorklet.addModule(url);
          return true;
        } catch {
          return false;
        } finally {
          URL.revokeObjectURL(url);
        }
      })();
    }
    return this.worklet;
  }

  /** (re)connects element -> [effect] -> volume */
  private async wire() {
    const { ctx, src, gain } = this;
    if (!ctx || !src || !gain) return;
    const want = this.lofi;
    const wantMono = this.mono;
    const nodes: AudioNode[] = [];
    let kind = "clean";
    if (want) {
      const lp = ctx.createBiquadFilter();
      lp.type = "lowpass";
      lp.frequency.value = 12500;
      lp.Q.value = 0.6;
      nodes.push(lp);
      let crush: AudioNode | null = null;
      if (await this.loadWorklet()) {
        try {
          const w = new AudioWorkletNode(ctx, "ls-crush", { outputChannelCount: [2] });
          w.parameters.get("hold")?.setValueAtTime(2, ctx.currentTime);
          crush = w;
          kind = "lofi";
        } catch {
          crush = null;
        }
      }
      if (!crush) {
        const soft = ctx.createBiquadFilter();
        soft.type = "lowpass";
        soft.frequency.value = 9500;
        soft.Q.value = 0.5;
        crush = soft;
        kind = "lofi-soft";
      }
      nodes.push(crush);
      if (wantMono) {
        const mono = ctx.createGain();
        mono.channelCount = 1;
        mono.channelCountMode = "explicit";
        mono.channelInterpretation = "speakers";
        nodes.push(mono);
      }
    }
    // (the switches may have changed while the worklet loaded: the newest wins)
    if (want !== this.lofi || wantMono !== this.mono) return;
    src.disconnect();
    this.fx.forEach((n) => n.disconnect());
    let at: AudioNode = src;
    for (const n of nodes) {
      at.connect(n);
      at = n;
    }
    at.connect(gain);
    this.fx = nodes;
    this.graph = want && !wantMono ? `${kind}+stereo` : kind;
    this.onChange();
  }

  get state(): PlayerState {
    if (this.failed) return "error";
    if (this.blocked) return "blocked";
    if (!this.el.paused) return "playing";
    return this.el.currentTime > 0 ? "paused" : "stopped";
  }
  private blocked = false;
  private failed = false;

  /** plays; `fade` starts from silence up to the volume over a couple of seconds */
  async play(fade: boolean) {
    await this.build();
    const target = gainOf(this.volume);
    this.setLevel(fade ? 0 : target);
    if (this.ctx && this.ctx.state !== "running") {
      await Promise.race([this.ctx.resume().catch(() => undefined), new Promise((r) => setTimeout(r, 300))]);
    }
    try {
      await this.el.play();
      this.blocked = false;
      this.failed = false;
    } catch (e) {
      // NotAllowedError: the webview wants a click first (the play button does it); anything
      // else (NotSupportedError, a load error): this engine can't play the file
      if (e instanceof DOMException && e.name === "NotAllowedError") this.blocked = true;
      else this.failed = true;
      this.onChange();
      return;
    }
    if (this.ctx && this.ctx.state !== "running") this.resumeOnClick();
    if (fade) this.fadeTo(target, FADE_S);
    this.onChange();
  }

  private resumeOnClick() {
    if (this.wake) return;
    this.wake = () => {
      void this.ctx?.resume();
      this.unwake();
    };
    document.addEventListener("pointerdown", this.wake, { once: true });
  }
  private unwake() {
    if (this.wake) document.removeEventListener("pointerdown", this.wake);
    this.wake = null;
  }

  private setLevel(g: number) {
    window.clearInterval(this.fadeTimer);
    if (this.gain && this.ctx) {
      this.gain.gain.cancelScheduledValues(this.ctx.currentTime);
      this.gain.gain.setValueAtTime(g, this.ctx.currentTime);
      this.el.volume = 1;
    } else {
      this.el.volume = Math.min(1, g);
    }
  }

  private fadeTo(g: number, seconds: number) {
    if (this.gain && this.ctx) {
      const now = this.ctx.currentTime;
      this.gain.gain.cancelScheduledValues(now);
      this.gain.gain.setValueAtTime(this.gain.gain.value, now);
      this.gain.gain.linearRampToValueAtTime(g, now + seconds);
      return;
    }
    window.clearInterval(this.fadeTimer);
    const from = this.el.volume;
    const t0 = performance.now();
    this.fadeTimer = window.setInterval(() => {
      const f = Math.min(1, (performance.now() - t0) / (seconds * 1000));
      this.el.volume = Math.min(1, from + (g - from) * f);
      if (f >= 1) window.clearInterval(this.fadeTimer);
    }, 50);
  }

  pause() {
    this.el.pause();
  }
  stop() {
    this.el.pause();
    try {
      this.el.currentTime = 0;
    } catch {
      /* not loaded yet */
    }
    this.blocked = false;
    this.failed = false;
    this.onChange();
  }
  restart() {
    try {
      this.el.currentTime = 0;
    } catch {
      /* not loaded yet */
    }
  }
  setVolume(v: number) {
    this.volume = v;
    this.setLevel(gainOf(v));
  }
  setLofi(on: boolean) {
    if (on === this.lofi) return;
    this.lofi = on;
    if (this.ctx) void this.wire();
  }
  setMono(on: boolean) {
    if (on === this.mono) return;
    this.mono = on;
    if (this.ctx && this.lofi) void this.wire();
  }

  destroy() {
    window.clearInterval(this.fadeTimer);
    this.unwake();
    this.onChange = () => {};
    this.el.pause();
    this.el.removeAttribute("src");
    this.el.load();
    void this.ctx?.close().catch(() => undefined);
    this.ctx = null;
  }
}

/** The player for one file: made when there's a file, gone when the page closes (it stops) */
export function useSitePlayer(url: string | null, volume: number, lofi: boolean, mono = true) {
  const ref = useRef<SitePlayer | null>(null);
  const [, bump] = useState(0);
  const [time, setTime] = useState(0);
  useEffect(() => {
    if (!url) return;
    const p = new SitePlayer(url, volume, lofi, mono);
    ref.current = p;
    p.onChange = () => {
      setTime(Math.floor(p.el.currentTime || 0));
      bump((n) => n + 1);
    };
    bump((n) => n + 1);
    return () => {
      p.destroy();
      ref.current = null;
    };
    // (volume and lo-fi follow below without a new player)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [url]);
  useEffect(() => ref.current?.setVolume(volume), [volume]);
  useEffect(() => ref.current?.setLofi(lofi), [lofi]);
  useEffect(() => ref.current?.setMono(mono), [mono]);
  const p = ref.current;
  return {
    player: p,
    state: (p?.state ?? "stopped") as PlayerState,
    graph: p?.graph ?? "",
    time,
    play: useCallback((fade = false) => void ref.current?.play(fade), []),
    pause: useCallback(() => ref.current?.pause(), []),
    stop: useCallback(() => ref.current?.stop(), []),
    restart: useCallback(() => ref.current?.restart(), []),
  };
}
