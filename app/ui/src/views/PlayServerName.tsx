// Play's Server name: the own game's name in the scoreboard and friends' server list. One saved
// name, the Friends tab's (/api/share {action: "server"}: friends.cfg), sent without the join
// password so that stays as it is. Empty, the game is "<in-game name>'s game" (default_name,
// sharing.rs), shown as the field's placeholder.
import { useEffect, useState } from "react";
import { getJson, isAbort, postJson, targetKey, useActions } from "../api";
import { crossGo } from "../hubs";
import { serverText, tr, Trans, useT } from "../i18n";
import { capName, NameLeft } from "../serverName";
import { BusyButton, Info, useConfirm, useToast } from "../ui";

type Named = { name: string; default_name?: string; phase?: string; ok?: boolean; error?: string };

export function PlayServerName() {
  const { t } = useT("play");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [saved, setSaved] = useState<Named | null>(null);
  const [draft, setDraft] = useState<string | null>(null);
  const tk = targetKey();
  useEffect(() => {
    setSaved(null);
    setDraft(null);
    getJson<Named>("/api/share")
      .then((r) => setSaved("phase" in r ? r : null))
      .catch((e) => !isAbort(e) && setSaved(null));
  }, [tk]);
  // (a server's name is on its own page; this is the person's own game only)
  if (!saved || saved.default_name === undefined) return null;
  const key = `play:${tk}:server-name`;
  const value = draft ?? saved.name;
  const changed = draft !== null && draft.trim() !== saved.name;
  const save = () =>
    run(key, async () => {
      const r = await postJson<Named>("/api/share", { action: "server", name: value.trim() }).catch(() => null);
      if (!r || (r.ok === false && r.error)) return toast(serverText(r) || tr("common:errors.unreachable"), true);
      setSaved(r);
      setDraft(null);
      toast(tr("friends:server.savedGame"));
    }, tr("friends:server.saving"));
  return (
    <form
      className="field server-name"
      onSubmit={(e) => {
        e.preventDefault();
        if (changed && !busy(key)) void save();
      }}
    >
      <span id="start-server-name-label">{tr("friends:server.name")}<Info text={t("field.serverNameInfo")} /></span>
      <div className="server-name-row">
        <input
          id="start-server-name"
          aria-labelledby="start-server-name-label"
          className="search"
          placeholder={saved.default_name}
          value={value}
          spellCheck={false}
          onChange={(e) => setDraft(capName(e.target.value))}
        />
        <BusyButton className="btn" type="submit" busy={busy(key)} disabled={!changed} label={tr("friends:server.save")} busyLabel={tr("friends:server.saving")} />
      </div>
      <NameLeft name={value} />
      <small className="same-as">
        <Trans t={t} k="field.serverNameSame" components={{ friends: <button type="button" className="link inline" onClick={() => void crossGo("friends", ask, { key: "play", label: tr("nav:page.quickPlay") })} /> }} />
      </small>
    </form>
  );
}
