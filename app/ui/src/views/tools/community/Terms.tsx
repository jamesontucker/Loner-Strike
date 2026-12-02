import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");
// A GameBanana page's terms (tools/credits.rs rights_of), shown before download in Get more and
// beside each asset on Publish: can you use it in a map you share, is it ported, who to credit.
// Light: Get more loads it in the start bundle.

export type Checklist = Partial<Record<"install" | "redistribute" | "modify_gb" | "modify_other" | "parts_gb" | "parts_other" | "nsfw" | "commercial", string>>;
export type Licence = {
  page?: string;
  name?: string;
  submitter?: { id: number; name: string };
  credits?: { group: string; authors: { name: string; role?: string; url?: string }[] }[];
  ported?: boolean;
  checklist?: Checklist;
  licence?: string;
};

const WORD = (): Record<string, string> => ({ yes: tx("yes"), ask: tx("askFirst"), only_if_same: tx("offerSameRights"), no: tx("no") });

/** "Use in a map you share": the stricter of the two sharing lines. */
export function shareWord(c?: Checklist): string {
  const order = ["no", "only_if_same", "ask", "yes"];
  const a = c?.parts_gb ?? "ask";
  const b = c?.parts_other ?? "ask";
  return WORD()[order.find((x) => x === a || x === b) ?? "ask"];
}

export function LicenseTerms({ licence }: { licence?: Licence | null }) {
  if (!licence || !licence.checklist) return null;
  const c = licence.checklist;
  const share = shareWord(c);
  const defaults = c.parts_gb === "ask" && c.parts_other === "ask" && c.commercial === "no";
  const people = (licence.credits ?? []).flatMap((g) => g.authors.map((a) => `${a.name}${g.group ? ` (${g.group})` : ""}`));
  return (
    <div className="panel" style={{ display: "grid", gap: 4, padding: "10px 12px", margin: "8px 0" }} aria-label={tx("itsTerms")}>
      <strong>{tx("itsTerms")}</strong>
      <span className="small-note">
        {tx("freeToInstall")} {WORD()[c.install ?? "ask"]} {tx("useInAMapYou")} <strong>{share}</strong> {tx("commercialUse")} {WORD()[c.commercial ?? "ask"]}
      </span>
      {defaults && <span className="muted small-note">{tx("gamebananaSDefaultTermsAsk")}</span>}
      {licence.ported && <span className="muted small-note">{tx("markedAsPortedFromAnother")}</span>}
      {people.length > 0 && <span className="muted small-note"><Trans t={tx} k="credits2" vars={{ join: people.join(", ") }} /></span>}
      {licence.licence && <span className="muted small-note">{licence.licence}</span>}
      <span className="muted small-note">{tx("byDownloadingYouAgreeTo")}</span>
    </div>
  );
}
