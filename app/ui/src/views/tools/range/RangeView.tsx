// The test range's picture: a canvas with the numbers and health bars over it, made again if the
// browser takes its 3D context away. The models load through the app's routes; without 3D or a
// player model it says so (onFail) and the studio shows its older preview instead.

import { forwardRef, useEffect, useImperativeHandle, useMemo, useRef, useState, type MutableRefObject } from "react";
import { Stopped, useRevive } from "../assets/context3d";
import { canDraw } from "../assets/modelMesh";
import { soundUrl } from "../creatures/creaturesApi";
import { loadKit, type Kit } from "./kits";
import { isOn, useLayers } from "./layers";
import { RangeSim, type Act, type Event, type Setup } from "./sim";
import { RangeStage, type Angle, type Kits, type Turned, type View } from "./stage";
import { isMuted, SoundPlayer, useMuted } from "./sounds";
import "./range.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "range");

export type Paths = { view?: string; gun?: string; me: string; stock?: string; target: string; projs: string[]; item?: string };
export type Handle = { /** `by: "edit"`: played back by itself after an edit (no sound) */ act: (a: Act, by?: "edit") => void; replay: () => void; reset: () => void; /** a class's camera */ angle: (a: Angle) => void };
export type Note = { id: number; text: string };

const QUIET = new Set(["display", "desc", "summary", "picked", "cost", "ammo_cost", "hud", "modes"]);
/** a class's camera goes there first (seconds) */
const LEAD = 0.4;
/** where each studio's side view was turned to: it stays through edits, other items and tabs */
const TURNED: Record<string, Turned | null> = {};

const calm = () => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

/** A note's words; a behavior's name comes from the studio's own list. */
function words(e: Extract<Event, { t: "note" }>) {
  const t = tx(`note.${e.key}`, e.vars as Vars) + (e.vars?.them ? ` ${tx("onThem")}` : "");
  return e.behavior && e.key.startsWith("did.") ? `${tr(`weapons:bh.${e.behavior}`)}: ${t}` : t;
}

