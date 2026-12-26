// Publish's credits: where each custom file the map ships came from (tools/credits.rs), who gets
// credit, and its terms. "Ask first" warns; "No" stops Publish until you record that you have the
// creator's permission (with a note: who said yes, where, when). A file nobody knows gets a credit you type.

import { useState } from "react";
import { BusyButton, useToast } from "../../../ui";
import { useBusy } from "../common/api";
import { notePermission, type CreditAsset } from "./communityApi";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

const SOURCE = (): Record<string, string> => ({
  gamebanana: tx("source.gamebanana"),
  community: tx("source.community"),
  manual: tx("source.manual"),
  unknown: tx("source.unknown"),
});
const VERDICT = (): Record<string, [string, string]> => ({ ok: ["ok", tx("shared")], ask: ["warn", tx("verdictAsk")], no: ["bad", tx("verdictNo")] });

function Row({ a, onChanged }: { a: CreditAsset; onChanged: () => void }) {
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const [note, setNote] = useState("");
  const [who, setWho] = useState("");
  const [page, setPage] = useState("");
  const { working, run } = useBusy();
  const granted = !!a.permission?.granted;
  const v = granted ? (["ok", tx("permissionRecorded")] as [string, string]) : VERDICT()[a.verdict] ?? ["ok", ""];
  const save = () =>
    run(tx("saving"), async () => {
      const r =
        a.source === "unknown"
          ? await notePermission({ key: `sha:${a.sha256}`, granted: false, note: "", authors: [{ name: who.trim(), role: "", url: "" }], page: page.trim() })
          : await notePermission({ key: a.page, granted: true, note: note.trim() });
      if (r.error) return toast(serverText(r), true);
      setOpen(false);
      onChanged();
    });
  const clear = () =>
    run(tx("saving"), async () => {
      const r = await notePermission({ key: a.page, granted: false, note: "" });
      if (r.error) return toast(serverText(r), true);
      onChanged();
    });
  const canNote = a.source === "unknown" || (a.page && (a.verdict === "ask" || a.verdict === "no" || granted));
  return (
    <li className="cm-credit">
      <div className="cm-credit-main">
        <code>{a.rel}</code>
        <span className="small-note">
          {SOURCE()[a.source] ?? a.source}
          {a.name ? `: ${a.name}` : ""}
          {a.authors.length ? ` · ${a.authors.map((x) => x.name).join(", ")}` : ""}
          {a.page ? <> · <a href={a.page} target="_blank" rel="noreferrer">{tx("pageLink")}</a></> : null}
        </span>
        {v[1] && <span className={`cm-line ${v[0]} small-note`}>{v[1]}{granted && a.permission?.note ? `: ${a.permission.note}` : ""}</span>}
        {!granted && a.verdict !== "ok" && <span className="muted small-note">{serverText(a, "why")}</span>}
      </div>
      {canNote && !open && (
        <div className="row">
          {granted ? (
            <BusyButton className="btn small" busy={working !== null} busyLabel={tx("saving")} label={tx("clearPermission")} onClick={clear} />
          ) : (
            <button className="btn small" onClick={() => setOpen(true)}>{a.source === "unknown" ? tx("addCredit") : tx("permissionGranted")}</button>
          )}
        </div>
      )}
      {open && (
        <form className="cm-credit-form" onSubmit={(e) => { e.preventDefault(); save(); }}>
          {a.source === "unknown" ? (
            <>
              <input value={who} maxLength={60} onChange={(e) => setWho(e.target.value)} placeholder={tx("whoMade")} aria-label={tx("whoMade")} />
              <input value={page} maxLength={200} onChange={(e) => setPage(e.target.value)} placeholder={tx("gamebananaPageOptional")} aria-label={tx("page")} />
            </>
          ) : (
            <input value={note} maxLength={300} onChange={(e) => setNote(e.target.value)} placeholder={tx("gotPermissionSaidYes")} aria-label={tx("gotPermission")} />
          )}
          <BusyButton type="submit" className="btn small primary" busy={working !== null} busyLabel={tx("saving")} label={tx("save")} disabled={a.source === "unknown" ? !who.trim() : !note.trim()} />
          <button type="button" className="btn small" onClick={() => setOpen(false)}>{tx("cancel")}</button>
        </form>
      )}
    </li>
  );
}

/** The shipped files that need credit (stock and your own files are left out). */
export function CreditsPanel({ assets, onChanged }: { assets: CreditAsset[]; onChanged: () => void }) {
  const shown = assets.filter((a) => a.source !== "stock" && a.source !== "mine");
  if (!shown.length) return null;
  return (
    <section className="cm-credits">
      <h4>{tx("creditsFilesUses")}</h4>
      <p className="muted small-note">{tx("lonerStrikeTracesFile")}</p>
      <ul>{shown.map((a) => <Row key={a.rel} a={a} onChanged={onChanged} />)}</ul>
    </section>
  );
}
