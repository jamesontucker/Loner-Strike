// "Play it", in Weapon Studio and Class Studio: starts the game in a mode that has the weapon or class
// (turning it on there first if need be). A game that's already running gets new ones with its next map,
// so it's restarted, or the one the map has is handed over at once.

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { BusyButton, Sheet } from "../../../ui";
import { tryGet } from "./api";
import "./playsheet.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

type Mode = { id: string; name: string };

export function PlaySheet({ name, how, modes, on, running, loaded, working, onStart, onSwitch, onClose }: {
  name: string;
  /** how players get it in the game (in the mode picked: the zombie modes have their own menus) */
  how: string | ((mode: string) => string);
  modes: Mode[];
  /** the ids of those it's on in */
  on: string[];
  running: boolean;
  /** the running map has it (as it was when the map started) */
  loaded: boolean;
  working: string | null;
  onStart: (mode: string, restart: boolean) => void;
  onSwitch: () => void;
  onClose: () => void;
}) {
  const [mode, setMode] = useState(on[0] ?? (modes.some((m) => m.id === "classic") ? "classic" : (modes[0]?.id ?? "")));
  // (at its main menu a game isn't running a map, but it's open all the same)
  const state = useQuery({ queryKey: ["tools", "classes", "state"], queryFn: ({ signal }) => tryGet<{ online?: boolean; game_open?: boolean }>("/api/state", signal), staleTime: 0, gcTime: 0 });
  const open = running || !!state.data?.game_open || !!state.data?.online;
  const group = (list: Mode[], label: string) =>
    list.length > 0 && (
      <optgroup label={label}>
        {list.map((m) => (
          <option key={m.id} value={m.id}>
            {m.name}
          </option>
        ))}
      </optgroup>
    );
  return (
    <Sheet label={tx("play.title", { name })} className="sheet play-sheet" onClose={working ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{tx("play.title", { name })}</h2>
        <label className="play-field">
          <span>{tx("play.mode")}</span>
          <select value={mode} aria-label={tx("play.mode")} disabled={!!working} onChange={(e) => setMode(e.target.value)}>
            {group(modes.filter((m) => on.includes(m.id)), tx("play.onIn"))}
            {group(modes.filter((m) => !on.includes(m.id)), tx("play.others"))}
          </select>
        </label>
        <p className="cs-note">{[on.includes(mode) ? "" : tx("play.turnsOn", { mode: modes.find((m) => m.id === mode)?.name ?? mode }), open ? tx("play.restartNote") : "", typeof how === "function" ? how(mode) : how].filter(Boolean).join(" ")}</p>
        <div className="row">
          <BusyButton className="btn primary" busy={!!working} disabled={!!working || !mode || state.isPending} label={tx(open ? "play.restart" : "play.start")} busyLabel={working ?? ""} onClick={() => onStart(mode, open)} />
          {loaded && (
            <button type="button" className="btn" disabled={!!working} onClick={onSwitch}>
              {tr("toolsCommon:kit.useNow")}
            </button>
          )}
          <button type="button" className="btn" disabled={!!working} onClick={onClose}>
            {tx("cancel")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}
