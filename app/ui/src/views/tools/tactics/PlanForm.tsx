// The open plan's settings: when it's used, and its groups with their stops. What most plans don't
// need is folded away under "More", for the plan, a group or a stop.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { Info } from "../../../ui";
import { modeName } from "../../../gameText";
import { Check } from "../common";
import { healthOptions } from "../health/healthApi";
import { tr, type Vars } from "../../../i18n";
import type { Vec3 } from "../viewer/coords";
import { COLORS, type Pick } from "./PlanMap";
import type { NavGraph } from "./route";
import { group as newGroup, stop as newStop, withoutGroup, type Problem } from "./plans";
import { cleanName, plainName, throwsOf, withOpt, type Group, type Opts, type Plan, type Result, type Stop, type TacticsFile, type Throw } from "./tacticsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");

/** What the next click on the map puts down. */
export type Arm = { group: number; kind: "stops" | "post" };
/** (`key`: edits with the same one, close together, are one step back) */
export type Edit = (next: Plan, key?: string) => void;

type Opt = readonly [value: string, label: string];
/** A choice; a value the app doesn't know (a newer file's) is kept and shown as it is. */
function Choice({ label, value, options, onPick, info, name }: { label: string; value: string; options: readonly Opt[]; onPick: (v: string) => void; info?: string; /** for a screen reader, when the label isn't on show */ name?: string }) {
  const box = (
    <select value={value} aria-label={name ?? label} onChange={(e) => onPick(e.target.value)}>
      {options.map(([v, l]) => (
        <option key={v} value={v}>{l}</option>
      ))}
      {!options.some(([v]) => v === value) && <option value={value}>{value}</option>}
    </select>
  );
  return name ? box : (
    <label className="tc-field">
      <span>{label}{info && <Info text={info} />}</span>
      {box}
    </label>
  );
}
function Num({ label, value, min, max, info, unit, placeholder, onChange }: { label: string; value: string; min: number; max: number; info?: string; unit?: string; placeholder?: string; onChange: (v: string) => void }) {
  return (
    <label className="tc-field">
      <span>{label}{info && <Info text={info} />}</span>
      <span className="tc-num">
        <input
          type="number" min={min} max={max} value={value} placeholder={placeholder} aria-label={label}
          onChange={(e) => {
            const n = Math.round(Number(e.target.value));
            onChange(e.target.value === "" || !Number.isFinite(n) ? "" : String(Math.max(0, Math.min(max, n))));
          }}
          onBlur={() => value && Number(value) < min && onChange(String(min))}
        />
        {unit && <span className="muted">{unit}</span>}
      </span>
    </label>
  );
}
function More({ children, label, changed }: { children: () => ReactNode; label: string; changed: boolean }) {
  const [open, setOpen] = useState(false);
  return (
    <details className="tc-more" onToggle={(e) => setOpen((e.currentTarget as HTMLDetailsElement).open)}>
      <summary>
        {label}
        {changed && <i className="tc-changed" title={tx("moreSet")} aria-label={tx("moreSet")} />}
      </summary>
      {open && <div className="tc-more-in">{children()}</div>}
    </details>
  );
}
const has = (o: Opts, ...keys: string[]) => keys.some((k) => o[k]);
const opts = (prefix: string, values: string) => values.split(" ").map((v) => [v, tx(`${prefix}.${v}`)] as const);

