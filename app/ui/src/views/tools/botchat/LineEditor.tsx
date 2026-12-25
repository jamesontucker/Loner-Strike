// Bot chat's line editor: what the bot types (with placeholders, team chat and a reply), the
// conditions built from pickers (who says it, what's going on, the one it's said to, how often),
// each said in plain words, and a preview from the app: which sample regulars would say it, what it
// waits on, and how it reads with the placeholders filled in.

import { useEffect, useMemo, useState } from "react";
import { BusyButton, Info } from "../../../ui";
import { fmtLanguage, fmtList, serverText, type Vars } from "../../../i18n";
import { archLabel, hobbyLabel, letterDesc, TRAIT_WORDS, word } from "../people/words";
import { checkChat, tokens, tokenText, type Checked, type Fact, type Mine, type MyLine, type Status, type Token } from "./botchatApi";
import { errorText } from "../common/api";
import { explain, factLabel, replyLabel, sectionLabel, tc, type Ctx } from "./chatWords";
const te = (k: string, v?: Vars) => tc(`editor.${k}`, v);

const OPS_ORDERED = [">=", "<=", "=", "!=", ">", "<"];
const OPS_EQ = ["=", "!="];

/** The text without @ and >tag, and those two */
function splitText(text: string): { body: string; team: boolean; reply: string } {
  let t = text.trim();
  const team = t.startsWith("@");
  if (team) t = t.slice(1).trimStart();
  const [body, tag] = t.split(">");
  return { body: body.trimEnd(), team, reply: tag?.trim() ?? "" };
}
const joinText = (body: string, team: boolean, reply: string) => `${team ? "@" : ""}${body.trim()}${reply ? ` >${reply}` : ""}`;

