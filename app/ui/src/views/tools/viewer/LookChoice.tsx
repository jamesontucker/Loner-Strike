// The Layers panel's "Look" row (under Lighting): as the game draws the map, or brighter.

import { Info, Segmented } from "../../../ui";
import { useLookMode } from "./look";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "viewer");

export function LookChoice() {
  const mode = useLookMode((s) => s.mode);
  const setMode = useLookMode((s) => s.setMode);
  return (
    <div className="setting">
      <span className="name">
        {tx("look")}
        <Info text={tx("likeTheGameTheLight")} />
      </span>
      <Segmented values="game bright" labels="Like the game|Bright" current={mode} onPick={(v) => setMode(v === "bright" ? "bright" : "game")} label={tx("look")} />
    </div>
  );
}
