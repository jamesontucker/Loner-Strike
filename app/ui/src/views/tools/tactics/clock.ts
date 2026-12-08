// The preview's clock: what plays a plan and what's drawn at its time share it, so playing
// redraws the bots and the slider and nothing else.

import { useEffect, useState, useSyncExternalStore } from "react";

const SPEED = 2.2;

export class Clock {
  t = 0;
  playing = false;
  end = 10;
  private subs = new Set<() => void>();
  private frame = 0;
  private last = 0;
  subscribe = (f: () => void) => {
    this.subs.add(f);
    return () => void this.subs.delete(f);
  };
  private tell() {
    for (const f of this.subs) f();
  }
  seek(t: number) {
    this.pause();
    this.t = Math.max(0, Math.min(this.end, t));
    this.tell();
  }
  play() {
    if (this.playing) return;
    if (this.t >= this.end - 0.2) this.t = 0;
    this.playing = true;
    this.last = performance.now();
    const step = (now: number) => {
      this.t += Math.min(0.1, (now - this.last) / 1000) * SPEED;
      this.last = now;
      if (this.t >= this.end) {
        this.t = this.end;
        this.playing = false;
      } else this.frame = requestAnimationFrame(step);
      this.tell();
    };
    this.frame = requestAnimationFrame(step);
    this.tell();
  }
  pause() {
    cancelAnimationFrame(this.frame);
    if (!this.playing) return;
    this.playing = false;
    this.tell();
  }
}

export function useMakeClock() {
  const [clock] = useState(() => new Clock());
  useEffect(() => () => clock.pause(), [clock]);
  return clock;
}
export const useTime = (c: Clock) => useSyncExternalStore(c.subscribe, () => c.t);
export const usePlaying = (c: Clock) => useSyncExternalStore(c.subscribe, () => c.playing);
