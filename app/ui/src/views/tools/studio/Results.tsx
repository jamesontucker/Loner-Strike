// The results under the canvas, like a compiler's output: the problems (click one to go to its
// node) and what the compiler said last. Two checks fill Problems: the quick check (the app's
// own, updated as you edit) and the full check (Compile: the real compiler), each item says
// which found it.

import { useEffect, useMemo, useState } from "react";
import { checkKey, useStudio, type ResultsTab } from "./store";
import { nodeTitle } from "./pins";
import type { Problem, TestRunState } from "./studioApi";
import { botFix, botFixLabel, isBotsNote, quietNode } from "./botNotes";
import { cancelTestRun } from "./studioApi";
import { tr, serverText } from "../../../i18n";
import { problemText } from "./problemText"; // 1.2

/** "Full check: ..." for the status line and the toolbar icon's hover text. */
/** A sentence's end: none after an ellipsis ("compiling…", not "compiling….") */
export const withStop = (t: string) => (t.endsWith("…") ? t : `${t}.`);

export function fullText(state: string, stale: boolean): string {
  if (state === "running") return tr("studio:results.fullCheckCompiling");
  if (state === "none") return tr("studio:results.fullCheckNeedsCompiling");
  if (stale) return tr("studio:results.fullCheckNeedsCompilingEdited");
  if (state === "ok") return tr("studio:results.fullCheckCompiledNoProblems");
  if (state === "warn") return tr("studio:results.fullCheckCompiledWithWarnings");
  if (state === "error") return tr("studio:results.fullCheckTheCompilerFound");
  return tr("studio:results.fullCheckTheCompilerCouldnt");
}

/** "Tested ✓ 2 min ago" and the like, for the toolbar. */
export function testText(run: TestRunState | null, stale: boolean, now: number): string {
  if (!run) return tr("studio:results.notTestRunYet");
  if (run.phase === "running") return tr("studio:results.testRunGoing");
  if (run.phase === "stopped") return tr("studio:results.testRunCanceled");
  if (run.phase === "failed") return tr("studio:results.theTestRunCouldntFinish", { error: run.error ?? tr("studio:results.itStopped") });
  const v = run.result?.verdict;
  const end = run.steps.length ? run.steps[run.steps.length - 1].at : run.started;
  const mins = Math.max(0, Math.round((now - end) / 60000));
  const ago = mins < 1 ? tr("studio:results.justNow") : tr("studio:results.minAgo", { minutes: mins });
  const what = v === "pass" ? tr("studio:results.testedOk") : v === "warn" ? tr("studio:results.testedWithWarnings") : tr("studio:results.testRunFailed");
  return tr(stale ? "studio:results.statusStale" : "studio:results.status", { what, ago });
}

