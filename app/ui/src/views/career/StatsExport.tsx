// Career stats export (career/statsexport.rs): every number the career keeps, as spreadsheet files
// (a folder of CSV files, one table each, with "About these files.txt") or one JSON file, saved where
// the person picks. On the League tab (with the results) and the Team tab (with the players).

import { ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, Info, useToast } from "../../ui";
import { failed, type Career, type Fail } from "./types";

type Done = { ok: true; folder?: string; file?: string; path: string } | { cancelled: true } | Fail;

/** Matches with a result in the save, and your own kills and deaths in them */
function tally(c: Career) {
  let matches = 0;
  let k = 0;
  let d = 0;
  let you = 0;
  for (const n of c.nights) {
    if (!n.result) continue;
    matches++;
    const me = n.result.teams[0].find((l) => l.id === "you");
    if (me) {
      you++;
      k += me.k;
      d += me.d;
    }
  }
  return { matches, k, d, you };
}

export function StatsExport({ c, compact }: { c: Career; compact?: boolean }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const id = encodeURIComponent(c.id);
  const save = (format: "csv" | "json") =>
    run(`career:stats:${format}:${c.id}`, async () => {
      const r = await postJson<Done>(`/api/career/${id}/stats/export`, { format }).catch((): Fail => ({ ok: false, error: t("errors.unreachable") }));
      if ("cancelled" in r) return;
      if (failed(r)) return toast(r.error, true);
      toast(r.folder ? t("stats.savedFolder", { folder: r.folder }) : t("stats.savedFile", { file: r.file ?? "" }));
    }, t("stats.saving"));
  const n = tally(c);
  // (the files are saved where the person at the computer picks: not from the phone, F7-02)
  if (!ON_THIS_COMPUTER) return null;
  return (
    <section className={`panel career-stats-export${compact ? " compact" : ""}`} aria-label={t("stats.title")} data-stats-export>
      <div className="cse-text">
        <h3>
          {t("stats.title")} <Info text={t("stats.info")} />
        </h3>
        <p className="muted">
          {n.matches === 0 ? t("stats.nothingYet") : n.you > 0 ? t("stats.summary", { count: n.matches, k: n.k, d: n.d }) : t("stats.summaryNoYou", { count: n.matches })} {!compact && t("stats.what")}
        </p>
      </div>
      <div className="row cse-actions">
        <BusyButton className="btn" busy={busy(`career:stats:csv:${c.id}`)} label={t("stats.csv")} busyLabel={t("stats.saving")} onClick={() => save("csv")} />
        <BusyButton className="btn" busy={busy(`career:stats:json:${c.id}`)} label={t("stats.json")} busyLabel={t("stats.saving")} onClick={() => save("json")} />
      </div>
    </section>
  );
}