/** The picker for one more condition */
function AddCondition({ st, ctx, onAdd }: { st: Status; ctx: Ctx; onAdd: (t: string) => void }) {
  const [key, setKey] = useState("");
  const [op, setOp] = useState("=");
  const [value, setValue] = useState("");
  const fact = st.facts.find((f) => f.key === key);
  const kind = key.startsWith("!") ? "option" : key === "@letters" ? "letters" : fact ? "fact" : "";
  const ops = fact && (fact.type === "trait" || fact.type === "number") ? OPS_ORDERED : OPS_EQ;
  const values: { v: string; label: string }[] = !fact
    ? []
    : fact.type === "kind"
      ? st.kinds.map((k) => ({ v: k.name, label: archLabel(k.name) }))
      : fact.type === "hobby"
        ? st.hobbies.map((h) => ({ v: h, label: hobbyLabel(h, ctx.hobbyWords) }))
        : fact.type === "mode"
          ? st.modes.map((m) => ({ v: m.id, label: m.name || m.id }))
          : fact.type === "lang"
            ? fact.values.map((l) => ({ v: l, label: fmtLanguage(l) }))
            : fact.values.map((v) => ({ v, label: key === "phase" || ["round", "play", "team", "time", "other", "mkind", "sex"].includes(key) ? tc(`value.${v}`) : word(v, key) }));
  const pickKey = (k: string) => {
    setKey(k);
    const f = st.facts.find((x) => x.key === k);
    setOp("=");
    setValue(k === "!odds" ? "40" : k === "!cd" ? "60" : k === "!once" ? "map" : f?.type === "number" ? "1" : "");
  };
  const text = kind === "option" ? `${key}=${value}` : kind === "letters" ? value : kind === "fact" ? `${key}${op}${value}` : "";
  const ok = !!text && !!value.trim() && !/\s/.test(value.trim());
  const groups: [string, Fact[]][] = [
    ["groupWho", st.facts.filter((f) => f.group === "who")],
    ["groupMoment", st.facts.filter((f) => f.group === "moment")],
    ["groupOther", st.facts.filter((f) => f.group === "other")],
  ];
  return (
    <div className="bc-addcond">
      <select value={key} aria-label={te("addCondition")} onChange={(e) => pickKey(e.target.value)}>
        <option value="">{te("addCondition")}</option>
        {groups.map(([g, list]) => (
          <optgroup key={g} label={te(g)}>
            {list.map((f) => (
              <option key={f.key} value={f.key}>
                {TRAIT_WORDS()[f.key]?.label ?? factLabel(f.key)}
              </option>
            ))}
            {g === "groupWho" && <option value="@letters">{te("groupLetters")}</option>}
          </optgroup>
        ))}
        <optgroup label={te("groupOptions")}>
          <option value="!odds">{tc("say.odds", { value: "N" })}</option>
          <option value="!cd">{tc("say.cd", { value: "N" })}</option>
          <option value="!once">{tc("say.once_map")} / {tc("say.once_session")}</option>
        </optgroup>
      </select>
      {kind === "fact" && fact && fact.type !== "kind" && fact.type !== "hobby" && fact.type !== "lang" && fact.type !== "mode" && fact.type !== "text" && (
        <select value={op} aria-label={te("compare")} onChange={(e) => setOp(e.target.value)}>
          {ops.map((o) => (
            <option key={o} value={o}>
              {fact.type === "number" ? tc(`numOp.${o}`) : tc(`op.${o}`)}
            </option>
          ))}
        </select>
      )}
      {kind === "fact" && fact && (fact.type === "kind" || fact.type === "hobby" || fact.type === "lang" || fact.type === "mode" || fact.type === "text") && (
        <select value={op} aria-label={te("compare")} onChange={(e) => setOp(e.target.value)}>
          {OPS_EQ.map((o) => (
            <option key={o} value={o}>
              {tc(`op.${o}`)}
            </option>
          ))}
        </select>
      )}
      {kind === "fact" && values.length > 0 && (
        <select value={value} aria-label={te("value")} onChange={(e) => setValue(e.target.value)}>
          <option value="">{te("pick")}</option>
          {values.map((x) => (
            <option key={x.v} value={x.v}>
              {x.label}
            </option>
          ))}
        </select>
      )}
      {((kind === "fact" && values.length === 0) || key === "!odds" || key === "!cd") && (
        <input className="search bc-num" value={value} inputMode={fact?.type === "number" || key.startsWith("!") ? "decimal" : "text"} aria-label={fact?.type === "number" || key.startsWith("!") ? te("number") : te("value")} onChange={(e) => setValue(e.target.value.replace(/\s/g, ""))} />
      )}
      {key === "!once" && (
        <select value={value} aria-label={te("value")} onChange={(e) => setValue(e.target.value)}>
          <option value="map">{tc("say.once_map")}</option>
          <option value="session">{tc("say.once_session")}</option>
        </select>
      )}
      {kind === "letters" && (
        <select value={value} aria-label={te("groupLetters")} onChange={(e) => setValue(e.target.value)}>
          <option value="">{te("pick")}</option>
          {st.letters.map((l) => (
            <option key={l.letter} value={l.letter}>
              {letterDesc(l)}
            </option>
          ))}
          {["-", "+", "^", "="].map((m) => (
            <option key={m} value={m}>
              {tc(`say.mood_${m}`)}
            </option>
          ))}
        </select>
      )}
      {kind && (
        <button type="button" className="btn small" disabled={!ok} onClick={() => {
          onAdd(text);
          setKey("");
          setValue("");
        }}>
          {te("addIt")}
        </button>
      )}
      {kind && ok && <span className="muted bc-addsays">{explain(tokens(text)[0], ctx)}</span>}
    </div>
  );
}

