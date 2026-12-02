// Yours: the creations this computer registered (sent to the Loner-Strike list, or waiting to
// be), and the packages made so far.

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { copyText } from "../../../api";
import { BusyButton, LoadError, useToast } from "../../../ui";
import { errorText, post } from "../common/api";
import { Empty, Loading } from "../common";
import { KIND_LABEL, ago, mine, reveal, sizeText, type Mine } from "./communityApi";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

function MineState({ m }: { m: Mine }) {
  if (m.state === "listed" || m.state === "sent") return <span className="cm-ok">{tx("listedInCommunityItShows")}</span>;
  if (m.state === "pending") return <span className="cm-warn">{tx("waitingForAModeratorTo")}</span>;
  if (m.state === "refused") return <span className="cm-bad"><Trans t={tx} k="refusedFixItAndAdd" vars={{ v1: m.error || tx("theLonerStrikeListTurned") }} /></span>;
  return <span className="cm-warn">Waiting to be sent (the Loner-Strike list didn't answer; it's tried again each time you open this)</span>;
}

type UnlistAnswer = { state?: "needs-proof" | "unlisted" | "listed" | null; code?: string | null; how?: string | null; note?: string | null; error?: string };

/** Unlist / List again for one of yours: the list service gives a code to put on the GameBanana
 *  page (that's the proof it's yours, as for registering), then does it once the page shows it. */
function UnlistControl({ m }: { m: Mine }) {
  const toast = useToast();
  const key = `${m.item.model === "Spray" ? "spray" : "mod"}:${m.item.gb}`;
  const [listed, setListed] = useState(true);
  const [proof, setProof] = useState<UnlistAnswer | null>(null);
  const [busy, setBusy] = useState(false);
  const ask = async () => {
    setBusy(true);
    try {
      const action = listed ? "unlist" : "list";
      const r = await post<UnlistAnswer>("/api/tools/community/unlist", { key, action });
      if (r.error) {
        // (the list knows better than this computer which way it is)
        if (/already unlisted/i.test(r.error)) setListed(false);
        else if (/already on the list/i.test(r.error)) setListed(true);
        toast(r.error, true);
        return;
      }
      if (r.state === "needs-proof") return setProof(r);
      setProof(null);
      setListed(r.state === "listed");
      toast(r.state === "unlisted" ? tx("isUnlisted", { name: m.item.name, v2: r.note ?? "" }) : tx("isOnTheListAgain", { name: m.item.name, v2: r.note ?? "" }));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="stack-tight">
      <BusyButton className="btn small" busy={busy} busyLabel={tx("checking")} label={proof ? tx("iVeAddedItCheck") : listed ? tx("unlist") : tx("listAgain")} onClick={() => void ask()} />
      {proof?.code && (
        <div className="small-note">
          <p>
            {proof.how} <code>{proof.code}</code>{" "}
            <button type="button" className="btn small" onClick={async () => toast((await copyText(proof.code ?? "")) ? tx("copied") : tx("couldnTCopyIt"))}>{tx("copy")}</button>
          </p>
          {proof.note && <p className="muted">{proof.note}</p>}
        </div>
      )}
    </div>
  );
}

export default function Yours({ onPublish }: { onPublish: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "mine"], queryFn: ({ signal }) => mine(signal), retry: false });
  if (q.isPending) return <Loading text={tx("loadingWhatYouVePublished")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("couldnTLoadWhatYou2"))} onRetry={() => q.refetch()} />;
  const { mine: list, packages } = q.data;
  if (!list.length && !packages.length)
    return (
      <Empty title={tx("nothingPublishedYet")} text={tx("makeAPackageOfA")}>
        <button className="btn primary" onClick={onPublish}>{tx("publishAMap")}</button>
      </Empty>
    );
  const show = async (file: string) => {
    const r = await reveal(file);
    if (r.error) toast(r.error, true);
  };
  return (
    <div className="stack-tight">
      <div className="row">
        <BusyButton className="btn" busy={q.isFetching} label={tx("refresh")} busyLabel={tx("loading")} onClick={() => q.refetch()} />
      </div>
      {list.length > 0 && (
        <section className="panel">
          <h3>{tx("onGamebanana")}</h3>
          <ul className="cm-mine">
            {list.map((m) => (
              <li key={`${m.item.model}:${m.item.gb}`}>
                <div>
                  <strong>{m.item.name}</strong> <span className="muted small-note">{KIND_LABEL[m.item.kind]} · {ago(m.when)}</span>
                  <div className="small-note">
                    <MineState m={m} />
                  </div>
                </div>
                <div className="row">
                  <a className="btn small" href={m.url} target="_blank" rel="noreferrer">{tx("openPage")}</a>
                  {(m.state === "listed" || m.state === "sent") && <UnlistControl m={m} />}
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
      {packages.length > 0 && (
        <section className="panel">
          <h3>{tx("packages")}</h3>
          <ul className="cm-mine">
            {packages.map((p) => (
              <li key={p.file}>
                <div>
                  <strong>{p.name}</strong> <span className="muted small-note"><code>{p.file}</code> · {sizeText(p.size)} · {ago(p.made)}</span>
                </div>
                <button className="btn small" onClick={() => show(p.file)}>{tx("showInFolder")}</button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
