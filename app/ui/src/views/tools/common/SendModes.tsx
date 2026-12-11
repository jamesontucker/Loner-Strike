// "Send my … to": turn what's sent on on the servers too, in the modes it's on in on this computer. The
// app says what exactly that send would do to each server's modes (tools/modelists.rs), that's shown
// before anything is sent, and the send goes by it: a server whose modes changed since isn't sent to.
// Weapon Studio and Class Studio use it.

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { get } from "./api";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

type Change = { id: string; name: string; on: string[]; off: string[]; noFit: string[]; unread: boolean };
type Look = { servers: { id: string; name: string; plan: string; modes: Change[]; error?: string; users?: string[] }[]; error?: string };
export type Kind = "weapons" | "classes";

const look = (kind: Kind, q: { servers: string[]; add: string[]; remove: string[]; modes: boolean }, signal?: AbortSignal) => get<Look>(`/api/tools/${kind}/send-preview?q=${encodeURIComponent(JSON.stringify(q))}`, signal);
const plansOf = (l: Look | undefined) => Object.fromEntries((l?.servers ?? []).map((s) => [s.id, s.plan]));
/** What a send does to the servers' modes, a line for each server. */
const lines = (l: Look) =>
  l.error
    ? [tx("send.modesUnread")]
    : l.servers.flatMap((s) => {
        const some = (k: "on" | "off" | "noFit") => s.modes.filter((m) => m[k].length).map((m) => m.name);
        const say = [
          s.error ? tx("send.modesUnread") : "",
          some("on").length ? tx("send.resultOn", { list: some("on").join(", ") }) : "",
          some("off").length ? tx("send.resultOff", { list: some("off").join(", ") }) : "",
          ...s.modes.flatMap((m) => [m.noFit.length ? tx("send.noFit", { list: m.noFit.join(", "), mode: m.name }) : "", m.unread ? tx("send.unread", { mode: m.name }) : ""]),
          // (taking one off: what there still names it)
          s.users?.length ? tx("send.stillNamed", { list: s.users.join(", ") }) : "",
        ].filter(Boolean);
        return say.length ? [`${s.name}: ${say.join("; ")}`] : [];
      });

/** The checkbox, with what it would change: `field` goes above Send, `modes` and `plans` go with the
 *  send, which waits till `ready`. */
export function useSendModes(kind: Kind, servers: string[], names: string[]) {
  const [modes, setModes] = useState(true);
  const picked = servers.length > 0 && names.length > 0;
  const q = useQuery({ queryKey: ["tools", kind, "servers", "modes", [...servers].sort(), [...names].sort(), modes], queryFn: ({ signal }) => look(kind, { servers, add: names, remove: [], modes }, signal), enabled: picked, staleTime: 0 });
  const said = q.data ? lines(q.data) : [];
  const field = (
    <div className="cs-check">
      <label className="tl-check">
        <input type="checkbox" checked={modes} onChange={(e) => setModes(e.target.checked)} /> {tx("send.modes")}
      </label>
      <div role="status" className="muted">
        {picked && (q.isFetching ? tx("send.modesLooking") : q.isError ? tx("send.modesUnread") : said.length ? said.map((l) => <p key={l}>{l}</p>) : modes ? tx("send.modesNone") : "")}
      </div>
    </div>
  );
  return { field, modes, plans: plansOf(q.data), ready: picked && !q.isFetching && !!q.data && !q.data.error };
}

/** Taking one off a server, before it's done: what to ask (null: no mode changes), and its plan. */
export async function askOff(kind: Kind, server: { id: string; name: string }, name: string): Promise<{ text: string | null; plans: Record<string, string> }> {
  const l = await look(kind, { servers: [server.id], add: [], remove: [name], modes: false });
  const said = lines(l);
  return { text: said.length ? `${tx("send.removeTitle", { name, server: server.name })} ${said.join(" ")}` : null, plans: plansOf(l) };
}
/** Sending one again, without turning it on anywhere: its plan. */
export const planFor = async (kind: Kind, server: string, name: string) => plansOf(await look(kind, { servers: [server], add: [name], remove: [], modes: false }));

export type ModesDone = { modes?: string[]; modesOff?: string[]; unread?: string[]; noFit?: { mode: string; names: string[] }[] };
/** What a send did to a server's modes, for its line in the summary. */
export const modesDone = (r: ModesDone) => [
  r.modes?.length ? tx("send.resultOn", { list: r.modes.join(", ") }) : "",
  r.modesOff?.length ? tx("send.resultOff", { list: r.modesOff.join(", ") }) : "",
  ...(r.noFit ?? []).map((f) => tx("send.noFit", { list: f.names.join(", "), mode: f.mode })),
  ...(r.unread ?? []).map((mode) => tx("send.unread", { mode })),
];
