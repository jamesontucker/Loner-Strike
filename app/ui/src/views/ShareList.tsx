import { useEffect, useState } from "react";
import { getJson, isSharedId, postJson, targetKey, useActions } from "../api";
import { Info, Switch, useConfirm, useToast } from "../ui";
import { tr, serverText } from "../i18n";

export type ListId = "admins" | "bans" | "filter" | "welcome" | "messages";
type Data = { lists: Record<ListId, string[]>; targets: { id: string; name: string; local?: boolean }[] };
/** A target's name: this computer's game in the current language */
const targetName = (t: { name: string; local?: boolean }) => (t.local ? serverText({ m: t.name, m_key: "lists.yourGame", m_args: {} }, "m") : t.name);

/** "Share across servers" for one list: a change saved on any of the checked servers
 *  (or your game) is copied to the others. */
export function ShareList(props: { list: ListId; onShared?: () => void }) {
  // a server a friend shared with you: its lists are its owner's to share
  return isSharedId(targetKey()) ? null : <ShareListFor {...props} />;
}

function ShareListFor({ list, onShared }: { list: ListId; onShared?: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const [data, setData] = useState<Data | null>(null);
  // your own game is "local:cstrike" or "local:czero" (each shares on its own)
  const me = targetKey() === "local" ? (data?.targets.find((t) => t.id.startsWith("local:"))?.id ?? "local") : targetKey();
  const { run, busy } = useActions();
  // switched on but nothing ticked yet: the list of servers to tick
  const [picking, setPicking] = useState(false);
  // what the spinner says, for the change going on now
  const [doing, setDoing] = useState("");
  const load = () => getJson<Data>("/api/lists").then(setData).catch(() => null);
  useEffect(() => {
    load();
  }, []);
  if (!data || data.targets.length < 2) return null;

  // the list's name as the page calls it (sharing:listName.*), quoted in the sentences
  const label = tr(`sharing:listName.${list}`);
  const members = data.lists[list] ?? [];
  const on = members.includes(me) && members.length >= 2;
  const others = data.targets.filter((t) => t.id !== me);
  const nameOf = (id: string) => {
    const t = data.targets.find((x) => x.id === id);
    return t ? targetName(t) : id;
  };
  const key = `share:${list}:${me}`;

  /** Saves who shares the list. Resolves true when it was saved. */
  const set = async (next: string[], from: string, done: string, saying: string) => {
    let ok = false;
    setDoing(saying);
    await run(key, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/lists", { list, members: next, from }).catch(() => ({ error: tr("sharing:post.couldntReachTheApp") }));
      if (r.error) return toast(serverText({ ...r }), true);
      ok = true;
      toast(done);
      await load();
      if (from !== me) onShared?.();
    }, saying);
    return ok;
  };

  const turn = async (v: boolean) => {
    if (!v) {
      if (picking && !on) return setPicking(false);
      // the ones who stay keep sharing (they all have the same list, so any of them is the source)
      const rest = members.filter((m) => m !== me);
      return set(rest, rest.find((m) => data.targets.some((t) => t.id === m)) ?? rest[0] ?? me, tr("sharing:shareList.stopped", { list: label }), tr("sharing:shareList.stopping", { list: label }));
    }
    // a group already shares it: join that one and take its list
    if (members.length >= 2) {
      const names = members.map(nameOf).join(", ");
      if (!(await ask(tr("sharing:shareListFor.useTheSharedByThis", { label, servers: names }), { ok: tr("sharing:shareListFor.useTheSharedList") }))) return;
      // the source has to be one the app can open right now (your other game may not be)
      const from = members.find((m) => data.targets.some((t) => t.id === m)) ?? members[0];
      return set([...members, me], from, tr("sharing:shareList.nowSharingWith", { list: label, servers: names }), tr("sharing:shareList.sharingBusy", { list: label }));
    }
    // nothing shared yet: pick which servers to share with
    setPicking(true);
  };
  const tick = async (id: string, v: boolean) => {
    if (v) {
      if (!(await ask(tr("sharing:shareListFor.sAreReplacedWithThis", { server: nameOf(id), label }), { ok: tr("sharing:shareListFor.shareThe", { label }) }))) return;
      // the first tick starts the group, with this one in it
      const next = on ? [...members, id] : [me, id];
      // the list stays open when it didn't work, to try again
      if (await set(next, me, tr("sharing:shareList.nowShares", { name: nameOf(id), label }), tr("sharing:shareList.sharingWith", { name: nameOf(id), label }))) setPicking(false);
      return;
    }
    set(members.filter((m) => m !== id), me, tr("sharing:shareList.keepsOwn", { name: nameOf(id), label }), tr("sharing:shareList.stoppingWith", { name: nameOf(id), label }));
  };

  const working = busy(key);
  return (
    <div className="share-list">
      <label className="row">
        <Switch on={on || picking} onChange={turn} label={tr("sharing:shareListFor.shareAcrossServers")} disabled={working} />
        <span>{tr("sharing:shareListFor.shareAcrossServers")}<Info text={tr("sharing:shareListFor.changesToTheHereAre", { label })} /></span>
        {working && (
          <span className="muted small-note" role="status">
            <span className="spinner" aria-hidden="true" />
            {doing}
          </span>
        )}
      </label>
      {picking && !on && <p className="muted small-note">{tr("sharing:shareListFor.tickTheServersToShare")}</p>}
      {(on || picking) && (
        <div className="share-with">
          {others.map((t) => (
            <label key={t.id} className="follow-toggle small-note">
              <input type="checkbox" checked={on && members.includes(t.id)} disabled={working} onChange={(e) => tick(t.id, e.target.checked)} /> {targetName(t)}
            </label>
          ))}
        </div>
      )}
      {!on && members.length >= 2 && <p className="muted small-note">{tr("sharing:shareListFor.sharedBy", { servers: members.map(nameOf).join(", ") })}</p>}
    </div>
  );
}
