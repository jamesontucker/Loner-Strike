// Where it's used: the modes that have this class and who may pick it there, summed up in a line
// ("CTs can pick it in Classic"). A mode's whole class list and its settings are one click away.

import { Segmented } from "../../../ui";
import { MenuButton } from "../common/Menu";
import { ModesField } from "../common/StudioKit";
import type { ModeClasses } from "./classesApi";
import { Block, More, Problems, Slide } from "./parts";
import type { TabProps } from "./Editor";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export type ModeRow = ModeClasses & { name: string };
const words = (v: string) => v.split(/[\s,]+/).filter(Boolean);

export function WhereTab({ c, set, p, limits, readOnly, modes, busy, unsaved, loadsNext, onServers, onAdd, onRemove, onMode }: TabProps & {
  /** this game's modes; none yet: still read */
  modes: ModeRow[] | null;
  /** a mode's list is being saved */
  busy: boolean;
  unsaved: boolean;
  /** the running game doesn't have it yet */
  loadsNext: boolean;
  onServers?: () => void;
  onAdd: (id: string) => void;
  onRemove: (id: string) => void;
  /** a mode's whole list and settings (none: pick one there) */
  onMode: (id?: string) => void;
}) {
  const only = words(c.modes);
  const inIt = (m: ModeRow) => m.classes.find((x) => x.class === c.name);
  const on = (modes ?? []).filter(inIt);
  const works = on.filter((m) => !only.length || only.includes(m.id));
  const off = (modes ?? []).filter((m) => !works.includes(m));
  const seg = (k: "team" | "side" | "role", list: string[]) => <Segmented label={tx(`key.${k}`)} values={list.join(" ")} labels={list.map((x) => tx(`${k}.${x}`)).join("|")} current={c[k]} onPick={(v) => set(k, v)} />;
  /** what a mode's own list says about it */
  const how = (m: ModeRow) => {
    const team = inIt(m)?.team ?? "any";
    const clash = team !== "any" && c.team !== "any" && team !== c.team;
    const bits = [only.length && !only.includes(m.id) ? tx("where.keptOut") : "", clash ? tx("where.clash") : team !== "any" ? tx(`where.only.${team}`) : "", tx(`where.how.${m.pick}`)].filter(Boolean);
    return { text: bits.join(" "), bad: clash || (only.length > 0 && !only.includes(m.id)) };
  };
  const who = tx(`who.${c.team}`);
  const line = !modes ? "" : !works.length ? tx("where.nobody") : tx("where.somebody", { who, modes: works.map((m) => m.name).join(", ") });
  const limits2 = [only.length ? tx("key.modes") : "", c.limit > 0 ? tx("key.limit") : "", c.side !== "any" ? tx(`side.${c.side}`) : "", c.role !== "any" ? tx(`role.${c.role}`) : ""].filter(Boolean).join(", ");
  // what could keep someone from picking it, each with what it is for this class
  const checks: [boolean, string][] = [
    [works.length > 0, works.length ? tx("check.mode", { modes: works.map((m) => m.name).join(", ") }) : tx("check.noMode")],
    [!unsaved, unsaved ? tx("check.unsaved") : tx("check.saved")],
    [c.team === "any", tx(`check.team.${c.team}`)],
    ...(c.limit > 0 ? ([[false, tx("check.limit", { count: c.limit })]] as [boolean, string][]) : []),
    ...(c.side !== "any" ? ([[false, tx(`check.side.${c.side}`)]] as [boolean, string][]) : []),
    ...(c.role !== "any" ? ([[false, tx(`check.role.${c.role}`)]] as [boolean, string][]) : []),
    ...works.filter((m) => m.pick !== "menu").map((m): [boolean, string] => [false, `${m.name}: ${tx(`where.how.${m.pick}`)}`]),
    ...works.filter((m) => (inIt(m)?.team ?? "any") !== "any").map((m): [boolean, string] => [false, `${m.name}: ${tx(`where.only.${inIt(m)!.team}`)}`]),
    ...(loadsNext ? ([[false, tx("check.map")]] as [boolean, string][]) : []),
  ];
  return (
    <>
      <Block title={tx("where.modes")}>
        {!modes ? (
          <p className="muted">
            <span className="spinner" aria-hidden="true" /> {tx("modes.reading")}
          </p>
        ) : (
          <>
            <p className={`cl-line${works.length ? " on" : ""}`} role="status">
              {line}
            </p>
            {on.length > 0 && (
              <ul className="cl-loadout cl-on">
                {on.map((m) => {
                  const h = how(m);
                  return (
                    <li key={m.id}>
                      <span>
                        <strong>{m.name}</strong>
                        <small className={h.bad ? "cs-warning" : undefined}>{h.text}</small>
                      </span>
                      <button type="button" className="btn small" disabled={busy} aria-label={tx("where.settingsOf", { mode: m.name })} onClick={() => onMode(m.id)}>
                        {tx("where.settings")}
                      </button>
                      <button type="button" className="cl-x" disabled={busy} aria-label={tx("where.takeOut", { mode: m.name })} title={tx("where.takeOut", { mode: m.name })} onClick={() => onRemove(m.id)}>
                        ×
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
            {off.length > 0 && <MenuButton className={`btn cl-add${works.length ? "" : " next"}`} icon={false} align="start" disabled={busy} label={busy ? tx("busy.turningOn") : tx("plusMode")} items={off.map((m) => ({ label: m.name, onClick: () => onAdd(m.id) }))} />}
          </>
        )}
      </Block>
      <fieldset className="cl-plain" disabled={readOnly}>
        <Block title={tx("key.team")} problems={p("team")}>
          {seg("team", limits.teams)}
        </Block>
      </fieldset>
      <More label={tx("check.title")}>
        <ul className="cl-checks">
          {checks.map(([ok, text], i) => (
            <li key={i} className={ok ? "ok" : "no"}>
              <span aria-hidden="true">{ok ? "✓" : "!"}</span> {text}
            </li>
          ))}
          <li>
            <span aria-hidden="true">›</span> {tx("check.menu")}
          </li>
          {onServers && (
            <li>
              <span aria-hidden="true">›</span> {tx("check.server")}{" "}
              <button type="button" className="link inline" onClick={onServers}>
                {tx("sendServers")}
              </button>
            </li>
          )}
        </ul>
      </More>
      <More hint={limits2 || tx("moreHints.where")} open={p("limit", "bot", "side", "role", "modes").length > 0}>
        {modes && modes.length > 0 && (
          <div className="cl-under">
            <button type="button" className="btn small" onClick={() => onMode(on[0]?.id)}>
              {tx("where.lists")}
            </button>
          </div>
        )}
        <fieldset className="cl-plain" disabled={readOnly}>
          <Slide label={tx("key.limit")} value={c.limit} min={0} max={limits.ranges.find((x) => x.key === "limit")?.max ?? 32} top={10} says={c.limit > 0 ? tx("says.perTeam") : tx("noLimit")} problems={p("limit")} onChange={(v) => set("limit", v)} />
          <Block title={tx("key.modes")} note={tx("note.modes")} problems={p("modes")}>
            <ModesField value={c.modes} modes={modes ?? []} label={tx("key.modes")} empty={tx("modesAll")} onChange={(v) => set("modes", v)} />
          </Block>
          <Block title={tx("key.side")} problems={p("side")}>
            {seg("side", limits.sides)}
          </Block>
          <Block title={tx("key.role")} problems={p("role")}>
            {seg("role", limits.roles)}
          </Block>
          <label className="cl-field">
            <span>{tx("key.bot")}</span>
            <select value={c.bot} onChange={(e) => set("bot", e.target.value)} aria-label={tx("key.bot")}>
              {limits.bots.map((b) => (
                <option key={b} value={b}>
                  {tx(`botNote.${b}`)}
                </option>
              ))}
            </select>
          </label>
          <Problems list={p("bot")} />
        </fieldset>
      </More>
    </>
  );
}
