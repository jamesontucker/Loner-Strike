// Bot people › Named bots: bots who are the same person in every game (people.ini [people], gm_people):
// their kind of person, skill, reflexes, how pushy they are and how they play stay theirs, whatever
// their name would roll. Added by hand or brought in from a Counter-Strike / Condition Zero
// BotProfile.db (a preview first: every bot, what it becomes, what doesn't carry over and why; an
// existing named bot is only replaced when the person ticks it; a bot friend's name is never touched).
// Changes go into the editor like the other tabs: Save writes them.

import { useMemo, useState } from "react";
import { BusyButton, Info, SexPick, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { Empty } from "../common";
import { serverText, tr, type Vars } from "../../../i18n";
import { previewBotProfile, sexOfPick, sexPickOf, type Arch, type BpBot, type BpPreview, type Catalog, type Fixed, type People, type Problem } from "./peopleApi";
import { archLabel, word } from "./words";
import { ageBand, FitVoicePick, useVoices, voiceFits } from "../../career/more/VoicePick";

const tx = (k: string, v?: Vars) => tr(`named.${k}`, v, "people");
const NUMS = ["aim", "reflexes", "aggression", "teamwork"] as const;
type Num = (typeof NUMS)[number];
const LIST_PAGE = 100;

/** How people know a bot by its aim (gm_people align_skill) */
export const levelOf = (aim: number) => (aim < 50 ? "newbie" : aim < 65 ? "average" : aim < 78 ? "good" : "pro");
const bare = (n: string) => n.replace(/^\s*[[({<|][^\])}>|]*[\])}>|]\s*/, "").trim().toLowerCase();
const styleOf = (f: Fixed) => f.traits.find((t) => t.key === "style")?.value ?? "";
const num = (v: number) => (Number.isInteger(v) ? String(v) : v.toFixed(2).replace(/0$/, ""));

/** A named bot's age word: their own age trait, else their kind's fixed one, else "" (rolled from the name) */
export function namedAge(f: Fixed, kinds: Arch[]): string {
  const own = f.traits.find((t) => t.key === "age")?.value;
  if (own) return own;
  return kinds.find((a) => a.name.toLowerCase() === f.arch.toLowerCase())?.fixed.find((t) => t.key === "age")?.value ?? "";
}

/** The fields Reset to as played puts back (played.rs AS_PLAYED) */
export const AS_PLAYED = ["arch", "style", "skill", "aim", "reflexes", "aggression", "teamwork", "sex"] as const;
export type AsPlayedField = (typeof AS_PLAYED)[number];
/** A field's value, to compare with as played */
export const fieldOf = (f: Fixed, k: AsPlayedField): string =>
  k === "arch" ? f.arch : k === "style" || k === "skill" ? (f.traits.find((t) => t.key === k)?.value ?? "") : k === "sex" ? (f.sex ?? "") : String(f[k] ?? "");
/** `fields` put back as `base` has them; a voice that doesn't fit the sex any more goes back to Automatic */
export function resetFields(f: Fixed, base: Fixed, fields: readonly AsPlayedField[]): Fixed {
  let x: Fixed = { ...f, traits: [...f.traits] };
  for (const k of fields) {
    if (k === "arch") x.arch = base.arch;
    else if (k === "style" || k === "skill") {
      const v = base.traits.find((t) => t.key === k)?.value;
      x.traits = [...x.traits.filter((t) => t.key !== k), ...(v ? [{ key: k, value: v }] : [])];
    } else if (k === "sex") x = { ...x, sex: base.sex ?? "", voice: x.voice && (base.sex ?? "") !== (f.sex ?? "") ? "" : x.voice };
    else x[k] = base[k];
  }
  return x;
}

/** `base`: who they are as played (Played with), each field marked as played or set by you with its
 *  own Reset; `baseSure`: "name" when that's worked out from the name rather than played */
