// "Send my … to": turn what's sent on on the servers too, in the modes it's on in on this computer.
// It says which modes would change before anything is sent. Weapon Studio and Class Studio use it.

import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** A server's mode: `on`, what sending would turn on in it; `has`, what's in its list now. */
export type ServerMode = { id: string; name: string; on: string[]; has: string[] };

export function SendModes({ servers, names, on, onChange }: { /** the ones picked */ servers: { id: string; name: string; modes?: ServerMode[] }[]; names: string[]; on: boolean; onChange: (v: boolean) => void }) {
  const lines = servers.map((s) => ({ id: s.id, name: s.name, modes: (s.modes ?? []).filter((m) => m.on.some((n) => names.includes(n))).map((m) => m.name) })).filter((l) => l.modes.length);
  return (
    <div className="cs-check">
      <label className="tl-check">
        <input type="checkbox" checked={on} onChange={(e) => onChange(e.target.checked)} /> {tx("send.modes")}
      </label>
      {on && names.length > 0 && servers.length > 0 && (
        <p className="muted" role="status">
          {lines.length ? lines.map((l) => tx("send.modesIn", { server: l.name, list: l.modes.join(", ") })).join(" ") : tx("send.modesNone")}
        </p>
      )}
    </div>
  );
}

/** What a send did to a server's modes, for its line in the summary. */
export const modesDone = (r: { modes?: string[]; modesOff?: string[] }) => [r.modes?.length ? tx("send.resultOn", { list: r.modes.join(", ") }) : "", r.modesOff?.length ? tx("send.resultOff", { list: r.modesOff.join(", ") }) : ""];
/** The modes taking it off a server takes it out of, for the button's hint. */
export const modesOff = (modes: ServerMode[] | undefined, name: string) => {
  const list = (modes ?? []).filter((m) => m.has.includes(name)).map((m) => m.name);
  return list.length ? tx("send.offHint", { list: list.join(", ") }) : undefined;
};
