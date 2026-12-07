// The test range's sounds: each file read and decoded once, then played as often as it's fired (an
// <audio> element per shot asked the app for the file again every time).

/** one for the whole app: making it takes a tenth of a second */
let ctx: AudioContext | null = null;
const files = new Map<string, Promise<AudioBuffer | null>>();

export class SoundPlayer {
  private playing = new Set<AudioBufferSourceNode>();
  private gone = false;

  private get(url: string) {
    let f = files.get(url);
    if (!f) {
      f = (async () => {
        try {
          ctx ??= new AudioContext();
          const r = await fetch(url);
          if (!r.ok) return null;
          return await ctx.decodeAudioData(await r.arrayBuffer());
        } catch {
          return null;
        }
      })();
      files.set(url, f);
    }
    return f;
  }
  /** read (and the sound system started) while nothing else goes on */
  ready(urls: string[]) {
    const go = () => {
      if (!this.gone) for (const u of urls) void this.get(u);
    };
    if (typeof requestIdleCallback === "function") requestIdleCallback(go, { timeout: 2000 });
    else setTimeout(go, 400);
  }
  play(url: string) {
    void this.get(url).then((b) => {
      if (!b || !ctx || this.gone || this.playing.size > 6) return;
      void ctx.resume();
      const s = ctx.createBufferSource(), g = ctx.createGain();
      g.gain.value = 0.6;
      s.buffer = b;
      s.connect(g).connect(ctx.destination);
      s.onended = () => this.playing.delete(s);
      this.playing.add(s);
      s.start();
    });
  }
  stop() {
    this.gone = true;
    this.playing.forEach((s) => s.stop());
  }
}