export function NamedForm({ f, archetypes, kinds, catalog, problems, onChange, base, baseSure }: { f: Fixed; archetypes: string[]; kinds: Arch[]; catalog: Catalog; problems: Problem[]; onChange: (f: Fixed) => void; base?: Fixed; baseSure?: "played" | "name" }) {
  const styles = catalog.traits.find((t) => t.key === "style")?.values ?? [];
  const skills = catalog.traits.find((t) => t.key === "skill")?.values ?? [];
  // (a man's or a woman's voice: a change of Man or woman sets it back to Automatic, and says so)
  const [reset, setReset] = useState(false);
  const voices = useVoices().data;
  const setSex = (v: string) => {
    const sex = sexOfPick(v);
    const back = !!f.voice && sex !== f.sex;
    setReset(back);
    onChange({ ...f, sex, voice: back ? "" : f.voice });
  };
  // (a kind of person fixes an age: a voice that doesn't fit the new one goes back to Automatic)
  const setKind = (arch: string) => {
    const next = { ...f, arch };
    const back = !!f.voice && !voiceFits(voices, f.voice, sexPickOf(f.sex), ageBand(`age=${namedAge(next, kinds)}`, null));
    setReset(back);
    onChange({ ...next, voice: back ? "" : f.voice });
  };
  const setTrait = (k: string, v: string) => onChange({ ...f, traits: [...f.traits.filter((t) => t.key !== k), ...(v ? [{ key: k, value: v }] : [])] });
  const skill = f.traits.find((t) => t.key === "skill")?.value ?? "";
  // (as played: each field the same, or set by you with what it was and a Reset)
  const px = (k: string, v?: Vars) => tr(`played.${k}`, v, "people");
  const worked = baseSure === "name";
  const label = (k: AsPlayedField) => (k === "arch" ? tx("kind") : k === "sex" ? tr("common:sexPick.label") : k === "style" ? tx("style") : k === "skill" ? tx("knownAs") : tx(`num.${k}`));
  const shown = (k: AsPlayedField, x: Fixed) => {
    const v = fieldOf(x, k);
    if (k === "arch") return v === "-" || !v ? tx("kindFromNameShort") : archLabel(v);
    if (k === "style") return v ? word(v) : tx("styleFromName");
    if (k === "skill") return v ? word(v) : tx("knownByAim");
    if (k === "sex") return tr(`common:sexPick.${v === "woman" ? "woman" : v === "man" ? "man" : "auto"}`);
    return v || tx("fromWhoTheyAre");
  };
  const changed = base ? AS_PLAYED.filter((k) => fieldOf(f, k) !== fieldOf(base, k)) : [];
  const back = (k: AsPlayedField) => {
    if (!base) return null;
    if (!changed.includes(k)) return <span className="muted pp-asplayed" data-asplayed={k}>{px(worked ? "keptWorkedOut" : "keptAsPlayed")}</span>;
    return (
      <span className="pp-asplayed pp-asplayed-mine" data-asplayed={k}>
        {px(worked ? "workedOutWas" : "playedWas", { value: shown(k, base) })}{" "}
        <button type="button" className="btn small" aria-label={px("resetOne", { what: label(k) })} onClick={() => (setReset(false), onChange(resetFields(f, base, [k])))}>{px("reset")}</button>
      </span>
    );
  };
  return (
    <div className="pp-form pp-named-form">
      {base && (
        <div className="row pp-asplayed-all" role="status">
          <span className={changed.length ? "" : "muted"}>{changed.length ? px("yoursN", { n: changed.length }) : px(worked ? "allWorkedOut" : "allAsPlayed")}</span>
          {changed.length > 0 && <button type="button" className="btn small" onClick={() => (setReset(false), onChange(resetFields(f, base, AS_PLAYED)))}>{px(worked ? "resetAllWorkedOut" : "resetAll")}</button>}
        </div>
      )}
      {problems.length > 0 && (
        <ul className="pp-problems">
          {problems.map((p, i) => (
            <li key={i} className={p.error ? "pp-error" : "pp-warning"}>{serverText(p, "text")}</li>
          ))}
        </ul>
      )}
      <label className="pp-named-field">
        <span>{tx("kind")} <Info text={tx("kindInfo")} /></span>
        <select value={f.arch === "-" ? "-" : f.arch} aria-label={tx("kind")} onChange={(e) => setKind(e.target.value)}>
          <option value="-">{tx("kindFromName")}</option>
          {!archetypes.includes(f.arch) && f.arch !== "-" && <option value={f.arch}>{f.arch}</option>}
          {archetypes.map((a) => (
            <option key={a} value={a}>{archLabel(a)}</option>
          ))}
        </select>
        {back("arch")}
      </label>
      <label className="pp-named-field" data-named="sex">
        <span>{tr("common:sexPick.label")}</span>
        <SexPick value={sexPickOf(f.sex)} onChange={(v) => setSex(v)} />
        {base ? back("sex") : <span className="muted pp-named-help">{tr("common:sexPick.helpBots")}</span>}
      </label>
      <div className="pp-named-field" data-named="voice">
        <FitVoicePick name={f.name} sex={sexPickOf(f.sex)} ageWord={namedAge(f, kinds)} value={f.voice ?? ""} onPick={(voice) => (setReset(false), onChange({ ...f, voice }))} />
        {reset && <span className="muted pp-named-help" role="status" data-voice-reset>{tr("looks:named.voiceReset")}</span>}
      </div>
      <label className="pp-named-field" data-named="micspam">
        <span>{tx("micspam")} <Info text={tx("micspamInfo")} /></span>
        <select value={f.micspam ?? ""} aria-label={tx("micspam")} onChange={(e) => onChange({ ...f, micspam: e.target.value })}>
          <option value="">{tx("micspamAuto")}</option>
          <option value="never">{tx("micspamNever")}</option>
          <option value="music">{tx("micspamMusic")}</option>
          <option value="sound">{tx("micspamSound")}</option>
        </select>
      </label>
      <label className="pp-named-field">
        <span>{tx("style")}</span>
        <select value={styleOf(f)} aria-label={tx("style")} onChange={(e) => setTrait("style", e.target.value)}>
          <option value="">{tx("styleFromName")}</option>
          {styles.map((v) => (
            <option key={v} value={v}>{word(v)}</option>
          ))}
        </select>
        {back("style")}
      </label>
      {/* (how good people take them for: their aim says it, unless they have one of their own) */}
      <label className="pp-named-field" data-named="skill">
        <span>{tx("knownAs")} <Info text={tx("knownAsInfo")} /></span>
        <select value={skill} aria-label={tx("knownAs")} onChange={(e) => setTrait("skill", e.target.value)}>
          <option value="">{tx("knownByAim")}</option>
          {skills.map((v) => (
            <option key={v} value={v}>{word(v)}</option>
          ))}
        </select>
        {back("skill")}
      </label>
      {NUMS.map((k) => {
        const v = f[k];
        return (
          <div key={k} className="pp-named-field">
            <span>{tx(`num.${k}`)} <Info text={tx(`numInfo.${k}`)} /></span>
            <span className="pp-num">
              <input type="checkbox" checked={v != null} aria-label={tx("setIt", { what: tx(`num.${k}`) })} onChange={(e) => onChange({ ...f, [k]: e.target.checked ? 50 : null })} />
              {v != null ? (
                <>
                  <input type="range" min={0} max={100} value={v} aria-label={tx(`num.${k}`)} onChange={(e) => onChange({ ...f, [k]: Number(e.target.value) })} />
                  <span className="pp-named-val"><NumBox value={v} min={0} max={100} label={tx(`num.${k}`)} onChange={(n) => onChange({ ...f, [k]: n })} />{k === "aim" ? ` · ${tx(`level.${levelOf(v)}`)}` : ""}</span>
                </>
              ) : (
                <span className="muted">{tx("fromWhoTheyAre")}</span>
              )}
            </span>
            {back(k)}
          </div>
        );
      })}
    </div>
  );
}

