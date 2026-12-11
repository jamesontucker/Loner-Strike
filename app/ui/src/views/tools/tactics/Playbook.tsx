// The playbook: which plan a side runs when. A part left empty is the bots' own choice.

import { Info, Segmented } from "../../../ui";
import { tr, type Vars } from "../../../i18n";
import { plainName, type Book, type Plan, type Side, type Slot } from "./tacticsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");

const SLOTS: Slot[] = ["pistol", "won", "lost", "gun", "slump", "last"];

/** `max`: lines a side's playbook can have (tools/tactics/format.rs MAX_BOOK) */
export function Playbook({ side, plans, book, max, onChange }: { side: Side; /** the side's */ plans: Plan[]; book: Book | undefined; max: number; onChange: (b: Book, key?: string) => void }) {
  const b: Book = book ?? { side, order: false, lines: [] };
  const put = (slot: Slot, list: string[]) => {
    const others = b.lines.filter((l) => l.slot !== slot);
    const lines = [...others, ...list.map((plan) => ({ slot, plan }))];
    lines.sort((x, y) => SLOTS.indexOf(x.slot) - SLOTS.indexOf(y.slot));
    onChange({ ...b, lines });
  };
  const known = (n: string) => plans.find((p) => plainName(p.name) === plainName(n));
  return (
    <div className="tc-book">
      <section className="tools-panel tc-book-head">
        <h3>{tx(`book.title.${side}`)}</h3>
        <p className="small-note">{tx(plans.length ? "book.intro" : "book.none")}</p>
      </section>
      {SLOTS.map((slot) => {
        const list = b.lines.filter((l) => l.slot === slot).map((l) => l.plan);
        const gun = slot === "gun";
        return (
          <section key={slot} className={`tools-panel${gun ? " tc-book-gun" : ""}`} aria-label={tx(`book.slot.${slot}`)} data-slot={slot}>
            <h3>{tx(`book.slot.${slot}`)} <Info text={tx(`book.info.${slot}`)} /></h3>
            {list.length === 0 && <p className="small-note muted">{tx("book.auto")}</p>}
            {gun && list.length > 1 && <Segmented label={tx("book.how")} values="order mix" labels={[tx("book.order"), tx("book.mix")].join("|")} current={b.order ? "order" : "mix"} onPick={(v) => onChange({ ...b, order: v === "order" })} />}
            <ol className="tc-book-list">
              {list.map((plan, i) => (
                <li key={i}>
                  {gun && b.order && list.length > 1 && <span className="tc-book-n">{i + 1}</span>}
                  <select value={known(plan)?.name ?? plan} aria-label={tx("book.planN", { n: i + 1 })} onChange={(e) => put(slot, list.map((x, j) => (j === i ? e.target.value : x)))}>
                    <option value="">{tx("book.normal")}</option>
                    {plans.map((p) => <option key={p.name} value={p.name}>{p.name}</option>)}
                    {plan && !known(plan) && <option value={plan}>{tx("book.gone", { plan })}</option>}
                  </select>
                  {gun && b.order && list.length > 1 && (
                    <>
                      <button type="button" className="btn small" aria-label={tx("book.up", { n: i + 1 })} disabled={i === 0} onClick={() => put(slot, list.map((x, j) => (j === i ? list[i - 1] : j === i - 1 ? plan : x)))}>↑</button>
                      <button type="button" className="btn small" aria-label={tx("book.down", { n: i + 1 })} disabled={i === list.length - 1} onClick={() => put(slot, list.map((x, j) => (j === i ? list[i + 1] : j === i + 1 ? plan : x)))}>↓</button>
                    </>
                  )}
                  <button type="button" className="tc-x" aria-label={tx("book.remove", { n: i + 1 })} title={tx("book.remove", { n: i + 1 })} onClick={() => put(slot, list.filter((_, j) => j !== i))}>×</button>
                </li>
              ))}
            </ol>
            <button type="button" className="btn small" disabled={b.lines.length >= max} onClick={() => put(slot, [...list, plans[list.length % Math.max(1, plans.length)]?.name ?? ""])}>
              {b.lines.length >= max ? tx("book.full", { count: max }) : tx(list.length ? "book.another" : "book.add")}
            </button>
          </section>
        );
      })}
    </div>
  );
}
