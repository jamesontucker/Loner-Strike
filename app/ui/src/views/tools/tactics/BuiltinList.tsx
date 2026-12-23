// The map's built-in playbook on the Plans tab (builtin.ts): a side's plans by round type in the plans list, and
// what a built-in plan is above its settings (read only, Copy to my plans, which version plays and when it doesn't).

import { Segmented } from "../../../ui";
import { tr, type Vars } from "../../../i18n";
import { COLORS } from "./PlanMap";
import { groupsOf, slotsOf } from "./builtin";
import { headCount, type Book, type Builtin, type Plan, type Plays, type Replace, type Side } from "./tacticsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");

export type Version = "pro" | "main";
const styleName = (b: Builtin) => tr(`games:botStyle.${b.style}`);

/** "T: your plans play · CT: built-in plays" */
const sidesLine = (plays: Record<Side, Plays>) => (["t", "ct"] as const).map((s) => tx(`builtin.side.${plays[s]}`, { side: s.toUpperCase() })).join(" · ");

/** Per map: what one's own plans replace of the built-in playbook (the file's `replace` line, kept on Save), and what
 *  each side plays with the plans as they are here (none: the map has no built-in playbook). */
export function ReplaceChoice({ b, value, plays, onPick, busy }: { b: Builtin; value: Replace; plays: Record<Side, Plays>; onPick: (v: Replace) => void; busy?: boolean }) {
  if (b.kind === "none") return null;
  return (
    <section className="tc-replace" data-replace={value}>
      <label className="tc-replace-pick">
        <span className="small-note">{tx("builtin.replaceLabel")}</span>
        <select value={value} disabled={busy} onChange={(e) => onPick(e.target.value === "both" ? "both" : "sides")}>
          <option value="sides">{tx("builtin.replaceSides")}</option>
          <option value="both">{tx("builtin.replaceBoth")}</option>
        </select>
      </label>
      <p className="small-note" data-note="builtin-sides">{sidesLine(plays)}</p>
    </section>
  );
}

/** The side's built-in plans, in the plans list (none: the map has no era playbook). */
export function BuiltinList({ side, b, plays, ver, onVer, plans, book, viewing, onLook, onCopyAll, busy }: {
  side: Side;
  b: Builtin;
  /** what each side plays with the plans as they are here (builtin.ts playsOf) */
  plays: Record<Side, Plays>;
  ver: Version;
  onVer: (v: Version) => void;
  /** the side's, in the version shown */
  plans: Plan[];
  book: Book | undefined;
  /** the built-in plan open, by name */
  viewing: string | null;
  onLook: (name: string) => void;
  onCopyAll: () => void;
  busy?: boolean;
}) {
  if (b.kind !== "era") return null;
  const label = side.toUpperCase();
  if (!b.sides?.[side])
    return (
      <section className="tc-builtin" aria-label={tx("builtin.title")} data-builtin="none">
        <h3 className="tc-builtin-head">{tx("builtin.title")}</h3>
        <p className="small-note muted">{tx("builtin.notShipped", { side: label })}</p>
      </section>
    );
  const both = !!b.versions?.pro && !!b.versions?.main;
  const mine = plays[side] === "own";
  // (built-in plans that would play, off because one's own plans replace both sides)
  const offBoth = plays[side] === "none" && !!b.offers?.[side] && !b.plansOff;
  const status = mine ? tx("builtin.offOwnSide", { side: label }) : offBoth ? tx("builtin.offBoth") : b.playing === ver ? tx("builtin.onNow") : b.playing === "none" ? tx("builtin.offStyle") : tx("builtin.otherNow", { version: tx(`builtin.${b.playing}`) });
  return (
    <section className="tc-builtin" aria-label={tx("builtin.title")} data-builtin={side}>
      <h3 className="tc-builtin-head">{tx("builtin.title")}</h3>
      {both && <Segmented label={tx("builtin.version")} values="pro main" labels={[tx("builtin.pro"), tx("builtin.main")].join("|")} current={ver} onPick={(v) => onVer(v as Version)} />}
      <p className={`small-note${b.playing === ver && !mine && !offBoth ? "" : " muted"}`} data-note="builtin-status">{status}</p>
      {groupsOf(plans, book).map((g) => (
        <div key={g.slot} className="tc-builtin-group" data-slot={g.slot}>
          <h4>{g.slot === "more" ? tx("builtin.more") : tx(`book.slot.${g.slot}`)}</h4>
          {g.plans.map((p) => (
            <button key={p.name} type="button" className="tc-plan builtin" aria-pressed={viewing === p.name} onClick={() => onLook(p.name)}>
              <strong>{p.name}</strong>
              <span>{tx("bots", { count: headCount(p) })}</span>
              <span className="tc-plan-groups">{p.groups.map((x, gi) => <i key={gi} style={{ background: COLORS[gi % COLORS.length], flexGrow: x.count }} />)}</span>
            </button>
          ))}
        </div>
      ))}
      <button type="button" className="btn small" disabled={busy} onClick={onCopyAll}>{tx("builtin.copyAll")}</button>
    </section>
  );
}

/** Above a built-in plan's settings: what it is, Copy to my plans, and which version plays on this map, when. */
export function BuiltinHead({ b, plan, book, ver, replace, sides, onCopy, busy }: { b: Builtin; plan: Plan; book: Book | undefined; ver: Version; replace: Replace; /** what each side plays (playsOf) */ sides: Record<Side, Plays>; onCopy: () => void; busy?: boolean }) {
  const slots = slotsOf(plan, book);
  const style = styleName(b);
  const plays = b.playing === "pro" ? tx("builtin.playsPro", { style }) : b.playing === "main" ? tx("builtin.playsMain", { style }) : tx("builtin.playsNone", { style });
  return (
    <section className="tools-panel tc-builtin-card" data-builtin-plan={plan.name}>
      <p className="tc-builtin-tag">{tx("builtin.readOnly")}</p>
      <p className="small-note">{slots.length ? tx("builtin.inRounds", { rounds: slots.map((s) => tx(`book.slot.${s}`)).join(", ") }) : tx("builtin.calledOnly")}</p>
      <button type="button" className="btn primary small" disabled={busy} onClick={onCopy}>{tx("builtin.copy")}</button>
      <p className="small-note muted" data-note="builtin-plays">{plays}</p>
      <p className="small-note" data-note="builtin-sides">{sidesLine(sides)}</p>
      <p className={`small-note${b.own ? "" : " muted"}`} data-note="builtin-own">{tx(replace === "sides" ? "builtin.ownRuleSides" : b.own ? "builtin.ownWins" : "builtin.ownRule")}</p>
      {b.plansOff && <p className="small-note" data-note="builtin-off">{tx("builtin.plansOff")}</p>}
      {b.installed && b.installed[ver] === false && <p className="small-note muted" data-note="builtin-missing">{tx("builtin.notInstalled")}</p>}
      <p className="small-note muted">{tx("builtin.career")}</p>
    </section>
  );
}