/** One bot in the preview: the file's numbers and what it becomes */
function PreviewRow({ b, on, onToggle }: { b: BpBot; on: boolean; onToggle: () => void }) {
  const g = b.game;
  const f = b.fixed;
  const can = b.status === "new" || b.status === "named";
  const style = styleOf(f);
  return (
    <tr className={`pp-bp-${b.status}`}>
      <td>
        <input type="checkbox" checked={on} disabled={!can} aria-label={tx("pick", { name: b.name })} onChange={onToggle} />
      </td>
      <td>
        <strong>{b.name}</strong>
        {b.templates.length > 0 && <span className="muted pp-bp-tpl">{b.templates.join("+")}</span>}
      </td>
      <td className="muted">{tx("gameLine", { skill: num(g.skill), reaction: num(g.reaction), aggression: num(g.aggression) })}{g.weapons[0] ? ` · ${g.weapons[0]}` : ""}</td>
      <td>
        {tx("becomes", { level: tx(`level.${b.level}`), aim: f.aim ?? 0, reflexes: f.reflexes ?? 0 })}
        {f.aggression != null && ` · ${tx("aggr", { n: f.aggression })}`}
        {f.teamwork != null && ` · ${tx("team", { n: f.teamwork })}`}
        {style && ` · ${word(style)}`}
      </td>
      <td>
        {b.status === "new" && <span className="tag ok">{tx("status.new")}</span>}
        {b.status === "named" && <span className="tag">{on ? tx("status.replace") : tx("status.named")}</span>}
        {b.status === "friend" && <span className="tag dim" title={b.why ?? ""}>{tx("status.friend")}</span>}
        {b.status === "bad" && <span className="tag bad" title={b.why ?? ""}>{tx("status.bad")}</span>}
        {b.status === "named" && b.was && <div className="muted pp-bp-was">{tx("was", { aim: b.was.aim ?? "-", reflexes: b.was.reflexes ?? "-" })}</div>}
        {(b.status === "bad" || b.status === "friend") && b.why && <div className="muted pp-bp-was">{b.why}</div>}
      </td>
    </tr>
  );
}