export function LineEditor({ st, lang, line, mine, isNew, onDone, onCancel }: {
  st: Status;
  lang: string;
  line: MyLine;
  mine: Mine;
  isNew: boolean;
  onDone: (l: MyLine) => void;
  onCancel: () => void;
}) {
  const [cond, setCond] = useState(line.cond);
  const parts = splitText(line.text);
  const [body, setBody] = useState(parts.body);
  const [team, setTeam] = useState(parts.team);
  const [reply, setReply] = useState(parts.reply);
  const [checked, setChecked] = useState<Checked | null>(null);
  // what the shown check was for (problems and preview only count while it's this line's), and why
  // the last one failed
  const [checkedKey, setCheckedKey] = useState("");
  const [checkError, setCheckError] = useState("");
  const [retry, setRetry] = useState(0);
  const [checking, setChecking] = useState(false);
  const ctx: Ctx = { letters: st.letters, hobbyWords: st.hobbyWords, modes: st.modes };
  const text = joinText(body, team, reply);
  const toks = tokens(cond);
  const now: MyLine = { section: line.section, cond: cond.trim() || "*", text };
  const key = JSON.stringify([lang, now.cond, now.text]);
  const fresh = !!checked && checkedKey === key;
  const replies = useMemo(
    () => st.sections.filter((s) => s.name.startsWith("r_")).map((s) => ({ tag: s.name.slice(2), label: sectionLabel(s.name) })).sort((a, b) => a.label.localeCompare(b.label)),
    [st.sections],
  );
  const title = te(isNew ? "newTitle" : "editTitle", { section: sectionLabel(line.section) });

  // the app's checks and preview, a moment after a change
  useEffect(() => {
    let live = true;
    setChecking(true);
    setCheckError("");
    const t = setTimeout(async () => {
      let r: Checked;
      try {
        r = await checkChat(lang, mine, now);
      } catch (e) {
        r = { error: errorText(e) };
      }
      if (!live) return;
      setChecking(false);
      if (r.error) setCheckError(serverText(r));
      else {
        setChecked(r);
        setCheckedKey(key);
      }
    }, 350);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [key, retry]); // eslint-disable-line react-hooks/exhaustive-deps

  const problems = fresh ? (checked?.line?.problems ?? []) : [];
  const errors = problems.filter((p) => p.error);
  const pv = fresh ? checked?.line?.preview : undefined;
  const setTokens = (list: Token[]) => setCond(list.map(tokenText).join(" "));
  const insert = (ph: string) => setBody((b) => `${b}${b && !b.endsWith(" ") ? " " : ""}${ph}`);

  return (
    <div className="panel bc-editor" role="group" aria-label={title}>
      <h4>{title}</h4>
      <label className="bc-field">
        <span>
          {te("text")} <Info text={te("textInfo")} />
        </span>
        <input className="search bc-text" value={body} maxLength={st.limits.line} placeholder={te("textPlaceholder")} aria-label={te("text")} onChange={(e) => setBody(e.target.value.replace(/^@/, "").replace(/>/g, ""))} />
      </label>
      <div className="row bc-textopts">
        <select value="" aria-label={te("insertLabel")} onChange={(e) => e.target.value && insert(e.target.value)}>
          <option value="">{te("insert")}…</option>
          {st.placeholders.map((p) => (
            <option key={p} value={`{${p}}`}>
              {`{${p}}`} {tc(`placeholder.${p}`)}
            </option>
          ))}
          <option value="{nice|ns|good one}">{te("choice")}: {"{a|b|c}"}</option>
        </select>
        <Info text={te("choiceInfo")} />
        <label className="bc-check">
          <input type="checkbox" checked={team} onChange={(e) => setTeam(e.target.checked)} /> {te("team")} <Info text={te("teamInfo")} />
        </label>
        <label className="bc-check">
          <span>{te("reply")}</span>
          <select value={reply} aria-label={te("reply")} onChange={(e) => setReply(e.target.value)}>
            <option value="">{te("replyNone")}</option>
            {reply && !replies.some((r) => r.tag === reply) && <option value={reply}>{replyLabel(reply)}</option>}
            {replies.map((r) => (
              <option key={r.tag} value={r.tag}>
                {r.label}
              </option>
            ))}
          </select>
          <Info text={te("replyInfo")} />
        </label>
      </div>
      <h5 className="bc-sub">
        {te("conditions")} <Info text={te("conditionsInfo")} />
      </h5>
      <ul className="bc-conds">
        {toks.length === 0 || (toks.length === 1 && toks[0].kind === "any") ? (
          <li className="muted">{te("anyone")}</li>
        ) : (
          toks.map((t, i) =>
            t.kind === "any" ? null : (
              <li key={i} className={`bc-cond bc-cond-${t.kind}`}>
                <span>{explain(t, ctx)}</span>
                <code className="muted">{tokenText(t)}</code>
                <button type="button" className="btn small" aria-label={te("removeCondition", { what: explain(t, ctx) })} onClick={() => setTokens(toks.filter((_, j) => j !== i))}>
                  ✕
                </button>
              </li>
            ),
          )
        )}
      </ul>
      <AddCondition st={st} ctx={ctx} onAdd={(t) => setTokens([...toks.filter((x) => x.kind !== "any"), ...tokens(t)])} />
      <details className="bc-advanced">
        <summary>{te("advanced")}</summary>
        <p className="muted bc-raw">
          {te("asWritten")} <code>{`${now.cond}|${now.text}`}</code>
        </p>
      </details>
      {problems.length > 0 && (
        <ul className="pp-problems">
          {problems.map((p, i) => (
            <li key={i} className={p.error ? "pp-error" : "pp-warning"}>
              {tc(p.error ? "problemFix" : "problemNote", { text: serverText(p, "text") })}
            </li>
          ))}
        </ul>
      )}
      <div className="bc-preview" aria-live="polite">
        <h5 className="bc-sub">{te("preview")}</h5>
        {checkError && !fresh ? (
          <p className="pp-warning bc-checkerr" role="alert">
            {te("checkFailed", { reason: checkError })}{" "}
            <button type="button" className="btn small" onClick={() => setRetry((n) => n + 1)}>
              {te("retry")}
            </button>
          </p>
        ) : !pv ? (
          !fresh && <p className="muted">{te("previewWaiting")}</p>
        ) : (
          <>
            <p>
              {pv.fit.length === pv.of ? te("fitAll", { of: pv.of }) : pv.fit.length === 0 ? te("fitNone", { of: pv.of }) : te("fitSome", { n: pv.fit.length, of: pv.of })}
              {pv.fit.length > 0 && pv.fit.length < pv.of && (
                <span className="bc-fit">
                  {" "}
                  {fmtList(pv.fit.slice(0, 8).map((f) => `${f.name} (${archLabel(f.arch)})`))}
                  {pv.fit.length > 8 && ` ${te("fitMore", { n: pv.fit.length - 8 })}`}
                </span>
              )}
            </p>
            {pv.waits.length > 0 && (
              <p>
                {te("waitsFor")} {pv.waits.map((t) => explain(t, ctx)).join("; ")}
              </p>
            )}
            {pv.examples.length > 0 && (
              <>
                <h5 className="bc-sub">
                  {te("examples")} <Info text={te("examplesInfo")} />
                </h5>
                <ul className="bc-examples">
                  {pv.examples.map((x, i) => (
                    <li key={i}>
                      <strong>{x.name}</strong>
                      {pv.team && <span className="muted"> ({tc("teamChat")})</span>}: {x.says}
                    </li>
                  ))}
                </ul>
                {pv.choices && <p className="muted">{te("choicesNote")}</p>}
              </>
            )}
          </>
        )}
      </div>
      <div className="row bc-editor-actions">
        <BusyButton className="btn primary" busy={checking || (!fresh && !checkError)} busyLabel={te("previewWaiting")} label={te("done")} disabled={!body.trim() || (fresh && errors.length > 0)} title={fresh && errors.length ? te("fixFirst") : undefined} onClick={() => onDone(now)} />
        <button type="button" className="btn" onClick={onCancel}>
          {te("cancel")}
        </button>
      </div>
    </div>
  );
}