export function PlanForm({ map, plan, others, limits, saved, nav, placeOf, problems, picked, arm, result, onEdit, onName, onNameDone, onPick, onArm, onDuplicate, onRemove, onNames, locked }: {
  map: string;
  plan: Plan;
  /** the side's other plans */
  others: Plan[];
  limits: TacticsFile["limits"];
  saved: Throw[];
  nav: NavGraph;
  placeOf: (at: Vec3) => string;
  problems: Problem[];
  picked: Pick | null;
  arm: Arm | null;
  /** how it did in games */
  result?: Result;
  onEdit: Edit;
  onName: (name: string) => void;
  onNameDone: () => void;
  onPick: (p: Pick | null) => void;
  onArm: (a: Arm | null) => void;
  /** none: there can't be more */
  onDuplicate?: () => void;
  onRemove: () => void;
  /** the map's nav has no place names: where to add them (Callouts) */
  onNames?: () => void;
  /** a built-in plan: shown as one's own are, nothing can be changed; this goes above it (what it is, Copy) */
  locked?: ReactNode;
}) {
  const set = (key: string, v: string) => onEdit({ ...plan, opts: withOpt(plan.opts, key, v) }, `plan.${key}`);
  const setGroup = (gi: number, g: Group, key?: string) => onEdit({ ...plan, groups: plan.groups.map((x, j) => (j === gi ? g : x)) }, key && `g${gi}.${key}`);
  const bad = problems.find((p) => p.kind !== "noWay");
  const o = plan.opts;
  const body = (
    <>
      <section className="tools-panel">
        <label className="tc-field">
          <span>{tx("planName")}</span>
          <input className="search" value={plan.name} aria-invalid={!!bad} onChange={(e) => onName(cleanName(e.target.value, limits.name))} onBlur={onNameDone} />
        </label>
        {bad && <p className="tc-bad small-note" role="alert">{tx(`problem.${bad.kind}`)}</p>}
        <p className="small-note muted">{tx("sayIt")}</p>
        {onNames && (
          <p className="small-note muted" data-note="no-places">
            {tx("noPlaces")} <button type="button" className="link inline" onClick={onNames}>{tx("addPlaces")}</button>
          </p>
        )}
        <div className="tc-two">
          <Choice label={tx("useIt")} value={o.when ?? "any"} options={opts("when", "any pistol broke")} onPick={(v) => set("when", v === "any" ? "" : v)} />
          <Choice label={tx("howOften")} value={o.often ?? "normal"} options={opts("often", "rarely normal often never")} onPick={(v) => set("often", v === "normal" ? "" : v)} />
        </div>
        <More label={tx("more")} changed={has(o, "modes", "min", "extras", "buy", "deadline", "limit") || plan.finish.length > 0 || !!plan.otherwise}>
          {() => (
            <>
              <div className="tc-two">
                <Choice label={tx("buy")} value={o.buy ?? ""} options={opts("buys", "save force").reduce<Opt[]>((l, x) => [...l, x], [["", tx("buys.any")]])} onPick={(v) => set("buy", v)} />
                <Choice
                  label={tx("extras")} info={tx("extrasInfo")} value={o.extras ?? ""}
                  options={[["", tx("extrasBy.auto")], ...opts("extrasBy", "big even free"), ...plan.groups.map((g, i) => [String(i + 1), g.name || tx("groupN", { n: i + 1 })] as const)]}
                  onPick={(v) => set("extras", v)}
                />
                <Num label={tx("min")} info={tx("minInfo")} value={o.min ?? ""} min={1} max={32} placeholder="2" onChange={(v) => set("min", v)} />
                <Num label={tx("limit")} info={tx("limitInfo")} value={o.limit ?? ""} min={1} max={99} placeholder={tx("noLimit")} onChange={(v) => set("limit", v)} />
                <Num label={tx("deadline")} info={tx("deadlineInfo")} value={o.deadline ?? ""} min={5} max={600} unit={tx("secs")} placeholder={tx("none")} onChange={(v) => set("deadline", v)} />
                <Choice label={tx("otherwise")} value={plan.otherwise} options={[["", tx("otherwiseNone")], ...others.map((p) => [p.name, p.name] as const)]} onPick={(v) => onEdit({ ...plan, otherwise: v })} />
              </div>
              <Finish plan={plan} others={others} max={limits.finish} onEdit={onEdit} />
              {result && <p className="small-note">{tx("record", { count: result.runs, won: result.won })}</p>}
              <Modes map={map} value={o.modes ?? ""} onChange={(v) => set("modes", v)} />
            </>
          )}
        </More>
        {!locked && (
          <div className="row">
            <button type="button" className="btn small" disabled={!onDuplicate} onClick={onDuplicate}>{tx("duplicate")}</button>
            <button type="button" className="btn small danger" onClick={onRemove}>{tx("removePlan")}</button>
          </div>
        )}
      </section>

      {plan.groups.map((g, gi) => (
        <GroupCard
          key={gi} g={g} gi={gi} plan={plan} limits={limits} saved={saved} nav={nav} placeOf={placeOf} picked={picked?.group === gi ? picked : null} arm={arm?.group === gi ? arm : null}
          broken={problems.filter((p) => p.kind === "noWay" && p.group === gi).map((p) => p.stop ?? 0)}
          onChange={(n, key) => setGroup(gi, n, key)} onPick={onPick} onArm={onArm}
          onRemove={plan.groups.length > 1 ? () => (onPick(null), onArm(null), onEdit(withoutGroup(plan, gi))) : undefined}
        />
      ))}
      {locked ? null : plan.groups.length >= limits.groups ? (
        <button type="button" className="btn tc-add-group" disabled>{tx("groupsFull", { count: limits.groups })}</button>
      ) : (
        <button
          type="button" className="btn tc-add-group"
          onClick={() => {
            // one from the biggest group, as far as the plan's head count goes
            const big = plan.groups.reduce((a, b) => (b.count > a.count ? b : a));
            const s = plan.groups[0].stops[0].at;
            const n = plan.groups.length;
            const g = newGroup(tx("groupN", { n: n + 1 }), 1, [newStop(nav.snap(s[0] + 120 * n, s[1], s[2]))]);
            onEdit({ ...plan, groups: [...plan.groups.map((x) => (x === big && big.count > 1 ? { ...x, count: x.count - 1 } : x)), g] });
            onArm({ group: n, kind: "stops" });
          }}
        >
          {tx("addGroup")}
        </button>
      )}
    </>
  );
  return (
    <aside className={`tools-side tc-form${locked ? " tc-locked" : ""}`} aria-label={tx("planSettings")}>
      {locked}
      {locked ? <fieldset disabled className="tc-locked-set">{body}</fieldset> : body}
    </aside>
  );
}