function Preview({ p, onCancel, onBring, nameCount }: { p: BpPreview; onCancel: () => void; onBring: (bots: BpBot[], names: "add" | "only" | "none") => void; nameCount: number }) {
  const [picked, setPicked] = useState<Set<string>>(() => new Set(p.bots.filter((b) => b.status === "new").map((b) => b.name)));
  const [names, setNames] = useState<"add" | "only" | "none">("add");
  const [q, setQ] = useState("");
  const toggle = (n: string) => setPicked((s) => {
    const x = new Set(s);
    if (x.has(n)) x.delete(n);
    else x.add(n);
    return x;
  });
  const chosen = p.bots.filter((b) => picked.has(b.name));
  const adding = chosen.filter((b) => b.status === "new").length;
  const replacing = chosen.filter((b) => b.status === "named").length;
  const tooMany = adding > p.room;
  const shown = p.bots.filter((b) => !q.trim() || b.name.toLowerCase().includes(q.trim().toLowerCase()));
  const strict = p.notes.filter((n) => n.strict).length;
  const allNew = p.bots.filter((b) => b.status === "new").map((b) => b.name);
  return (
    <div className="panel pp-bp">
      <h3>{tx("previewTitle", { file: p.file || "BotProfile.db", n: p.bots.length })}</h3>
      <p className="muted pp-hint">{tx("previewIntro")}</p>
      <div className="row pp-bp-counts">
        <span className="tag ok">{tx("count.new", { count: p.counts.new })}</span>
        {p.counts.named > 0 && <span className="tag">{tx("count.named", { count: p.counts.named })}</span>}
        {p.counts.friend > 0 && <span className="tag dim">{tx("count.friend", { count: p.counts.friend })}</span>}
        {p.counts.bad > 0 && <span className="tag bad">{tx("count.bad", { count: p.counts.bad })}</span>}
      </div>
      <details className="pp-bp-more">
        <summary>{tx("howTheyCarryOver")}</summary>
        <ul className="pp-bp-map">
          <li>{tx("map.skill")}</li>
          <li>{tx("map.reaction")}</li>
          <li>{tx("map.aggression")}</li>
          <li>{tx("map.gun")}</li>
          <li>{tx("map.person")}</li>
        </ul>
        <h4>{tx("notUsed")}</h4>
        <ul className="pp-bp-map">
          {p.unused.map((u) => (
            <li key={u.field}><b>{u.field}</b>: {serverText(u, "why")}</li>
          ))}
        </ul>
        {p.templates.length > 0 && (
          <>
            <h4>{tx("templates", { n: p.templates.length })}</h4>
            <ul className="pp-bp-map">
              {p.templates.map((t) => (
                <li key={t.name}><b>{t.name}</b>{t.sets ? `: ${t.sets}` : ""}</li>
              ))}
            </ul>
          </>
        )}
      </details>
      {p.notes.length > 0 && (
        <details className="pp-bp-more">
          <summary>{tx("notes", { n: p.notes.length })}{strict > 0 && ` · ${tx("notesStrict", { n: strict })}`}</summary>
          <ul className="pp-bp-map">
            {p.notes.map((n, i) => (
              <li key={i}>
                {n.line > 0 && <span className="muted">{tx("line", { n: n.line })} </span>}
                {serverText(n, "text")}
                {n.strict && <span className="muted"> {tx("strict")}</span>}
              </li>
            ))}
          </ul>
        </details>
      )}
      {p.bots.length > 0 && (
        <>
          <div className="row pp-bp-tools">
            <input className="search" type="search" placeholder={tx("searchBots")} aria-label={tx("searchBots")} value={q} onChange={(e) => setQ(e.target.value)} />
            <button type="button" className="btn small" onClick={() => setPicked(new Set(allNew))}>{tx("pickAllNew")}</button>
            <button type="button" className="btn small" onClick={() => setPicked(new Set())}>{tx("pickNone")}</button>
          </div>
          <div className="pp-bp-table">
            <table>
              <thead>
                <tr>
                  <th />
                  <th>{tx("col.bot")}</th>
                  <th>{tx("col.file")}</th>
                  <th>{tx("col.becomes")}</th>
                  <th>{tx("col.here")}</th>
                </tr>
              </thead>
              <tbody>
                {shown.slice(0, 400).map((b) => (
                  <PreviewRow key={b.name} b={b} on={picked.has(b.name)} onToggle={() => toggle(b.name)} />
                ))}
              </tbody>
            </table>
          </div>
          <fieldset className="pp-bp-names">
            <legend>{tx("namesTitle")}</legend>
            <label><input type="radio" name="bp-names" checked={names === "add"} onChange={() => setNames("add")} /> {tx("namesAdd", { n: nameCount })}</label>
            <label><input type="radio" name="bp-names" checked={names === "only"} onChange={() => setNames("only")} /> {tx("namesOnly", { n: nameCount })}</label>
            <label><input type="radio" name="bp-names" checked={names === "none"} onChange={() => setNames("none")} /> {tx("namesNone")}</label>
          </fieldset>
        </>
      )}
      {tooMany && <p className="pp-warning">{tx("tooMany", { room: p.room, n: adding })}</p>}
      <div className="row pp-bp-actions">
        <button type="button" className="btn primary" disabled={chosen.length === 0 || tooMany} onClick={() => onBring(chosen, names)}>
          {replacing > 0 ? tx("bringReplace", { n: adding, r: replacing }) : tx("bring", { n: adding })}
        </button>
        <button type="button" className="btn" onClick={onCancel}>{tx("cancel")}</button>
        <span className="muted">{tx("bringNote")}</span>
      </div>
    </div>
  );
}

