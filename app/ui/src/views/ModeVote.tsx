import { serverText, tr } from "../i18n";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJsonAt, postJson, targetKey, useActions } from "../api";
import { useTarget } from "../queries";
import type { Online } from "../types";
import { BusyButton, Info, useToast } from "../ui";
import { modeName } from "../gameText";
import { Fragment } from "react";
import { useModeGroups } from "../modeGroups";

type ModeVoteData = { modes: { id: string; name: string }[]; chosen: string[]; custom: boolean; error?: string };

/** Which modes players can vote for (rock the vote and the vote at map end), for the Rules page. */
export function ModeVoteList({ data }: { data: Online }) {
  const modeGroups = useModeGroups();
  const target = useTarget();
  const qc = useQueryClient();
  const toast = useToast();
  const { run, busy } = useActions();
  const queryKey = ["modevote", target];
  const q = useQuery({
    queryKey,
    queryFn: ({ signal }) => getJsonAt<ModeVoteData>("/api/modevote", target, signal),
    staleTime: 30000,
  });
  const setting = data.settings.find((s) => s.cvar === "gm_modevote");
  if (!setting) return null;
  const key = `modevote:${targetKey()}`;
  const working = busy(key);
  const send = (body: { modes?: string[]; reset?: boolean }, done: string) =>
    run(key, async () => {
      const r = await postJson<ModeVoteData>("/api/modevote", body);
      if (r.error) return toast(serverText(r), true);
      qc.setQueryData(queryKey, r);
      toast(done);
    }, tr("misc:modeVote.saving"));
  const d = q.data && !q.data.error ? q.data : null;
  const chosen = d?.chosen ?? [];
  const tick = (id: string, on: boolean) => {
    if (!d) return;
    // in the order of the mode list, so the file reads like modes.ini
    const next = d.modes.map((m) => m.id).filter((m) => (m === id ? on : chosen.includes(m)));
    send({ modes: next }, on ? tr("misc:modeVote.added") : tr("misc:modeVote.removed"));
  };
  const zombieToo = chosen.includes("zombie");
  return (
    <div className="modevote">
      <h3>
        {tr("misc:modeVote.title")}
        <Info text={tr("misc:modeVote.info")} />
        {working && (
          <span className="muted small-note">
            {" "}
            <span className="spinner" aria-hidden="true" />
            {tr("misc:modeVote.savingShort")}
          </span>
        )}
      </h3>
      {setting.value === "0" && <p className="muted small-note">{tr("misc:modeVote.off")}</p>}
      {q.isError || q.data?.error ? (
        <p className="muted small-note">{tr("misc:modeVote.loadFailed")}</p>
      ) : !d ? (
        <p className="muted small-note">{tr("misc:modeVote.loading")}</p>
      ) : (
        <>
          <div className="share-with">
            {/* (in their groups, as every mode list: modeGroups.ts) */}
            {modeGroups.group(d.modes, (m) => m).map((g) => (
              <Fragment key={g.id || "all"}>
                {g.id && <span className="mode-vote-group" role="heading" aria-level={4}>{g.label}</span>}
                {g.items.map((m) => (
                  <label key={m.id} className="follow-toggle small-note">
                    <input type="checkbox" checked={chosen.includes(m.id)} disabled={working} onChange={(e) => tick(m.id, e.target.checked)} /> {modeName(m)}
                    {m.id === "zp5" && !zombieToo && <span className="muted"> {tr("misc:modeVote.asZp")}</span>}
                  </label>
                ))}
              </Fragment>
            ))}
          </div>
          {d.custom && (
            <p className="small-note">
              <BusyButton className="btn small" busy={working} label={tr("misc:modeVote.useDefault")} busyLabel={tr("misc:modeVote.savingShort")} onClick={() => send({ reset: true }, tr("misc:modeVote.backToDefault"))} />
            </p>
          )}
        </>
      )}
    </div>
  );
}