export const RangeView = forwardRef<Handle, { setup: Setup; paths: Paths; view: View; speed: number; inset: boolean; baseSound?: string; label: string; onTick: (s: RangeSim) => void; onNotes: (n: Note[]) => void; onFail: () => void }>(function RangeView({ setup, paths, view, speed, inset, baseSound, label, onTick, onNotes, onFail }, ref) {
  const box = useRef<HTMLDivElement>(null);
  const over = useRef<HTMLDivElement>(null);
  const stage = useRef<RangeStage | null>(null);
  const sim = useRef<RangeSim | null>(null);
  const kits = useRef<Kits>({ view: null, me: null, stock: null, target: null, gun: null, proj: new Map(), item: null });
  const notes = useRef<Note[]>([]);
  const [loading, setLoading] = useState(true);
  const revive = useRevive();
  const lost = revive.round;
  const place = setup.cls ? "class" : "weapon";
  const [turned, setTurned] = useState(() => !!TURNED[place]);
  const now = useRef({ onTick, onNotes, onFail, baseSound });
  now.current = { onTick, onNotes, onFail, baseSound };

  const say = (e: Extract<Event, { t: "note" }>) => {
    const text = words(e);
    const list = notes.current.filter((n) => n.text !== text);
    notes.current = [...list, { id: (list[list.length - 1]?.id ?? 0) + 1, text }].slice(-3);
    now.current.onNotes(notes.current);
  };
  // (an edit played back by itself makes no noise)
  const quiet = useRef(false);
  const player = useRef<SoundPlayer | null>(null);
  const sound = (file: string) => {
    const f = file || now.current.baseSound;
    if (f && !quiet.current && !isMuted()) (player.current ??= new SoundPlayer()).play(soundUrl(f));
  };

  const muted = useMuted();
  useEffect(() => {
    if (muted) player.current?.hush();
  }, [muted]);

  // what it'll fire with, read before it's fired
  const heard = setup.w && !loading ? setup.w.snd_fire.trim() || baseSound || "" : "";
  useEffect(() => {
    if (heard) (player.current ??= new SoundPlayer()).ready(heard.split(/\s+/).map((f) => soundUrl(f)));
  }, [heard]);

  // the 3D view itself
  useEffect(() => {
    if (revive.stopped) return;
    if (!canDraw()) return now.current.onFail();
    const s = new RangeSim(setup);
    if (setup.cls) s.lead = LEAD;
    sim.current = s;
    // (a canvas of its own each time: one that lost its context can't draw again)
    const canvas = document.createElement("canvas");
    box.current!.prepend(canvas);
    let st: RangeStage;
    try {
      st = new RangeStage(box.current!, canvas, over.current!, kits.current, s, {
        tag: (k, vars) => tx(`tag.${k}`, vars),
        measure: (k, vars) => tx(`m.${k}`, vars),
        words: (k, n) => tx(`said.${k}`, { n: n ?? 0 }),
        onNote: say,
        onSound: sound,
        onTick: () => sim.current && now.current.onTick(sim.current),
        onTurned: (t) => {
          TURNED[place] = t;
          setTurned(!!t);
        },
      }, calm(), TURNED[place]);
    } catch {
      canvas.remove();
      return now.current.onFail();
    }
    stage.current = st;
    revive.watch(canvas, () => st.restored(), () => st.lost());
    st.setView(view);
    st.speed = speed;
    st.inset = inset;
    return () => {
      stage.current = null;
      st.dispose();
      canvas.remove();
      player.current?.stop();
      player.current = null;
    };
  }, [lost, revive.stopped]); // eslint-disable-line react-hooks/exhaustive-deps

  // the models: the players (they stay from weapon to weapon), then the weapon's own
  const held = [useRef<Kit[]>([]), useRef<Kit[]>([])];
  // (the view itself goes: runs before the models' own clean-up below)
  const gone = useRef(false);
  useEffect(() => {
    gone.current = false;
    return () => void (gone.current = true);
  }, []);
  const useKits = (was: MutableRefObject<Kit[]>, names: string, load: (get: (p?: string) => Promise<Kit | null>) => Promise<Partial<Kits> | null>, none: Partial<Kits>) =>
    // eslint-disable-next-line react-hooks/rules-of-hooks
    useEffect(() => {
      const ac = new AbortController();
      const mine: Kit[] = [], old = [...was.current];
      const get = async (p?: string) => {
        const k = p ? await loadKit(p, () => stage.current?.wake(), ac.signal) : null;
        if (k && ac.signal.aborted) k.dispose();
        else if (k) mine.push(k);
        return ac.signal.aborted ? null : k;
      };
      void load(get).then((got) => {
        if (ac.signal.aborted) return;
        if (!got) return now.current.onFail();
        Object.assign(kits.current, got);
        stage.current?.setKits();
        // (the last ones stayed up till now: a changed model isn't an empty hand for a moment)
        old.forEach((k) => k.dispose());
        was.current = mine;
      });
      return () => {
        ac.abort();
        if (was.current !== mine) mine.forEach((k) => k.dispose());
        if (!gone.current) return;
        Object.assign(kits.current, none);
        stage.current?.setKits();
        was.current.forEach((k) => k.dispose());
        was.current = [];
      };
    }, [names]); // eslint-disable-line react-hooks/exhaustive-deps
  useKits(
    held[0],
    [paths.me, paths.target, paths.stock].join("|"),
    async (get) => {
      setLoading(true);
      const [me, target, stock] = await Promise.all([get(paths.me), get(paths.target), get(paths.stock)]);
      setLoading(false);
      return me || target ? { me, target, stock } : null;
    },
    { me: null, target: null, stock: null },
  );
  useKits(
    held[1],
    [paths.view, paths.gun, paths.item, ...paths.projs].join("|"),
    async (get) => {
      const [v, gun, item, ...pj] = await Promise.all([get(paths.view), get(paths.gun), get(paths.item), ...paths.projs.map(get)]);
      return { view: v, gun, item, proj: new Map(paths.projs.map((p, i) => [p, pj[i]])) };
    },
    { view: null, gun: null, item: null, proj: new Map() },
  );

  // a changed weapon, distance or aim: the range starts over
  // (not for a new name or note: those don't change what it does)
  const key = useMemo(() => JSON.stringify(setup, (k, v) => (QUIET.has(k) ? undefined : v)), [setup]);
  const fresh = (seed: number, keepCamera: boolean) => {
    const s = new RangeSim({ ...setup, seed });
    if (setup.cls) s.lead = LEAD;
    sim.current = s;
    notes.current = [];
    now.current.onNotes([]);
    stage.current?.setSim(s, keepCamera);
    return s;
  };
  const first = useRef(true);
  useEffect(() => {
    if (first.current) first.current = false;
    else {
      fresh(setup.seed, true);
      stage.current?.poke();
      // a new distance is a new place to look from (the angle turned to stays)
      stage.current?.setView(view);
    }
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  // a layer switched in the View menu
  const shown = useLayers();
  useEffect(() => stage.current?.layersOn(), [shown]);
  useEffect(() => stage.current?.setView(view), [view]);
  useEffect(() => {
    if (stage.current) stage.current.speed = speed;
  }, [speed]);
  useEffect(() => {
    if (!stage.current) return;
    stage.current.inset = inset;
    stage.current.wake();
  }, [inset]);

  useImperativeHandle(ref, () => ({
    act: (a, by) => {
      quiet.current = by === "edit";
      // (a class's: only what's said about this one)
      if (setup.cls) {
        notes.current = [];
        now.current.onNotes([]);
      }
      stage.current?.aim(a);
      sim.current?.act(a);
      stage.current?.wake();
    },
    replay: () => {
      quiet.current = false;
      const s = sim.current;
      if (!s) return;
      const { seed, list, start } = s.recorded();
      const next = fresh(seed, true);
      if (list[0]) stage.current?.aim(list[0].act);
      next.play(list, start);
      stage.current?.wake();
    },
    angle: (a) => stage.current?.setAngle(a),
    reset: () => void fresh((sim.current?.setup.seed ?? 1) + 1, true),
  }));

  return (
    <div ref={box} className="rg-view" data-state="idle" role="group" aria-label={label}>
      <div ref={over} className="rg-over" aria-hidden="true" />
      {inset && isOn(place, "inset") && <span className={`rg-inset rg-inset-${view}`} aria-hidden="true" />}
      {revive.stopped && <Stopped onRetry={revive.retry} />}
      {turned && !revive.stopped && (place === "class" || view === "side") && (
        <button type="button" className="btn small v3d-home" onClick={() => stage.current?.resetView()}>
          {tr("assets:resetView")}
        </button>
      )}
      {loading && !revive.stopped && (
        <p className="muted cs-preview-wait rg-wait">
          <span className="spinner" aria-hidden="true" /> {tx("loading")}
        </p>
      )}
    </div>
  );
});