function TestRunTab({ focus, titleOf, onStart }: { focus: (id: string) => void; titleOf: (id: string) => string; onStart?: () => void }) {
  const run = useStudio((s) => s.testRun);
  const [now, setNow] = useState(Date.now());
  const [showNever, setShowNever] = useState(false);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (run?.phase !== "running") return;
    const t = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(t);
  }, [run?.phase]);
  if (!run)
    return (
      <div className="st-test-empty">
        <p className="st-muted">{tr("studio:results.testRunPlaysTheMode")}</p>
        {onStart && <button type="button" className="btn" data-testid="studio-test-start" onClick={onStart}>{tr("studio:results.startATestRun")}</button>}
      </div>
    );
  const r = run.result;
  const steps = (
        <ol className="st-test-steps">
        {run.steps.map((s, i) => {
          const last = i === run.steps.length - 1 && run.phase === "running";
          return (
            <li key={i} className={last ? "on" : ""}>
              {last ? <span className="spinner" /> : <span className="st-test-done">{"\u2713"}</span>} {serverText(s, "label")}
              {last ? ` … ${tr("studio:results.secs", { secs: Math.floor((now - s.at) / 1000) })}` : s.secs != null ? ` (${tr("studio:results.secs", { secs: s.secs })})` : ""}
            </li>
          );
        })}
      </ol>
  );
  const took = run.steps.length ? Math.round((run.steps[run.steps.length - 1].at - run.started) / 1000) : 0;
  return (
    <div className="st-test" data-testid="studio-testrun">
      {run.phase === "running" && steps}
      {run.phase === "running" && (
        <button type="button" className="btn small" onClick={() => void cancelTestRun()}>
          {tr("studio:results.cancel")}
        </button>
      )}
      {run.phase === "stopped" && <p className="st-muted">{tr("studio:results.canceledTheHiddenServer")}</p>}
      {run.phase === "failed" && <p className="st-test-verdict fail">{tr("studio:results.theTestRunCouldntFinish", { error: serverText(run, "error") })}</p>}
      {run.phase === "done" && r && (
        <>
          <p className={`st-test-verdict ${r.verdict}`} data-testid="studio-test-verdict" data-verdict={r.verdict}>
            {r.verdict === "pass" ? tr("studio:results.passed") : r.verdict === "warn" ? tr("studio:results.passedWithWarnings") : tr("studio:results.failed")}
          </p>
          <ul className="st-test-summary">
            {r.summary.map((l, i) => (
              <li key={i}>{serverText({ m: l, m_key: r.summary_keys?.[i], m_args: r.summary_args?.[i] }, "m")}</li>
            ))}
          </ul>
          {r.problems.length > 0 && (
            <ul className="st-results-list">
              {r.problems.map((p, i) => (
                <li key={i} className={p.level}>
                  <span className="st-results-level">{p.level === "error" ? tr("studio:results.error") : tr("studio:results.warning")}</span>
                  {p.node ? (
                    <button type="button" className="st-link" onClick={() => focus(p.node!)}>
                      {titleOf(p.node)}
                    </button>
                  ) : (
                    <span className="st-muted">{tr("studio:results.theMode")}</span>
                  )}{" "}
                  {problemText(p)}
                </li>
              ))}
            </ul>
          )}
          {r.cost && (
            <p className="st-muted">
              {tr("studio:results.serverCost")}{" "}{r.cost.baseline && r.cost.mode ? tr("studio:results.framesASecondAndCpu", { count: Math.round(r.cost.mode.fps), cpu: Math.round(r.cost.mode.cpu), baseFps: Math.round(r.cost.baseline.fps), baseCpu: Math.round(r.cost.baseline.cpu) }) : ""}
              {r.cost.nodeRunsPerSec ?? 0} {tr("studio:results.nodeRunsASecond")}
            </p>
          )}
          {!!r.neverRan?.length && (
            <p className="st-muted">
              {tr("studio:results.neverRan", { count: r.neverRan.length })}{" "}
              <button type="button" className="st-link" onClick={() => setShowNever(!showNever)}>
                {showNever ? tr("studio:results.hide") : tr("studio:results.them")}
              </button>
              {showNever && (
                <span className="st-test-never">
                  {r.neverRan.map((id) => (
                    <button key={id} type="button" className="st-link" onClick={() => focus(id)}>
                      {titleOf(id)}
                    </button>
                  ))}
                </span>
              )}
            </p>
          )}
          <button
            type="button"
            className="btn small"
            onClick={() => {
              void navigator.clipboard?.writeText(r.log).then(() => (setCopied(true), setTimeout(() => setCopied(false), 1500)));
            }}
          >
            {copied ? tr("studio:results.copied") : tr("studio:results.copyTheLog")}
          </button>
        </>
      )}
      {run.phase !== "running" && (
        <details>
          <summary className="st-muted">
            {tr("studio:results.stepsSummary", { count: run.steps.length, secs: took })}
          </summary>
          {steps}
        </details>
      )}
    </div>
  );
}

/** The bots note's one-click fix (where there's one right fix) and "Don't warn for this one". */
function BotsNoteActions({ node }: { node: string }) {
  const graph = useStudio((s) => s.graph);
  if (!graph) return null;
  const label = botFixLabel(graph, node);
  return (
    <span className="st-results-fix">
      {" "}
      {label && (
        <button type="button" className="btn small" onClick={() => useStudio.getState().edit((g) => botFix(g, node))}>
          {label}
        </button>
      )}{" "}
      <button type="button" className="st-link" onClick={() => useStudio.getState().edit((g) => quietNode(g, node))}>
        {tr("studio:results.dontWarnForThisOne")}
      </button>
    </span>
  );
}

