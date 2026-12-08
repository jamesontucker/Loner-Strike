// Weapons: what players of the class start with, and (More) what they may use.

import { useState } from "react";
import { useLeaveFor } from "../common/shell";
import { Segmented } from "../../../ui";
import { matches, searchWords } from "../common/search";
import { customName, customValue, useCustomWeapons } from "../common/WeaponPicker";
import { STOCK } from "../weapons/stock";
import { Block, Gallery, More } from "./parts";
import type { TabProps } from "./Editor";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const GEAR: [string, string][] = [["knife", "Knife"], ["hegrenade", "HE grenade"], ["flashbang", "Flashbang"], ["smokegrenade", "Smoke grenade"], ["c4", "C4"]];
/** The stock weapons and items a class can be given or named with. */
const STOCK_GIVE: [string, string][] = [GEAR[0], ...STOCK.map((s) => [s.id, s.label] as [string, string]), ...GEAR.slice(1)];
const KINDS = ["pistol", "smg", "shotgun", "rifle", "sniper", "mg"];
/** A weapon by the name players know. */
export const weaponLabel = (w: string, custom: { name: string; display: string }[]) => {
  const own = customName(w);
  return own ? custom.find((x) => x.name === own)?.display || own : (STOCK_GIVE.find(([v]) => v === w)?.[1] ?? w);
};
const words = (v: string) => v.split(/\s+/).filter(Boolean);

/** Every weapon there is, as buttons: yours first, then the game's by kind. */
function WeaponGallery({ has, onPick, onClose }: { /** what it starts with already */ has: string[]; onPick: (v: string) => void; onClose: () => void }) {
  const leaveFor = useLeaveFor();
  const custom = useCustomWeapons();
  const [q, setQ] = useState("");
  const w = searchWords(q);
  const groups: [string, [string, string][]][] = [
    [tx("wkind.yours"), custom.map((c) => [customValue(c.name), c.display || c.name])],
    ...KINDS.map((k): [string, [string, string][]] => [tx(`wkind.${k}`), STOCK.filter((s) => s.cls === k).map((s) => [s.id, s.label])]),
    [tx("wkind.gear"), GEAR],
  ];
  return (
    <Gallery title={tx("addWeapon")} onClose={onClose}>
      <input className="search cl-find" type="search" placeholder={tx("findWeapon")} aria-label={tx("findWeapon")} value={q} onChange={(e) => setQ(e.target.value)} />
      <div className="cl-arms">
        {groups.map(([title, list], i) => {
          const hit = list.filter(([, l]) => matches(w, l, title));
          if (!hit.length && (i > 0 || q)) return null;
          return (
            <section key={title} aria-label={title}>
              <h3>{title}</h3>
              {hit.length ? (
                <div className="cl-arm-list">
                  {hit.map(([v, l]) => (
                    <button key={v} type="button" className="btn" aria-pressed={has.includes(v)} data-weapon={v} onClick={() => onPick(v)}>
                      {has.includes(v) && "✓ "}
                      {l}
                    </button>
                  ))}
                </div>
              ) : (
                <p className="cl-note">{tx("noneOfYours")}</p>
              )}
              {i === 0 && !q && (
                <button type="button" className="link inline" onClick={() => (onClose(), void leaveFor("weapons"))}>
                  {tx("openWeapons")}
                </button>
              )}
            </section>
          );
        })}
      </div>
    </Gallery>
  );
}

