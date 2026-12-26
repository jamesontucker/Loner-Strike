// What an AI feature needs (C13, aispecs.rs): in plain words next to where it's turned on, what
// this computer gets, and (folded) the minimum, the recommended computer, what happens on a slower
// one and what the numbers were measured on. The words are downloads.json `specs`; the verdict for
// this computer and the measurements come from GET /api/features `specs`.

import { hasText, serverText, tr } from "../i18n";
import { size } from "./SmarterChat";
import { useFeatures, machineParts, type Features } from "./Downloads";
import { DocsLink } from "./DocsLink";

export type SpecKey = "orders_small" | "orders_big" | "ai_light" | "ai_full" | "voices_pack" | "voices_live" | "speech_base" | "speech_small";
type Need = { threads: number; ramGb: number; vramGb: number; gpu: "no" | "optional" | "needed"; estimated: boolean };
export type SpecItem = { key: SpecKey; feature: string; model: string; disk: number; min: Need; rec: Need; weaker: string; measured: string[]; measured_keys?: (string | null)[]; here: { verdict: "rec" | "ok" | "slow" | "no"; why: string } | null };
export type Specs = { list: SpecItem[]; ordersMs: number | null; ordersOn: string; coach: string };

const ts = (k: string, v?: Record<string, string | number>) => tr(`downloads:specs.${k}`, v);

function whyText(item: SpecItem, f: Features, specs: Specs): string {
  const why = item.here?.why ?? "";
  const m = machineParts(f.machine);
  // (live lines' reasons are about the graphics card: features.rs live_fit)
  const live = why === "measured" && item.here?.verdict !== "rec" ? "measuredSlow" : why;
  return ts(item.key === "voices_live" ? `why.live.${live}` : `why.${why}`, { ms: specs.ordersMs ?? 0, gpu: m.gpu, cores: m.cores, ram: m.ram });
}

/** One feature's needs: a line, this computer's verdict, and the folded details. `bare`: no box
 *  (inside a row that has its own) */
export function AiSpecs({ k, bare }: { k: SpecKey; bare?: boolean }) {
  const q = useFeatures();
  const f = q.data;
  const specs = f?.specs;
  const item = specs?.list.find((x) => x.key === k);
  const name = ts(`feature.${k}.name`);
  const sized = hasText(`downloads:specs.feature.${k}.minDisk`);
  return (
    <div className={`ai-specs${bare ? " bare" : ""}`} aria-label={ts("needs") + " " + name}>
      <p className="ai-specs-line">
        <b>{ts("needs")}</b> {ts(`feature.${k}.short`)}
      </p>
      {item?.here && f && specs && (
        <p className="ai-specs-here">
          <b className={`ai-specs-verdict ${item.here.verdict}`}>{ts(`here.${item.here.verdict}`)}</b> {whyText(item, f, specs)}
        </p>
      )}
      <details className="ai-specs-more">
        <summary>{ts("more")}</summary>
        <dl>
          {/* (a size that changes with the pinned model or pack - the voice pack, the big order
              model - is the pin's own, from GET /api/features: minDisk with {{disk}}) */}
          {(!sized || item) && (
            <>
              <dt>{ts("min")}</dt>
              <dd>{sized && item ? ts(`feature.${k}.minDisk`, { disk: size(item.disk) }) : ts(`feature.${k}.min`)}{item?.min.estimated ? ` ${ts("estimated")}` : ""}</dd>
            </>
          )}
          <dt>{ts("rec")}</dt>
          <dd>{ts(`feature.${k}.rec`)}{item?.rec.estimated ? ` ${ts("estimated")}` : ""}</dd>
          <dt>{ts("weaker")}</dt>
          <dd>{ts(`feature.${k}.weaker`)}</dd>
          {item && item.measured.length > 0 && (
            <>
              <dt>{ts("measured")}</dt>
              <dd>
                <ul>
                  {item.measured.map((m, i) => (
                    <li key={m}>{serverText({ m, m_key: item.measured_keys?.[i] ?? undefined }, "m")}</li>
                  ))}
                </ul>
              </dd>
            </>
          )}
        </dl>
        <p className="ai-specs-docs"><DocsLink to="ai-specs" what={name} /></p>
      </details>
    </div>
  );
}