function Finish({ plan, others, max, onEdit }: { plan: Plan; others: Plan[]; max: number; onEdit: Edit }) {
  if (!others.length && !plan.finish.length) return null;
  const on = (n: string) => plan.finish.some((f) => plainName(f) === plainName(n));
  const gone = plan.finish.filter((f) => !others.some((p) => plainName(p.name) === plainName(f)));
  return (
    <fieldset className="tc-set">
      <legend>{tx("finish")} <Info text={tx("finishInfo")} /></legend>
      {[...others.map((p) => p.name), ...gone].map((n) => (
        <Check key={n} checked={on(n)} disabled={!on(n) && plan.finish.length >= max} label={n} onChange={(v) => onEdit({ ...plan, finish: v ? [...plan.finish, n] : plan.finish.filter((f) => plainName(f) !== plainName(n)) })} />
      ))}
    </fieldset>
  );
}

function Modes({ map, value, onChange }: { map: string; value: string; onChange: (v: string) => void }) {
  const q = useQuery({ queryKey: ["tools", "health", "options", map], queryFn: () => healthOptions(map), staleTime: 60_000, retry: false });
  // (Hide and Seek: Chase plays Hide and Seek's plans: gm_tactics tells the brain "hns" in both, so a plan
  // only for hns_chase would never play)
  const list = (q.data?.modes ?? []).filter((m) => m.id !== "hns_chase");
  const on = value.split(",").filter(Boolean);
  if (!list.length && !on.length) return null;
  const all = [...list.map((m) => ({ id: m.id, name: modeName(m) })), ...on.filter((id) => !list.some((m) => m.id === id)).map((id) => ({ id, name: id }))];
  // (the file's line takes 80 letters of them)
  const next = (id: string, v: boolean) => (v ? [...on, id] : on.filter((x) => x !== id)).join(",");
  return (
    <fieldset className="tc-set">
      <legend>{tx("modes")} <Info text={tx("modesInfo")} /></legend>
      <div className="tc-modes">
        {all.map((m) => (
          <Check key={m.id} checked={on.includes(m.id)} disabled={!on.includes(m.id) && next(m.id, true).length > 80} label={m.name} onChange={(v) => onChange(next(m.id, v))} />
        ))}
      </div>
    </fieldset>
  );
}

