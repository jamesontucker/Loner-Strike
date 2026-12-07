// The class's player model in Creature Studio's 3D view (its own chunk, with three.js): the
// model the game would put on the player for the team picked, playing the game's own player
// animations (idle, walk, run...). With a class it's the 3D test range (range/ClassRange): its
// abilities played, its speed and jump beside a stock player's; the plain model where that can't
// be drawn, and in Community's picture.

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { ClassRange } from "../range/ClassRange";
import type { Class } from "./classesApi";
import CreaturePreview from "../creatures/CreaturePreview";
import { lookModel } from "../creatures/creaturesApi";
import { errorText } from "../common/api";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const ZERO: [number, number, number] = [0, 0, 0];

export default function ClassPreview({ path, c }: { path: string; c?: Class }) {
  const [plain, setPlain] = useState(false);
  return c && !plain ? <ClassRange c={c} path={path} onFail={() => setPlain(true)} /> : <PlainModel path={path} />;
}

function PlainModel({ path }: { path: string }) {
  const look = useQuery({ queryKey: ["tools", "classes", "look", path], queryFn: ({ signal }) => lookModel(path, [], false, signal), staleTime: 60_000, retry: false, placeholderData: keepPreviousData });
  if (look.isPending)
    return (
      <p className="muted cl-wait">
        <span className="spinner" aria-hidden="true" /> {tx("openingModel")}
      </p>
    );
  if (look.isError) return <p className="cs-error">{errorText(look.error, tx("couldntOpenModel"))}</p>;
  if (!look.data.model) return <p className="cs-error">{look.data.modelError || tx("couldntOpenModel")}</p>;
  return <CreaturePreview look={look.data} skin={0} glow={ZERO} fallbackGlow={ZERO} scale={1} camera="class" waiting={look.isPlaceholderData} />;
}