/** Words picked from the weapon classes, stock weapons and your custom ones (allow / forbid). */
function WordsField({ value, classes, label, onChange }: { value: string; classes: string[]; label: string; onChange: (v: string) => void }) {
  const custom = useCustomWeapons();
  const list = words(value);
  const nameOf = (w: string) => (classes.includes(w) ? tx(`wclass.${w}`) : customName(w) ? custom.find((c) => customValue(c.name) === w)?.display || customName(w)! : (STOCK_GIVE.find(([v]) => v === w)?.[1] ?? w));
  return (
    <div className="ws-sounds">
      {list.map((w) => (
        <span key={w} className="ws-chip">
          <span>{nameOf(w)}</span>
          <button type="button" className="link inline" aria-label={tx("takeOut", { name: nameOf(w) })} onClick={() => onChange(list.filter((x) => x !== w).join(" "))}>
            ×
          </button>
        </span>
      ))}
      <select
        value=""
        aria-label={label}
        onChange={(e) => {
          if (e.target.value && !list.includes(e.target.value)) onChange([...list, e.target.value].join(" "));
        }}
      >
        <option value="">{tx("addWord")}</option>
        <optgroup label={tx("weaponKinds")}>
          {classes.map((c) => (
            <option key={c} value={c}>
              {tx(`wclass.${c}`)}
            </option>
          ))}
        </optgroup>
        <optgroup label={tr("toolsCommon:weaponPicker.stock")}>
          {STOCK_GIVE.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </optgroup>
        {custom.length > 0 && (
          <optgroup label={tr("toolsCommon:weaponPicker.yours")}>
            {custom.map((c) => (
              <option key={c.name} value={customValue(c.name)}>
                {c.display || c.name}
              </option>
            ))}
          </optgroup>
        )}
      </select>
    </div>
  );
}

export function WeaponsTab({ c, set, p, limits, readOnly }: TabProps) {
  const custom = useCustomWeapons();
  const [adding, setAdding] = useState(false);
  const given = words(c.weapons);
  const nameOf = (w: string) => {
    const own = customName(w);
    return own && !custom.some((x) => x.name === own) ? tr("toolsCommon:weaponPicker.missing", { name: own }) : weaponLabel(w, custom);
  };
  return (
    <>
      <Block title={tx("key.weapons")} problems={p("weapons", "strip")}>
        {given.length > 0 ? (
          <ul className="cl-loadout">
            {given.map((w, i) => (
              <li key={w + i}>
                <strong>{nameOf(w)}</strong>
                {customName(w) && <span className="cs-tag own">{tx("yours")}</span>}
                {!readOnly && (
                  <button type="button" className="cl-x" aria-label={tx("takeOut", { name: nameOf(w) })} onClick={() => set("weapons", given.filter((_, j) => j !== i).join(" "))}>
                    ×
                  </button>
                )}
              </li>
            ))}
          </ul>
        ) : (
          <p className="cl-note">{tx(c.strip >= 1 ? "weaponsNothing" : "weaponsMode")}</p>
        )}
        {given.length < limits.maxWeapons && !readOnly && (
          <button type="button" className="btn cl-add" onClick={() => setAdding(true)}>
            {tx("plusWeapon")}
          </button>
        )}
      </Block>
      {(given.length > 0 || c.strip >= 1) && (
        <Block title={tx("stripTitle")}>
          <Segmented label={tx("stripTitle")} values="0 1" labels={[tx("strip.keep"), tx("strip.only")].join("|")} current={c.strip >= 1 ? "1" : "0"} onPick={(v) => set("strip", Number(v))} />
        </Block>
      )}
      <More open={p("allow", "forbid").length > 0} hint={[c.allow ? tx("key.allow") : "", c.forbid ? tx("key.forbid") : ""].filter(Boolean).join(", ") || tx("moreHints.weapons")}>
        <Block title={tx("key.allow")} note={tx("note.allow")} problems={p("allow")}>
          <WordsField value={c.allow} classes={limits.weaponClasses} label={tx("key.allow")} onChange={(v) => set("allow", v)} />
        </Block>
        <Block title={tx("key.forbid")} note={tx("note.forbid")} problems={p("forbid")}>
          <WordsField value={c.forbid} classes={limits.weaponClasses} label={tx("key.forbid")} onChange={(v) => set("forbid", v)} />
        </Block>
      </More>
      {adding && (
        <WeaponGallery
          has={given}
          onClose={() => setAdding(false)}
          onPick={(v) => {
            set("weapons", [...given, v].join(" "));
            setAdding(false);
          }}
        />
      )}
    </>
  );
}