export function NamedBots({ people, catalog, names, problems, onChange, onNames }: {
  people: People;
  catalog: Catalog;
  names: string[];
  problems: Problem[];
  onChange: (p: People) => void;
  /** add these names to the regulars' names, or (only) make them the only ones */
  onNames: (list: string[], only: boolean) => void;
}) {
  const toast = useToast();
  const ask = useConfirm();
  const [preview, setPreview] = useState<BpPreview | null>(null);
  const [opening, setOpening] = useState(false);
  const [sel, setSel] = useState<number | null>(null);
  const [q, setQ] = useState("");
  const [newName, setNewName] = useState("");
  const fixed = people.fixed ?? [];
  const archetypes = people.archetypes.map((a) => a.name);
  const setFixed = (list: Fixed[]) => onChange({ ...people, fixed: list });
  const list = useMemo(() => fixed.map((f, i) => ({ f, i })).filter(({ f }) => !q.trim() || f.name.toLowerCase().includes(q.trim().toLowerCase())), [fixed, q]);
  const open = async () => {
    setOpening(true);
    try {
      const r = await previewBotProfile(people, names);
      if (r.cancelled) return;
      if (r.error) return toast(serverText(r), true);
      setPreview(r);
    } finally {
      setOpening(false);
    }
  };
  const bring = async (bots: BpBot[], mode: "add" | "only" | "none") => {
    if (mode === "only" && !(await ask(tx("onlyAsk", { n: names.length, m: bots.length }), { ok: tx("onlyOk"), danger: true }))) return;
    const replaced = new Set(bots.filter((b) => b.status === "named").map((b) => bare(b.name)));
    const kept = fixed.filter((f) => !replaced.has(bare(f.name)));
    // (a named bot brought in again keeps the man or woman chosen for it)
    setFixed([...kept, ...bots.map((b) => (b.was?.sex ? { ...b.fixed, sex: b.was.sex } : b.fixed))]);
    if (mode !== "none") onNames(bots.map((b) => b.name), mode === "only");
    setPreview(null);
    toast(tx("brought", { n: bots.length }));
  };
  const add = () => {
    const n = newName.trim();
    if (!n || fixed.some((f) => bare(f.name) === bare(n))) return;
    setFixed([...fixed, { name: n, arch: "-", traits: [], aim: null, reflexes: null, aggression: null, teamwork: null, sex: "", other: [] }]);
    setSel(fixed.length);
    setNewName("");
  };
  const remove = (i: number) => {
    setFixed(fixed.filter((_, j) => j !== i));
    setSel(null);
  };
  const ofLine = (i: number) => problems.filter((p) => p.where === `fixed:${i}`);
  return (
    <div className="pp-named">
      <div className="panel">
        <h3>{tx("title")} <span className="muted pp-count">{fixed.length}</span></h3>
        <p className="muted pp-hint">{tx("intro")}</p>
        <div className="row pp-add">
          <BusyButton className="btn primary" busy={opening} label={tx("open")} busyLabel={tx("opening")} onClick={open} />
          <span className="muted">{tx("openNote")}</span>
        </div>
        <div className="row pp-add">
          <input className="search pp-newname" value={newName} placeholder={tx("addByHand")} aria-label={tx("addByHand")} maxLength={31} onChange={(e) => setNewName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
          <button type="button" className="btn" disabled={!newName.trim() || fixed.some((f) => bare(f.name) === bare(newName))} onClick={add}>{tx("add")}</button>
        </div>
      </div>
      {preview && <Preview p={preview} nameCount={names.length} onCancel={() => setPreview(null)} onBring={bring} />}
      <div className="panel">
        {fixed.length === 0 ? (
          <Empty plain title={tx("none")} text={tx("noneText")} />
        ) : (
          <>
            <input className="search" type="search" placeholder={tx("search")} aria-label={tx("search")} value={q} onChange={(e) => setQ(e.target.value)} />
            <ul className="pp-names pp-named-list">
              {list.slice(0, LIST_PAGE).map(({ f, i }) => {
                const style = styleOf(f);
                const errs = ofLine(i);
                return (
                  <li key={i} className="pp-name-row">
                    <strong className="pp-name-text">{f.name}</strong>
                    <span className="muted pp-who">
                      {f.arch !== "-" ? archLabel(f.arch) : tx("kindFromNameShort")}
                      {sexPickOf(f.sex) && ` · ${tr(sexPickOf(f.sex) === "f" ? "common:sexPick.woman" : "common:sexPick.man")}`}
                      {f.micspam && ` · ${tx("micspam")}: ${tx(f.micspam === "never" ? "micspamNever" : f.micspam === "music" ? "micspamMusic" : "micspamSound")}`}
                      {f.aim != null && ` · ${tx("aimIs", { n: f.aim, level: tx(`level.${levelOf(f.aim)}`) })}`}
                      {f.aggression != null && ` · ${tx("aggr", { n: f.aggression })}`}
                      {style && ` · ${word(style)}`}
                      {errs.some((p) => p.error) && <span className="pp-dot err" title={serverText(errs[0], "text")} />}
                    </span>
                    <span className="pp-name-actions">
                      <button type="button" className="btn small" aria-expanded={sel === i} onClick={() => setSel(sel === i ? null : i)}>{sel === i ? tx("close") : tx("edit")}</button>
                      <button type="button" className="btn small" aria-label={tx("removeIt", { name: f.name })} onClick={() => remove(i)}>{tx("remove")}</button>
                    </span>
                    {sel === i && <NamedForm f={f} archetypes={archetypes} kinds={people.archetypes} catalog={catalog} problems={errs} onChange={(x) => setFixed(fixed.map((y, j) => (j === i ? x : y)))} />}
                  </li>
                );
              })}
            </ul>
            {list.length > LIST_PAGE && <p className="muted">{tx("showingFirst", { n: LIST_PAGE })}</p>}
          </>
        )}
      </div>
    </div>
  );
}

export type { Num };
