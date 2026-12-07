// The 3D view of the class (its own chunk, with three.js): the test range's picture, what happened
// said in it, and the few buttons that go with what's on show.

import { forwardRef, useEffect, useImperativeHandle, useMemo, useRef, useState } from "react";
import { RangeView, type Handle, type Note, type Paths } from "../range/RangeView";
import { RangeInfo } from "../range/RangeInfo";
import { layersFor } from "../range/layers";
import { MuteButton } from "../range/MuteButton";
import { ViewMenu } from "../range/ViewMenu";
import type { Act, Setup } from "../range/sim";
import type { Angle } from "../range/stage";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");
const rx = (k: string) => tr(k, undefined, "range");

export default forwardRef<{ act: (a: Act, by?: "edit") => void }, { setup: Setup; paths: Paths; label: string; caption: string; /** "run": against a normal player; "replay": what was played */ moves: "" | "run" | "replay"; onFail: () => void }>(function ClassRangeView({ setup: given, paths, label, caption, moves, onFail }, ref) {
  const view = useRef<Handle>(null);
  const [slow, setSlow] = useState(false);
  const [angle, setAngle] = useState<Angle>("auto");
  const [notes, setNotes] = useState<Note[]>([]);
  const [staged, setStaged] = useState<Setup["staged"]>({});
  const setup = useMemo(() => ({ ...given, staged }), [given, staged]);
  const [played, setPlayed] = useState(false);
  // (another tab: what was played there is over)
  useEffect(() => {
    setPlayed(false);
    setSlow(false);
  }, [moves]);
  const act = (a: Act, by?: "edit") => {
    setPlayed(true);
    view.current?.act(a, by);
  };
  useImperativeHandle(ref, () => ({ act }));
  return (
    <div className="cl-range" data-testid="range">
      <RangeView ref={view} setup={setup} paths={paths} view="side" speed={slow && moves ? 0.2 : 1} inset={false} label={label} onTick={() => undefined} onNotes={setNotes} onFail={onFail} />
      <div className="cl-says-what" role="status">
        {notes.length ? notes.map((n) => <p key={n.id}>{n.text}</p>) : caption && <p>{caption}</p>}
      </div>
      {moves && (
        <div className="cl-moves" role="group" aria-label={tx("tryHere")}>
          {moves === "run" && (
            <>
              <button type="button" className="btn small" onClick={() => act("race")}>
                {tx("race")}
              </button>
              <button type="button" className="btn small" onClick={() => act("jump")}>
                {tx("jump")}
              </button>
              <button type="button" className="btn small" title={rx("getShotNote")} onClick={() => act("shot")}>
                {rx("getShot")}
              </button>
            </>
          )}
          {moves === "replay" && played && (
            <>
              <button type="button" className="btn small" onClick={() => view.current?.replay()}>
                {rx("replay")}
              </button>
              <button type="button" className="btn small" onClick={() => view.current?.reset()}>
                {rx("reset")}
              </button>
            </>
          )}
          <button type="button" className="btn small" aria-pressed={slow} onClick={() => setSlow(!slow)}>
            {rx("slow")}
          </button>
          <ViewMenu
            place="class"
            {...layersFor(setup)}
            cameras={(["auto", "close", "side", "above"] as Angle[]).map((a) => [a, tx(`angle.${a}`)] as const)}
            camera={angle}
            onCamera={(a) => {
              setAngle(a as Angle);
              view.current?.angle(a as Angle);
            }}
          />
          <MuteButton />
          <RangeInfo setup={setup} onStaged={(k, on) => setStaged({ ...staged, [k]: on })} doing={moves === "replay" ? tr("range:shows.stagedClass") : undefined} />
        </div>
      )}
    </div>
  );
});