function GroupCard({ g, gi, plan, limits, saved, nav, placeOf, picked, arm, broken, onChange, onPick, onArm, onRemove }: {
  g: Group;
  gi: number;
  plan: Plan;
  limits: TacticsFile["limits"];
  saved: Throw[];
  nav: NavGraph;
  placeOf: (at: Vec3) => string;
  picked: Pick | null;
  arm: Arm | null;
  /** stops there's no way to */
  broken: number[];
  onChange: (g: Group, key?: string) => void;
  onPick: (p: Pick | null) => void;
  onArm: (a: Arm | null) => void;
  onRemove?: () => void;
}) {
  const set = (key: string, v: string) => onChange({ ...g, opts: withOpt(g.opts, key, v) }, key);
  const setStop = (k: number, s: Stop, key?: string) => onChange({ ...g, stops: g.stops.map((x, j) => (j === k ? s : x)) }, key && `${k}.${key}`);
  const name = g.name || tx("groupN", { n: gi + 1 });
  const arming = (kind: Arm["kind"]) => arm?.kind === kind;
  const place = (kind: Arm["kind"]) => onArm(arming(kind) ? null : { group: gi, kind });
  return (
    <section className="tools-panel tc-group" style={{ borderLeftColor: COLORS[gi % COLORS.length] }} aria-label={name}>
      <header>
        <input className="search" value={g.name} aria-label={tx("groupName")} placeholder={tx("groupN", { n: gi + 1 })} onChange={(e) => onChange({ ...g, name: cleanName(e.target.value, limits.name) }, "name")} onBlur={() => g.name !== g.name.trim() && onChange({ ...g, name: g.name.trim() }, "name")} />
        <span className="tc-count" role="group" aria-label={tx("howMany", { group: name })}>
          <button type="button" className="btn small" aria-label={tx("fewer", { group: name })} disabled={g.count <= 1} onClick={() => onChange({ ...g, count: g.count - 1 }, "count")}>−</button>
          <b>{g.count}</b>
          <button type="button" className="btn small" aria-label={tx("moreIn", { group: name })} disabled={g.count >= 16} onClick={() => onChange({ ...g, count: g.count + 1 }, "count")}>+</button>
        </span>
      </header>
      <ol className="tc-stops">
        {g.stops.map((s, k) => (k === 0 ? null : (
          <StopRow
            key={k} s={s} k={k} last={k === g.stops.length - 1} name={placeOf(s.at)} plan={plan} gi={gi} saved={saved} nav={nav}
            on={picked?.kind === "stops" && picked.i === k} broken={broken.includes(k)}
            onPick={() => onPick({ group: gi, kind: "stops", i: k })}
            onChange={(n, key) => setStop(k, n, key)}
            onRemove={() => (onPick(null), onChange({ ...g, stops: g.stops.filter((_, j) => j !== k) }))}
          />
        )))}
      </ol>
      <div className="row">
        <button type="button" className={`btn small${arming("stops") ? " primary" : ""}`} aria-pressed={arming("stops")} disabled={g.stops.length >= limits.stops} onClick={() => place("stops")}>
          {arming("stops") ? tx("clickMap") : g.stops.length >= limits.stops ? tx("stopsFull", { count: limits.stops }) : tx("addStop")}
        </button>
        {onRemove && <button type="button" className="btn small push" onClick={onRemove}>{tx("removeGroup")}</button>}
      </div>
      <More label={tx("more")} changed={has(g.opts, "for", "pri", "need", "gun", "move", "knife", "job", "rotate") || !!g.who || g.post.length > 0}>
        {() => (
          <>
            <div className="tc-two">
              <Choice label={tx("who")} info={tx("whoInfo")} value={g.opts.for ?? "any"} options={opts("kinds", "any awp entry support lurk bomb caller anchor rotator")} onPick={(v) => set("for", v === "any" ? "" : v)} />
              <Choice label={tx("job")} value={g.opts.job ?? ""} options={[["", tx("jobs.any")], ...opts("jobs", "entry trade flank bait alive")]} onPick={(v) => set("job", v)} />
              <Choice label={tx("gun")} info={tx("gunInfo")} value={g.opts.gun ?? "any"} options={opts("guns", "any awp rifle smg cheap save")} onPick={(v) => set("gun", v === "any" ? "" : v)} />
              <label className="tc-field">
                <span>{tx("bot")}<Info text={tx("botInfo")} /></span>
                <input className="search" value={g.who} placeholder={tx("anyone")} onChange={(e) => onChange({ ...g, who: cleanName(e.target.value, limits.name) }, "who")} onBlur={() => g.who !== g.who.trim() && onChange({ ...g, who: g.who.trim() }, "who")} />
              </label>
              <Choice label={tx("pri")} info={tx("priInfo")} value={g.opts.pri ?? "5"} options={opts("pris", "1 5 9")} onPick={(v) => set("pri", v === "5" ? "" : v)} />
            </div>
            <Check checked={g.opts.need === "1"} label={tx("need")} title={tx("needInfo")} onChange={(v) => set("need", v ? "1" : "")} />
            <Check checked={g.opts.move === "walk"} label={tx("quiet")} onChange={(v) => set("move", v ? "walk" : "")} />
            <Check checked={g.opts.knife === "1"} label={tx("knife")} title={tx("knifeInfo")} onChange={(v) => set("knife", v ? "1" : "")} />
            <Check checked={g.opts.rotate === "never"} label={tx("stay")} title={tx("stayInfo")} onChange={(v) => set("rotate", v ? "never" : "")} />
            <fieldset className="tc-set">
              <legend>{tx("post")} <Info text={tx(plan.side === "ct" ? "postInfoCt" : "postInfoT")} /></legend>
              {g.post.map((s, i) => (
                <div key={i} className={`tc-post${picked?.kind === "post" && picked.i === i ? " on" : ""}`}>
                  <button type="button" className="tc-link" onClick={() => onPick({ group: gi, kind: "post", i })}>{`${i + 1}. ${placeOf(s.at)}`}</button>
                  <X label={tx("removeSpot", { n: i + 1 })} onClick={() => (onPick(null), onChange({ ...g, post: g.post.filter((_, j) => j !== i) }))} />
                </div>
              ))}
              <button type="button" className={`btn small${arming("post") ? " primary" : ""}`} aria-pressed={arming("post")} disabled={g.post.length >= limits.stops} onClick={() => place("post")}>
                {arming("post") ? tx("clickMap") : g.post.length >= limits.stops ? tx("stopsFull", { count: limits.stops }) : tx("addSpot")}
              </button>
            </fieldset>
          </>
        )}
      </More>
    </section>
  );
}