export function Results({ focus, onTestRun }: { focus: (id: string) => void; onTestRun?: () => void }) {
  const graph = useStudio((s) => s.graph);
  const problems = useStudio((s) => s.problems);
  const output = useStudio((s) => s.output);
  const full = useStudio((s) => s.full);
  const ask = useStudio((s) => s.resultsAsk);
  const [tab, setTab] = useState<ResultsTab>("problems");
  const [open, setOpen] = useState(true);
  useEffect(() => {
    if (ask.n) (setTab(ask.tab), setOpen(true));
  }, [ask]);
  const stale = useMemo(() => !!graph && full.state !== "running" && full.state !== "none" && full.key !== checkKey(graph), [graph, full]);
  if (!graph) return null;
  const items: { p: Problem; from: "quick" | "full" }[] = [...problems.map((p) => ({ p, from: "quick" as const })), ...full.problems.map((p) => ({ p, from: "full" as const }))];
  const errors = items.filter((x) => x.p.level === "error").length;
  const quickErrors = problems.filter((p) => p.level === "error").length;
  const quick = problems.length === 0 ? tr("studio:results.quickCheckNoProblems") : tr("studio:results.quickCheckList", { list: [quickErrors ? tr("studio:results.nErrors", { count: quickErrors }) : "", problems.length > quickErrors ? tr("studio:count.warnings", { count: problems.length - quickErrors }) : ""].filter(Boolean).join(", ") });
  return (
    <section className={`st-results${open ? "" : " closed"}`} aria-label={tr("studio:results.results")}>
      <div className="st-results-tabs" role="tablist">
        <button type="button" role="tab" aria-selected={tab === "problems"} className={tab === "problems" ? "on" : ""} onClick={() => (setTab("problems"), setOpen(true))}>
          {tr("studio:results.problems")}{" "}
          <span className={`st-count${errors ? " bad" : items.length ? " warn" : ""}`}>{items.length}</span>
        </button>
        <button type="button" role="tab" aria-selected={tab === "output"} className={tab === "output" ? "on" : ""} onClick={() => (setTab("output"), setOpen(true))}>
          {tr("studio:results.compilerOutput")}
        </button>
        <button type="button" role="tab" aria-selected={tab === "testrun"} className={tab === "testrun" ? "on" : ""} onClick={() => (setTab("testrun"), setOpen(true))}>
          {tr("studio:results.testRun")}
        </button>
        <span className="st-grow" />
        <button type="button" className="st-link" onClick={() => setOpen(!open)}>
          {open ? tr("studio:results.hide") : tr("studio:results.show")}
        </button>
      </div>
      {open && tab === "problems" && (
        <ul className="st-results-list">
          <li className="st-muted st-results-status" data-testid="studio-check-status">
            {quick} {tr("studio:results.updatedAsYouEdit")}{" "}{withStop(fullText(full.state, stale))}
          </li>
          {items.map(({ p, from }, i) => (
            <li key={i} className={`${p.level}${from === "full" && stale ? " stale" : ""}`}>
              <span className="st-results-level">{p.level === "error" ? tr("studio:results.error") : tr("studio:results.warning")}</span>
              <span className="st-results-from" title={from === "quick" ? tr("studio:results.foundByTheQuickCheck") : stale ? tr("studio:results.foundByTheLastFull") : tr("studio:results.foundByTheFullCheck")}>
                {from === "quick" ? tr("studio:results.quickCheck") : tr("studio:results.fullCheck")}
              </span>
              {p.node ? (
                <button type="button" className="st-link" onClick={() => focus(p.node!)}>
                  {(() => {
                    const n = graph.nodes.find((x) => x.id === p.node);
                    return n ? nodeTitle(graph, n) : p.node;
                  })()}
                </button>
              ) : (
                <span className="st-muted">{tr("studio:results.theMode")}</span>
              )}{" "}
              {problemText(p)}
              {from === "quick" && p.node && isBotsNote(p.message) && <BotsNoteActions node={p.node} />}
            </li>
          ))}
        </ul>
      )}
      {open && tab === "testrun" && <TestRunTab focus={focus} onStart={onTestRun} titleOf={(id) => {
            const n = graph.nodes.find((x) => x.id === id);
            return n ? nodeTitle(graph, n) : id;
          }} />}
      {open && tab === "output" && <pre className="st-results-out">{output ?? tr("studio:results.nothingCompiledYet")}</pre>}
    </section>
  );
}
