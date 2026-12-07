// A class's player model by itself, in Creature Studio's 3D view (its own chunk, with three.js):
// where the test range can't be drawn, and in Community's picture.

import { keepPreviousData, useQuery } from "@tanstack/react-query";
import CreaturePreview from "../creatures/CreaturePreview";
import { lookModel } from "../creatures/creaturesApi";
import { errorText } from "../common/api";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const ZERO: [number, number, number] = [0, 0, 0];

export default function ClassPreview({ path }: { path: string }) {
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