const X = ({ label, onClick }: { label: string; onClick: () => void }) => (
  <button type="button" className="tc-x" aria-label={label} title={label} onClick={onClick}>×</button>
);

function StopRow({ s, k, last, name, plan, gi, saved, nav, on, broken, onPick, onChange, onRemove }: {
  s: Stop;
  k: number;
  last: boolean;
  name: string;
  plan: Plan;
  gi: number;
  saved: Throw[];
  nav: NavGraph;
  on: boolean;
  broken: boolean;
  onPick: () => void;
  onChange: (s: Stop, key?: string) => void;
  onRemove: () => void;
}) {
  const row = useRef<HTMLLIElement>(null);
  useEffect(() => {
    if (on) row.current?.scrollIntoView({ block: "nearest" });
  }, [on]);
  const set = (key: string, v: string) => onChange({ ...s, opts: withOpt(s.opts, key, v) }, key);
  const o = s.opts;
  const act = o.do ?? "go";
  const thrown = throwsOf(s);
  const setThrow = (n: number, v: string) => {
    const l = [...thrown];
    if (v) l[n] = v;
    else l.splice(n, 1);
    const next = { ...s, opts: withOpt(o, "throw", l.join(",")) };
    onChange(l.length ? next : { ...next, opts: withOpt(next.opts, "on", "") });
  };
  const changeAct = (v: string) => {
    let next = withOpt(o, "do", v === "go" ? "" : v);
    // (what only a wait, or only a hold, has)
    if (v !== "wait") for (const key of ["until", "group", "or"]) next = withOpt(next, key, "");
    if (v === "go") next = withOpt(next, "for", "");
    if (v !== "hold") next = withOpt(next, "on", "");
    onChange({ ...s, opts: next });
  };
  const nades: Opt[] = [["", tx("noThrow")], ...opts("nades", "flash smoke he")];
  const pickThrow = (n: number) => (
    <select key={n} value={thrown[n] ?? ""} aria-label={tx("throwAt", { place: name })} onChange={(e) => setThrow(n, e.target.value)}>
      {nades.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
      {saved.length > 0 && (
        <optgroup label={tx("savedThrows")}>
          {saved.map((t) => <option key={t.opts.id} value={`#${t.opts.id}`}>{t.name}</option>)}
        </optgroup>
      )}
      {thrown[n] && !nades.some(([v]) => v === thrown[n]) && !saved.some((t) => `#${t.opts.id}` === thrown[n]) && <option value={thrown[n]}>{tx("goneThrow")}</option>}
    </select>
  );
  const until = act !== "wait" ? "" : o.group ? "group" : o.for ? "for" : o.until ? "until" : "all";
  const ends = (o.or ?? "").split(",").filter(Boolean);
  // (on=contact is about a throw: without one it does nothing)
  const tuned = has(o, "for", "until", "group", "or", "yaw") || (!!o.on && thrown.length > 0) || thrown.length > 1;
  const floors = nav.floors(s.at[0], s.at[1]);
  const here = floors.reduce((b, f, i) => (Math.abs(f - s.at[2]) < Math.abs(floors[b] - s.at[2]) ? i : b), 0);
  return (
    <li ref={row} className={on ? "on" : ""} data-row={`${gi}-${k}`}>
      <div className="tc-stop-head">
        <button type="button" className="tc-link tc-stop-name" aria-pressed={on} onClick={onPick}>{`${k}. ${name}`}</button>
        <X label={tx("removeStop", { n: k })} onClick={onRemove} />
      </div>
      {broken && <p className="tc-bad small-note">{tx("problem.noWay")}</p>}
      <div className="tc-two">
        <select value={act} aria-label={tx("doAt", { place: name })} onChange={(e) => changeAct(e.target.value)}>
          {/* (there's no waiting at the end of it) */}
          {(last && act !== "wait" ? ["go", "hold"] : ["go", "wait", "hold"]).map((v) => <option key={v} value={v}>{tx(last && v === "go" ? "acts.end" : `acts.${v}`)}</option>)}
          {!["go", "wait", "hold"].includes(act) && <option value={act}>{act}</option>}
        </select>
        {pickThrow(0)}
      </div>
      {/* (on the picked one, and any that has something set) */}
      {(on || tuned) && <More label={tx("more")} changed={tuned}>
        {() => (
          <>
            {thrown.length > 0 && <div className="tc-two">{[1, 2].filter((n) => n <= thrown.length).map(pickThrow)}</div>}
            {act === "hold" && thrown.length > 0 && <Check checked={o.on === "contact"} label={tx("onContact")} onChange={(v) => set("on", v ? "contact" : "")} />}
            {act === "wait" && !last && (
              <div className="tc-two">
                <Choice
                  label={tx("waitFor")} value={until}
                  options={[["all", tx("waits.all")], ...(plan.groups.length > 1 ? [["group", tx("waits.group")] as const] : []), ["for", tx("waits.for")], ["until", tx("waits.until")]]}
                  onPick={(v) => {
                    let next = o;
                    for (const key of ["for", "until", "group"]) next = withOpt(next, key, "");
                    if (v === "for") next = withOpt(next, "for", "5");
                    if (v === "until") next = withOpt(next, "until", "30");
                    if (v === "group") next = withOpt(next, "group", String(plan.groups.findIndex((_, j) => j !== gi) + 1));
                    onChange({ ...s, opts: next });
                  }}
                />
                {until === "group" && <Choice label={tx("theGroup")} value={o.group} options={plan.groups.map((x, j) => [String(j + 1), x.name || tx("groupN", { n: j + 1 })] as const).filter((_, j) => j !== gi)} onPick={(v) => set("group", v)} />}
                {until === "for" && <Num label={tx("howLong")} value={o.for ?? ""} min={1} max={600} unit={tx("secs")} onChange={(v) => set("for", v || "1")} />}
                {until === "until" && <Num label={tx("intoRound")} value={o.until ?? ""} min={1} max={600} unit={tx("secs")} onChange={(v) => set("until", v || "1")} />}
              </div>
            )}
            {act === "wait" && !last && (
              <fieldset className="tc-set">
                <legend>{tx("goEarly")}</legend>
                {["contact", "kill", "smoke"].map((e) => <Check key={e} checked={ends.includes(e)} label={tx(`ends.${e}`)} onChange={(v) => set("or", (v ? [...ends, e] : ends.filter((x) => x !== e)).join(","))} />)}
              </fieldset>
            )}
            {act === "hold" && !last && (
              <div className="tc-two">
                <Num label={tx("howLong")} value={o.for ?? ""} min={1} max={600} placeholder="15" unit={tx("secs")} onChange={(v) => set("for", v)} />
                <Num label={tx("leaveBy")} info={tx("leaveByInfo")} value={o.until ?? ""} min={1} max={600} placeholder={tx("none")} unit={tx("secs")} onChange={(v) => set("until", v)} />
              </div>
            )}
            {act !== "go" && <Choice label={tx("facing")} value={o.yaw ?? ""} options={[["", tx("faces.auto")], ...["90", "45", "0", "315", "270", "225", "180", "135"].map((y) => [y, tx(`faces.${y}`)] as const)]} onPick={(v) => set("yaw", v)} />}
            {floors.length > 1 && (
              <Choice label={tx("floor")} value={String(here)} options={floors.map((_, i) => [String(i), tx(i === 0 ? "floors.low" : i === floors.length - 1 ? "floors.top" : "floors.mid")] as const)} onPick={(v) => onChange({ ...s, at: [s.at[0], s.at[1], floors[Number(v)]] })} />
            )}
          </>
        )}
      </More>}
    </li>
  );
}
