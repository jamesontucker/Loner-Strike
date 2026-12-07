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

export function WhereTab({ c, set, p, limits, readOnly, modes, busy, unsaved, loadsNext, teamChanged, onServers, onSave, onAdd, onRemove, onEveryone, onMode }: TabProps & {
  /** this game's modes; none yet: still read */
  modes: ModeRow[] | null;
  /** a mode's list is being saved */
  busy: boolean;
  unsaved: boolean;
  /** the running game doesn't have it yet */
  loadsNext: boolean;
  /** who can pick it isn't what's saved */
  teamChanged: boolean;
  onServers?: () => void;
  onSave: () => void;
  onAdd: (id: string) => void;
  onRemove: (id: string) => void;
  /** both teams may have it: in the class and in these modes' own lists */
  onEveryone: (ids: string[]) => void;
  /** a mode's whole list and settings (none: pick one there) */
  onMode: (id?: string) => void;
}) {
  const only = words(c.modes);
  // (its team was just changed: saving takes the modes' own team limits off it)
  const inIt = (m: ModeRow) => {
    const x = m.classes.find((y) => y.class === c.name);
    return x && teamChanged ? { ...x, team: "any" } : x;
  };
  const on = (modes ?? []).filter(inIt);
  const works = on.filter((m) => !only.length || only.includes(m.id));
  const off = (modes ?? []).filter((m) => !works.includes(m));
  const seg = (k: "team" | "side" | "role", list: string[]) => <Segmented label={tx(`key.${k}`)} values={list.join(" ")} labels={list.map((x) => tx(`${k}.${x}`)).join("|")} current={c[k]} onPick={(v) => set(k, v)} />;
  /** the team that really can: the class's own and the mode's, both */
  const teamIn = (m: ModeRow) => {
    const team = inIt(m)?.team ?? "any";
    return team === "any" ? c.team : c.team === "any" || c.team === team ? team : "none";
  };
  /** what a mode's own list says about it */
  const how = (m: ModeRow) => {
    const team = inIt(m)?.team ?? "any";
    const out = only.length > 0 && !only.includes(m.id);
    // (the mode narrows it further than the class does)
    const narrow = team !== "any" && team !== c.team;
    return { text: [out ? tx("where.keptOut") : "", narrow ? tx(`where.only.${team}`) : "", tx(`where.how.${m.pick}`)].filter(Boolean).join(" "), bad: out || narrow, narrow };
  };
  // who can, where: one sentence for each group of modes that's alike
  const groups = new Map<string, string[]>();
  for (const m of works) {
    const k = teamIn(m) === "none" ? "none" : `${m.pick === "menu" ? "pick" : "get"}.${teamIn(m)}`;
    groups.set(k, [...(groups.get(k) ?? []), m.name]);
  }
  const line = !works.length ? tx("where.nobody") : [...groups].map(([k, names]) => tx(`where.line.${k}`, { modes: names.join(", ") })).join(" ");
  const limits2 = [only.length ? tx("key.modes") : "", c.limit > 0 ? tx("key.limit") : "", c.side !== "any" ? tx(`side.${c.side}`) : "", c.role !== "any" ? tx(`role.${c.role}`) : ""].filter(Boolean).join(", ");
  // what could keep someone from picking it, each with what it is for this class and the way out
  type Check = { ok: boolean; text: string; fix?: string; run?: () => void };
  const fixable = (k: string, run: () => void) => (readOnly ? {} : { fix: tx(`check.fix.${k}`), run });
  const narrowed = works.filter((m) => (inIt(m)?.team ?? "any") !== "any");
  const checks: Check[] = [
    works.length ? { ok: true, text: tx("check.mode", { modes: works.map((m) => m.name).join(", ") }) } : { ok: false, text: tx("check.noMode") },
    unsaved ? { ok: false, text: tx("check.unsaved"), fix: tx("save"), run: onSave } : { ok: true, text: tx("check.saved") },
    // (the class's own team and the modes': one thing to whoever is kept out, so one way out)
    c.team === "any" && !narrowed.length ? { ok: true, text: tx("check.team.any") } : { ok: false, text: c.team !== "any" ? tx(`check.team.${c.team}`) : narrowed.map((m) => tx("check.modeTeam", { mode: m.name, who: tx(`team.${inIt(m)!.team}`) })).join(" "), ...(readOnly && c.team !== "any" ? {} : { fix: tx("check.fix.everyone"), run: () => onEveryone(narrowed.map((m) => m.id)) }) },
    ...works.filter((m) => m.pick !== "menu").map((m): Check => ({ ok: false, text: `${m.name}: ${tx(`where.how.${m.pick}`)}`, fix: tx("where.change"), run: () => onMode(m.id) })),
    ...(c.limit > 0 ? [{ ok: false, text: tx("check.limit", { count: c.limit }), ...fixable("limit", () => set("limit", 0)) }] : []),
    ...(c.side !== "any" ? [{ ok: false, text: tx(`check.side.${c.side}`), ...fixable("both", () => set("side", "any")) }] : []),
    ...(c.role !== "any" ? [{ ok: false, text: tx(`check.role.${c.role}`), ...fixable("both", () => set("role", "any")) }] : []),
    ...(loadsNext ? [{ ok: false, text: tx("check.map") }] : []),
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
                      {h.narrow && (
                        <button type="button" className="btn small" disabled={busy} onClick={() => onEveryone([m.id])}>
                          {tx("check.fix.everyone")}
                        </button>
                      )}
                      <button type="button" className="btn small" disabled={busy} aria-label={tx("where.settingsOf", { mode: m.name })} onClick={() => onMode(m.id)}>
                        {tx("where.change")}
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
          {checks.map((k, i) => (
            <li key={i} className={k.ok ? "ok" : "no"}>
              <span aria-hidden="true">{k.ok ? "✓" : "!"}</span> {k.text}{" "}
              {k.fix && (
                <button type="button" className="btn small" disabled={busy} onClick={k.run}>
                  {k.fix}
                </button>
              )}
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
